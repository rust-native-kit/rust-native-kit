#if os(macOS)
import AppKit
private typealias GestureView = NSView
#else
import UIKit
private typealias GestureView = UIView
#endif

public typealias CanvasReport = @convention(c) (UInt64, UnsafePointer<RNKitPoint>?, Int) -> Void

func localPoint(_ location: CGPoint, _ timestamp: TimeInterval, _ id: UInt64, _ phase: UInt8,
                _ kind: UInt8, _ bounds: CGRect, _ logical: CGSize) -> RNKitPoint {
    let x = Float((location.x - bounds.minX) * logical.width / max(bounds.width, 1))
    let y = Float((location.y - bounds.minY) * logical.height / max(bounds.height, 1))
    return RNKitPoint(id: id, ms: timestamp * 1000, x: x, y: y, pressure: .nan,
                    tiltX: .nan, tiltY: .nan, buttons: phase < 2 ? 1 : 0, phase: phase, kind: kind)
}

#if os(macOS)
private final class GroupInput: NSGestureRecognizer {
    var token: UInt64 = 0
    var report: CanvasReport?
    var capture = false
    private var last: RNKitPoint?
    private func send(_ event: NSEvent, _ phase: UInt8) {
        guard let view else { return }
        let tablet = event.subtype == .tabletPoint
        let kind: UInt8 = tablet ? (event.pointingDeviceType == .eraser ? 4 : 2) : 3
        var p = localPoint(view.convert(event.locationInWindow, from: nil), event.timestamp,
                           1, phase, last?.kind ?? kind, view.bounds, view.bounds.size)
        if !view.isFlipped { p.y = Float(view.bounds.height) - p.y }
        if tablet {
            p.pressure = event.pressure
            p.tiltX = Float(event.tilt.x) * 90
            p.tiltY = Float(event.tilt.y) * 90
        }
        last = phase == 2 ? nil : p
        report?(token, &p, 1)
    }
    override func mouseDown(with event: NSEvent) {
        if let view {
            var target = view.hitTest(view.superview?.convert(event.locationInWindow, from: nil) ?? .zero)
            while let child = target, child !== view {
                if (child is NSControl && (child as? NSTextField)?.isEditable != false)
                    || child.gestureRecognizers.contains(where: { $0 is GroupInput }) {
                    state = .failed
                    return
                }
                target = child.superview
            }
        }
        send(event, 0)
        if capture { state = .began }
    }
    override func mouseDragged(with event: NSEvent) {
        if last != nil { send(event, 1) }
        if capture { state = .changed }
    }
    override func mouseUp(with event: NSEvent) {
        if last != nil { send(event, 2) }
        state = capture ? .ended : .failed
    }
    override func reset() {
        if var p = last {
            last = nil
            p.phase = 3
            p.buttons = 0
            report?(token, &p, 1)
        }
        super.reset()
    }
}
#else
final class TouchContacts {
    private var contacts = [ObjectIdentifier: UInt64]()
    private var nextContact: UInt64 = 0
    var isEmpty: Bool { contacts.isEmpty }
    func cancel(_ token: UInt64, _ report: CanvasReport?) {
        for id in contacts.values {
            var p = RNKitPoint()
            p.id = id
            p.kind = UInt8(id & 7)
            p.phase = 3
            p.x = .nan
            report?(token, &p, 1)
        }
        contacts.removeAll(keepingCapacity: true)
    }
    func send(_ touches: Set<UITouch>, event: UIEvent?, phase: UInt8,
              view: UIView, logical: CGSize, token: UInt64, report: CanvasReport?) {
        guard token != 0 else { return }
        var batch = [RNKitPoint]()
        for touch in touches {
            let pen = touch.type == .pencil
            var kind: UInt8 = pen ? 2 : 1
            if #available(iOS 13.4, *), touch.type == .indirectPointer { kind = 3 }
            let key = ObjectIdentifier(touch)
            if phase == 0 {
                nextContact &+= 1
                contacts[key] = (nextContact << 3) | UInt64(kind)
            }
            guard let id = contacts[key] else { continue }
            func add(_ touch: UITouch) {
                var p = localPoint(touch.preciseLocation(in: view), touch.timestamp, id, phase, kind, view.bounds, logical)
                if touch.maximumPossibleForce > 0 && (pen || view.traitCollection.forceTouchCapability == .available) {
                    p.pressure = Float(touch.force / touch.maximumPossibleForce)
                }
                if pen {
                    let az = touch.azimuthAngle(in: view)
                    let altitude = touch.altitudeAngle
                    p.tiltX = Float(atan2(cos(az) * cos(altitude), sin(altitude)) * 180 / .pi)
                    p.tiltY = Float(atan2(sin(az) * cos(altitude), sin(altitude)) * 180 / .pi)
                }
                batch.append(p)
            }
            if phase == 1, let all = event?.coalescedTouches(for: touch), !all.isEmpty {
                for position in all { add(position) }
            } else { add(touch) }
            if phase >= 2 { contacts.removeValue(forKey: key) }
        }
        if touches.count > 1 { batch.sort { $0.ms < $1.ms } }
        if !batch.isEmpty { batch.withUnsafeBufferPointer { report?(token, $0.baseAddress, $0.count) } }
    }

}
private final class GroupInput: UIGestureRecognizer, UIGestureRecognizerDelegate {
    var token: UInt64 = 0
    var report: CanvasReport?
    var capture = false
    private let stream = TouchContacts()

