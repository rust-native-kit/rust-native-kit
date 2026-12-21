# Apple bindings

AppKit, UIKit and the rest of the macOS and iOS SDKs.

On macOS and iOS the bindings are the framework crates of [objc2](https://docs.rs/objc2), one crate for a framework, and next to them `rnkit-apple-sdk` for what they leave out. `tools/rnkit-codegen` writes that crate. clang reads the headers of every framework, as it does for Apple's documentation, the tool looks for each declaration in the source of the crates, and writes a binding for each one that is not there. [`api-macos.tsv`](../../platforms/apple/api-macos.tsv) and [`api-ios.tsv`](../../platforms/apple/api-ios.tsv) list every declaration with the Rust path that reaches it and the Cargo features that path needs, or with the reason why there is none.

| SDK 27.2 | Frameworks | With headers | With a crate | Declarations | Using objc2 directly | Using `rnkit-apple-sdk` | With a Rust path |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| macOS | 332 | 230 | 159 | 205,859 | 112,717 | 85,780 | 198,497 (96.4%) |
| iOS | 314 | 205 | 144 | 127,502 | 84,386 | 40,598 | 124,984 (98.0%) |

Some selectors have an upstream method that requires a value even though the SDK explicitly permits a nil result. The generator routes 20 declarations on each target to distinct extension methods ending in `_nullable`. For example, import `rnkit_apple_sdk::Photos::PHAssetExt` and use `asset.addedDate_nullable()` inside an unsafe block on iOS or macOS 26 and later. An empty asset returns `None`. The original inherent method on the upstream type still exists. Using the distinct method name avoids Rust selecting that method first. Ambiguous SDK signatures, optional inputs and raw pointers need separate review. The signature inventory keeps the original discrepancy visible.

GameKit can forward a getter even when the class method table lacks its selector. For ten known nullable getters the debug build checks the instance's response and signature before using `performSelector:` if lookup fails. Only zero-argument getters returning an unowned object qualify. Release builds send the getter directly. The [SDK sample tests](../../platforms/apple/rnkit-apple/tests/sdk.rs) round-trip an offline `GKAchievement` identifier. The runtime inventory still reports every missing table entry, including getters whose behavior needs an instance to check.

```rust
use objc2::AnyThread;
use objc2_foundation::{NSString, NSUUID};
use rust_native::ios::sdk::{
    AVFoundation::AVAsynchronousKeyValueLoadingExt, Foundation::NSUUIDExt, Matter::MTRSetupPayload, Network,
};

// A class of a framework that no crate of objc2 binds.
let payload = unsafe { MTRSetupPayload::initWithPayload(MTRSetupPayload::alloc(), &NSString::from_str(code)) };
// A method that the crate of Foundation leaves out of its `NSUUID`.
let uuid = unsafe { NSUUID::initWithUUIDBytes(NSUUID::alloc(), bytes.as_ptr()) };
// A method that the crate of AVFoundation leaves out of a protocol, on an object with the protocol.
let status = unsafe { asset.statusOfValueForKey_error(&key, std::ptr::null_mut()) };
// A macro of a header, as the constant that it is in C.
let limit: u32 = Network::NW_LISTENER_INFINITE_CONNECTION_LIMIT;
```

- A declaration is a class, a protocol, a method, a property and its setter, an enum and each case, a struct and each field, a function, a constant or a macro that the headers give to Objective-C and C. The crates are objc2 0.6.5 with its 180 framework crates at 0.3.2.
- Every class, protocol and enum of both SDKs has a Rust path: 5,196 classes, 1,050 protocols and 3,057 enums on macOS, and 5,480, 1,141 and 2,885 on iOS. The frameworks that the Kit draws with are nearly whole: 14,125 of 14,153 declarations of AppKit, 12,220 of 12,269 of UIKit, and 7,605 of 7,904 of Foundation on macOS.
- Each framework is a module of `rnkit-apple-sdk` behind a Cargo feature of its name, 193 of them, and `all` turns every one on. Each feature compiles alone. A feature brings the crates of objc2 that the module names. `rust_native::macos::sdk` and `rust_native::ios::sdk` are the crate, and an app depends on it for the features it wants.
- A type that a crate of objc2 has stays the type of that crate. What the crate leaves out of a class is a trait, `NSViewExt` for `NSView`, and its methods are there once the trait is in scope. What it leaves out of a protocol is a trait that every type with the protocol has, `MTLDeviceExt` for `MTLDevice`. There are 405 traits for classes and 94 for protocols. A framework without a crate is a module of its own types: Matter has 26,305 declarations, and 26,294 of them are bound.
- Every method and function is `unsafe`, because the headers do not say what a call needs to be sound. A method gives an object back as `Retained`, and a function of C as a pointer, as its header leaves open who owns it.
- A macro that stands for a number or a text is a constant with the type that C gives it: 11,534 of them on macOS and 1,611 on iOS, the constants of OpenGL, OpenCL and IOKit among them. The crates have 2,306 and 939 more. clang works out each value, for arm64. A text of C is a `&CStr`. `@".."` and `CFSTR("..")` make an object, which a constant of Rust cannot be, so the constant is the text (`&str`), and for a UUID that a macro asks CoreFoundation for it is the 16 bytes. A macro that stands for its file or line is left out.
- A function or a variable is bound when a library of the SDK gives it out. 729 functions of macOS are in a header and in no library, and have no binding.
- The simulator of iOS lacks 29 frameworks of the SDK. The 6 modules that need them, MetalFX and ScreenCaptureKit among them, are left out of a build for the simulator, so `all` links there too.
- Not bound on macOS are 7,362 declarations and on iOS 2,518. The largest groups: macros that take arguments (1,753 and 395) or stand for a type, a mark for the compiler or code (1,165 and 675), functions and methods with a vector of the processor (732 and 474), functions that a header itself defines (537 and 419), and fields that are some bits of a number (705 and 10). Each row says which.
- The Clang tables keep one row for each module without headers. The [Swift SDK catalog](../swift.md) separately covers Swift declarations in mixed frameworks, Swift frameworks and SDK overlays.
- The C library, the Objective-C runtime and libdispatch are outside the frameworks, under `usr/include`, and outside the table. The structs that the frameworks use from there are in the module `c`.

```sh
cargo run -p rnkit-codegen --release -- apple crates ~/.cargo/registry/src/<registry>/objc2-0.6.5 0.3.2 target/apple-crates/list
CARGO_HOME="$PWD/target/apple-crates/home" cargo fetch --manifest-path target/apple-crates/list/Cargo.toml
cargo run -p rnkit-codegen --release -- apple sdk "$(xcrun --sdk macosx --show-sdk-path)" "$(xcrun --sdk iphoneos --show-sdk-path)" "$(xcrun --sdk iphonesimulator --show-sdk-path)" target/apple-crates/home/registry/src/<registry> platforms/apple/rnkit-apple-sdk platforms/apple/api-macos.tsv platforms/apple/api-ios.tsv
cargo test -p rnkit-codegen --release --test apple_sdk -- --ignored
cargo test -p rnkit-apple-sdk --features all --test runtime-macos -- --include-ignored --nocapture
cargo test -p rnkit-apple --test sdk
python3 tools/rnkit-codegen/scripts/check_ios_runtime.py "$SIMULATOR_UDID" --test sdk
python3 tools/rnkit-codegen/scripts/check_ios_runtime.py "$SIMULATOR_UDID" --test pencilkit
python3 tools/rnkit-codegen/scripts/check_ios_runtime.py "$SIMULATOR_UDID"
```

The first command writes a package that depends on every framework crate, and the second fetches their source into `target`, apart from the registry of the machine. The third needs Xcode and takes about three minutes: it writes the crate and both tables. A header that does not compile on its own is left out and named in the table. Two frameworks of macOS are not read at all: DriverKit, which is C++, and Kernel. The fourth command writes everything again elsewhere and compares every byte with the repository.

Set `SIMULATOR_UDID` to the identifier of a booted iOS simulator. The last command prints any frameworks in the installed simulator SDK that are absent on that runtime. It excludes those features for that test build. For iOS 26.2 with the 27.2 SDK these are `LinkSecurity` and `StateReporting`. Applications should select features available on their oldest supported system. A hard-linked framework that is missing can stop the loader before the first availability check.

The [PencilKit integration test](../../platforms/apple/rnkit-ios/tests/pencilkit.rs) runs on the main thread. It makes a pen stroke in Rust, puts it on a native `PKCanvasView`, saves the drawing and checks the decoded points and pressure. The runner creates a temporary bundle with an identifier so PencilKit can persist its drawing replica state. This uses `rnkit_apple_sdk::PencilKit` together with `objc2_pencil_kit`. Constructing strokes requires iOS 14. Only the separate check of `substrokeWithRange:` requires iOS 27. The test uses programmatic samples and does not measure stylus latency.

On iOS 26.2, two selectors on `CPNavigationWaypoint` and one on `PKStroke` already exist with incompatible types. Generated calls check the public introduction versions (iOS 26.4 for CarPlay and iOS 27 for PencilKit) and panic before dispatch on earlier versions. Check availability before calling. The test counts these separately. The `PHAsset` getters for adjustments and playback inspect their result encoding once per selector to support both the older unsigned short and the SDK's `NSInteger`. The SDK test reads both values on an empty asset.

What is checked of the generated crate:

- It type-checks with every feature for macOS, for iOS and for the simulator of iOS. The layout of each struct is the one that clang gives it for arm64, and the crate does not compile there when a struct of Rust comes out otherwise.
- [The macOS runtime check](../../platforms/apple/rnkit-apple-sdk/tests/runtime_macos.rs) inspected 20,646 methods and 10,097 functions and variables on macOS 27.2.1. The [iOS check](../../platforms/apple/rnkit-apple-sdk/tests/runtime_ios.rs) inspected 22,199 methods and 4,889 functions and variables on a 27.2 simulator. All referenced symbols were present on these two runtimes. No method found on its declared class had a different encoding. On macOS, 120 methods were absent from the declaring classes. On the simulator, 10 unavailable classes accounted for 30 methods, and 50 more selectors were absent from their declaring classes. Protocol and subclass findings are reported separately.
- On the 26.2 simulator, the reduced feature set above had 148 missing symbols. One binary with that same feature set was checked again on 27.2, where all 4,889 were present. A declaration in the SDK is not proof of availability on a deployment target. Check OS versions before calling newer functions and accessing variables.
- `rnkit_apple_sdk::class_available::<T>()` looks up an Objective-C class by name without requesting its class object through `T::class()`. This requires the containing framework to have loaded. For optional instance methods with generated `supports_…` probes, check the exact receiver. Five subclasses implement `commitEditing` with a void return where the AppKit extension expects a boolean. These guarded calls check the receiver's signature in release builds too. The [SDK tests](../../platforms/apple/rnkit-apple/tests/sdk.rs) cover missing, incompatible and compatible receivers. Remaining unchecked calls still require their documented safety and availability checks.
- The same tests ask every class of the system below a class of the crate, because an object takes a message as its own class has it. That found `NSUUID`: its objects take the bytes as a pointer where the header writes an array, and the crate has the two methods that way.
- They ask about the methods of protocols too, 459 on macOS and 518 in the simulator, and about every class that has the protocol and the method by itself. The runtime has a protocol when loaded code uses it: 31 protocols with 120 of the methods are not there on macOS, and 55 with 167 in the simulator. That found `AudioUnit`: the header of macOS has the name for a pointer to a struct of Carbon, while the system and the crate of objc2 have it for another, and the binding takes the type of the crate.
- The tests also name the type of every block of the crate as one that a closure of Rust can become, 306 on macOS and 371 on iOS, which the compiler checks. A `bool` of C inside a block is the `Bool` of objc2 for that reason.
- [`tests/sdk.rs`](../../platforms/apple/rnkit-apple/tests/sdk.rs) of `rnkit-apple` calls one of each kind and looks at what comes back: a class of Matter that reads a pairing code, a function of Network that calls a block, methods that take an array, functions of a library inside Accelerate, a method that a protocol of AVFoundation gets through its trait, and macros of five kinds. It passes on macOS and in the simulator of iOS.
- Not checked: the protocols that the runtime does not have, the layouts and the values of macros for x86_64, a device with iOS, and Mac Catalyst.

## Swift SDK bindings

Select Apple frameworks with Cargo features on [rnkit-swift-sdk](../../platforms/apple/rnkit-swift-sdk/Cargo.toml). Builds generate only the requested modules. The [Swift guide](../swift.md) covers ownership, deployment versions, a PencilKit drawing example and independent checks of the tables, exported functions and runtime behavior. The [macOS](../../platforms/apple/rnkit-swift-sdk/api-macos.tsv) and [iOS](../../platforms/apple/rnkit-swift-sdk/api-ios.tsv) tables include a reason for each skipped Swift declaration. The [simulator differences](../../platforms/apple/rnkit-swift-sdk/simulator.tsv) apply down to individual methods.


## Development signing

The CLI leaves Xcode's simulator signing enabled so a simulated app can
use Keychain. Device archives still need your distribution signing setup.

macOS debug bundles use ad hoc signing by default. macOS can ask for
Keychain access again after a native rebuild because an ad hoc signature
identifies one specific build. See [Apple's explanation of code identity](https://developer.apple.com/documentation/technotes/tn3127-inside-code-signing-requirements).

For projects that need a stable development identity, choose the name or
identifier of your own local Apple Development certificate.

```sh
security find-identity -v -p codesigning
RNKIT_MACOS_DEV_IDENTITY="Apple Development" rnkit dev macos --locked
```

Use the complete identity when several match. RNKit passes this selection
to `codesign` for the debug app and any embedded Swift compatibility
library. A failed signature stops the build. The setting has no effect
on release signing, iOS or other hosts. A previous identity can still
require a one-time OS approval. Avoid committing user-specific settings.
