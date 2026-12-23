# Upgrade to 0.4

Rust Native Kit 0.4 keeps the native projects of an app up to date and settles
which parts of the API [stay compatible](./stability). Version 0.3 added optional [network clients and queries](../guide/networking)
and inspection protocol 3. The app, CLI, DevTools and shared UI crates must
use the same release line. An existing 0.3 project can stay on its pinned
tools until you are ready to rebuild. The screen format is still 7.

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

`rnkit upgrade` moves the app, and the crates of the same Git repository
that it uses by path with the workspace they belong to. A requirement such
as `"0.3"` becomes `"0.4"`, and a range such as `">=0.3, <0.5"` stays.
`rnkit upgrade --check` lists the files and writes nothing.

The command follows the newest release. To reproduce 0.4.0 exactly,
install its CLI with `cargo install rnkit --version '=0.4.0' --locked`.
In the existing `[workspace.dependencies]` table, change the version of
each of the following packages that your app already uses. Preserve any
features such as `canvas`.

```toml
[workspace.dependencies]
rust-native-kit = "=0.4.0"
rnkit-test = "=0.4.0"
rnkit-platform = "=0.4.0"
```

After a manual edit, run `cargo update --workspace`. Review the changes
to both Cargo files. A shared [UI package](../guide/parts) with a
`"0.2"` or `"0.3"` requirement needs a 0.4-compatible release too. Run
`cargo tree -d` to spot two versions of a Rust UI type. Check for
`lock.status` equal to `matching` in `rnkit context --json` and build
each target that you ship. Start a fresh `rnkit dev` session.

A CLI built with `scripts/install.sh` upgrades such an app too. If the CLI
is older than the release, the one from crates.io replaces it.

## Native projects

The files in `hosts` belong to your app. `rnkit upgrade` merges what the kit
changed in them since they were made, and keeps what you changed. Review the
result like any other merge before you commit. When you and the kit changed the
same lines, the file stays as it is and the command prints what it still lacks.
A comment of yours beside the same code is kept and is no conflict.

`rnkit upgrade --check` and `rnkit doctor` list the files that are behind, and
write nothing. An upgrade to 0.4 from an earlier CLI ends before this step, so
run `rnkit upgrade` once more.

## Apps with local paths

Apps using local paths follow the checkout. Update those paths or the
checkout and rebuild its CLI. When upgrading an app generated before
0.1.7, review the [native host changes](../guide/layout#window-and-page-bounds)
for rotation and edge-to-edge content.

## Moving from 0.3

| Compiler message | What to change |
| --- | --- |
| `non-exhaustive patterns: _ not covered` | Add a `_` arm. It is for values of a later release. This can happen for `Permission`, `PermissionStatus`, `Connection`, `Haptic`, `Curve`, `ImageFit`, `SheetHeight`, `DrawerMode`, `SocketState`, `ListError`, `NavigationError`, `ComputeError`, `PointerKind`, `GestureSignal` and `VisitKind`. |
| `cannot create non-exhaustive struct` | Compare the fields that you need instead of a whole `GestureEvent`, `ScrollMetrics`, `CrashReport`, `TransferProgress`, `ImageCacheStats`, `NetworkEvent` or `NetworkPage`. |
| `match` or a struct literal of `FieldCommand`, `Edit`, `SheetOptions` or `Font` in a custom host | Add `FieldCommand::Tell` and `Select`, `Edit::Selected`, `SheetOptions::max_width`, and `Font::underline` and `strikethrough`. |
| `expected Kind::SecretField` in a custom renderer | Draw it like `Kind::TextField` and hide the letters. Its create opcode is 37. `Command::Around` is 38. |

Build and ship the native host together with the screens. A 0.3 host cannot
read the new commands.

## Moving from 0.2

Networking is opt-in. Choose the Cargo features you need and keep native
clients in `src/api.rs`. Move shared data caches into `#[model]`. Existing
apps can keep their own transport. Rebuild the native host to register
new API functions, update the local assistant guide with `rnkit ai` and
restart `rnkit dev`. Tools that speak the inspector protocol directly
should handle `network.since` and the new `network` response.

An app generated before 0.3 may need the following lint setting if it
mentions `rnkit_vm_guest` in Rust source. Merge it into any existing
`[lints.rust]` table.

```toml
[lints.rust]
unexpected_cfgs = { level = "warn", check-cfg = ['cfg(rnkit_vm_guest)'] }
```

## Screen code

If you are moving from 0.1, also check the following changes introduced in 0.2.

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

For 0.3.0, rebuild the native app, record the new store build and ship it.
Check the [OTA package against that record](../ota#check-a-store-build)
before distributing it to matching installations.
