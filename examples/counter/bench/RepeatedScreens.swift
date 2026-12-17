// Repeat a screen's lifetime within one process. The app retains its window
// scene on iOS. Every root and list is recreated, attached and released.
import Foundation
import QuartzCore
#if os(macOS)
import AppKit
#else
import UIKit
#endif

private func footprint() -> Double {
    var info = task_vm_info_data_t()
    var words = mach_msg_type_number_t(MemoryLayout.size(ofValue: info) / 4)
    let status = withUnsafeMutablePointer(to: &info) {
        $0.withMemoryRebound(to: integer_t.self, capacity: Int(words)) {
            task_info(mach_task_self_, task_flavor_t(TASK_VM_INFO), $0, &words)
        }
    }
    precondition(status == KERN_SUCCESS)
    return Double(info.phys_footprint) / 1048576
}

@MainActor final class RepeatedScreens {
    static let shared = RepeatedScreens()
    private let warm = 6
    private let count = CommandLine.arguments.contains("stress") ? 420
        : (CommandLine.arguments.contains("long") ? 180 : 30)
    private let noCache = CommandLine.arguments.contains("no-cache")
    private var index = 0
    private var records = [[String: Any]]()
    private weak var root: View?
    private weak var collection: Collection?
    private weak var reference: Feed?
    private var periodStart = 0.0
    private var remaining = 0

    static var enabled: Bool { CommandLine.arguments.contains("cycles") }

    func start() {
        // Each third removal happens before image zero can finish. For the
        // other two wait for the first four images to be displayed.
        if index == 0 && noCache {trial_cache_limit(0)}
        periodStart = now()
        let trial = Trial.shared
        let ready = trial.mount()
        root = ready
        collection = trial.rows
        reference = trial.feed
        remaining = index % 3 == 0 ? 2 : 0
        checkReady()
    }

    private func checkReady() {
        let trial = Trial.shared
        precondition(now() - periodStart < 8000, "photo fixture timed out")
        if remaining > 0 {
            remaining -= 1
        } else if index % 3 == 0 || trial.ready(0) {
            let early = index % 3 == 0
            precondition(!early || !trial.ready(0), "expected outstanding image")
            #if os(iOS)
            if index == 1, trial.isKit, CommandLine.arguments.contains("pressure") {
                let before = trial_cache_bytes()
                precondition(before > 0)
                NotificationCenter.default.post(name: UIApplication.didReceiveMemoryWarningNotification,
                                                object: UIApplication.shared)
                precondition(trial_cache_bytes() == 0 && trial.ready(0))
                print("PRESSURE", before, "visible", trial.ready(0))
                fflush(stdout)
            }
            #endif
            let loaded = footprint()
            let elapsed = now() - periodStart
            let started = now()
            trial.unmount()
            let close = now() - started
            if trial.isKit {
                precondition(trial_root(trial.key) == nil)
            }
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.65) {
                self.sample(early: early, loaded: loaded, elapsed: elapsed, close: close)
            }
            return
        }
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.016) { self.checkReady() }
    }

    private func sample(early: Bool, loaded: Double, elapsed: Double, close: Double) {
        let retained = [root != nil, collection != nil, reference != nil]
        let after = footprint()
        let bytes = trial_cache_bytes()
        let entries = trial_cache_count()
        precondition(bytes <= (noCache ? 0 : 32 * 1024 * 1024))
        precondition(entries <= 256 && trial_cache_pending() == 0)
        records.append([
            "index": index, "early": early, "openMs": elapsed, "closeMs": close,
            "openFootprintMiB": loaded, "footprintMiB": after, "rssMiB": resident(),
            "cacheBytes": bytes, "entries": entries,
            "root": retained[0], "collection": retained[1], "feed": retained[2],
        ])
        index += 1
        if index % 30 == 0 {
            print("SAMPLE", index, "footprint", after, "entries", entries, "bytes", bytes)
            fflush(stdout)
        }
        if index < warm + count {
            DispatchQueue.main.async { self.start() }
            return
        }
        trial_cache_clear()
        precondition(trial_cache_bytes() == 0 && trial_cache_count() == 0)
        let inspect = CommandLine.arguments.contains("inspect")
        if inspect {
            // This process stays idle after every window, list and image
            // has been released so heap tools never scan a new live screen.
            print("CLOSED", index)
            fflush(stdout)
        }
        DispatchQueue.main.asyncAfter(deadline: .now() + (inspect ? 30 : 1)) { self.finish() }
    }

    private func finish() {
        let result: [String: Any] = [
            "cacheEnabled": !noCache, "afterClearMiB": footprint(),
            "engine": Trial.shared.isKit ? "rnkit" : "native",
            "warmup": warm, "samples": records,
        ]
        let data = try! JSONSerialization.data(withJSONObject: result)
        print("CYCLES " + String(decoding: data, as: UTF8.self))
        fflush(stdout)
        exit(0)
    }
}
