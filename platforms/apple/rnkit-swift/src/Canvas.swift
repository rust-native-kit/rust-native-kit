#if os(macOS)
import AppKit
private typealias PadView = NSView
#else
import UIKit
private typealias PadView = UIView
#endif

private struct Figure {
    let path: CGPath
    let color: CGColor
    let width: CGFloat
}

private final class DrawingSurface: PadView {
    var logical = CGSize(width: 1, height: 1)
    var report: CanvasReport?
    var token: UInt64 = 0
    private var figures = [Figure]()
    override var intrinsicContentSize: CGSize { logical }

    func replace(_ keep: Int, _ ops: UnsafeBufferPointer<RNKitElement>) {
        figures.removeLast(figures.count - keep)
        var path = CGMutablePath()
        for e in ops {
            let p = CGPoint(x: CGFloat(e.x), y: CGFloat(e.y))
            switch e.op {
            case 1: path.move(to: p)
            case 2: path.addLine(to: p)
            case 3: path.addQuadCurve(to: CGPoint(x: CGFloat(e.a), y: CGFloat(e.b)), control: p)
            case 4: path.addCurve(to: CGPoint(x: CGFloat(e.c), y: CGFloat(e.d)), control1: p,
                                  control2: CGPoint(x: CGFloat(e.a), y: CGFloat(e.b)))
            case 5: path.closeSubpath()
            case 6, 7:
                func channel(_ shift: UInt32) -> CGFloat { CGFloat((e.argb >> shift) & 255) / 255 }
                let color = CGColor(srgbRed: channel(16), green: channel(8), blue: channel(0), alpha: channel(24))
                figures.append(Figure(path: path, color: color, width: e.op == 6 ? 0 : CGFloat(e.x)))
                path = CGMutablePath()
            default: break
            }
        }
        #if os(macOS)
        needsDisplay = true
        #else
        setNeedsDisplay()
        #endif
    }

    override func draw(_ rect: CGRect) {
        #if os(macOS)
        guard let context = NSGraphicsContext.current?.cgContext else { return }
        #else
        guard let context = UIGraphicsGetCurrentContext() else { return }
        #endif
        context.saveGState()
        context.scaleBy(x: bounds.width / logical.width, y: bounds.height / logical.height)
        context.setLineJoin(.round)
        context.setLineCap(.round)
        for item in figures {
            context.addPath(item.path)
            if item.width == 0 {
                context.setFillColor(item.color)
                context.fillPath()
            } else {
                context.setStrokeColor(item.color)
                context.setLineWidth(item.width)
                context.strokePath()
            }
        }
        context.restoreGState()
    }

    #if os(macOS)
    private var contact: RNKitPoint?
    private var tracking: NSTrackingArea?
    override var isFlipped: Bool { true }
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { token != 0 }
    override func hitTest(_ p: NSPoint) -> NSView? { token == 0 ? nil : super.hitTest(p) }
    override func updateTrackingAreas() {
        super.updateTrackingAreas()
        if let tracking { removeTrackingArea(tracking) }
        guard token != 0 else { return }
        let area = NSTrackingArea(rect: .zero, options: [.mouseMoved, .activeInKeyWindow, .inVisibleRect],
                                  owner: self, userInfo: nil)
        addTrackingArea(area)
        tracking = area
    }
    override func viewWillMove(toWindow window: NSWindow?) {
        let center = NotificationCenter.default
        center.removeObserver(self, name: NSWindow.didResignKeyNotification, object: self.window)
        super.viewWillMove(toWindow: window)
        if token != 0, let window {
            center.addObserver(self, selector: #selector(cancelContact), name: NSWindow.didResignKeyNotification, object: window)
        }
    }
    @objc private func cancelContact() {
        guard var event = contact else { return }
        contact = nil
        event.phase = 3
        event.buttons = 0
        report?(token, &event, 1)
    }
    private func send(_ event: NSEvent, phase: UInt8) {
        let tablet = event.subtype == .tabletPoint
        let kind: UInt8 = tablet ? (event.pointingDeviceType == .eraser ? 4 : 2) : 3
        var sample = localPoint(convert(event.locationInWindow, from: nil), event.timestamp, 1,
                           phase, contact?.kind ?? kind, bounds, logical)
        if tablet {
            sample.pressure = event.pressure
            sample.tiltX = Float(event.tilt.x) * 90
            sample.tiltY = Float(event.tilt.y) * 90
        }
        if phase != 4 { contact = phase == 2 ? nil : sample }
        report?(token, &sample, 1)
    }
    override func mouseDown(with event: NSEvent) { cancelContact(); send(event, phase: 0) }
    override func mouseDragged(with event: NSEvent) { send(event, phase: 1) }
    override func mouseUp(with event: NSEvent) { send(event, phase: 2) }
    override func mouseMoved(with event: NSEvent) { send(event, phase: 4) }
    #else
    private let stream = TouchContacts()
    private func send(_ touches: Set<UITouch>, event: UIEvent?, phase: UInt8) {
        stream.send(touches, event: event, phase: phase, view: self, logical: logical, token: token, report: report)
    }
    override func touchesBegan(_ touches: Set<UITouch>, with event: UIEvent?) { send(touches, event: event, phase: 0) }
    override func touchesMoved(_ touches: Set<UITouch>, with event: UIEvent?) { send(touches, event: event, phase: 1) }
    override func touchesEnded(_ touches: Set<UITouch>, with event: UIEvent?) { send(touches, event: event, phase: 2) }
    override func touchesCancelled(_ touches: Set<UITouch>, with event: UIEvent?) { send(touches, event: event, phase: 3) }
    #endif
}

@_cdecl("rnkit_canvas_create")
public func makeCanvas(_ width: UInt16, _ height: UInt16, _ bytes: UnsafePointer<UInt8>, _ len: Int,
                       _ token: UInt64, _ report: @escaping CanvasReport) -> UnsafeMutableRawPointer {
    let view = DrawingSurface(frame: .zero)
    view.token = token
    view.report = report
    view.logical = CGSize(width: CGFloat(width), height: CGFloat(height))
    let alt = String(decoding: UnsafeBufferPointer(start: bytes, count: len), as: UTF8.self)
    #if os(macOS)
    view.wantsLayer = true
    view.layer?.masksToBounds = true
    view.layerContentsRedrawPolicy = .onSetNeedsDisplay
    view.setAccessibilityElement(!alt.isEmpty)
    view.setAccessibilityRole(.image)
    view.setAccessibilityLabel(alt)
    #else
    view.contentMode = .redraw
    view.isOpaque = false
    view.clipsToBounds = true
    view.isUserInteractionEnabled = token != 0
    view.isMultipleTouchEnabled = token != 0
    view.isAccessibilityElement = !alt.isEmpty
    view.accessibilityTraits = .image
    view.accessibilityLabel = alt
    #endif
    return Unmanaged.passRetained(view).toOpaque()
}

@_cdecl("rnkit_canvas_paint")
public func paintCanvas(_ raw: UnsafeMutableRawPointer, _ keep: Int, _ ops: UnsafePointer<RNKitElement>, _ len: Int) {
    let view = Unmanaged<DrawingSurface>.fromOpaque(raw).takeUnretainedValue()
    view.replace(keep, UnsafeBufferPointer(start: ops, count: len))
}
