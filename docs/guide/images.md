# Images

Images from the app bundle and from the network.

Declare public resources under `[package.metadata.rnkit.app]` in the app's
Cargo.toml. List paths relative to the app root.

```toml
images = ["assets/covers/Autumn.png", "assets/표지/아침 하늘.jpg"]
```

```rust
image("assets/표지/아침 하늘.jpg")
    .dimensions(240, 160)
    .fit(ImageFit::Contain)
    .alt("Morning sky")
```

Use the exact spelling, capitalization and forward slashes in both places.
Keep paths under `assets/`. The build rejects hidden components, symlinks,
duplicate outputs and files over 16 MiB. It checks PNG, JPEG, GIF and WebP
signatures. Decoding depends on the host. Prefer still PNG or JPEG for
portability. A signature check cannot guarantee a valid image. The runtime
leaves the reserved frame empty on a missing or unreadable resource.

RNKit copies the listed files into `rnkit-images/` with portable names. The
image component decodes on demand and shares decoded entries until
eviction, memory pressure or an explicit cache clear. Native apps use the
packaged resources without a network permission. The web build keeps
images separate from Wasm. Serve the whole site, including `rnkit-images/`,
from one origin. A resource name is derived from its path. Revalidate files
when replacing their contents at that path or use a versioned filename.
A browser needs the site to serve an image on first access.

See the [offline image check](../../scripts/pictures/README.md) for inspecting
a release and testing the same screen on multiple hosts.

## Images inside a package

A library package can ship its own images. Every app that depends on it
bundles them without copying files. List them in the package's Cargo.toml,
not under `app`:

```toml
[package.metadata.rnkit]
images = ["assets/star.png"]
```

Name them with `asset!` in the package's code. It points at the package's
own `assets/` folder, so the same path in the app or in another package
never collides.

```rust
use rust_native::prelude::*;

pub fn rating() -> impl View {
    icon(asset!("assets/star.png")).size(16)
}
```

The build follows the app's normal dependencies, including packages from
crates.io, and applies the same checks as for app images. Keep `assets/` in
the published files. Cargo includes it unless the package sets `include` or
`exclude` in a way that leaves it out. In the app's own code keep using
`image("assets/...")`.

## Network images

```rust
use rust_native::prelude::*;

fn thumbnail(url: String) -> impl View {
    image(url)
        .dimensions(84, 64)
        .fit(ImageFit::Cover)
        .alt("Sunset over the mountains")
}
```

An image reserves a 48 × 48 frame by default. Use `.size(40)` for a square. `Cover` centers and crops the content, while `Contain` shows the whole image. Use `image(move || url.get())` with a reactive string to update the existing control. Unavailable images leave the frame empty. Supply an accessible label for meaningful content.

## While a picture loads, and when it fails

`.on_load` tells when the picture has arrived (`true`) or could not be loaded (`false`): no network, no such file, or a file that is not a picture. Show what you like in the meantime.

```rust
use rust_native::prelude::*;

#[component]
fn avatar(url: String) -> impl View {
    // None while the picture is on its way.
    let loaded = state(|| None::<bool>);
    stack! {
        image(url).size(64).alt("Profile picture").on_load(move |ok| loaded.set(Some(ok))),
        when(move || loaded.get().is_none(), || spinner()),
        when(move || loaded.get() == Some(false), || text("No picture")),
    }
}
```

The handler is told once for each source, also for a picture that was loaded before and for one from the bundle. With a reactive source set your own state back when you change the source.

