# App settings

Name, icon, URL schemes, images, fonts and window size, in the application's Cargo.toml.

The [counter manifest](../../examples/counter/Cargo.toml) owns shared display settings. The host build invokes [rnkit](../../tools/rnkit) automatically. [rnkit-build](../../tools/rnkit-build) reads the application manifest on the build machine. Neither tool belongs to the runtime dependency graph.

```toml
[package.metadata.rnkit]
targets = ["ios", "android", "macos", "windows", "web"]

[package.metadata.rnkit.app]
display_name = "RNKit Counter"
schemes = ["rnkit-counter"]
# icon = "assets/app.png"
# images = ["assets/covers/Autumn.png"]
# fonts = ["assets/fonts/Pretendard-Regular.otf"]

[package.metadata.rnkit.ios]
supports_tablet = true
# high_refresh_rate = false
# team = "ABCDE12345"

[package.metadata.rnkit.android]
orientation = "unspecified"
shrink = true
# abis = ["arm64-v8a", "x86_64"]
```

RNKit sets [`CADisableMinimumFrameDurationOnPhone`](https://developer.apple.com/documentation/bundleresources/information-property-list/cadisableminimumframedurationonphone) by default in iOS builds. This lets apps request the full ProMotion range on supported iPhones. iOS chooses the actual refresh rate. To opt out, set `high_refresh_rate = false` under `[package.metadata.rnkit.ios]` and rebuild the app.

Set `team` to the ten-character ID of your Apple development team when this Mac has certificates of several teams. The environment variable `RNKIT_IOS_TEAM` takes precedence.

For `rnkit run` and `rnkit dev`, the device picks the first compatible CPU in
its preference order. Standalone builds default to ARM64. See
[Android CPU targets](../release.md#android-cpu-targets) for a multi-ABI
APK, App Bundle and 16 KB page checks.

New Android hosts enable [R8 optimization](https://developer.android.com/topic/performance/app-optimization/enable-app-optimization) for release APKs and app bundles. Set `shrink = false` for an unoptimized comparison. Omitting the setting preserves the Gradle host’s choice. Debug builds are unchanged. See the [release guide](../release.md) for symbol maps and JNI.

Use a nonempty display name. Optional URL schemes are distinct lowercase names without `://`. The optional icon is a square PNG relative to the application's Cargo.toml, up to 4096 pixels on a side. For iOS use an opaque image of at least 1024 × 1024. An app without this setting gets the [RNKit icon](../../tools/rnkit-build/assets/icon.png). A host that names an icon in its own files keeps it.

```sh
cargo run --locked -q -p rnkit -- config --manifest-path examples/counter/Cargo.toml
cargo run --locked -q -p rnkit -- doctor --manifest-path examples/counter/Cargo.toml
cargo run --locked -q -p rnkit -- doctor --manifest-path examples/counter/Cargo.toml --target ios
```

`config` prints JSON. `doctor` checks the metadata, icons, selected host directories, Android launcher declarations and the web template. It also reports the build tools, signing certificate and paired phones of this computer. The host adapters call `config --target <name> --out-dir <build-directory>` to prepare files in a dedicated generated directory. Do not point it at a source directory. The CLI refuses to adopt a nonempty unmarked directory.

| Host | Build integration |
| --- | --- |
| iOS and iPadOS | [build.sh](../../examples/counter/hosts/ios/build.sh) passes the requested device family to Xcode before it plans the build. The project's Rust build phase generates plist input and optionally compiles the example's icon catalog. When opening Xcode directly, keep Targeted Device Family consistent with `supports_tablet`. A mismatch stops the build. |
| Android | Gradle merges the generated label, optional launcher icon, orientation and URI filters into the host. Schemes and orientation use the single MAIN/LAUNCHER activity. Conflicting host declarations fail the build. |
| macOS | The bundle script merges display name, icon and schemes with the app's own bundle information. The main window reads its title from the bundle. |
| Windows | MSBuild compiles the generated title and scheme list and includes the optional ICO. Registering protocols on a user's computer is left to the installer of this unpackaged host. |
| Web | The build script inserts the title, manifest link and optional icon at `<!-- rnkit:head -->` in a copy of the host template. Serve `target/counter-web`. Native scheme registration does not apply to this example. |

The platform hosts keep their identifiers, entry points, signing, entitlements and permissions. New projects can [route an incoming URL](../guide/navigation.md#opening-a-linked-screen) to a retained tab. The counter configuration example registers its scheme independently of the routing demo. Other host projects need to connect their own build phases.

## Desktop launch size

The optional `[package.metadata.rnkit.window]` table applies to the initial
window in the generated macOS and Windows applications.

```toml
[package.metadata.rnkit.window]
size = [840, 600]
min_size = [480, 360]
max_size = [1440, 960]
resizable = true
```

Use positive width and height pairs up to 65,535. Bounds include their
endpoints. Each field is optional. All dimensions describe the content in
points or DIPs, excluding the native frame and title bar. The OS can enforce
its own limits. Use `environment().size()` to observe the actual dimensions.
A fixed window also disables interactive maximization on Windows.

A new app starts with `size = [960, 640]` and `min_size = [360, 480]`.
With no explicit size, AppKit measures the root once before showing it,
growing the initial 400 × 280 content area within the visible display.
Later changes leave the user's window size alone. WinUI starts at its native
size unless a request or limit calls for a resize. Limits are converted for
the current monitor. Mobile and browser hosts ignore this table.

Build with the CLI to apply the settings. `rnkit init` writes the entry
points once. When adopting this feature in an older app, merge changes
from [the macOS entry](../../tools/rnkit-build/templates/hosts/macos/entry.rs)
or both [the Windows Rust entry](../../tools/rnkit-build/templates/hosts/windows/entry.rs)
and [its C# host](../../tools/rnkit-build/templates/hosts/windows/Program.cs).
Preserve any local startup and activation logic. The earlier `macos::run`
and `windows::mount_window` remain available to custom hosts.
