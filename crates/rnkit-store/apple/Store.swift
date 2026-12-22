import Foundation
import StoreKit

typealias Reply = @convention(c) (UInt64, UnsafePointer<UInt8>, Int) -> Void

/// Rust sends each request as JSON with a number, and gets one answer for it.
@_cdecl("rnkit_store_send")
public func storeSend(_ number: UInt64, _ text: UnsafePointer<UInt8>, _ length: Int,
                      _ reply: @escaping @convention(c) (UInt64, UnsafePointer<UInt8>, Int) -> Void) -> Bool {
    guard #available(iOS 15, macOS 12, *) else { return false }
    let data = Data(bytes: text, count: length)
    guard let request = try? JSONDecoder().decode(Request.self, from: data) else { return false }
    if request.ask == "listen" {
        Task { @MainActor in Store.listen(reply) }
        return true
    }
    Task { @MainActor in
        do {
            let value = try await Store.run(request)
            send(number, ["ok": value], reply)
        } catch {
            send(number, ["error": Store.name(error)], reply)
        }
    }
    return true
}
private func send(_ number: UInt64, _ value: Any, _ reply: Reply) {
    guard let data = try? JSONSerialization.data(withJSONObject: value) else { return }
    data.withUnsafeBytes { bytes in
        guard let start = bytes.bindMemory(to: UInt8.self).baseAddress else { return }
        reply(number, start, data.count)
    }
}

private struct Request: Decodable, Sendable {
    struct Order: Decodable, Sendable {
        let product: String
        let account: String?
    }
    struct Bought: Decodable, Sendable { let id: String }
    let ask: String
    let ids: [String]?
    let order: Order?
    let purchase: Bought?
}

@available(iOS 15, macOS 12, *)
@MainActor
private enum Store {
    enum Problem: Error { case unknown, account, unsigned }
    static var updates: Task<Void, Never>?

    static func run(_ request: Request) async throws -> Any {
        switch request.ask {
        case "products":
            let ids = request.ids ?? []
            let found = try await Product.products(for: ids)
            let order = { (product: Product) in ids.firstIndex(of: product.id) ?? ids.count }
            return found.sorted { order($0) < order($1) }.map(json)
        case "purchase":
            guard let order = request.order,
                  let product = try await Product.products(for: [order.product]).first else { throw Problem.unknown }
            var options = Set<Product.PurchaseOption>()
            if let account = order.account {
                guard let id = UUID(uuidString: account) else { throw Problem.account }
                options.insert(.appAccountToken(id))
            }
            switch try await product.purchase(options: options) {
            case .success(let result):
                guard case .verified = result else { throw Problem.unsigned }
                return ["bought": json(result, finished: false)]
            case .pending: return "pending"
            case .userCancelled: return "cancelled"
            @unknown default: return "cancelled"
            }
        case "restore":
            try await AppStore.sync()
            return await owned()
        case "purchases":
            return await owned()
        default:
            // A transaction that is already finished is gone from the list.
            for await result in Transaction.unfinished where String(result.unsafePayloadValue.id) == request.purchase?.id {
                await result.unsafePayloadValue.finish()
            }
            return NSNull()
        }
    }

    /// StoreKit starts with everything that an earlier run left unfinished.
    static func listen(_ reply: @escaping Reply) {
        updates?.cancel()
        updates = Task { @MainActor in
            for await result in Transaction.updates {
                guard case .verified(let transaction) = result, transaction.revocationDate == nil else { continue }
                send(0, json(result, finished: false), reply)
            }
        }
    }

    static func owned() async -> [[String: Any]] {
        var open = [UInt64: [String: Any]]()
        for await result in Transaction.unfinished {
            guard case .verified(let transaction) = result, transaction.revocationDate == nil else { continue }
            open[transaction.id] = json(result, finished: false)
        }
        var all = [[String: Any]]()
        for await result in Transaction.currentEntitlements {
            guard case .verified(let transaction) = result else { continue }
            all.append(open.removeValue(forKey: transaction.id) ?? json(result, finished: true))
        }
        return all + open.sorted { $0.key < $1.key }.map(\.value)
    }

    static func json(_ product: Product) -> [String: Any] {
        let kind: String
        switch product.type {
        case .consumable: kind = "consumable"
        case .autoRenewable, .nonRenewable: kind = "subscription"
        default: kind = "permanent"
        }
        return [
            "id": product.id, "kind": kind, "title": product.displayName, "description": product.description,
            "price": product.displayPrice, "currency": product.priceFormatStyle.currencyCode,
            "period": product.subscription.map { period($0.subscriptionPeriod) } ?? NSNull(),
        ]
    }
    static func period(_ period: Product.SubscriptionPeriod) -> String {
        let unit: String
        switch period.unit {
        case .day: unit = "D"
        case .week: unit = "W"
        case .month: unit = "M"
        case .year: unit = "Y"
        @unknown default: unit = "D"
        }
        return "P\(period.value)\(unit)"
    }
    static func json(_ result: VerificationResult<Transaction>, finished: Bool) -> [String: Any] {
        let transaction = result.unsafePayloadValue
        return [
            "product": transaction.productID, "id": String(transaction.id), "pending": false, "finished": finished,
            "expires": transaction.expirationDate.map { Int64($0.timeIntervalSince1970 * 1000) } ?? NSNull(),
            "proof": ["store": "app_store", "jws": result.jwsRepresentation],
        ]
    }

    static func name(_ error: Error) -> Any {
        switch error {
        case Problem.unknown, Product.PurchaseError.productUnavailable: return "unknown_product"
        case Problem.account: return ["failed": "Apple only takes a UUID as the account"]
        case Problem.unsigned: return ["failed": "the signature of the transaction is wrong"]
        case StoreKitError.networkError: return "network"
        case StoreKitError.notAvailableInStorefront: return "unknown_product"
        default: return ["failed": error.localizedDescription]
        }
    }
}
