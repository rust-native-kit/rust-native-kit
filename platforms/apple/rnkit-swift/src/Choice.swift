// Checkbox, radio button, select, date and time. AppKit has all of them.
// UIKit has no checkbox or radio button: those are a system button with the
// system's symbol.
import Foundation
#if os(macOS)
import AppKit
typealias ChoiceView = NSView
typealias ChoiceColor = NSColor
#else
import UIKit
typealias ChoiceView = UIView
typealias ChoiceColor = UIColor
#endif

private let utc: Calendar = {
    var calendar = Calendar(identifier: .gregorian)
    calendar.timeZone = TimeZone(secondsFromGMT: 0)!
    return calendar
}()
// Days count from 1900-01-01.
private let first: Double = -25567 * 86400

@MainActor
protocol Choice: AnyObject {
    var choice: UInt16 { get set }
    func name(_ label: String)
    func tint(_ color: ChoiceColor)
}

private func day(_ value: UInt16) -> Date { Date(timeIntervalSince1970: first + Double(value) * 86400) }
private func minute(_ value: UInt16) -> Date { Date(timeIntervalSince1970: Double(value) * 60) }
private func number(_ date: Date, time: Bool) -> UInt16 {
    let seconds = date.timeIntervalSince1970
    if time { return UInt16(Int((seconds / 60).rounded(.down)) % 1440) }
    return UInt16(max(0, min(65535, ((seconds - first) / 86400).rounded(.down))))
}

#if os(macOS)
/// AppKit draws the mark only in the accent color of the system. Title, focus
/// ring, keyboard and VoiceOver stay with the button.
private final class MarkCell: NSButtonCell {
    var tint = NSColor.controlAccentColor
    var radio = false
    override func drawImage(_ image: NSImage, withFrame frame: NSRect, in view: NSView) {
        let side: CGFloat = 16
        let box = NSRect(x: frame.midX - side / 2, y: frame.midY - side / 2, width: side, height: side)
        let edge = box.insetBy(dx: 0.75, dy: 0.75)
        let shape = radio ? NSBezierPath(ovalIn: edge) : NSBezierPath(roundedRect: edge, xRadius: 3.5, yRadius: 3.5)
        let alpha: CGFloat = isEnabled ? 1 : 0.4
        shape.lineWidth = 1.5
        guard state == .on else {
            NSColor(white: 0.5, alpha: (isHighlighted ? 1 : 0.8) * alpha).setStroke()
            shape.stroke()
            return
        }
        let color = tint.withAlphaComponent(alpha)
        color.setStroke()
        color.setFill()
        shape.stroke()
        if radio {
            NSBezierPath(ovalIn: box.insetBy(dx: 4, dy: 4)).fill()
            return
        }
        shape.fill()
        let tick = NSBezierPath()
        // The view counts from the top.
        let up: CGFloat = view.isFlipped ? 1 : -1
        tick.move(to: NSPoint(x: box.midX - 3.6, y: box.midY + 0.2 * up))
        tick.line(to: NSPoint(x: box.midX - 1, y: box.midY + 2.8 * up))
        tick.line(to: NSPoint(x: box.midX + 3.8, y: box.midY - 3 * up))
        tick.lineWidth = 1.8
        tick.lineCapStyle = .round
        tick.lineJoinStyle = .round
        NSColor.white.setStroke()
        tick.stroke()
    }
}
private final class MarkButton: NSButton, Choice {
    override class var cellClass: AnyClass? {
        get { MarkCell.self }
        set { }
    }
    var choice: UInt16 {
        get { state == .on ? 1 : 0 }
        set { state = newValue == 0 ? .off : .on }
    }
    func name(_ label: String) { title = label }
    func tint(_ color: NSColor) {
        (cell as? MarkCell)?.tint = color
        needsDisplay = true
    }
}
private final class PopUp: NSPopUpButton, Choice {
    var choice: UInt16 {
        get { UInt16(max(0, indexOfSelectedItem)) }
        set { selectItem(at: Int(newValue)) }
    }
    func name(_ label: String) {
        let parts = label.components(separatedBy: "\u{1f}")
        let old = indexOfSelectedItem
        // Items can repeat, and adding by title would merge them.
        menu?.removeAllItems()
        for text in parts.dropFirst() { menu?.addItem(withTitle: text, action: nil, keyEquivalent: "") }
        if old >= 0 && old < numberOfItems { selectItem(at: old) }
        setAccessibilityLabel(parts[0])
    }
    func tint(_ color: NSColor) { contentTintColor = color }
}
private final class DateView: NSDatePicker, Choice {
    var time = false
    var choice: UInt16 {
        get { number(dateValue, time: time) }
        set { dateValue = time ? minute(newValue) : day(newValue) }
    }
    func name(_ label: String) { setAccessibilityLabel(label) }
    func tint(_ color: NSColor) { textColor = color }
}

