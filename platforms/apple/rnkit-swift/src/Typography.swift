#if os(macOS)
import AppKit
private typealias Label = NSTextField
private typealias Weight = NSFont.Weight
#else
import UIKit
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

// Only labels opt into this. The platform shapes the complete string,
// measures it under native constraints and owns the accessibility value.
@MainActor @_cdecl("rnkit_label_type")
public func labelType(_ raw: UnsafeMutableRawPointer, _ word: UInt64) {
    let view = Unmanaged<Label>.fromOpaque(raw).takeUnretainedValue()
    let size = CGFloat(word & 0xffff)
    let face = weight(Int((word >> 16) & 0xffff))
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
    view.usesSingleLineMode = lines == 1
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
