# Native packages

Ship Swift, Kotlin, C# or JavaScript sources inside a Rust package.

For HTTP, shared queries, WebSocket, gRPC or debug traffic, start with
[RNKit networking packages](../guide/networking.md). Enabling one of
these clients requires only a Cargo feature in a generated RNKit app.

A part made of views of the kit needs none of this: [Make a part of your own](../guide/parts.md) shows how to write, test and publish one. An ordinary Rust dependency needs only Cargo. A package with images lists them under `[package.metadata.rnkit] images` and names them with `asset!("assets/...")`. Apps bundle them automatically, see [Images inside a package](../guide/images.md#images-inside-a-package). For a package with native source files, see [the five-platform observer](../../tools/rnkit-build/tests/fixtures/observer). To try the example in a generated app, add these sections to its manifest and adjust the relative path to your SDK checkout.

```toml
[dependencies.observer]
path = "../rust-native-kit/tools/rnkit-build/tests/fixtures/observer"
package = "rnkit-example-observer"
optional = true

[features]
observer = ["dep:observer"]
```

```sh
cargo generate-lockfile
rnkit check --target web --locked --features observer --json
rnkit dev --target web --locked --features observer
```

Check the `data-extension` attribute of `main#app` in the browser. Stop the server and run without `--features observer` to remove it. For macOS and iOS, look for `RnkitObserver attached` in the application log. Android uses the `RnkitObserver` log tag. On Windows the extension appends “· Observer” to the window title.

`check` runs Cargo type checking for the chosen host. It matches [Cargo metadata](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html) against compiled target artifacts and follows normal dependencies in dependency-first order. A shared dependency with different aliases registers once. The plan includes a route to each selected package. `build`, `run`, `dev` and the host part of `test` also compile the platform sources. A successful check alone cannot verify a native entry signature or SDK availability at runtime.

The **package author** declares a single `[package.metadata.rnkit.extension]` or an array of tables. Here is the Android part of a package that only runs when the app selects its camera feature.

```toml
[package.metadata.rnkit.extension]
schema = 1
id = "org.example.camera"
when_any = ["camera", "camera-*"]

[package.metadata.rnkit.extension.android]
sources = ["android/Camera.kt"]
entry = "org.example.Camera"
minimum = "28"
permissions = ["android.permission.CAMERA"]
```

- Each platform table accepts package-relative `sources` and an optional `entry`. Web modules need an entry from that list. Use `optional = true` at the extension level to allow an omitted platform. The plan lists skipped IDs. Required unsupported targets, duplicate IDs, conflicting entries, invalid paths and inconsistent dependency versions fail before native linking.
- Android extensions that call JVM classes by name from Rust can declare `keep_classes = ["org.example.CameraBridge", "org.example.Camera$Listener"]`. Prefer exact JVM names. Use a package subtree like `org.example.camera.**` only for generated bindings that need it. RNKit keeps those classes and their members when the extension is active.
- Android packages can add entries to the application in the manifest. `services = [{ name = "org.example.Messages", action = "org.example.EVENT" }]` declares a service that only the app itself can start, and a `meta_data` table holds plain values. `providers = [{ name = "org.example.Files", authority = "example.files" }]` declares a content provider that other apps reach only through an address your app hands out. Its authority is that of the app, a dot and yours, so two apps with the package can be on one device. A value under `android.meta_data` in the app's Cargo.toml wins over one of a package.
- `artifacts` accepts pinned Maven coordinates on Android and NuGet package/version pairs on Windows. The [Android library bindings](../../platforms/android/rnkit-android-libraries/Cargo.toml) select Maven inputs from active Cargo features. Swift packages can list Apple `frameworks`. Supply native SDK adapters in the extension sources or in the editable host for more complex build requirements.
- The app names the permissions in its [Cargo.toml](../guide/permissions.md) or in the host manifest. The app retains control over prompts and runtime permission handling.
- `rnkit dev` watches the selected local extension manifests and declared native sources, including files outside the app directory. Use `--watch` for other local package inputs. The build report lives in `target/rnkit/<target>/<profile>/extensions.json`, outside the published website. Generated host inputs are owned by this build and never replace editable project files.

| Target | Entry and cleanup contract |
| --- | --- |
| iOS, macOS | A Swift type exposes a main-actor static `install` taking the root UIView or NSView and returning a main-actor cleanup closure |
| Android | A Kotlin object or static Java `install(Activity)` returns `AutoCloseable` for each launcher activity |
| Windows | A static `Install(Window)` returns `IDisposable` for that WinUI window |
| Web | The named export `install(root)` returns a cleanup function. A page retained in the back/forward cache keeps its registration |

The host calls typed entries directly and releases active registrations in reverse order on ordinary teardown. Abrupt process termination does not guarantee cleanup callbacks. Extension code has the app's privileges. Review native code and dependencies before building an unfamiliar package.
