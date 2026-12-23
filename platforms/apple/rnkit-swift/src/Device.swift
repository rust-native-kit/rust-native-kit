// The system features behind rnkit's device module. One call in, one answer
// out, both on the main thread.
#if RNKIT_CAMERA || RNKIT_MICROPHONE
import AVFoundation
#endif
#if RNKIT_LOCATION
import CoreLocation
#endif
import Foundation
#if RNKIT_BIOMETRICS
import LocalAuthentication
#endif
import Network
#if RNKIT_PHOTOS
import Photos
#endif
import Security
import UserNotifications
#if os(macOS)
import AppKit
#else
import UIKit
#endif
import UniformTypeIdentifiers

public typealias DeviceReport = @convention(c) (UInt64, UInt8, UnsafePointer<UInt8>?, Int, Double, Double) -> Void

private enum Answer {
    case done, text(String), nothing, index(Int), days(Int), minutes(Int), point(Double, Double)
    case file(String, Data), denied, unsupported
    /// Where a picked file stands. Rust reads it on a thread.
    case path(String, String)
}

/// The kinds of file that an app asks for, or nil for every file.
@available(iOS 14, macOS 11, *)
private func contents(_ types: String) -> [UTType]? {
    let kinds = types.split(separator: "\u{1f}").flatMap { name -> [UTType] in
        switch name {
        case "image/*": return [.image]
        case "video/*": return [.movie]
        case "audio/*": return [.audio]
        case "text/*": return [.text]
        case let name where name.contains("/"): return UTType(mimeType: String(name)).map { [$0] } ?? []
        // An ending that no app has declared gets a type of its own, which
        // is another one for a file than for something without contents.
        default:
            return UTType.types(tag: String(name), tagClass: .filenameExtension, conformingTo: nil)
                + (UTType(filenameExtension: String(name)).map { [$0] } ?? [])
        }
    }
    return kinds.isEmpty ? nil : kinds
}

@MainActor
private final class Device: NSObject {
    static let shared = Device()
    var report: DeviceReport?
    /// Delegates and pickers live until they answer.
    var open: [ObjectIdentifier: NSObject] = [:]

    func send(_ token: UInt64, _ answer: Answer) {
        guard let report else { return }
        func bytes(_ code: UInt8, _ data: [UInt8], _ x: Double = 0) {
            data.withUnsafeBufferPointer { report(token, code, $0.baseAddress, $0.count, x, 0) }
        }
        switch answer {
        case .done: report(token, 0, nil, 0, 0, 0)
        case .text(let text): bytes(1, Array(text.utf8))
        case .nothing: report(token, 2, nil, 0, 0, 0)
        case .index(let n): report(token, 3, nil, 0, Double(n), 0)
        case .days(let n): report(token, 4, nil, 0, Double(n), 0)
        case .minutes(let n): report(token, 5, nil, 0, Double(n), 0)
        case .point(let a, let b): report(token, 6, nil, 0, a, b)
        case .file(let name, let data):
            // The name comes first. Its length is the number.
            bytes(7, Array(name.utf8) + [UInt8](data), Double(name.utf8.count))
        case .path(let name, let path):
            bytes(10, Array((name + path).utf8), Double(name.utf8.count))
        case .denied: report(token, 8, nil, 0, 0, 0)
        case .unsupported: report(token, 9, nil, 0, 0, 0)
        }
    }
    func keep(_ object: NSObject) { open[ObjectIdentifier(object)] = object }
    func drop(_ object: NSObject) { open[ObjectIdentifier(object)] = nil }
    func has(_ key: String) -> Bool { Bundle.main.object(forInfoDictionaryKey: key) != nil }

    func call(_ op: Int32, _ a: String, _ b: String, _ n: Int64, _ token: UInt64) {
        switch op {
        case 0: copy(a); send(token, .done)
        case 1: send(token, paste().map(Answer.text) ?? .nothing)
        case 2: link(a, token)
        case 3: share(a, token)
        case 4: UserDefaults.standard.set(b, forKey: "rnkit." + a); send(token, .done)
        case 5: send(token, UserDefaults.standard.string(forKey: "rnkit." + a).map(Answer.text) ?? .nothing)
        case 6: UserDefaults.standard.removeObject(forKey: "rnkit." + a); send(token, .done)
        case 7: send(token, keychain(a, save: b) ? .done : .denied)
        case 8: send(token, keychain(a).map(Answer.text) ?? .nothing)
        case 9: _ = SecItemDelete(query(a) as CFDictionary); send(token, .done)
        case 10: choose(a, b.components(separatedBy: "\u{1f}"), Int(n), token)
        case 11: pick(Date(timeIntervalSince1970: Double(n) * 86400), time: false, token)
        case 12: pick(Date(timeIntervalSince1970: Double(n) * 60), time: true, token)
        case 13: toast(a); send(token, .done)
        case 14: notify(a, b, token)
        case 15: file(a, token)
        #if RNKIT_CAMERA
        case 16: photo(token)
        #endif
        case 17: allow(n, token)
        #if RNKIT_LOCATION
        case 18: locate(token)
        #endif
        #if RNKIT_BIOMETRICS
        case 19: authenticate(a, token)
        #endif
        #if os(iOS)
        case 20: pressFeedback(n == 1); send(token, .done)
        case 22: send(token, statusBar(Int(n)) ? .done : .unsupported)
        #endif
        case 23: send(token, splash(n == 1) ? .done : .unsupported)
        case 24: allowed(n, token)
        case 25: settings(token)
        case 26: awake(n == 1); send(token, .done)
        case 27: notice(a, b.components(separatedBy: "\u{1f}"), Double(n) / 1000, token)
        case 28: cancel(a); send(token, .done)
        case 29: Connections.shared.wait(Int(n), token)
        #if os(macOS)
        case 21: NSApp.appearance = NSAppearance(named: n == 1 ? .darkAqua : .aqua); send(token, .done)
        #else
        // The tab controller sets its own window.
        case 21: send(token, .done)
        #endif
        default: send(token, .unsupported)
        }
    }

