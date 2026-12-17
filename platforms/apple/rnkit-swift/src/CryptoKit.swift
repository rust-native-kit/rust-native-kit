import CryptoKit
import Foundation

// Borrow Rust's contiguous input for this synchronous call. Only the fixed
// size digest crosses back. Swift values and allocations stay on this side.
private func writeDigest<H: HashFunction>(
    _ type: H.Type, _ bytes: UnsafeRawPointer, _ count: Int, _ output: UnsafeMutableRawPointer
) {
    let input = UnsafeRawBufferPointer(start: bytes, count: count)
    H.hash(data: input).withUnsafeBytes { result in
        output.copyMemory(from: result.baseAddress!, byteCount: result.count)
    }
}

@_cdecl("rnkit_swift_sha256")
public func sha256(_ bytes: UnsafeRawPointer, _ count: Int, _ output: UnsafeMutableRawPointer) {
    writeDigest(SHA256.self, bytes, count, output)
}

@_cdecl("rnkit_swift_sha384")
public func sha384(_ bytes: UnsafeRawPointer, _ count: Int, _ output: UnsafeMutableRawPointer) {
    writeDigest(SHA384.self, bytes, count, output)
}

@_cdecl("rnkit_swift_sha512")
public func sha512(_ bytes: UnsafeRawPointer, _ count: Int, _ output: UnsafeMutableRawPointer) {
    writeDigest(SHA512.self, bytes, count, output)
}
