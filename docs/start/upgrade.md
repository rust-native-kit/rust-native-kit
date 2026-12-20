# Upgrade to 0.2

Rust Native Kit 0.2.0 changes the renderer types used by the platform
adapters and the screen format used for hot reload and OTA. Upgrade the
CLI and app together. An app that stays on 0.1 can keep building with its
0.1 dependencies.

## Upgrade an app from crates.io

Save the current manifest and lockfile in version control. Stop any
`rnkit dev` session for this app before changing the CLI. Run these
commands in the folder that contains the app's workspace manifest.

```sh
rnkit upgrade --check
rnkit upgrade
rnkit --version
rnkit context --json
cargo test --locked
```

`rnkit upgrade` follows the newest release. To reproduce 0.2.0 exactly,
install its CLI with `cargo install rnkit --version '=0.2.0' --locked`.
In the existing `[workspace.dependencies]` table, change the version of
each of the following packages that your app already uses. Preserve any
features such as `canvas`.

```toml
[workspace.dependencies]
rust-native-kit = "=0.2.0"
rnkit-test = "=0.2.0"
rnkit-platform = "=0.2.0"
```

After a manual edit, run `cargo update --workspace`. Review the changes
to both Cargo files. A shared [UI package](../guide/parts) with a
`"0.1"` requirement needs a 0.2-compatible release too. Run
`cargo tree -d` to spot two versions of a Rust UI type. Check for
`lock.status` equal to `matching` in `rnkit context --json` and build
each target that you ship. Start a fresh `rnkit dev` session.

Apps using local paths follow the checkout. Update those paths or the
checkout and rebuild its CLI. When upgrading an app generated before
0.1.7, review the [native host changes](../guide/layout#window-and-page-bounds)
for rotation and edge-to-edge content.

## Screen code

| Existing code or symptom | What to change |
| --- | --- |
| `keyed(key, build)` | Use [`switch_view(key, build)`](../guide/layout#conditional-content). The old name still works with a deprecation warning. Add [`.transition(...)`](../guide/animation#timing-and-view-replacement) to animate replacements. |
| Content clips at the sides during a slide | Give the transition the full page. Apply padding to the content inside each page. |
| A background tap handler exists only to blur a field | Remove it on standard RNKit surfaces. Check [focus transfer and keyboard layout](../guide/text-input#the-keyboard-on-a-phone) on the page and in sheets. |
| A footer should stay behind the keyboard | Set `.keyboard_overlay(|| true)` on the outermost stack. Leave it unset for a root that resizes above the keyboard on supported mobile hosts. |
| A scrolling sheet needs a handle above the list | Choose a [sized sheet](../guide/dialogs#choose-the-mobile-sheet-size-and-surface) and call `.floating_grabber(tint)`. The existing `.grabber(bool)` builder still works. |

For a custom renderer, update `SheetOptions::grabber` to
`Option<SheetGrabber>`. Use `Hidden`, `System` or `Floating { tint }`.
Handle `Curve::Bezier` when matching curves. Fill newly added layout and
decoration fields using `..Default::default()` when appropriate. Defer
work that needs all siblings to `Renderer::finish_updates`. Run the
[interruption checks](../transition-testing) on a compiled and a reloaded
screen.

## Store builds and OTA

Keep the old source revision, CLI, lockfile and store build record for
each app still in distribution. A store build using format 6 cannot apply
a format 7 update. To fix that build, pack the fix with its original tools
and check it against the original record.

For 0.2.0, rebuild the native app, record the new store build and ship it.
Check the [OTA package against that record](../ota#check-a-store-build)
before distributing it to matching installations.