    // MARK: Keychain
    private func query(_ key: String) -> [String: Any] {
        [kSecClass as String: kSecClassGenericPassword, kSecAttrAccount as String: key,
         kSecAttrService as String: (Bundle.main.bundleIdentifier ?? "app") + ".rnkit"]
    }
    private func keychain(_ key: String, save value: String) -> Bool {
        var item = query(key)
        SecItemDelete(item as CFDictionary)
        item[kSecValueData as String] = Data(value.utf8)
        item[kSecAttrAccessible as String] = kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
        return SecItemAdd(item as CFDictionary, nil) == errSecSuccess
    }
    private func keychain(_ key: String) -> String? {
        var item = query(key)
        item[kSecReturnData as String] = true
        var found: CFTypeRef?
        guard SecItemCopyMatching(item as CFDictionary, &found) == errSecSuccess, let data = found as? Data else { return nil }
        return String(data: data, encoding: .utf8)
    }

    // MARK: Permissions
    private func notifications(_ then: @escaping (Bool) -> Void) {
        // The center traps in a program without a bundle.
        guard Bundle.main.bundleIdentifier != nil else { return then(false) }
        Banner.listen()
        UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .sound, .badge]) { ok, _ in
            DispatchQueue.main.async { then(ok) }
        }
    }
    private func notify(_ title: String, _ body: String, _ token: UInt64) {
        notifications { ok in
            guard ok else { return self.send(token, .denied) }
            let center = UNUserNotificationCenter.current()
            let content = UNMutableNotificationContent()
            content.title = title
            content.body = body
            content.sound = .default
            center.add(UNNotificationRequest(identifier: UUID().uuidString, content: content, trigger: nil)) { error in
                DispatchQueue.main.async { self.send(token, error == nil ? .done : .denied) }
            }
        }
    }
    private func notice(_ id: String, _ texts: [String], _ seconds: Double, _ token: UInt64) {
        notifications { ok in
            guard ok, texts.count == 3 else { return self.send(token, .denied) }
            let content = UNMutableNotificationContent()
            content.title = texts[0]
            content.body = texts[1]
            content.sound = .default
            if !texts[2].isEmpty { content.userInfo = ["link": texts[2]] }
            let trigger = seconds > 0 ? UNTimeIntervalNotificationTrigger(timeInterval: seconds, repeats: false) : nil
            let request = UNNotificationRequest(identifier: id, content: content, trigger: trigger)
            UNUserNotificationCenter.current().add(request) { error in
                DispatchQueue.main.async { self.send(token, error == nil ? .done : .denied) }
            }
        }
    }
    private func cancel(_ id: String) {
        guard Bundle.main.bundleIdentifier != nil else { return }
        let center = UNUserNotificationCenter.current()
        center.removePendingNotificationRequests(withIdentifiers: [id])
        center.removeDeliveredNotifications(withIdentifiers: [id])
    }
    /// What the person has said so far, without a question.
    private func allowed(_ kind: Int64, _ token: UInt64) {
        switch kind {
        case 0:
            guard Bundle.main.bundleIdentifier != nil else { return send(token, .unsupported) }
            UNUserNotificationCenter.current().getNotificationSettings { settings in
                let answer: Answer
                switch settings.authorizationStatus {
                case .notDetermined: answer = .nothing
                case .denied: answer = .denied
                default: answer = .done
                }
                DispatchQueue.main.async { self.send(token, answer) }
            }
        #if RNKIT_LOCATION
        case 1:
            switch CLLocationManager.authorizationStatus() {
            case .notDetermined: send(token, .nothing)
            case .denied, .restricted: send(token, .denied)
            default: send(token, .done)
            }
        #endif
        #if RNKIT_CAMERA
        case 2: send(token, capture(.video))
        #endif
        #if RNKIT_MICROPHONE
        case 3: send(token, capture(.audio))
        #endif
        #if RNKIT_PHOTOS
        case 4:
            let status: PHAuthorizationStatus
            if #available(iOS 14, macOS 11, *) { status = PHPhotoLibrary.authorizationStatus(for: .readWrite) }
            else { status = PHPhotoLibrary.authorizationStatus() }
            send(token, photos(status))
        #endif
        default: send(token, .unsupported)
        }
    }
    #if RNKIT_CAMERA || RNKIT_MICROPHONE
    private func capture(_ kind: AVMediaType) -> Answer {
        switch AVCaptureDevice.authorizationStatus(for: kind) {
        case .notDetermined: return .nothing
        case .denied, .restricted: return .denied
        default: return .done
        }
    }
    #endif
    #if RNKIT_PHOTOS
    private func photos(_ status: PHAuthorizationStatus) -> Answer {
        switch status {
        case .notDetermined: return .nothing
        case .denied, .restricted: return .denied
        // A person can also allow a few pictures only.
        default: return .done
        }
    }
    #endif
    private func allow(_ kind: Int64, _ token: UInt64) {
        switch kind {
        case 0: notifications { self.send(token, $0 ? .done : .denied) }
        #if RNKIT_LOCATION
        case 1:
            guard let finder = finder(token, find: false) else { return }
            finder.start()
        #endif
        #if RNKIT_CAMERA
        case 2:
            guard has("NSCameraUsageDescription") else { return send(token, .unsupported) }
            AVCaptureDevice.requestAccess(for: .video) { ok in
                DispatchQueue.main.async { self.send(token, ok ? .done : .denied) }
            }
        #endif
        #if RNKIT_MICROPHONE
        case 3:
            guard has("NSMicrophoneUsageDescription") else { return send(token, .unsupported) }
            AVCaptureDevice.requestAccess(for: .audio) { ok in
                DispatchQueue.main.async { self.send(token, ok ? .done : .denied) }
            }
        #endif
        #if RNKIT_PHOTOS
        case 4:
            guard has("NSPhotoLibraryUsageDescription") else { return send(token, .unsupported) }
            let done: (PHAuthorizationStatus) -> Void = { status in
                DispatchQueue.main.async { self.send(token, self.photos(status)) }
            }
            if #available(iOS 14, macOS 11, *) { PHPhotoLibrary.requestAuthorization(for: .readWrite, handler: done) }
            else { PHPhotoLibrary.requestAuthorization(done) }
        #endif
        default: send(token, .unsupported)
        }
    }
    #if RNKIT_LOCATION
    private func finder(_ token: UInt64, find: Bool) -> Finder? {
        // Without the text for its question the system ends the app.
        guard has("NSLocationWhenInUseUsageDescription") || has("NSLocationUsageDescription") else {
            send(token, .unsupported)
            return nil
        }
        let finder = Finder(token, find)
        keep(finder)
        return finder
    }
    private func locate(_ token: UInt64) { finder(token, find: true)?.start() }
    #endif
    #if RNKIT_BIOMETRICS
    private func authenticate(_ reason: String, _ token: UInt64) {
        let context = LAContext()
        guard context.canEvaluatePolicy(.deviceOwnerAuthentication, error: nil) else { return send(token, .unsupported) }
        context.evaluatePolicy(.deviceOwnerAuthentication, localizedReason: reason.isEmpty ? " " : reason) { ok, _ in
            DispatchQueue.main.async { self.send(token, ok ? .done : .denied) }
        }
    }
    #endif
}

