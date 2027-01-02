# RNKit Studio

Studio is a desktop RNKit application. Both macOS and Windows run the same
[workspace](src/ui.rs), [scene editor](src/lib.rs) and [game viewport](src/viewport.rs).
The viewport uses the public `rnkit_game::game_view` API. Games can use
[`rnkit-game`](../../crates/rnkit-game) independently of Studio.

## How a window opens

| Platform | Application entry | RNKit host | Output |
| --- | --- | --- | --- |
| macOS | [Rust executable](src/main.rs) | [AppKit](../../platforms/apple/rnkit-macos/src/desktop.rs) through `rust_native::macos::run_with_window` | [Local .app bundle](src/macos_launch.rs) containing the executable |
| Windows | [WinUI 3 project](hosts/windows) | [RNKit Windows template](../rnkit-build/templates/hosts/windows) loads the Rust editor through `rnkit_host_windows.dll` | [Self-contained directory](src/windows_launch.rs) containing `RNKit.Studio.exe`, libraries and resources |

Only Windows needs a separate application project under `hosts/`. On macOS the
Rust executable is the application. The SDK also targets mobile games. These
desktop hosts contain the editor and are never bundled in a mobile game.

## Run from the repository root

```sh
cargo run --locked -p rnkit-studio --profile play -- --build-host
cargo run --locked -p rnkit-studio --profile play -- --project path/to/game
cargo run --locked -p rnkit-studio --no-default-features -- --project path/to/game --check
```

Use a signed-in desktop for the second command. The third command validates
the document, declared [project components](../../docs/game/content.ko.md),
scene audio and one simulated second without opening a window.
See the [Studio guide](../../docs/game/studio.ko.md) and
[Windows verification](../../docs/game/windows.ko.md) for setup and native checks.