    func gestureRecognizer(_ gestureRecognizer: UIGestureRecognizer, shouldReceive touch: UITouch) -> Bool {
        var target = touch.view
        while let child = target, child !== view {
            if child is UIControl || child is UIScrollView ||
                child.gestureRecognizers?.contains(where: { $0 is GroupInput }) == true { return false }
            target = child.superview
        }
        return true
    }

    private func send(_ touches: Set<UITouch>, _ event: UIEvent, _ phase: UInt8) {
        guard let view else { return }
        stream.send(touches, event: event, phase: phase, view: view, logical: view.bounds.size, token: token, report: report)
    }
    override func touchesBegan(_ touches: Set<UITouch>, with event: UIEvent) {
        send(touches,event,0)
        if capture { state = state == .possible ? .began : .changed }
    }
    override func touchesMoved(_ touches: Set<UITouch>, with event: UIEvent) {
        send(touches,event,1)
        if capture { state = .changed }
    }
    override func touchesEnded(_ touches: Set<UITouch>, with event: UIEvent) {
        send(touches,event,2)
        if stream.isEmpty { state = capture ? .ended : .failed }
    }
    override func touchesCancelled(_ touches: Set<UITouch>, with event: UIEvent) {
        send(touches,event,3)
        if stream.isEmpty { state = capture ? .cancelled : .failed }
    }
    override func reset() {
        stream.cancel(token, report)
        super.reset()
    }
}
#endif

@_cdecl("rnkit_input_attach")
public func attachInput(_ raw: UnsafeMutableRawPointer, _ token: UInt64, _ capture: UInt8,
                        _ report: @escaping CanvasReport) -> UnsafeMutableRawPointer {
    let view = Unmanaged<GestureView>.fromOpaque(raw).takeUnretainedValue()
    let g = GroupInput(target: nil, action: nil)
    g.token = token
    g.report = report
    g.capture = capture != 0
    #if os(macOS)
    g.delaysPrimaryMouseButtonEvents = false
    #else
    g.delegate = g
    g.cancelsTouchesInView = false
    g.delaysTouchesBegan = false
    g.delaysTouchesEnded = false
    view.isUserInteractionEnabled = true
    view.isMultipleTouchEnabled = true
    #endif
    view.addGestureRecognizer(g)
    return Unmanaged.passRetained(g).toOpaque()
}
@_cdecl("rnkit_input_detach")
public func detachInput(_ raw: UnsafeMutableRawPointer) {
    let g = Unmanaged<GroupInput>.fromOpaque(raw).takeRetainedValue()
    g.report = nil
    g.view?.removeGestureRecognizer(g)
}

@_cdecl("rnkit_input_deadline")
public func inputDeadline(_ key: UInt64, _ after: UInt32, _ tick: @escaping @convention(c) (UInt64) -> Void) {
    DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(Int(after))) { tick(key) }
}