#if RNKIT_LOCATION
@MainActor
private final class Finder: NSObject, @preconcurrency CLLocationManagerDelegate {
    let token: UInt64
    let find: Bool
    let manager = CLLocationManager()
    private var finished = false
    init(_ token: UInt64, _ find: Bool) {
        self.token = token
        self.find = find
        super.init()
        manager.delegate = self
    }
    private func finish(_ answer: Answer) {
        guard !finished else { return }
        finished = true
        manager.delegate = nil
        Device.shared.send(token, answer)
        Device.shared.drop(self)
    }
    func start() {
        let status = CLLocationManager.authorizationStatus()
        if status == .notDetermined { manager.requestWhenInUseAuthorization() } else { changed(status) }
    }
    private func changed(_ status: CLAuthorizationStatus) {
        switch status {
        case .notDetermined: return
        case .denied, .restricted: finish(.denied)
        default: if find { manager.requestLocation() } else { finish(.done) }
        }
    }
    func locationManager(_ manager: CLLocationManager, didChangeAuthorization status: CLAuthorizationStatus) { changed(status) }
    func locationManager(_ manager: CLLocationManager, didUpdateLocations locations: [CLLocation]) {
        if let place = locations.last?.coordinate { finish(.point(place.latitude, place.longitude)) }
    }
    func locationManager(_ manager: CLLocationManager, didFailWithError error: Error) { finish(.nothing) }
}
#endif

/// Without a delegate the system hides a notification of the open app and
/// keeps to itself which one the person tapped.
private final class Banner: NSObject, UNUserNotificationCenterDelegate {
    static let shared = Banner()
    /// An app can have a delegate of its own, which then stays.
    static func listen() {
        guard Bundle.main.bundleIdentifier != nil else { return }
        let center = UNUserNotificationCenter.current()
        if center.delegate == nil { center.delegate = shared }
    }
    func userNotificationCenter(_ center: UNUserNotificationCenter, didReceive response: UNNotificationResponse,
                                withCompletionHandler done: @escaping () -> Void) {
        let link = response.notification.request.content.userInfo["link"] as? String
        DispatchQueue.main.async {
            if let link, let url = URL(string: link) { arrive(url) }
            done()
        }
    }
    func userNotificationCenter(_ center: UNUserNotificationCenter, willPresent notification: UNNotification,
                                withCompletionHandler done: @escaping (UNNotificationPresentationOptions) -> Void) {
        if #available(iOS 14, macOS 11, *) { done([.banner, .sound]) } else { done([.alert, .sound]) }
    }
}

