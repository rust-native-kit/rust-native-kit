#if os(macOS)
import AppKit
private typealias Panel = NSView
#else
import UIKit
private typealias Panel = UIView

// UIStackView lays out arranged children only. The passive background tracks
// bounds via autoresizing without KVO or a new layout constraint.
private final class Backdrop: UIView {
    override class var layerClass: AnyClass { CAGradientLayer.self }
}
#endif

private func color(_ argb: UInt32) -> CGColor? {
    guard argb != 0 else { return nil }
    return CGColor(srgbRed: CGFloat((argb >> 16) & 255) / 255,
                   green: CGFloat((argb >> 8) & 255) / 255,
                   blue: CGFloat(argb & 255) / 255, alpha: CGFloat(argb >> 24) / 255)
}

#if os(macOS)
private final class Backdrop: CAGradientLayer {}

@MainActor
private func updateGradient(_ layer: CALayer, enabled: Bool) -> CAGradientLayer? {
    let gradient = layer.sublayers?.first(where: { $0 is Backdrop }) as? Backdrop
    guard enabled else { gradient?.removeFromSuperlayer(); return nil }
    if let gradient { return gradient }
    let result = Backdrop()
    result.frame = layer.bounds
    result.autoresizingMask = [.layerWidthSizable, .layerHeightSizable]
    layer.insertSublayer(result, at: 0)
    return result
}
#else
@MainActor
private func updateGradient(_ view: UIView, enabled: Bool) -> CAGradientLayer? {
    let backdrop = view.subviews.first(where: { $0 is Backdrop }) as? Backdrop
    guard enabled else { backdrop?.removeFromSuperview(); return nil }
    if let backdrop { return backdrop.layer as? CAGradientLayer }
    let result = Backdrop(frame: view.bounds)
    result.autoresizingMask = [.flexibleWidth, .flexibleHeight]
    result.isUserInteractionEnabled = false
    result.accessibilityElementsHidden = true
    view.insertSubview(result, at: 0)
    return result.layer as? CAGradientLayer
}
#endif

// Observe the actual parent in its layout pass. No app state or second
// cross-language layout request is involved in rotation and live resize.
@MainActor private final class Geometry: Panel {
    var design = CGSize.zero
    var radii: [CGFloat] = []
    let outline = CAShapeLayer()
    let maskLayer = CAShapeLayer()
    #if os(macOS)
    override func hitTest(_ point: NSPoint) -> NSView? { nil }
    override func layout() { super.layout(); update() }
    #else
    override func layoutSubviews() { super.layoutSubviews(); update() }
    #endif
    func update() {
        guard let owner = superview else { return }
        #if os(macOS)
        guard let layer = owner.layer else { return }
        #else
        let layer = owner.layer
        #endif
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        defer { CATransaction.commit() }
        if design.width > 0 && design.height > 0 {
            let k = min(owner.bounds.width / design.width, owner.bounds.height / design.height)
            layer.sublayerTransform = CATransform3DMakeScale(k,k,1)
        }
        guard radii.count == 4 else { return }
        let w = layer.bounds.width, h = layer.bounds.height
        var corners = radii.map { min($0,w/2,h/2) }
        #if os(macOS)
        if !owner.isFlipped { corners.reverse() }
        #endif
        let path = CGMutablePath()
        path.move(to: CGPoint(x:corners[0],y:0))
        let points = [CGPoint(x:w,y:0),CGPoint(x:w,y:h),CGPoint(x:0,y:h),CGPoint.zero]
        for i in 0..<4 {
            path.addArc(tangent1End:points[i],tangent2End:points[(i+1)%4],radius:corners[(i+1)%4])
        }
        path.closeSubpath()
        maskLayer.frame = layer.bounds
        maskLayer.path = path
        outline.frame = layer.bounds
        outline.path = path
    }
}

@MainActor private func geometry(_ view: Panel) -> Geometry {
    if let current = view.subviews.first(where: { $0 is Geometry }) as? Geometry { return current }
    let observer = Geometry(frame:view.bounds)
    #if os(macOS)
    view.wantsLayer = true
    observer.autoresizingMask = [.width,.height]
    #else
    observer.isUserInteractionEnabled = false
    observer.accessibilityElementsHidden = true
    observer.autoresizingMask = [.flexibleWidth,.flexibleHeight]
    #endif
    view.addSubview(observer)
    return observer
}

@MainActor @_cdecl("rnkit_constrain")
public func constrain(_ raw: UnsafeMutableRawPointer, _ w: Int32, _ h: Int32,
                      _ x: UInt16, _ y: UInt16, _ a: UInt16, _ b: UInt16, _ passive: Bool) {
    let view = Unmanaged<Panel>.fromOpaque(raw).takeUnretainedValue()
    if w >= 0 { view.widthAnchor.constraint(lessThanOrEqualToConstant:CGFloat(w)).isActive = true }
    if h >= 0 { view.heightAnchor.constraint(lessThanOrEqualToConstant:CGFloat(h)).isActive = true }
    if x > 0 && y > 0 {
        let ratio = view.widthAnchor.constraint(equalTo:view.heightAnchor, multiplier:CGFloat(x)/CGFloat(y))
        ratio.priority = .init(rawValue:999.5)
        ratio.isActive = true
    }
    if a > 0 && b > 0 {
        let probe = geometry(view)
        probe.design = CGSize(width:CGFloat(a),height:CGFloat(b))
        probe.update()
    }
    #if os(iOS)
    if passive { view.isUserInteractionEnabled = false }
    #endif
}

