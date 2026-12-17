# Test packaged images

To use the offline conversation directly, run
`rnkit init notes --example conversation --targets web` in a new workspace.
The CLI embeds the illustrations so the app has no image server dependency.
The web app still serves the files on its own origin.

## Check a smaller fixture

From the kit root, create an app with two declared images and an unlisted
file in the same folder. One logical name contains a space and Korean text,
and one has an uppercase extension. The [app](app.rs) uses a cache
observation to wait for loading. Ordinary apps can bind `image()` directly.

```sh
cargo build -p rnkit-cli --locked
cli="$PWD/target/debug/rnkit"
app="$(mktemp -d)/Pictures App"
python3 scripts/pictures/prepare.py "$app" --cli "$cli"
cd "$app"
"$cli" test packaged_images --target macos --release --locked --json
"$cli" test picture_pixels --target macos --release --locked --snapshots desktop --json
```

The [first scenario](ui.rs) changes the image, waits for the second decoded
entry and returns to the first. Inspect only the declared files under
`rnkit-images/` in the app resources, site, Android assets or Windows output.
Compare SHA-256 hashes with the original files. Rebuild after removing
a path from the manifest and confirm that the old output disappears.

For the second scenario, follow the [snapshot guide](../../docs/testing.md).
The first run reports `NO_BASELINE`. Inspect the three files. The first and
last show the same blue hills. The middle shows an orange sky. Use separate
profiles for different display scales. On Android use a debug build for
PixelCopy and run the first scenario in release mode with a test key.

The 16 PNGs in the [conversation starter](../../tools/rnkit-build/templates/conversation/assets/walk)
are original test illustrations. They come from `picture(0)` through
`picture(15)` in [photos.py](../../examples/counter/photos.py).
