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

@MainActor @_cdecl("rnkit_decoration")
public func decoration(_ raw: UnsafeMutableRawPointer, _ colors: UInt64, _ edge: UInt64, _ options: UInt64) {
    let view = Unmanaged<Panel>.fromOpaque(raw).takeUnretainedValue()
    let axis = options & 255
    let radius = CGFloat(edge >> 48)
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
    layer.cornerRadius = radius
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

    if let gradient, let first = base, let last = color(UInt32(colors >> 32)) {
        gradient.colors = [first, last]
        gradient.cornerRadius = radius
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