@MainActor @_cdecl("rnkit_decoration")
public func decoration(_ raw: UnsafeMutableRawPointer, _ colors: UInt64, _ edge: UInt64, _ options: UInt64, _ radii: UInt64, _ shade: UInt64, _ offset: UInt64) {
    let view = Unmanaged<Panel>.fromOpaque(raw).takeUnretainedValue()
    let axis = options & 255
    let corners = (0..<4).map { CGFloat((radii >> (16 * $0)) & 65535) }
    let radius = corners.max() ?? 0
    let z = CGFloat((options >> 8) & 65535)
    CATransaction.begin()
    CATransaction.setDisableActions(true)
    defer { CATransaction.commit() }
    #if os(macOS)
    view.wantsLayer = true
    guard let layer = view.layer else { return }
    let gradient = updateGradient(layer, enabled: axis != 0)
    let top: CGFloat = view.isFlipped ? 0 : 1
    #else
    let layer = view.layer
    let gradient = updateGradient(view, enabled: axis != 0)
    let top: CGFloat = 0
    #endif

    let base = color(UInt32(truncatingIfNeeded: colors))
    let upper: [CACornerMask] = top == 0
        ? [.layerMinXMinYCorner,.layerMaxXMinYCorner,.layerMaxXMaxYCorner,.layerMinXMaxYCorner]
        : [.layerMinXMaxYCorner,.layerMaxXMaxYCorner,.layerMaxXMinYCorner,.layerMinXMinYCorner]
    let complex = corners.contains { $0 > 0 && $0 != radius }
    var selected = CACornerMask()
    for (i,r) in corners.enumerated() where r > 0 { selected.insert(upper[i]) }
    layer.maskedCorners = selected
    layer.cornerRadius = complex ? 0 : radius
    if #available(iOS 13, macOS 10.15, *) {
        layer.cornerCurve = (shade >> 63) != 0 ? .continuous : .circular
        gradient?.cornerCurve = layer.cornerCurve
    }
    #if os(macOS)
    if #available(macOS 14, *) { view.clipsToBounds = options >> 24 & 1 == 1 }
    #endif
    layer.masksToBounds = options >> 24 & 1 == 1
    layer.backgroundColor = axis == 0 ? base : nil
    layer.borderColor = color(UInt32(truncatingIfNeeded: edge))
    layer.borderWidth = CGFloat((edge >> 32) & 65535)
    layer.shadowColor = CGColor(gray: 0, alpha: 1)
    layer.shadowRadius = z * 0.8
    layer.shadowOffset = CGSize(width: 0, height: (0.5 - top) * z)
    layer.shadowOpacity = z > 0 ? 0.18 : 0

    if (shade >> 62) & 1 == 1 {
        layer.shadowColor = color(UInt32(truncatingIfNeeded:shade))
        layer.shadowOpacity = 1
        layer.shadowRadius = CGFloat((shade >> 32) & 65535) / 2
        let x = CGFloat(Int16(truncatingIfNeeded:offset))
        let y = CGFloat(Int16(truncatingIfNeeded:offset >> 16))
        layer.shadowOffset = CGSize(width:x,height:(1-2*top)*y)
    }
    if complex {
        let probe = geometry(view)
        probe.radii = corners
        probe.outline.fillColor = nil
        probe.outline.strokeColor = layer.borderColor
        probe.outline.lineWidth = layer.borderWidth * 2
        probe.outline.zPosition = 1
        if probe.outline.superlayer == nil { layer.addSublayer(probe.outline) }
        layer.borderWidth = 0
        layer.mask = probe.maskLayer
        probe.update()
    } else if let probe = view.subviews.first(where: { $0 is Geometry }) as? Geometry, !probe.radii.isEmpty {
        probe.radii = []
        probe.outline.removeFromSuperlayer()
        layer.mask = nil
    }
    if let gradient {
        let clear = CGColor(gray:0,alpha:0)
        let first = base ?? clear
        let last = color(UInt32(colors >> 32)) ?? clear
        gradient.maskedCorners = selected
        gradient.colors = [first, last]
        gradient.cornerRadius = layer.cornerRadius
        gradient.masksToBounds = radius > 0
        switch axis {
        case 2:
            gradient.startPoint = CGPoint(x: 0, y: 0.5)
            gradient.endPoint = CGPoint(x: 1, y: 0.5)
        case 3:
            gradient.startPoint = CGPoint(x: 0, y: top)
            gradient.endPoint = CGPoint(x: 1, y: 1 - top)
        case 4:
            gradient.startPoint = CGPoint(x: 0, y: 1 - top)
            gradient.endPoint = CGPoint(x: 1, y: top)
        default:
            gradient.startPoint = CGPoint(x: 0.5, y: top)
            gradient.endPoint = CGPoint(x: 0.5, y: 1 - top)
        }
    }
}
