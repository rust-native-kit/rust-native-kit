import Foundation
import ImageIO
#if os(macOS)
import AppKit
private final class Picture: NSView {
    /// Only the shape of an icon counts. This color fills it.
    var ink: NSColor? { didSet { refill() } }
    func refill() {
        guard let ink else { return }
        effectiveAppearance.performAsCurrentDrawingAppearance { layer?.backgroundColor = ink.cgColor }
    }
    override func viewDidChangeEffectiveAppearance() {
        super.viewDidChangeEffectiveAppearance()
        refill()
    }
    lazy var imageWidth = widthAnchor.constraint(equalToConstant: frame.width)
    lazy var imageHeight = heightAnchor.constraint(equalToConstant: frame.height)
}

@MainActor @_cdecl("rnkit_image_resize")
public func resizePicture(_ ptr: UnsafeMutableRawPointer, _ w: UInt16, _ h: UInt16) {
    let view = Unmanaged<Picture>.fromOpaque(ptr).takeUnretainedValue()
    view.imageWidth.constant = CGFloat(w)
    view.imageHeight.constant = CGFloat(h)
}

// Core Animation can keep a display backing store with its CGImage. Give
// layers a separate descriptor sharing the decoded bytes, and reuse a small
// working set during reverse scrolling. The Rust cache owns each key.
@MainActor private let layerContents: NSCache<CGImage, CGImage> = {
    let cache = NSCache<CGImage, CGImage>()
    cache.countLimit = 48
    cache.totalCostLimit = 4 * 1024 * 1024
    return cache
}()

@MainActor private func contents(for image: CGImage) -> CGImage {
    if let cached = layerContents.object(forKey: image) { return cached }
    guard let display = image.copy() else { return image }
    let cost = image.bytesPerRow * image.height
    if cost <= layerContents.totalCostLimit {
        layerContents.setObject(display, forKey: image, cost: cost)
    }
    return display
}
#else
import UIKit
private typealias Picture = UIImageView
/// Only the shape of an icon counts. The tint color fills it.
private final class Glyph: UIImageView {}
#endif

public typealias ImageDone = @convention(c) (UInt64, UnsafeMutableRawPointer?, Int, UnsafePointer<UInt8>?, Int, UInt64) -> Void

