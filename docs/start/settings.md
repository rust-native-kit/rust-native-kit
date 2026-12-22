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

The files of the platform hosts stay yours. The build puts what `Cargo.toml` sets over them and never writes into them. New projects can [route an incoming URL](../guide/navigation.md#opening-a-linked-screen) to a retained tab. The counter configuration example registers its scheme independently of the routing demo. Other host projects need to connect their own build phases.

## Identifier and version

```toml
[package]
version = "1.2.0"

[package.metadata.rnkit.app]
id = "com.example.notes"
build = 14
```

`id` names the app for every store and cannot change after the first upload. Its parts have letters and digits only, since no other character works everywhere. `ios.id`, `macos.id` and `android.id` replace it on one platform. Windows takes its [identity](release-app.md#windows) from Partner Center.

With `build` the version of the package and this number go into the app on every platform. Without the two settings the values in `hosts` stay in charge, so an existing app does not change.

Changing the identifier makes a different app: it installs next to the old one and does not see its data.

## Launch screen

```toml
[package.metadata.rnkit.splash]
background = { light = "#FFFFFF", dark = "#101014" }
image = "assets/mark.png"
# image_dark = "assets/mark-dark.png"
# size = 160
```

`background` can be a single color. The image is a square PNG and `size` its width in points. It shows on iOS, on Android and in a browser until the first screen is there. macOS and Windows have no launch screen.

Keep it while the first screen loads its data:

```rust
use rust_native::{prelude::*, splash};

#[screen]
fn home() -> impl View {
    splash::keep();
    on_appear(|| device::storage::load("session", |_| splash::hide()));
    text("Hello")
}
```

Every path has to reach `splash::hide()`. In a browser `keep` does nothing.

## Android icon in layers

Android cuts an icon into the shape that the phone uses, and tints it with the colors of the person.

```toml
[package.metadata.rnkit.android.icon]
foreground = "assets/icon-front.png"
background = "#2F55E6"
monochrome = "assets/icon-mono.png"
```

`background` is a color or a PNG. Keep the important part of each picture in the middle two thirds. `monochrome` counts only by its transparency, and it is also the small icon of notifications.

## Environments

Install a test version next to the real one, with its own server.

```toml
[package.metadata.rnkit.vars]
SERVER_URL = "https://api.example.com"

[package.metadata.rnkit.env.dev]
id_suffix = ".dev"
display_name = "Notes Dev"
icon = "assets/icon-dev.png"
vars = { SERVER_URL = "http://127.0.0.1:8080" }
```

```sh
rnkit dev ios --env dev
rnkit build android --env dev
```

`RNKIT_ENV=dev` does the same. Read the values with `rust_native::app`:

```rust
use rust_native::app;

let server = app::var("SERVER_URL");
let line = format!("{} ({:?})", app::version(), app::build());
```

`app::id()` and `app::environment()` tell the rest. Everyone who has the app can read these variables, so they are no place for a secret. Hot reload keeps the values of the installed app.

## Push services

`google_services` under `[package.metadata.rnkit.android]` is the path of the `google-services.json` from Firebase, and `profile` under `[package.metadata.rnkit.macos]` the provisioning profile of a signed Mac app. [Push messages](../guide/push.md) explains both.

## Web links

```toml
[package.metadata.rnkit.app]
domains = ["example.com"]
```

A link such as `https://example.com/note/7` then opens the app, and `on_open_url` receives it. The site has to agree, with one file for each system.

`https://example.com/.well-known/apple-app-site-association`, served as JSON without a redirect:

```json
{ "applinks": { "details": [
  { "appIDs": ["ABCDE12345.com.example.notes"], "components": [{ "/": "/note/*" }] }
] } }
```

`https://example.com/.well-known/assetlinks.json`:

```json
[{ "relation": ["delegate_permission/common.handle_all_urls"],
   "target": { "namespace": "android_app", "package_name": "com.example.notes",
               "sha256_cert_fingerprints": ["14:6D:E9:..."] } }]
```

Play Console shows the fingerprint of the key that Google signs with. An environment with an `id_suffix` needs an entry of its own.

An iOS host made before this release needs the two functions with `NSUserActivity` from the [current App.swift](../../tools/rnkit-build/templates/hosts/ios/App.swift). The build says so. On macOS the entitlement for web links needs a Developer ID or App Store profile, so add it yourself under `macos.entitlements`. Windows needs an MSIX and a [file on the site](https://learn.microsoft.com/en-us/windows/apps/develop/launch/web-to-app-linking).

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
