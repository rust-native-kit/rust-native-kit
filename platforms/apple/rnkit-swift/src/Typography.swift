#if os(macOS)
import AppKit
private typealias NativeFont = NSFont
private typealias Label = NSTextField
private typealias Weight = NSFont.Weight
#else
import UIKit
private typealias NativeFont = UIFont
private typealias Label = UILabel
private typealias Weight = UIFont.Weight
#endif

private func weight(_ numeric: Int) -> Weight {
    switch numeric {
    case 100: return .ultraLight
    case 200: return .thin
    case 300: return .light
    case 500: return .medium
    case 600: return .semibold
    case 700: return .bold
    case 800: return .heavy
    case 900: return .black
    default: return .regular
    }
}

// Only labels with extra space use a custom native class. Intrinsic labels,
// including dense list rows, stay on the system's standard path.
#if os(macOS)
private final class AlignedCell: NSTextFieldCell {
    var vertical: UInt64 = 0

    override func drawInterior(withFrame frame: NSRect, in view: NSView) {
        var rect = frame
        if vertical != 1 {
            let height = ceil(cellSize(forBounds: frame).height)
            if height > 0 && height < frame.height {
                let extra = frame.height - height
                rect.origin.y += vertical == 3 ? extra : floor(extra / 2)
                rect.size.height = height
            }
        }
        super.drawInterior(withFrame: rect, in: view)
    }
}

private final class AlignedLabel: NSTextField {
    override class var cellClass: AnyClass? {
        get { AlignedCell.self }
        set { }
    }
}
#else
private final class AlignedLabel: UILabel {
    var vertical: UInt64 = 0

    override func drawText(in rect: CGRect) {
        guard vertical == 1 || vertical == 3 else {
            super.drawText(in: rect)
            return
        }
        let lineBox = super.textRect(forBounds: rect, limitedToNumberOfLines: numberOfLines)
        let height = min(ceil(lineBox.height), rect.height)
        let y = vertical == 1 ? rect.minY : rect.maxY - height
        super.drawText(in: CGRect(x: rect.minX, y: y, width: rect.width, height: height))
    }
}
#endif

@MainActor @_cdecl("rnkit_label_with_height")
public func labelWithHeight() -> UnsafeMutableRawPointer {
    #if os(macOS)
    let label = AlignedLabel(labelWithString: "")
    #else
    let label = AlignedLabel(frame: .zero)
    #endif
    return Unmanaged.passRetained(label).toOpaque()
}

/// The size and weight that the app asked for, before the system scales
/// them. A font of the app is made from these again.
private final class Asked: NSObject {
    let size: CGFloat
    let weight: Int
    init(_ size: CGFloat, _ weight: Int) {
        self.size = size
        self.weight = weight
    }
}
private nonisolated(unsafe) var askedKey: UInt8 = 0

@MainActor
private func face(_ asked: Asked?, _ family: UnsafePointer<CChar>?) -> NativeFont {
    let size = asked?.size ?? 17
    let numeric = asked?.weight ?? 400
    #if os(macOS)
    var font = NSFont.systemFont(ofSize: size, weight: weight(numeric))
    if let family {
        let name = String(cString: family)
        let traits: [NSFontDescriptor.TraitKey: Any] = [.weight: weight(numeric).rawValue]
        let wanted = NSFontDescriptor(fontAttributes: [.family: name, .traits: traits])
        // Without the family AppKit answers with another font. Keep the system one then.
        if let made = NSFont(descriptor: wanted, size: size),
           made.familyName?.caseInsensitiveCompare(name) == .orderedSame {
            font = made
        }
    }
    return font
    #else
    var plain = UIFont.systemFont(ofSize: size, weight: weight(numeric))
    if let family {
        let name = String(cString: family)
        let traits: [UIFontDescriptor.TraitKey: Any] = [.weight: weight(numeric).rawValue]
        let wanted = UIFontDescriptor(fontAttributes: [.family: name, .traits: traits])
        let made = UIFont(descriptor: wanted, size: size)
        if made.familyName.caseInsensitiveCompare(name) == .orderedSame { plain = made }
    }
    return plain
    #endif
}

/// Assign only the font. Rewriting attributed text would reset composition,
/// selection and undo history in an active editor.
@MainActor @_cdecl("rnkit_editor_font")
public func editorFont(_ raw: UnsafeMutableRawPointer, _ word: UInt64, _ family: UnsafePointer<CChar>?) {
    #if os(macOS)
    let root = Unmanaged<NSView>.fromOpaque(raw).takeUnretainedValue()
    #else
    let root = Unmanaged<UIView>.fromOpaque(raw).takeUnretainedValue()
    #endif
    if word != 0 {
        let style = Asked(CGFloat(word & 0xffff), Int((word >> 16) & 0xffff))
        objc_setAssociatedObject(root, &askedKey, style, .OBJC_ASSOCIATION_RETAIN_NONATOMIC)
    }
    let plain = face(objc_getAssociatedObject(root, &askedKey) as? Asked, family)
    #if os(macOS)
    if let field = root as? NSTextField {
        field.font = plain
        if let hint = field.placeholderAttributedString {
            let hint = NSMutableAttributedString(attributedString: hint)
            hint.addAttribute(.font, value: plain, range: NSRange(location: 0, length: hint.length))
            field.placeholderAttributedString = hint
        }
    } else if let area = (root as? NSScrollView)?.documentView as? NSTextView {
        area.font = plain
    }
    #else
    let font = UIFontMetrics(forTextStyle: .body).scaledFont(for: plain, compatibleWith: root.traitCollection)
    if let field = root as? UITextField { field.font = font }
    else if let area = root as? UITextView { area.font = font }
    #endif
}

