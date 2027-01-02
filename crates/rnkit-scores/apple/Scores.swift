import Foundation
import GameKit

/// Rust sends each request as JSON with a number, and gets one answer for it.
@_cdecl("rnkit_scores_send")
public func scoresSend(_ number: UInt64, _ text: UnsafePointer<UInt8>, _ length: Int,
                       _ reply: @escaping @convention(c) (UInt64, UnsafePointer<UInt8>, Int) -> Void) -> Bool {
    guard #available(iOS 15, macOS 12, *) else { return false }
    let data = Data(bytes: text, count: length)
    guard let request = try? JSONDecoder().decode(Request.self, from: data) else { return false }
    Task { @MainActor in
        var answer: [String: Any]
        do {
            answer = ["ok": try await Scores.run(request)]
        } catch {
            answer = ["error": Scores.name(error)]
        }
        guard let data = try? JSONSerialization.data(withJSONObject: answer) else { return }
        data.withUnsafeBytes { bytes in
            guard let start = bytes.bindMemory(to: UInt8.self).baseAddress else { return }
            reply(number, start, data.count)
        }
    }
    return true
}

private struct Request: Decodable, Sendable {
    let ask: String
    let id: String?
    let score: Int?
    let count: Int?
    let percent: Double?
}

@available(iOS 15, macOS 12, *)
@MainActor
private enum Scores {
    enum Problem: Error { case signedOut, unknown, hidden }
    /// Everybody who asked before the system answered.
    static var waiting = [CheckedContinuation<Void, Error>]()
    static var asked = false
    static let closer = Closer()

    static func run(_ request: Request) async throws -> Any {
        if request.ask == "sign_in" {
            try await signIn()
            let player = GKLocalPlayer.local
            return ["id": player.gamePlayerID, "name": player.displayName]
        }
        guard GKLocalPlayer.local.isAuthenticated else { throw Problem.signedOut }
        switch request.ask {
        case "submit":
            try await GKLeaderboard.submitScore(
                request.score ?? 0, context: 0, player: GKLocalPlayer.local, leaderboardIDs: [request.id ?? ""])
        case "top":
            guard let board = try await GKLeaderboard.loadLeaderboards(IDs: [request.id ?? ""]).first else {
                throw Problem.unknown
            }
            let range = NSRange(location: 1, length: request.count ?? 10)
            let (_, entries, _) = try await board.loadEntries(for: .global, timeScope: .allTime, range: range)
            return entries.map { entry -> [String: Any] in
                ["rank": entry.rank, "name": entry.player.displayName, "score": entry.score,
                 "text": entry.formattedScore, "me": entry.player.gamePlayerID == GKLocalPlayer.local.gamePlayerID]
            }
        case "achieve":
            let achievement = GKAchievement(identifier: request.id ?? "")
            achievement.percentComplete = request.percent ?? 100
            achievement.showsCompletionBanner = true
            try await GKAchievement.report([achievement])
        default:
            let page = request.id.map {
                GKGameCenterViewController(leaderboardID: $0, playerScope: .global, timeScope: .allTime)
            } ?? GKGameCenterViewController(state: .achievements)
            page.gameCenterDelegate = closer
            try present(page)
        }
        return NSNull()
    }

    static func signIn() async throws {
        if GKLocalPlayer.local.isAuthenticated { return }
        try await withCheckedThrowingContinuation { (one: CheckedContinuation<Void, Error>) in
            waiting.append(one)
            // The system calls this again whenever something changes.
            if asked && waiting.count > 1 { return }
            asked = true
            GKLocalPlayer.local.authenticateHandler = { page, error in
                MainActor.assumeIsolated {
                    if let page {
                        do { try present(page) } catch { answer(.failure(error)) }
                    } else if GKLocalPlayer.local.isAuthenticated {
                        answer(.success(()))
                    } else {
                        answer(.failure(error ?? Problem.signedOut))
                    }
                }
            }
        }
    }
    static func answer(_ result: Result<Void, Error>) {
        let all = waiting
        waiting = []
        all.forEach { $0.resume(with: result) }
    }

    #if os(macOS)
    static func present(_ page: NSViewController) throws {
        guard let window = NSApplication.shared.keyWindow ?? NSApplication.shared.windows.first(where: \.isVisible)
        else { throw Problem.hidden }
        let dialog = GKDialogController.shared()
        dialog.parentWindow = window
        guard let page = page as? NSViewController & GKViewController, dialog.present(page) else { throw Problem.hidden }
    }
    #else
    static func present(_ page: UIViewController) throws {
        let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
        let window = scenes.flatMap(\.windows).first(where: \.isKeyWindow)
        guard var top = window?.rootViewController else { throw Problem.hidden }
        while let next = top.presentedViewController, !next.isBeingDismissed { top = next }
        top.present(page, animated: true)
    }
    #endif

    static func name(_ error: Error) -> Any {
        switch error {
        case Problem.signedOut: return "signed_out"
        case Problem.unknown: return "unknown"
        case Problem.hidden: return ["failed": "the app has no window on the screen"]
        case let error as GKError:
            switch error.code {
            case .notAuthenticated, .cancelled, .userDenied: return "signed_out"
            case .communicationsFailure: return "network"
            case .notSupported, .gameUnrecognized: return "unsupported"
            default: break
            }
        default: break
        }
        return ["failed": error.localizedDescription]
    }
}

private final class Closer: NSObject, GKGameCenterControllerDelegate {
    func gameCenterViewControllerDidFinish(_ page: GKGameCenterViewController) {
        #if os(macOS)
        MainActor.assumeIsolated { GKDialogController.shared().dismiss(self) }
        #else
        MainActor.assumeIsolated { page.dismiss(animated: true) }
        #endif
    }
}