@MainActor @_cdecl("rnkit_image_new")
public func makePicture(_ width: UInt16, _ height: UInt16, _ cover: Bool,
                        _ tint: Bool, _ alt: UnsafePointer<UInt8>, _ len: Int) -> UnsafeMutableRawPointer {
    let label = String(decoding: UnsafeBufferPointer(start: alt, count: len), as: UTF8.self)
    let frame = CGRect(x: 0, y: 0, width: Int(width), height: Int(height))
    #if os(macOS)
    let view = Picture(frame: frame)
    #else
    let view: UIImageView = tint ? Glyph(frame: frame) : UIImageView(frame: frame)
    if tint { view.tintColor = .label }
    #endif
    #if os(macOS)
    view.wantsLayer = true
    view.layer?.contentsGravity = cover ? .resizeAspectFill : .resizeAspect
    view.layer?.masksToBounds = true
    if tint { view.ink = .labelColor }
    view.setAccessibilityElement(!label.isEmpty)
    view.setAccessibilityRole(.image)
    view.setAccessibilityLabel(label)
    #else
    view.contentMode = cover ? .scaleAspectFill : .scaleAspectFit
    view.clipsToBounds = true
    view.isAccessibilityElement = !label.isEmpty
    view.accessibilityLabel = label
    #endif
    #if os(macOS)
    NSLayoutConstraint.activate([view.imageWidth, view.imageHeight])
    #else
    view.widthAnchor.constraint(equalToConstant: CGFloat(width)).isActive = true
    view.heightAnchor.constraint(equalToConstant: CGFloat(height)).isActive = true
    #endif
    return Unmanaged.passRetained(view).toOpaque()
}
@MainActor @_cdecl("rnkit_image_scale")
public func pictureScale(_ ptr: UnsafeMutableRawPointer) -> Double {
    let view = Unmanaged<Picture>.fromOpaque(ptr).takeUnretainedValue()
    #if os(macOS)
    return Double(view.window?.backingScaleFactor ?? NSScreen.main?.backingScaleFactor ?? 1)
    #else
    return Double(view.window?.screen.scale ?? UIScreen.main.scale)
    #endif
}
@MainActor @_cdecl("rnkit_image_show")
public func showPicture(_ ptr: UnsafeMutableRawPointer, _ value: UnsafeMutableRawPointer?) {
    let view = Unmanaged<Picture>.fromOpaque(ptr).takeUnretainedValue()
    let image = value.map { Unmanaged<CGImage>.fromOpaque($0).takeUnretainedValue() }
    #if os(macOS)
    if view.ink != nil {
        let mask = CALayer()
        mask.frame = view.layer?.bounds ?? view.bounds
        mask.autoresizingMask = [.layerWidthSizable, .layerHeightSizable]
        mask.contentsGravity = view.layer?.contentsGravity ?? .resizeAspect
        mask.contents = image.map { contents(for: $0) }
        view.layer?.mask = mask
        return
    }
    view.layer?.contents = image.map { contents(for: $0) }
    #else
    let picture = image.map { UIImage(cgImage: $0, scale: pictureScale(ptr), orientation: .up) }
    view.image = view is Glyph ? picture?.withRenderingMode(.alwaysTemplate) : picture
    #endif
}
@MainActor @_cdecl("rnkit_image_tint")
public func tintPicture(_ ptr: UnsafeMutableRawPointer, _ argb: UInt32) {
    let view = Unmanaged<Picture>.fromOpaque(ptr).takeUnretainedValue()
    let part = { (shift: UInt32) in CGFloat((argb >> shift) & 255) / 255 }
    #if os(macOS)
    if view.ink != nil { view.ink = NSColor(srgbRed: part(16), green: part(8), blue: part(0), alpha: 1) }
    #else
    if view is Glyph { view.tintColor = UIColor(red: part(16), green: part(8), blue: part(0), alpha: 1) }
    #endif
}
@MainActor @_cdecl("rnkit_image_release")
public func releasePicture(_ ptr: UnsafeMutableRawPointer) {
    let owned = Unmanaged<CGImage>.fromOpaque(ptr)
    #if os(macOS)
    layerContents.removeObject(forKey: owned.takeUnretainedValue())
    #endif
    owned.release()
}

private let byteLimit = 16 * 1024 * 1024
private final class ResponseLimit: NSObject, URLSessionDataDelegate {
    func urlSession(_ session: URLSession, dataTask: URLSessionDataTask, didReceive response: URLResponse,
                    completionHandler: @escaping (URLSession.ResponseDisposition) -> Void) {
        completionHandler(response.expectedContentLength > byteLimit ? .cancel : .allow)
    }
}
private let downloads: URLSession = {
    let config = URLSessionConfiguration.default
    let app = Bundle.main.bundleIdentifier ?? ProcessInfo.processInfo.processName
    let directory = FileManager.default.urls(for: .cachesDirectory, in: .userDomainMask).first?
        .appendingPathComponent(app, isDirectory: true)
        .appendingPathComponent("rnkit.thumbnails", isDirectory: true)
    config.urlCache = URLCache(memoryCapacity: 2 << 20, diskCapacity: 64 << 20, directory: directory)
    config.timeoutIntervalForRequest = 20
    config.httpMaximumConnectionsPerHost = 6
    config.httpShouldSetCookies = false
    let queue = OperationQueue()
    queue.maxConcurrentOperationCount = 3
    return URLSession(configuration: config, delegate: ResponseLimit(), delegateQueue: queue)
}()
@MainActor private var tasks: [UInt64: () -> Void] = [:]
private let fileDecodes: OperationQueue = {
    let queue = OperationQueue()
    queue.name = "dev.rnkit.image.resources"
    queue.maxConcurrentOperationCount = 2
    queue.qualityOfService = .userInitiated
    return queue
}()

