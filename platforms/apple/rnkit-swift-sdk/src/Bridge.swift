import Foundation
import CoreGraphics

// Never reinterpret a Rust layout as a Swift value. Opaque handles retain
// the box, including for enum payloads and structs with copy-on-write fields.
final class RNKitBox<T: ~Copyable> {
    var value: T
    init(_ value: consuming T) { self.value = value }
}

@inline(__always)
func rnkitRetain<T: ~Copyable>(_ value: consuming T) -> UnsafeMutableRawPointer {
    Unmanaged.passRetained(RNKitBox(value)).toOpaque()
}

@c(rnkit_swift_value_release)
public func rnkitSwiftValueRelease(_ pointer: UnsafeMutableRawPointer) {
    Unmanaged<AnyObject>.fromOpaque(pointer).release()
}

// One owner for a contiguous output buffer. Object elements are separately
// retained for the corresponding Rust handles. No pointer into a Swift Array
// escapes a withUnsafe... closure.
private final class RNKitStorage<T> {
    let base: UnsafeMutablePointer<T>
    let count: Int

    init<C: Collection>(_ values: C) where C.Element == T {
        count = values.count
        base = .allocate(capacity: max(count, 1))
        _ = UnsafeMutableBufferPointer(start: base, count: count).initialize(from: values)
    }

    deinit {
        base.deinitialize(count: count)
        base.deallocate()
    }
}

extension RNKitSwiftArgument {
    @inline(__always) var missing: Bool { count < 0 }
    @inline(__always) var real: Double { Double(bitPattern: bits) }
    @inline(__always) var float: Float { Float(bitPattern: UInt32(truncatingIfNeeded: bits)) }
    @inline(__always) var flag: Bool { bits != 0 }
    @inline(__always) var date: Date { Date(timeIntervalSince1970: real) }
    @inline(__always) func number<T: FixedWidthInteger>(_: T.Type) -> T { T(truncatingIfNeeded: bits) }
    @inline(__always) func box<T: ~Copyable>(_: T.Type) -> RNKitBox<T> {
        Unmanaged<RNKitBox<T>>.fromOpaque(pointer!).takeUnretainedValue()
    }
    @inline(__always) func object<T>(_: T.Type) -> T { box(T.self).value }
    func objects<T>(_: T.Type) -> [T] {
        guard count > 0 else { return [] }
        return (0..<count).map { i in
            let p = pointer!.load(fromByteOffset: i * MemoryLayout<UnsafeRawPointer>.stride, as: UnsafeRawPointer.self)
            return Unmanaged<RNKitBox<T>>.fromOpaque(p).takeUnretainedValue().value
        }
    }
    func values<T>(_: T.Type) -> [T] {
        guard count > 0 else { return [] }
        return Array(UnsafeBufferPointer(start: pointer!.assumingMemoryBound(to: T.self), count: count))
    }
    var data: Data { count == 0 ? Data() : Data(bytes: pointer!, count: count) }
    var string: String {
        guard count > 0 else { return "" }
        return String(decoding: UnsafeRawBufferPointer(start: pointer!, count: count), as: UTF8.self)
    }
    var uuid: UUID { UUID(uuid: pointer!.loadUnaligned(as: uuid_t.self)) }
    private func component(_ index: Int) -> CGFloat {
        CGFloat(pointer!.load(fromByteOffset: index * MemoryLayout<Double>.stride, as: Double.self))
    }
    var point: CGPoint { CGPoint(x: component(0), y: component(1)) }
    var size: CGSize { CGSize(width: component(0), height: component(1)) }
    var vector: CGVector { CGVector(dx: component(0), dy: component(1)) }
    var rect: CGRect { CGRect(x: component(0), y: component(1), width: component(2), height: component(3)) }
    var affine: CGAffineTransform {
        CGAffineTransform(a: component(0), b: component(1), c: component(2), d: component(3), tx: component(4), ty: component(5))
    }
    var closed: ClosedRange<CGFloat> { component(0)...component(1) }
}

extension RNKitSwiftOutput {
    @inline(__always) mutating func handle<T: ~Copyable>(_ value: consuming T) { pointer = rnkitRetain(value) }
    @inline(__always) mutating func number<T: FixedWidthInteger>(_ value: T) { bits = UInt64(truncatingIfNeeded: value) }
    @inline(__always) mutating func real(_ value: Double) { bits = value.bitPattern }
    @inline(__always) mutating func float(_ value: Float) { bits = UInt64(value.bitPattern) }
    @inline(__always) mutating func flag(_ value: Bool) { bits = value ? 1 : 0 }
    @inline(__always) mutating func date(_ value: Date) { real(value.timeIntervalSince1970) }

    mutating func buffer<C: Collection>(_ values: C) {
        let storage = RNKitStorage<C.Element>(values)
        pointer = UnsafeMutableRawPointer(storage.base)
        count = storage.count
        owner = Unmanaged.passRetained(storage).toOpaque()
    }
    mutating func string(_ value: String) { buffer(value.utf8) }
    mutating func objects<T>(_ values: [T]) { buffer(values.lazy.map { rnkitRetain($0) }) }

    mutating func uuid(_ value: UUID) {
        withUnsafeBytes(of: value.uuid) { buffer($0) }
    }
    mutating func point(_ p: CGPoint) { components.0 = Double(p.x); components.1 = Double(p.y) }
    mutating func size(_ s: CGSize) { components.0 = Double(s.width); components.1 = Double(s.height) }
    mutating func vector(_ v: CGVector) { components.0 = Double(v.dx); components.1 = Double(v.dy) }
    mutating func rect(_ r: CGRect) {
        point(r.origin)
        components.2 = Double(r.size.width)
        components.3 = Double(r.size.height)
    }
    mutating func affine(_ t: CGAffineTransform) {
        components = (Double(t.a), Double(t.b), Double(t.c), Double(t.d), Double(t.tx), Double(t.ty))
    }
    mutating func closed(_ range: ClosedRange<CGFloat>) {
        components.0 = Double(range.lowerBound)
        components.1 = Double(range.upperBound)
    }
}

// The hash(into:) requirement crosses framework boundaries. One shared
// Swift.Hasher lets a small selection use it without all of module Swift.
@c(rnkit_swift_hasher_begin)
public func rnkitSwiftHasherBegin() -> UnsafeMutableRawPointer {
    rnkitRetain(Swift.Hasher())
}

@c(rnkit_swift_hasher_finish)
public func rnkitSwiftHasherFinish(_ pointer: UnsafeRawPointer) -> Int {
    Unmanaged<RNKitBox<Swift.Hasher>>.fromOpaque(pointer).takeUnretainedValue().value.finalize()
}