/// Give the app a link as if another app had opened it.
@MainActor
private func arrive(_ url: URL) {
    #if os(macOS)
    NSApp.delegate?.application?(NSApp, open: [url])
    #else
    let scenes = UIApplication.shared.connectedScenes
    guard let scene = scenes.first(where: { $0.activationState == .foregroundActive }) else {
        // The tap started the app or brings it back, and its window follows.
        var waiting: NSObjectProtocol?
        waiting = NotificationCenter.default.addObserver(
            forName: UIScene.didActivateNotification, object: nil, queue: .main
        ) { _ in
            if let waiting { NotificationCenter.default.removeObserver(waiting) }
            waiting = nil
            DispatchQueue.main.async { arrive(url) }
        }
        return
    }
    guard url.scheme == "https" || url.scheme == "http" else { return UIApplication.shared.open(url) }
    // The system would open the web address of this app in the browser.
    let activity = NSUserActivity(activityType: NSUserActivityTypeBrowsingWeb)
    activity.webpageURL = url
    scene.delegate?.scene?(scene, continue: activity)
    #endif
}

/// iOS reports the tap that started the app only to a delegate that is there
/// when the launch ends, so App.swift calls this first. An older host without
/// the call gets it with the first window. A second call does nothing.
@MainActor @_cdecl("rnkit_device_ready")
public func deviceReady() { Banner.listen() }

/// The connection of the device. A request waits here until it changes.
@MainActor
private final class Connections {
    static let shared = Connections()
    private var monitor: NWPathMonitor?
    private var now: Int?
    private var waiting: [(known: Int, token: UInt64)] = []

    func wait(_ known: Int, _ token: UInt64) {
        if let now, now != known { return Device.shared.send(token, .index(now)) }
        waiting.append((known, token))
        guard monitor == nil else { return }
        let monitor = NWPathMonitor()
        self.monitor = monitor
        monitor.pathUpdateHandler = { path in
            let code: Int
            if path.status != .satisfied { code = 0 }
            else if path.usesInterfaceType(.wifi) { code = 1 }
            else if path.usesInterfaceType(.cellular) { code = 2 }
            else if path.usesInterfaceType(.wiredEthernet) { code = 3 }
            else { code = 4 }
            DispatchQueue.main.async { Connections.shared.changed(code) }
        }
        monitor.start(queue: DispatchQueue(label: "dev.rnkit.connection"))
    }
    private func changed(_ code: Int) {
        now = code
        let ready = waiting.filter { $0.known != code }
        waiting.removeAll { $0.known != code }
        for item in ready { Device.shared.send(item.token, .index(code)) }
    }
}

private let utc: Calendar = {
    var calendar = Calendar(identifier: .gregorian)
    calendar.timeZone = TimeZone(secondsFromGMT: 0)!
    return calendar
}()

#if os(macOS)
@MainActor private var awakeActivity: NSObjectProtocol?