- On Android an app needs the permission to use the network: `internet = true` under `[package.metadata.rnkit.permissions]` in Cargo.toml, see [Permissions](permissions.md). A new app with an Android host has the line. Without it every picture from the network fails, and the log names the missing line.
- Supply an absolute HTTPS URL for a public static image. The component also accepts HTTP on `127.0.0.1` and `localhost` for development if host policy permits. The browser supports blob URLs and requires CORS access for cross-origin fetches. This API has no custom request headers. Use versioned URLs for changing content.
- The [Rust pool](../../crates/rnkit-image/src/pool.rs) shares pending downloads and decodes by URL, target pixel size and fit on each UI thread. Removing the last binding requests cancellation. Late results cannot update a recycled cell. Native lists may retain a binding for a prefetched or recently visible row.
- The default decoded cache holds up to 32 MiB and 256 entries per UI thread. HTTP entries use explicit `max-age` with a five-minute cap and exclude `private`, `no-cache` and `no-store`. Active controls, temporary decoder buffers and the HTTP cache consume additional memory. Apple and Android configure 64 MiB HTTP disk caches. Windows and browsers use the system HTTP cache. Reuse across launches depends on the server headers and host policy.
- Apple uses ImageIO thumbnails, Android uses ImageDecoder or sampled BitmapFactory, and WinUI uses Windows Imaging Component. The browser draws an asynchronous ImageBitmap into a device-sized canvas and releases the bitmap. It can temporarily decode the source at full resolution. Serve thumbnail-sized assets for large originals.
- For custom Android hosts include [RnkitImages.kt](../../platforms/android/rnkit-android/kotlin/dev/rnkit/RnkitImages.kt), `android.permission.INTERNET` and `com.squareup.okhttp3:okhttp:4.12.0`. For a custom WinUI host include [RnkitImage.cs](../../platforms/windows/rnkit-windows/RnkitImage.cs) and call `RnkitImage.Install(module, window)` on the dispatcher before mounting, alongside `RnkitList.Install(module)` for lists. The example uses the Rust control path on both systems.

Use `rust_native::image_cache()` on the UI thread to manage reuse. Its
`stats()` reports decoded bytes, budget, entry count and pending requests.
`set_budget(bytes)` immediately evicts least recently used thumbnails as
needed. Zero disables reuse. `clear()` preserves the budget. Requests
started before a clear can update mounted views without refilling the
cleared cache.

The first request connects to [iOS memory warnings](https://developer.apple.com/documentation/uikit/uiapplication/didreceivememorywarningnotification),
[macOS pressure events](https://developer.apple.com/documentation/dispatch/dispatchsource/makememorypressuresource%28eventmask%3Aqueue%3A%29)
or [Android memory callbacks](https://developer.android.com/reference/android/content/ComponentCallbacks2).
Warning or critical pressure on macOS, an iOS warning, or an Android app
hiding its UI releases reusable images. Active views keep their images.
Windows and the browser expose the same explicit cache controls.

Run `cargo test --locked -p rnkit-image` for the [pool and frame tests](../../crates/rnkit-image/tests/pipeline.rs). To run the [100,000-row example](../../examples/counter/src/lib.rs), start `python3 examples/counter/photos.py` on the host serving the app's loopback address. It serves 16 generated PNGs on port 18637 and deliberately delays the first. Each pair of adjacent rows shares a URL. Swap changes only the first image. Mid, End and Back exercise recycling.

| Host | Run with the fixture active |
| --- | --- |
| macOS | `RNKIT_PHOTOS=1 cargo run --locked -p counter-native --example appkit_history` |
| iOS simulator | Launch Counter with the Xcode argument `-photos`. |
| Android debug | Run `adb -s emulator-5554 reverse tcp:18637 tcp:18637` and then `python3 examples/counter/hosts/android/check.py emulator-5554 --photos`. For interactive use, launch CounterActivity with `--es screen photos`. Remove the mapping with `adb -s emulator-5554 reverse --remove tcp:18637` after testing. Only the debug example permits HTTP to 127.0.0.1. |
| Windows | Run the WinUI example with `--photos --check` in an interactive desktop session. |
| Web | Open [the photo screen](http://127.0.0.1:4173/#photos) after the [browser build](../counter.md#browser). The Chromium tests launch a separate HTTP fixture to check decoding, shared requests, cancellation and row reuse across 50,000 distinct URLs. |

See the [photo list performance probes](../../examples/counter/bench/README.md) to compare opening, scrolling and closing the same list with direct platform code.
