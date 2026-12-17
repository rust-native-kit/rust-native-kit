# Using Swift SDK members from Rust

Select frameworks in the application package. Cargo compiles the selected bridges during the normal build. A shared Rust screen can still use the ordinary UIKit or AppKit adapter for controls. The optional dependency below assumes the app and the kit are adjacent checkouts.

```toml
[target.'cfg(any(target_os = "ios", target_os = "macos"))'.dependencies]
rnkit-swift-sdk = { path = "../rust-native-kit/platforms/apple/rnkit-swift-sdk", features = ["PencilKit"] }
```

With the `swift-sdk` feature of `rust-native-kit`, the same selected modules are also reachable as `rust_native::swift_sdk`. That feature alone enables no framework. Plain Rust targets and the default feature set require no Swift compilation.

```rust
#[cfg(any(target_os = "ios", target_os = "macos"))]
fn copy_drawing(bytes: &[u8]) -> Result<Vec<u8>, rnkit_swift_sdk::Error> {
    use rnkit_swift_sdk::PencilKit::PKDrawing;
    // SAFETY: The app calls this from its main thread in a bundle with
    // an identifier. PencilKit owns the decoded drawing on that thread.
    unsafe {
        let drawing = PKDrawing::new_data(bytes)?;
        drawing.data_representation()
    }
}
```

The [drawing test](../platforms/apple/rnkit-swift-sdk/tests/drawing.rs) creates real ink and control points, checks the path, mutates a copy, saves it and decodes it again. The existing [Objective-C test](../platforms/apple/rnkit-ios/tests/pencilkit.rs) exercises the UIKit canvas.

## What a result means

- A row with a Rust path is a supported declaration or type. A getter and its setter can have separate entries. A raw declaration may also be a type with no public initializer. Follow a framework's factories or methods returning that type.
- A row beginning with `- ` in the Rust column records an omission and reason. These include generic owners, protocol requirements, compiler-only literals, async calls, callbacks and signatures that require an unknown lifetime. Swift extensions projected from Clang declarations have a separate identity in the input index.
- An archive check compares every declared Rust function with the actual exported Swift functions. The check includes both directions of primitive conversion. It establishes symbol coverage for that particular build. It cannot establish that the installed OS implements each API or that arbitrary arguments are valid.
- Only the named runtime tests below exercise framework behavior. Simulator success leaves hardware, permissions, entitlements and stylus latency untested.

The checked-in SDK tables target Apple SDK 27.2. The bridge uses Swift 6 mode with the [`@c` calling convention](https://github.com/swiftlang/swift-evolution/blob/main/proposals/0495-cdecl.md) introduced in Swift 6.3. Use Xcode with an SDK exposing your selection. Set `IPHONEOS_DEPLOYMENT_TARGET` or `MACOSX_DEPLOYMENT_TARGET` to the application's deployment version. The reference builds use arm64, iOS 13 or macOS 11 as the compiler floor. Some features require later system versions. Mac Catalyst has no catalog yet.

When a method or type has an introduction version, generated Swift checks [OS availability](https://developer.apple.com/documentation/xcode/running-code-on-a-specific-version) before using it. `Err(Error::Unavailable)`, `Err(Error::Thrown(message))` and `Ok(None)` are distinct. A missing framework can stop the loader before a guard runs. Include only frameworks compatible with the oldest supported OS. A Swift trap or Objective-C exception is outside this error channel. Check documented preconditions before calling an unsafe method.

## Ownership and execution

Swift owns values in strongly typed boxes. Each Rust handle owns a retain and releases it on drop through [Unmanaged](https://developer.apple.com/documentation/swift/unmanaged). Handles stay on the creating thread. The generated bridge checks main-actor access before entering Swift. Synchronous inputs are borrowed for that call. Returned UTF-8, byte buffers and arrays are copied to Rust. Native images and colors use retained Objective-C objects. No callback holds on to a borrowed input.

The `Swift` feature also lets a caller retain a primitive receiver across instance methods. For example, `Swift::String::from_rust("애랑")` makes an owned Swift string. `count()` counts its characters, and `to_rust()` returns a UTF-8 copy. See [values.rs](../platforms/apple/rnkit-swift-sdk/tests/values.rs) for Unicode, integer limits and mutations. A generated `hash_into(&mut state)` borrows an exclusive `SwiftHasher`. Create it with `SwiftHasher::begin()` and read `state.finish()` within the same process. The hash is unsuitable as a persistent identifier.

## Verify a build

```sh
# Rebuild Rust, Swift, Cargo features and the simulator delta without Xcode.
cargo test --locked --release -p rnkit-codegen --test swift_sdk -- --ignored --nocapture

# Xcode and all three arm64 Rust targets. Use --target macos for a subset.
python3 tools/rnkit-codegen/scripts/check_swift.py

# Run selected modules on macOS, then in a booted iOS simulator.
cargo test --locked --release -p rnkit-swift-sdk --features Swift,PencilKit --lib --test drawing --test values
export IPHONEOS_DEPLOYMENT_TARGET=13.0
python3 tools/rnkit-codegen/scripts/check_ios_runtime.py "$SIMULATOR_UDID" --test drawing
python3 tools/rnkit-codegen/scripts/check_ios_runtime.py "$SIMULATOR_UDID" --test values
cargo test --locked -p rnkit-swift-sdk --features Swift,PencilKit --test drawing --test values --no-run --target aarch64-apple-ios

# Measure CPU work on macOS. Each sample averages a batch of operations.
cargo run --locked --release -p rnkit-swift-sdk --features Swift,PencilKit --example swift_cost
```

## Refresh after an SDK update

A maintainer extracts [Swift symbol graphs](https://github.com/swiftlang/swift-docc-symbolkit) for frameworks and SDK overlays. The following writes a review copy. Application developers do not need these steps.

```sh
mkdir -p target/swift
for pair in macos:macosx ios:iphoneos ios-sim:iphonesimulator; do
  os=${pair%:*}
  sdk=$(xcrun --sdk "${pair#*:}" --show-sdk-path)
  cargo run --release --locked -p rnkit-codegen -- apple swift-index "$os" "$sdk" "target/swift/$os.tsv"
done
cargo run --release --locked -p rnkit-codegen -- apple swift-bind \
  target/swift/macos.tsv target/swift/ios.tsv target/swift/ios-sim.tsv \
  target/swift/review --modules all \
  --except platforms/apple/rnkit-swift-sdk/exceptions.tsv --emit target/swift/source
cargo run --release --locked -p rnkit-codegen -- changes \
  platforms/apple/rnkit-swift-sdk/api-ios.tsv target/swift/review/api-ios.tsv --check
```

Review changes for both operating systems and `simulator.tsv`. Stable IDs in compiler diagnostics map to the emitted Swift and Rust source and the `.symbols` files. The narrow [exception list](../platforms/apple/rnkit-swift-sdk/exceptions.tsv) identifies individual calls, including setters introduced later than the original property. The SDK crate builds from the checked-in tables and verifies each selection. Use `check_swift.py --regenerate` to compare fresh SDK extraction and build all three archives, or `--tables-only` to run the comparison alone.
