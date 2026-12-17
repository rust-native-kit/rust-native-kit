import __FRAMEWORK__

@MainActor
private final class RnkitExtensionScope {
    var cleanups: [@MainActor () -> Void] = []
    func uninstall() {
        while let cleanup = cleanups.popLast() { cleanup() }
    }
}

@MainActor
@_cdecl("rnkit_extensions_attach")
public func rnkitExtensionsAttach(_ pointer: UnsafeMutableRawPointer) -> UnsafeMutableRawPointer {
    let root = Unmanaged<__ROOT__>.fromOpaque(pointer).takeUnretainedValue()
    let scope = RnkitExtensionScope()
__INSTALL__
    return Unmanaged.passRetained(scope).toOpaque()
}

@MainActor
@_cdecl("rnkit_extensions_close")
public func rnkitExtensionsClose(_ pointer: UnsafeMutableRawPointer) {
    Unmanaged<RnkitExtensionScope>.fromOpaque(pointer).takeRetainedValue().uninstall()
}