extension Device {
    // A Mac shows its window with the first frame, without a launch screen.
    private func splash(_ keep: Bool) -> Bool { false }
    private func settings(_ token: UInt64) {
        guard let url = URL(string: "x-apple.systempreferences:com.apple.preference.security?Privacy") else { return }
        send(token, NSWorkspace.shared.open(url) ? .done : .nothing)
    }
    private func awake(_ on: Bool) {
        if let held = awakeActivity { ProcessInfo.processInfo.endActivity(held) }
        awakeActivity = on ? ProcessInfo.processInfo.beginActivity(
            options: [.idleDisplaySleepDisabled, .userInitiated], reason: "The app keeps the screen on") : nil
    }
    private var window: NSWindow? { NSApp.keyWindow ?? NSApp.mainWindow ?? NSApp.windows.first { $0.isVisible } }
    private func copy(_ text: String) {
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(text, forType: .string)
    }
    private func paste() -> String? { NSPasteboard.general.string(forType: .string) }
    private func link(_ text: String, _ token: UInt64) {
        guard let url = URL(string: text) else { return send(token, .nothing) }
        send(token, NSWorkspace.shared.open(url) ? .done : .nothing)
    }
    private func share(_ text: String, _ token: UInt64) {
        guard let view = window?.contentView, let window else { return send(token, .unsupported) }
        let mouse = view.convert(window.mouseLocationOutsideOfEventStream, from: nil)
        NSSharingServicePicker(items: [text]).show(relativeTo: NSRect(origin: mouse, size: NSSize(width: 1, height: 1)), of: view, preferredEdge: .minY)
        send(token, .done)
    }
    private func choose(_ title: String, _ items: [String], _ selected: Int, _ token: UInt64) {
        let target = MenuTarget(token)
        keep(target)
        let menu = NSMenu(title: title)
        menu.autoenablesItems = false
        for (index, text) in items.enumerated() {
            let item = NSMenuItem(title: text, action: #selector(MenuTarget.pick(_:)), keyEquivalent: "")
            item.target = target
            item.tag = index
            item.state = index == selected ? .on : .off
            menu.addItem(item)
        }
        // The press that asked for the menu has to finish first.
        DispatchQueue.main.async {
            if let view = Pressed.view, view.window != nil {
                menu.minimumWidth = view.bounds.width
                menu.popUp(positioning: nil, at: NSPoint(x: 0, y: view.isFlipped ? view.bounds.maxY + 4 : -4), in: view)
            } else {
                menu.popUp(positioning: nil, at: NSEvent.mouseLocation, in: nil)
            }
            // The action runs after tracking ends.
            DispatchQueue.main.async { target.finish(.nothing) }
        }
    }
    private func pick(_ start: Date, time: Bool, _ token: UInt64) {
        let picker = NSDatePicker(frame: NSRect(x: 0, y: 0, width: time ? 120 : 140, height: time ? 28 : 148))
        picker.calendar = utc
        picker.timeZone = utc.timeZone
        picker.datePickerElements = time ? .hourMinute : .yearMonthDay
        picker.datePickerStyle = time ? .textFieldAndStepper : .clockAndCalendar
        picker.dateValue = start
        let alert = NSAlert()
        alert.messageText = time ? NSLocalizedString("Time", comment: "") : NSLocalizedString("Date", comment: "")
        alert.accessoryView = picker
        alert.addButton(withTitle: NSLocalizedString("OK", comment: ""))
        alert.addButton(withTitle: NSLocalizedString("Cancel", comment: ""))
        let finish = { (response: NSApplication.ModalResponse) in
            guard response == .alertFirstButtonReturn else { return self.send(token, .nothing) }
            let seconds = picker.dateValue.timeIntervalSince1970
            self.send(token, time ? .minutes(Int(seconds / 60) % 1440) : .days(Int((seconds / 86400).rounded(.down))))
        }
        if let window { alert.beginSheetModal(for: window, completionHandler: finish) } else { finish(alert.runModal()) }
    }
    private func file(_ types: String, _ token: UInt64) {
        let panel = NSOpenPanel()
        panel.canChooseDirectories = false
        panel.allowsMultipleSelection = false
        if #available(macOS 11, *), let types = contents(types) { panel.allowedContentTypes = types }
        let finish = { (response: NSApplication.ModalResponse) in
            guard response == .OK, let url = panel.url else { return self.send(token, .nothing) }
            self.send(token, .path(url.lastPathComponent, url.path))
        }
        if let window { panel.beginSheetModal(for: window, completionHandler: finish) } else { finish(panel.runModal()) }
    }
    #if RNKIT_CAMERA
    private func photo(_ token: UInt64) { send(token, .unsupported) }
    #endif
    private func toast(_ text: String) {
        guard let view = window?.contentView else { return }
        let label = NSTextField(labelWithString: text)
        label.font = .systemFont(ofSize: 15)
        label.textColor = .white
        label.sizeToFit()
        let width = min(label.frame.width, view.bounds.width - 80)
        let box = NSView(frame: NSRect(x: view.bounds.midX - width / 2 - 18, y: view.isFlipped ? view.bounds.maxY - 88 : 48,
                                       width: width + 36, height: 40))
        box.wantsLayer = true
        box.layer?.backgroundColor = NSColor(white: 0.13, alpha: 0.94).cgColor
        box.layer?.cornerRadius = 20
        label.frame = NSRect(x: 18, y: (40 - label.frame.height) / 2, width: width, height: label.frame.height)
        box.addSubview(label)
        view.addSubview(box)
        NSAccessibility.post(element: NSApp as Any, notification: .announcementRequested,
                             userInfo: [.announcement: text, .priority: NSAccessibilityPriorityLevel.high.rawValue])
        DispatchQueue.main.asyncAfter(deadline: .now() + 2) {
            NSAnimationContext.runAnimationGroup({ $0.duration = 0.2; box.animator().alphaValue = 0 }, completionHandler: { box.removeFromSuperview() })
        }
    }
}
@MainActor
private final class MenuTarget: NSObject {
    let token: UInt64
    private var finished = false
    init(_ token: UInt64) { self.token = token }
    @objc func pick(_ item: NSMenuItem) { finish(.index(item.tag)) }
    func finish(_ answer: Answer) {
        guard !finished else { return }
        finished = true
        Device.shared.send(token, answer)
        Device.shared.drop(self)
    }
}
#else
// What the status bar shows. The controller at the root of the window
// answers the system with these.
private var barStyle = UIStatusBarStyle.default
private var barHidden = false

/// The launch screen once more, as a view over the window of the app.
@MainActor
private final class Cover {
    static let shared = Cover()
    private var view: UIView?
    private var wanted = false
    private var observer: NSObjectProtocol?

