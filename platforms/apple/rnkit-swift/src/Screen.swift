// What the development tools see of a window: where a view is, and a picture.
// Only debug builds of the Rust side call these functions.
import Foundation
#if os(macOS)
import AppKit
#else
import UIKit
#endif

#if os(macOS)
private typealias Surface = NSView
#else
private typealias Surface = UIView
#endif

@MainActor private func borrow(_ raw: UnsafeRawPointer) -> Surface {
    Unmanaged<Surface>.fromOpaque(raw).takeUnretainedValue()
}

@MainActor @_cdecl("rnkit_screen_size")
public func screenSize(_ raw: UnsafeRawPointer, _ out: UnsafeMutablePointer<Float>) {
    #if os(macOS)
    let size = borrow(raw).window?.contentView?.bounds.size ?? borrow(raw).bounds.size
    #else
    let size = borrow(raw).window?.bounds.size ?? borrow(raw).bounds.size
    #endif
    out[0] = Float(size.width)
    out[1] = Float(size.height)
}

/// False for a view that nobody can see.
@MainActor @_cdecl("rnkit_screen_frame")
public func screenFrame(_ raw: UnsafeRawPointer, _ out: UnsafeMutablePointer<Float>) -> Bool {
    let view = borrow(raw)
    guard let window = view.window else { return false }
    #if os(macOS)
    if view.isHiddenOrHasHiddenAncestor { return false }
    // The app may have changed something since the last frame.
    window.layoutIfNeeded()
    var rect = view.convert(view.bounds, to: nil)
    let content = window.contentView?.frame ?? .zero
    rect.origin.y = content.maxY - rect.maxY
    rect.origin.x -= content.minX
    #else
    var next: UIView? = view
    while let parent = next {
        if parent.isHidden || parent.alpha < 0.01 { return false }
        next = parent.superview
    }
    window.layoutIfNeeded()
    let rect = view.convert(view.bounds, to: nil)
    #endif
    out[0] = Float(rect.minX)
    out[1] = Float(rect.minY)
    out[2] = Float(rect.width)
    out[3] = Float(rect.height)
    return true
}

/// Sharp enough for text in the tools, and small enough for one message.
private let longest: CGFloat = 1500

@MainActor @_cdecl("rnkit_screen_picture")
public func screenPicture(
    _ raw: UnsafeRawPointer, _ context: UnsafeMutableRawPointer,
    _ deliver: @convention(c) (UnsafeMutableRawPointer, UnsafePointer<UInt8>?, Int) -> Void
) {
    let data = picture(borrow(raw))
    guard let data else { return deliver(context, nil, 0) }
    data.withUnsafeBytes { bytes in
        deliver(context, bytes.bindMemory(to: UInt8.self).baseAddress, bytes.count)
    }
}

#if os(macOS)
@MainActor private func picture(_ view: NSView) -> Data? {
    guard let window = view.window, let content = window.contentView else { return nil }
    let size = content.bounds.size
    guard size.width > 0, size.height > 0 else { return nil }
    let scale = min(window.backingScaleFactor, longest / max(size.width, size.height))
    guard let canvas = CGContext(
        data: nil, width: Int(size.width * scale), height: Int(size.height * scale),
        bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!,
        bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
    else { return nil }
    canvas.interpolationQuality = .high
    let whole = CGRect(x: 0, y: 0, width: size.width * scale, height: size.height * scale)
    if let image = composed(window, content) {
        canvas.draw(image, in: whole)
    } else {
        window.effectiveAppearance.performAsCurrentDrawingAppearance {
            canvas.setFillColor(window.backgroundColor.cgColor)
        }
        canvas.fill(whole)
        if let drawn = content.bitmapImageRepForCachingDisplay(in: content.bounds) {
            content.cacheDisplay(in: content.bounds, to: drawn)
            if let image = drawn.cgImage { canvas.draw(image, in: whole) }
        }
    }
    guard let image = canvas.makeImage() else { return nil }
    return NSBitmapImageRep(cgImage: image)
        .representation(using: .jpeg, properties: [.compressionFactor: 0.85])
}

/// The window as the system shows it. An app may read its own windows without
/// a permission. New SDKs hide this function, so look it up by name.
@MainActor private func composed(_ window: NSWindow, _ content: NSView) -> CGImage? {
    typealias Read = @convention(c) (CGRect, UInt32, UInt32, UInt32) -> Unmanaged<CGImage>?
    guard window.isVisible, window.occlusionState.contains(.visible) || window.isVisible,
        let symbol = dlsym(UnsafeMutableRawPointer(bitPattern: -2), "CGWindowListCreateImage"),
        let screen = NSScreen.screens.first
    else { return nil }
    let read = unsafeBitCast(symbol, to: Read.self)
    var rect = window.convertToScreen(content.convert(content.bounds, to: nil))
    rect.origin.y = screen.frame.maxY - rect.maxY
    // Only this window, without its shadow.
    return read(rect, 1 << 3, UInt32(window.windowNumber), 1)?.takeRetainedValue()
}
#else
@MainActor private func picture(_ view: UIView) -> Data? {
    guard let window = view.window, window.bounds.width > 0 else { return nil }
    let size = window.bounds.size
    let format = UIGraphicsImageRendererFormat()
    format.scale = min(window.screen.scale, longest / max(size.width, size.height))
    format.opaque = true
    return UIGraphicsImageRenderer(bounds: window.bounds, format: format)
        .jpegData(withCompressionQuality: 0.85) { _ in
            window.drawHierarchy(in: window.bounds, afterScreenUpdates: false)
        }
}
#endif
