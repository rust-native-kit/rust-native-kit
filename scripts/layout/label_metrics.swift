// swiftc platforms/apple/rnkit-swift/src/Typography.swift scripts/layout/label_metrics.swift -o /tmp/rnkit-type
// Run /tmp/rnkit-type in an interactive macOS session.
import AppKit

@main
@MainActor
struct TypographyCheck {
    static func main() {
        _ = NSApplication.shared
        let bounds = NSRect(x: 0, y: 0, width: 200, height: 90)
        let window = NSWindow(contentRect: bounds, styleMask: .borderless, backing: .buffered, defer: false)
        window.backgroundColor = .white
        let root = window.contentView!

        // Compare the ink on the same line with and without a line limit.
        // Looking only at the field's frame misses a shifted or clipped baseline.
        func ink(_ size: Int, _ line: UInt16, _ limit: Int, _ tail: Bool, _ fixed: Bool) -> ClosedRange<Int> {
            let field = fixed
                ? Unmanaged<NSTextField>.fromOpaque(labelWithHeight()).takeRetainedValue()
                : NSTextField(labelWithString: "")
            let raw = Unmanaged.passUnretained(field).toOpaque()
            field.stringValue = "Header"
            let style = UInt64(size) | (700 << 16) | (UInt64(limit) << 32) | (2 << 48)
            labelType(raw, style | (tail ? 1 << 50 : 0))
            "Helvetica".withCString { labelFont(raw, $0, line, -30) }
            field.textColor = .black
            precondition(field.maximumNumberOfLines == limit)
            if limit == 1 {
                precondition(field.cell?.wraps == false)
                precondition(field.lineBreakMode == (tail ? .byTruncatingTail : .byClipping))
            }
            let h = fixed ? 66 : field.intrinsicContentSize.height
            field.translatesAutoresizingMaskIntoConstraints = false
            root.addSubview(field)
            NSLayoutConstraint.activate([
                field.widthAnchor.constraint(equalToConstant: bounds.width),
                field.centerXAnchor.constraint(equalTo: root.centerXAnchor),
                field.centerYAnchor.constraint(equalTo: root.centerYAnchor),
                field.heightAnchor.constraint(equalToConstant: h)
            ])
            root.layoutSubtreeIfNeeded()
            defer { field.removeFromSuperview() }
            let image = root.bitmapImageRepForCachingDisplay(in: bounds)!
            root.cacheDisplay(in: bounds, to: image)
            let rows = (0..<image.pixelsHigh).filter { y in
                (0..<image.pixelsWide).contains { x in
                    (image.colorAt(x: x, y: y)?.alphaComponent ?? 0) > 0.5
                }
            }
            guard let first = rows.first, let last = rows.last else {
                preconditionFailure("Empty label at size \(size), line height \(line)")
            }
            return first...last
        }

        for fixed in [false, true] {
            for (size, height) in [(11, 0), (16, 0), (24, 31), (34, 51)] {
                let natural = ink(size, UInt16(height), 0, false, fixed)
                for tail in [false, true] {
                    let single = ink(size, UInt16(height), 1, tail, fixed)
                    precondition(abs(natural.lowerBound - single.lowerBound) <= 1 &&
                                 abs(natural.upperBound - single.upperBound) <= 1,
                                 "size \(size), line \(height), fixed \(fixed), tail \(tail), \(natural) vs \(single)")
                }
            }
        }
    }
}