    func keep() -> Bool {
        // The launch screen is gone as soon as a window has been shown.
        let shown = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
            .contains { $0.windows.contains { !$0.isHidden } }
        guard !shown, view == nil, let color = UIColor(named: "RnkitSplash") else { return false }
        wanted = true
        // This arrives while the window appears, before its first frame.
        observer = NotificationCenter.default.addObserver(forName: UIWindow.didBecomeVisibleNotification, object: nil, queue: nil) { note in
            MainActor.assumeIsolated { Cover.shared.place(note.object as? UIWindow, color) }
        }
        return true
    }
    private func place(_ window: UIWindow?, _ color: UIColor) {
        guard wanted, view == nil, let window else { return }
        let cover = UIView(frame: window.bounds)
        cover.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        cover.backgroundColor = color
        if let mark = UIImage(named: "RnkitMark") {
            let image = UIImageView(image: mark)
            image.center = CGPoint(x: cover.bounds.midX, y: cover.bounds.midY)
            image.autoresizingMask = [.flexibleTopMargin, .flexibleBottomMargin, .flexibleLeftMargin, .flexibleRightMargin]
            cover.addSubview(image)
        }
        window.addSubview(cover)
        view = cover
    }
    func hide() {
        wanted = false
        if let observer { NotificationCenter.default.removeObserver(observer) }
        observer = nil
        guard let cover = view else { return }
        view = nil
        UIView.animate(withDuration: 0.2) { cover.alpha = 0 } completion: { _ in cover.removeFromSuperview() }
    }
}

extension Device {
    private func splash(_ keep: Bool) -> Bool {
        if keep { return Cover.shared.keep() }
        Cover.shared.hide()
        return true
    }
    private func settings(_ token: UInt64) {
        guard let url = URL(string: UIApplication.openSettingsURLString) else { return }
        UIApplication.shared.open(url) { ok in self.send(token, ok ? .done : .nothing) }
    }
    private func awake(_ on: Bool) { UIApplication.shared.isIdleTimerDisabled = on }