private func thumbnail(_ data: Data, _ w: UInt32, _ h: UInt32, _ cover: Bool) -> CGImage? {
    guard data.count <= byteLimit,
          let source = CGImageSourceCreateWithData(data as CFData, [kCGImageSourceShouldCache: false] as CFDictionary),
          let info = CGImageSourceCopyPropertiesAtIndex(source, 0, nil) as? [CFString: Any],
          var width = info[kCGImagePropertyPixelWidth] as? Int,
          var height = info[kCGImagePropertyPixelHeight] as? Int,
          width > 0, height > 0, width <= 100_000_000 / height else { return nil }
    if (info[kCGImagePropertyOrientation] as? Int ?? 1) >= 5 { swap(&width, &height) }
    let sx = Double(w) / Double(width), sy = Double(h) / Double(height)
    let ratio = min(1, cover ? max(sx, sy) : min(sx, sy))
    let limit = min(4096, Int(ceil(Double(max(width, height)) * ratio)))
    let options: [CFString: Any] = [
        kCGImageSourceCreateThumbnailFromImageAlways: true,
        kCGImageSourceCreateThumbnailWithTransform: true,
        kCGImageSourceShouldCacheImmediately: true,
        kCGImageSourceThumbnailMaxPixelSize: limit
    ]
    return CGImageSourceCreateThumbnailAtIndex(source, 0, options as CFDictionary)
}

public typealias ImagePressure = @convention(c) () -> Void

#if os(macOS)
@MainActor private var memorySource: DispatchSourceMemoryPressure?
#else
@MainActor private var warningObserver: NSObjectProtocol?
#endif

// Register once on the first fetch. The callback outlives any window and
// drops only the cache's references. Onscreen controls own their own images.
@MainActor private func observePressure(_ release: @escaping ImagePressure) {
    #if os(macOS)
    guard memorySource == nil else { return }
    let source = DispatchSource.makeMemoryPressureSource(eventMask: [.warning, .critical], queue: .main)
    source.setEventHandler { release() }
    memorySource = source
    source.activate()
    #else
    guard warningObserver == nil else { return }
    warningObserver = NotificationCenter.default.addObserver(
        forName: UIApplication.didReceiveMemoryWarningNotification, object: nil, queue: .main
    ) { _ in release() }
    #endif
}

private func deliver(_ job: UInt64, _ image: CGImage?, _ policy: String,
                     _ age: UInt64, _ done: @escaping ImageDone) {
    DispatchQueue.main.async {
        guard tasks.removeValue(forKey: job) != nil else { return }
        let cost = image.map { $0.bytesPerRow * $0.height } ?? 0
        let result = image.map { Unmanaged.passRetained($0).toOpaque() }
        Array(policy.utf8).withUnsafeBufferPointer { done(job, result, cost, $0.baseAddress, $0.count, age) }
    }
}

@MainActor @_cdecl("rnkit_image_start")
public func loadPicture(_ job: UInt64, _ bytes: UnsafePointer<UInt8>, _ len: Int,
                        _ w: UInt32, _ h: UInt32, _ cover: Bool, _ done: @escaping ImageDone,
                        _ pressure: @escaping ImagePressure) {
    observePressure(pressure)
    let address = String(decoding: UnsafeBufferPointer(start: bytes, count: len), as: UTF8.self)
    if address.hasPrefix("rnkit-images/") {
        // Rust supplies a flat, generated resource name. Read and downsample
        // off the main thread, without involving URLSession or its disk cache.
        let url = Bundle.main.resourceURL?.appendingPathComponent(address)
        let task = BlockOperation {
            let image: CGImage? = autoreleasepool {
                guard let url, let data = try? Data(contentsOf: url, options: .mappedIfSafe) else { return nil }
                return thumbnail(data, w, h, cover)
            }
            deliver(job, image, "", 0, done)
        }
        tasks[job] = { task.cancel() }
        fileDecodes.addOperation(task)
        return
    }
    guard let url = URL(string: address) else { done(job, nil, 0, nil, 0, 0); return }
    let task = downloads.dataTask(with: url) { data, response, error in
        let http = response as? HTTPURLResponse
        let ok = error == nil && (200..<300).contains(http?.statusCode ?? 0)
        let image = ok ? data.flatMap { thumbnail($0, w, h, cover) } : nil
        let policy = http?.value(forHTTPHeaderField: "Cache-Control") ?? ""
        let age = UInt64(http?.value(forHTTPHeaderField: "Age") ?? "") ?? 0
        deliver(job, image, policy, age, done)
    }
    tasks[job] = { task.cancel() }
    task.resume()
}

@MainActor @_cdecl("rnkit_image_cancel")
public func cancelPicture(_ job: UInt64) {
    tasks.removeValue(forKey: job)?()
}