@MainActor func makeChoice(_ kind: UInt8) -> NSView & Choice {
    switch kind {
    case 3, 4:
        let button = MarkButton(frame: .zero)
        button.setButtonType(kind == 3 ? .switch : .radio)
        (button.cell as? MarkCell)?.radio = kind == 4
        button.font = .systemFont(ofSize: 17)
        return button
    case 5:
        let button = PopUp(frame: .zero, pullsDown: false)
        button.isBordered = false
        button.font = .systemFont(ofSize: 17)
        return button
    default:
        let picker = DateView(frame: .zero)
        picker.time = kind == 7
        picker.calendar = utc
        picker.timeZone = utc.timeZone
        picker.datePickerElements = kind == 7 ? .hourMinute : .yearMonthDay
        picker.datePickerStyle = .textField
        picker.font = .systemFont(ofSize: 17)
        picker.isBezeled = false
        picker.isBordered = false
        picker.drawsBackground = false
        if #available(macOS 10.15.4, *), kind == 6 { picker.presentsCalendarOverlay = true }
        return picker
    }
}
#else
private final class MarkButton: UIButton, Choice {
    private let off: String
    private let on: String
    private let radio: Bool
    init(radio: Bool) {
        self.radio = radio
        off = radio ? "circle" : "square"
        on = radio ? "largecircle.fill.circle" : "checkmark.square.fill"
        super.init(frame: .zero)
        let font = UIFontMetrics.default.scaledFont(for: .systemFont(ofSize: 17))
        titleLabel?.font = font
        titleLabel?.adjustsFontForContentSizeCategory = true
        setTitleColor(.label, for: .normal)
        setPreferredSymbolConfiguration(UIImage.SymbolConfiguration(font: font, scale: .large), forImageIn: .normal)
        let gap: CGFloat = effectiveUserInterfaceLayoutDirection == .rightToLeft ? -8 : 8
        titleEdgeInsets = UIEdgeInsets(top: 0, left: gap, bottom: 0, right: -gap)
        contentEdgeInsets = UIEdgeInsets(top: 0.01, left: 0.01, bottom: 0.01, right: 8)
        show()
        addTarget(self, action: #selector(flip), for: .touchUpInside)
    }
    required init?(coder: NSCoder) { fatalError("Use programmatic initialization") }
    private func show() {
        setImage(UIImage(systemName: choice == 0 ? off : on), for: .normal)
        accessibilityTraits = choice == 0 ? .button : [.button, .selected]
    }
    @objc private func flip() {
        let next: UInt16 = radio ? 1 : 1 - choice
        guard next != choice else { return }
        choice = next
        sendActions(for: .valueChanged)
    }
    var choice: UInt16 = 0 { didSet { show() } }
    func name(_ label: String) { setTitle(label, for: .normal) }
    func tint(_ color: UIColor) { tintColor = color }
}
private final class PopUp: UIButton, Choice {
    private var items: [String] = []
    var choice: UInt16 = 0 { didSet { show() } }
    func setup() {
        let font = UIFontMetrics.default.scaledFont(for: .systemFont(ofSize: 17))
        titleLabel?.font = font
        titleLabel?.adjustsFontForContentSizeCategory = true
        titleLabel?.lineBreakMode = .byTruncatingTail
        setTitleColor(.label, for: .normal)
        setPreferredSymbolConfiguration(UIImage.SymbolConfiguration(font: font, scale: .small), forImageIn: .normal)
        setImage(UIImage(systemName: "chevron.down"), for: .normal)
        // The symbol follows the title.
        let rtl = effectiveUserInterfaceLayoutDirection == .rightToLeft
        semanticContentAttribute = rtl ? .forceLeftToRight : .forceRightToLeft
        imageEdgeInsets = UIEdgeInsets(top: 0, left: rtl ? 0 : 6, bottom: 0, right: rtl ? 6 : 0)
        contentEdgeInsets = UIEdgeInsets(top: 0.01, left: 0.01, bottom: 0.01, right: 6)
        tintColor = .secondaryLabel
        if #available(iOS 14, *) { showsMenuAsPrimaryAction = true }
        else { addTarget(self, action: #selector(step), for: .touchUpInside) }
    }
    /// With room to spare the words begin at the start and the symbol ends the
    /// field, as on the other platforms.
    override func layoutSubviews() {
        super.layoutSubviews()
        guard let words = titleLabel, let mark = imageView,
              bounds.width > intrinsicContentSize.width + 1 else { return }
        // Setup turned the direction around to put the symbol last.
        let rtl = semanticContentAttribute == .forceLeftToRight
        words.frame.origin.x = rtl ? bounds.maxX - words.frame.width : 0
        mark.frame.origin.x = rtl ? 0 : bounds.maxX - mark.frame.width
    }
    private func pick(_ index: Int) {
        guard index != Int(choice) else { return }
        choice = UInt16(index)
        sendActions(for: .valueChanged)
    }
    /// iOS 13 cannot open a menu from a button. Step through the items there.
    @objc private func step() { if !items.isEmpty { pick((Int(choice) + 1) % items.count) } }
    private func show() {
        let now = Int(choice)
        guard items.indices.contains(now) else { return }
        setTitle(items[now], for: .normal)
        accessibilityValue = items[now]
        if #available(iOS 14, *) {
            menu = UIMenu(title: "", children: items.enumerated().map { index, text in
                UIAction(title: text, state: index == now ? .on : .off) { [weak self] _ in self?.pick(index) }
            })
        }
    }
    func name(_ label: String) {
        let parts = label.components(separatedBy: "\u{1f}")
        items = Array(parts.dropFirst())
        accessibilityLabel = parts[0]
        show()
    }
    func tint(_ color: UIColor) { tintColor = color }
}
private final class DateView: UIDatePicker, Choice {
    var choice: UInt16 {
        get { number(date, time: datePickerMode == .time) }
        set { date = datePickerMode == .time ? minute(newValue) : day(newValue) }
    }
    func name(_ label: String) { accessibilityLabel = label }
    func tint(_ color: UIColor) { tintColor = color }
}

@MainActor func makeChoice(_ kind: UInt8) -> UIView & Choice {
    switch kind {
    case 3, 4: return MarkButton(radio: kind == 4)
    case 5:
        let button = PopUp(type: .system)
        button.setup()
        return button
    default:
        let picker = DateView(frame: .zero)
        picker.calendar = utc
        picker.timeZone = utc.timeZone
        picker.datePickerMode = kind == 7 ? .time : .date
        if #available(iOS 13.4, *) { picker.preferredDatePickerStyle = .compact }
        return picker
    }
}
#endif