    /// The host owns the controller at the root, and only that controller
    /// can tell the system how the bar looks. Give the object a class made
    /// here, below its own, that answers with the values above. Key-value
    /// observing changes the class of an object the same way.
    private func statusBar(_ code: Int) -> Bool {
        guard let root = window?.rootViewController, let base = object_getClass(root) else { return false }
        barStyle = code & 3 == 1 ? .lightContent : code & 3 == 2 ? .darkContent : .default
        barHidden = code & 4 != 0
        let mark = "RNKitStatusBar_"
        let name = NSStringFromClass(base)
        if !name.hasPrefix(mark) {
            guard !name.hasPrefix("NSKVONotifying_") else { return false }
            var made: AnyClass? = objc_lookUpClass(mark + name)
            if made == nil, let pair = objc_allocateClassPair(base, mark + name, 0) {
                let style: @convention(block) (AnyObject) -> Int = { _ in barStyle.rawValue }
                let hidden: @convention(block) (AnyObject) -> Bool = { _ in barHidden }
                // A child of the root would decide instead of it.
                let nobody: @convention(block) (AnyObject) -> AnyObject? = { _ in nil }
                for (selector, block) in [
                    (#selector(getter: UIViewController.preferredStatusBarStyle), style as Any),
                    (#selector(getter: UIViewController.prefersStatusBarHidden), hidden as Any),
                    (#selector(getter: UIViewController.childForStatusBarStyle), nobody as Any),
                    (#selector(getter: UIViewController.childForStatusBarHidden), nobody as Any),
                ] {
                    guard let method = class_getInstanceMethod(UIViewController.self, selector) else { return false }
                    class_addMethod(pair, selector, imp_implementationWithBlock(block), method_getTypeEncoding(method))
                }
                objc_registerClassPair(pair)
                made = pair
            }
            guard let made else { return false }
            object_setClass(root, made)
        }
        UIView.animate(withDuration: 0.2) { root.setNeedsStatusBarAppearanceUpdate() }
        return true
    }
    private var window: UIWindow? {
        let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
        let windows = (scenes.first { $0.activationState == .foregroundActive } ?? scenes.first)?.windows
        return windows?.first { $0.isKeyWindow } ?? windows?.first
    }
    private func show(_ controller: UIViewController, _ token: UInt64) -> Bool {
        guard let window, var host = window.rootViewController else { send(token, .unsupported); return false }
        while let next = host.presentedViewController, !next.isBeingDismissed { host = next }
        if let popover = controller.popoverPresentationController {
            if let view = Pressed.view, view.window === window {
                popover.sourceView = view
                popover.sourceRect = view.bounds
                popover.permittedArrowDirections = [.up, .down]
            } else {
                popover.sourceView = host.view
                popover.sourceRect = CGRect(x: host.view.bounds.midX, y: host.view.bounds.midY, width: 1, height: 1)
                popover.permittedArrowDirections = []
            }
        }
        host.present(controller, animated: true)
        return true
    }
    private func copy(_ text: String) { UIPasteboard.general.string = text }
    private func paste() -> String? { UIPasteboard.general.string }
    private func link(_ text: String, _ token: UInt64) {
        guard let url = URL(string: text) else { return send(token, .nothing) }
        UIApplication.shared.open(url) { ok in self.send(token, ok ? .done : .nothing) }
    }
    private func share(_ text: String, _ token: UInt64) {
        let item: Any = URL(string: text).flatMap { $0.scheme == nil ? nil : $0 } ?? text
        if show(UIActivityViewController(activityItems: [item], applicationActivities: nil), token) { send(token, .done) }
    }
    private func choose(_ title: String, _ items: [String], _ selected: Int, _ token: UInt64) {
        let list = ChoiceList(items, selected, Pressed.view?.bounds.width ?? 0, token)
        list.modalPresentationStyle = .popover
        list.popoverPresentationController?.delegate = list
        list.view.accessibilityLabel = title
        _ = show(list, token)
    }
    private func pick(_ start: Date, time: Bool, _ token: UInt64) {
        let page = DatePage(start, time, token)
        let nav = UINavigationController(rootViewController: page)
        nav.presentationController?.delegate = page
        if #available(iOS 15, *), let sheet = nav.sheetPresentationController { sheet.detents = [.medium(), .large()] }
        _ = show(nav, token)
    }
    private func file(_ types: String, _ token: UInt64) {
        let picker: UIDocumentPickerViewController
        if #available(iOS 14, *) { picker = UIDocumentPickerViewController(forOpeningContentTypes: contents(types) ?? [.item], asCopy: true) }
        else { picker = UIDocumentPickerViewController(documentTypes: ["public.item"], in: .import) }
        let owner = FilePicker(token)
        keep(owner)
        picker.delegate = owner
        if !show(picker, token) { drop(owner) }
    }
    #if RNKIT_CAMERA
    private func photo(_ token: UInt64) {
        guard has("NSCameraUsageDescription"), UIImagePickerController.isSourceTypeAvailable(.camera) else { return send(token, .unsupported) }
        let picker = UIImagePickerController()
        picker.sourceType = .camera
        let owner = FilePicker(token)
        keep(owner)
        picker.delegate = owner
        if !show(picker, token) { drop(owner) }
    }
    #endif
    private func toast(_ text: String) {
        guard let window else { return }
        let label = UILabel()
        label.text = text
        label.font = .systemFont(ofSize: 15)
        label.textColor = .white
        label.numberOfLines = 2
        let box = UIView()
        box.isUserInteractionEnabled = false
        box.backgroundColor = UIColor(white: 0.13, alpha: 0.94)
        box.layer.cornerRadius = 20
        for view in [label, box] { view.translatesAutoresizingMaskIntoConstraints = false }
        box.addSubview(label)
        window.addSubview(box)
        NSLayoutConstraint.activate([
            label.leadingAnchor.constraint(equalTo: box.leadingAnchor, constant: 18),
            label.trailingAnchor.constraint(equalTo: box.trailingAnchor, constant: -18),
            label.centerYAnchor.constraint(equalTo: box.centerYAnchor),
            box.heightAnchor.constraint(greaterThanOrEqualToConstant: 40),
            box.heightAnchor.constraint(greaterThanOrEqualTo: label.heightAnchor, constant: 20),
            box.centerXAnchor.constraint(equalTo: window.centerXAnchor),
            box.widthAnchor.constraint(lessThanOrEqualTo: window.widthAnchor, constant: -40),
            box.bottomAnchor.constraint(equalTo: window.safeAreaLayoutGuide.bottomAnchor, constant: -64)
        ])
        UIAccessibility.post(notification: .announcement, argument: text)
        UIView.animate(withDuration: 0.2, delay: 2, options: []) { box.alpha = 0 } completion: { _ in box.removeFromSuperview() }
    }
}
/// The items in a popover next to the control, on a phone as well.
@MainActor
private final class ChoiceList: UITableViewController, UIPopoverPresentationControllerDelegate {
    private let items: [String]
    private let selected: Int
    private let token: UInt64
    private static let row: CGFloat = 44
    init(_ items: [String], _ selected: Int, _ width: CGFloat, _ token: UInt64) {
        self.items = items
        self.selected = selected
        self.token = token
        super.init(style: .plain)
        let font = UIFont.preferredFont(forTextStyle: .body)
        let widest = items.map { ($0 as NSString).size(withAttributes: [.font: font]).width }.max() ?? 0
        preferredContentSize = CGSize(width: min(340, max(180, width, ceil(widest) + 76)),
                                      height: min(8.5, CGFloat(items.count)) * Self.row)
    }
    required init?(coder: NSCoder) { fatalError("Use programmatic initialization") }
    override func viewDidLoad() {
        super.viewDidLoad()
        tableView.rowHeight = Self.row
        tableView.backgroundColor = .clear
        tableView.separatorInset = .zero
        tableView.alwaysBounceVertical = false
        tableView.register(UITableViewCell.self, forCellReuseIdentifier: "item")
    }
    override func tableView(_ tableView: UITableView, numberOfRowsInSection section: Int) -> Int { items.count }
    override func tableView(_ tableView: UITableView, cellForRowAt path: IndexPath) -> UITableViewCell {
        let cell = tableView.dequeueReusableCell(withIdentifier: "item", for: path)
        cell.textLabel?.text = items[path.row]
        cell.textLabel?.font = .preferredFont(forTextStyle: .body)
        cell.backgroundColor = .clear
        cell.tintColor = .label
        cell.accessoryType = path.row == selected ? .checkmark : .none
        return cell
    }
    override func tableView(_ tableView: UITableView, didSelectRowAt path: IndexPath) {
        dismiss(animated: true)
        Device.shared.send(token, .index(path.row))
    }
    // Without this a phone shows the list as a full sheet.
    func adaptivePresentationStyle(for controller: UIPresentationController, traitCollection: UITraitCollection) -> UIModalPresentationStyle { .none }
    func presentationControllerDidDismiss(_ controller: UIPresentationController) { Device.shared.send(token, .nothing) }
}
@MainActor
private final class FilePicker: NSObject, UIDocumentPickerDelegate {
    let token: UInt64
    init(_ token: UInt64) { self.token = token }
    fileprivate func finish(_ answer: Answer) {
        Device.shared.send(token, answer)
        Device.shared.drop(self)
    }
    func documentPicker(_ controller: UIDocumentPickerViewController, didPickDocumentsAt urls: [URL]) {
        guard let url = urls.first else { return finish(.nothing) }
        finish(.path(url.lastPathComponent, url.path))
    }
    func documentPickerWasCancelled(_ controller: UIDocumentPickerViewController) { finish(.nothing) }
}
#if RNKIT_CAMERA
extension FilePicker: UIImagePickerControllerDelegate, UINavigationControllerDelegate {
    func imagePickerControllerDidCancel(_ picker: UIImagePickerController) {
        picker.dismiss(animated: true)
        finish(.nothing)
    }
    func imagePickerController(_ picker: UIImagePickerController, didFinishPickingMediaWithInfo info: [UIImagePickerController.InfoKey: Any]) {
        picker.dismiss(animated: true)
        guard let image = info[.originalImage] as? UIImage else { return finish(.nothing) }
        // A full picture is more than most apps send or show.
        let scale = min(1, 1600 / max(image.size.width, image.size.height))
        let size = CGSize(width: image.size.width * scale, height: image.size.height * scale)
        let format = UIGraphicsImageRendererFormat()
        format.scale = 1
        let small = UIGraphicsImageRenderer(size: size, format: format).image { _ in image.draw(in: CGRect(origin: .zero, size: size)) }
        guard let data = small.jpegData(compressionQuality: 0.85) else { return finish(.unsupported) }
        finish(.file("photo.jpg", data))
    }
}
#endif
@MainActor
private final class DatePage: UIViewController, UIAdaptivePresentationControllerDelegate {
    private let picker = UIDatePicker()
    private let token: UInt64
    private let time: Bool
    init(_ start: Date, _ time: Bool, _ token: UInt64) {
        self.token = token
        self.time = time
        super.init(nibName: nil, bundle: nil)
        picker.calendar = utc
        picker.timeZone = utc.timeZone
        picker.datePickerMode = time ? .time : .date
        if #available(iOS 14, *), !time { picker.preferredDatePickerStyle = .inline }
        else if #available(iOS 13.4, *) { picker.preferredDatePickerStyle = .wheels }
        picker.date = start
    }
    required init?(coder: NSCoder) { fatalError("Use programmatic initialization") }
    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .systemBackground
        navigationItem.leftBarButtonItem = UIBarButtonItem(barButtonSystemItem: .cancel, target: self, action: #selector(cancel))
        navigationItem.rightBarButtonItem = UIBarButtonItem(barButtonSystemItem: .done, target: self, action: #selector(finish))
        picker.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(picker)
        NSLayoutConstraint.activate([
            picker.topAnchor.constraint(equalTo: view.safeAreaLayoutGuide.topAnchor, constant: 8),
            picker.centerXAnchor.constraint(equalTo: view.centerXAnchor),
            picker.widthAnchor.constraint(lessThanOrEqualTo: view.widthAnchor, constant: -24)
        ])
    }
    @objc private func cancel() {
        dismiss(animated: true)
        Device.shared.send(token, .nothing)
    }
    @objc private func finish() {
        dismiss(animated: true)
        let seconds = picker.date.timeIntervalSince1970
        Device.shared.send(token, time ? .minutes(Int(seconds / 60) % 1440) : .days(Int((seconds / 86400).rounded(.down))))
    }
    func presentationControllerDidDismiss(_ controller: UIPresentationController) { Device.shared.send(token, .nothing) }
}
#endif

@MainActor @_cdecl("rnkit_device_call")
public func deviceCall(_ op: Int32, _ a: UnsafePointer<UInt8>, _ aLength: Int, _ b: UnsafePointer<UInt8>, _ bLength: Int,
                       _ number: Int64, _ token: UInt64, _ report: @escaping DeviceReport) {
    let first = String(decoding: UnsafeBufferPointer(start: a, count: aLength), as: UTF8.self)
    let second = String(decoding: UnsafeBufferPointer(start: b, count: bLength), as: UTF8.self)
    Device.shared.report = report
    Device.shared.call(op, first, second, number, token)
}