/// Give a label a family of the app or the system, a line height, the space
/// between its letters and the lines under and through them. Call it again after the text, the style or the
/// color of the label changed: a line height and letter space live in an
/// attributed string, which those replace.
@MainActor @_cdecl("rnkit_label_font")
public func labelFont(_ raw: UnsafeMutableRawPointer, _ family: UnsafePointer<CChar>?,
                      _ lineHeight: UInt16, _ spacing: Int16, _ lines: UInt8) {
    let view = Unmanaged<Label>.fromOpaque(raw).takeUnretainedValue()
    let asked = objc_getAssociatedObject(view, &askedKey) as? Asked
    let plain = face(asked, family)
    #if os(macOS)
    let font = plain
    let scale: CGFloat = 1
    #else
    let metrics = UIFontMetrics(forTextStyle: .body)
    let font = metrics.scaledFont(for: plain, compatibleWith: view.traitCollection)
    let scale = metrics.scaledValue(for: 1, compatibleWith: view.traitCollection)
    #endif
    view.font = font
    guard lineHeight > 0 || spacing != 0 || lines != 0 else {
        view.invalidateIntrinsicContentSize()
        return
    }
    let paragraph = NSMutableParagraphStyle()
    paragraph.lineBreakMode = view.lineBreakMode
    if lineHeight > 0 {
        paragraph.minimumLineHeight = CGFloat(lineHeight) * scale
        paragraph.maximumLineHeight = CGFloat(lineHeight) * scale
    }
    var attributes: [NSAttributedString.Key: Any] = [
        .font: font, .paragraphStyle: paragraph, .kern: CGFloat(spacing) / 100 * scale,
    ]
    let line = NSUnderlineStyle.single.rawValue
    if lines & 1 != 0 { attributes[.underlineStyle] = line }
    if lines & 2 != 0 { attributes[.strikethroughStyle] = line }
    #if os(macOS)
    paragraph.alignment = view.alignment
    if let color = view.textColor { attributes[.foregroundColor] = color }
    view.attributedStringValue = NSAttributedString(string: view.stringValue, attributes: attributes)
    #else
    paragraph.alignment = view.textAlignment
    if let color = view.textColor { attributes[.foregroundColor] = color }
    view.attributedText = NSAttributedString(string: view.text ?? "", attributes: attributes)
    #endif
    view.invalidateIntrinsicContentSize()
}

// Only labels opt into this. The platform shapes the complete string,
// measures it under native constraints and owns the accessibility value.
@MainActor @_cdecl("rnkit_label_type")
public func labelType(_ raw: UnsafeMutableRawPointer, _ word: UInt64) {
    let view = Unmanaged<Label>.fromOpaque(raw).takeUnretainedValue()
    let size = CGFloat(word & 0xffff)
    let face = weight(Int((word >> 16) & 0xffff))
    objc_setAssociatedObject(view, &askedKey, Asked(size, Int((word >> 16) & 0xffff)),
                             .OBJC_ASSOCIATION_RETAIN_NONATOMIC)
    let lines = Int((word >> 32) & 0xffff)
    let logical = (word >> 48) & 3
    let truncate = word & (1 << 50) != 0
    let vertical = (word >> 51) & 3
    let mode: NSLineBreakMode = truncate ? .byTruncatingTail :
        (lines == 1 ? .byClipping : .byWordWrapping)
    #if os(macOS)
    if let cell = view.cell as? AlignedCell, cell.vertical != vertical {
        cell.vertical = vertical
        view.needsDisplay = true
    }
    let rtl = view.userInterfaceLayoutDirection == .rightToLeft
    view.font = NSFont.systemFont(ofSize: size, weight: face)
    view.alignment = logical == 2 ? .center : ((logical == 1) != rtl ? .left : .right)
    // Single-line cells shift the baseline as the font size changes, even
    // when the field has the correct height. Limit wrapping and line count
    // without switching the cell to a different text layout mode.
    view.cell?.wraps = lines != 1
    // Tail truncation as the line break mode disables wrapping in AppKit.
    // For multiline labels let the cell truncate just its last visible line.
    view.maximumNumberOfLines = lines
    view.lineBreakMode = lines == 1 ? mode : .byWordWrapping
    view.cell?.truncatesLastVisibleLine = lines != 1 && truncate
    #else
    if let label = view as? AlignedLabel, label.vertical != vertical {
        label.vertical = vertical
        label.setNeedsDisplay()
    }
    let rtl = view.effectiveUserInterfaceLayoutDirection == .rightToLeft
    let font = UIFont.systemFont(ofSize: size, weight: face)
    view.font = UIFontMetrics(forTextStyle: .body).scaledFont(for: font, compatibleWith: view.traitCollection)
    view.adjustsFontForContentSizeCategory = true
    view.textAlignment = logical == 2 ? .center : ((logical == 1) != rtl ? .left : .right)
    view.numberOfLines = lines
    view.lineBreakMode = mode
    #endif
    view.invalidateIntrinsicContentSize()
}
