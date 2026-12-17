# The counter example

The example and test app of this repository. It owns its native host projects, unlike an app that `rnkit init` creates.

Use a Rust 2024 toolchain. The local checks used Rust 1.94.0. Run all commands from the workspace root.

## macOS

Run the first command in a graphical macOS session to build, locally sign and open the example. The second command launches a separate test app. It needs foreground focus for AppKit input.

```sh
sh examples/counter/hosts/macos/bundle.sh run
sh examples/counter/hosts/macos/bundle.sh check
```

The adapter creates NSStackView, NSButton and NSTextField objects. AppKit manages sizing, alignment and keyboard focus. The check queues mouse events in that application, sends a space key to a focused button, resizes the window, closes it and opens another.

## iPhone and iPad

Use Xcode on Apple silicon. The included project builds and links the Rust static library automatically. Open `examples/counter/hosts/ios/Counter.xcodeproj` to run interactively. The commands below use the two iOS 26.2 simulators tested locally. Substitute installed device names as needed.

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
ios=examples/counter/hosts/ios/build.sh
sh "$ios" -destination 'generic/platform=iOS' CODE_SIGNING_ALLOWED=NO build
for device in 'iPhone 17 Pro' 'iPad Pro 11-inch (M5)'; do
    sh "$ios" -parallel-testing-enabled NO \
      -destination "platform=iOS Simulator,name=$device,OS=26.2" test || exit 1
done
```

Rust creates UIKit buttons, labels and stacks. A Swift scene owns the window and releases its Rust host on disconnect. The UI test taps the middle row, checks the button frame at 9 and 10, rotates, taps again and relaunches. The unsigned device build checks linking only.

## Android

The generated Android activity keeps content clear of [system bars, cutouts](https://developer.android.com/develop/ui/views/layout/edge-to-edge) and the [docked keyboard](https://developer.android.com/develop/ui/views/layout/sw-keyboard). To manage insets in an existing Android host, mount into your own frame with `android::open`. New host themes include light and night resources.

Use an ARM64 emulator and a macOS or Linux build host with Gradle 9.4.1, Android SDK 36, NDK 27.1.12297006 and `ANDROID_HOME` set. Replace the emulator serial below if needed. Gradle compiles the Rust library for arm64-v8a and packages it into the APK.

```sh
rustup target add aarch64-linux-android
android=examples/counter/hosts/android
gradle -p "$android" assembleDebug assembleRelease
adb -s emulator-5554 install -r "$android/build/outputs/apk/debug/Counter-debug.apk"
python3 "$android/check.py" emulator-5554
python3 "$android/check.py" emulator-5554 --switches
python3 "$android/check.py" emulator-5554 --fields --history --cards
python3 "$android/check.py" emulator-5554 --bindings
python3 "$android/check.py" emulator-5554 --components
python3 "$android/check.py" emulator-5554 --probe
python3 "$android/check.py" emulator-5554 --burst
```

The same screen reaches Android views in four ways. In the `made` path Rust writes the Activity too: the manifest names `dev.rnkit.counter.Home`, no class has that name, and [`android_components.rs`](../examples/counter/hosts/native/src/android_components.rs) answers it with two lines. In the `rust` path Rust creates and changes the views itself through the generated bindings, and Kotlin passes only the root of its Activity. In the `direct` and `packed` paths Rust sends commands over JNI to views that Kotlin creates. Only the `made` and `rust` paths can place a view class of the platform or lend a view to the app.

The standard check runs all four paths, including a rotation in each direction and a fresh launch. It restores the emulator's rotation setting. Configuration changes keep the Rust state and replace the Activity, controls and callback token. A process restart starts at zero. `--switches` runs the [switch screen](native/index.md) across two rotations, in the Kotlin Activity and in the one that Rust writes. `--bindings` calls platform classes from Rust and compares what Kotlin reads back. `--components` starts an Activity, a service, a receiver and a provider of the manifest that are each a class that Rust writes, and asks them from the shell.

The optional `--probe` adds 64 consecutive button activations per path and times identical groups of text updates on the UI thread. Times include encoding, delivery and applying the properties. They exclude drawing and presentation. Direct calls remain the default in the example Activity. The separate `--burst` diagnostic compares nine unpaced shell taps on the same Android button with Kotlin-only, direct JNI and packed JNI listeners. In the emulator all nine touch pairs can reach the button while fewer clicks are recorded in all three modes. Both probes are debug-only.

## Windows

On an interactive x64 Windows desktop, use the .NET 8 SDK, Windows SDK and MSVC build tools. The project uses an unpackaged WinUI 3 host with [self-contained Windows App SDK deployment](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/self-contained-deploy/deploy-self-contained-apps). MSBuild invokes Cargo and copies `counter_native.dll` beside the app. Run the UI checks from a signed-in desktop session. On the validation machine, launching the same executable in SSH session 0 terminated inside Microsoft.UI.Xaml before the checks ran.

```powershell
rustup target add x86_64-pc-windows-msvc
dotnet build examples/counter/hosts/windows/Counter.csproj -c Release -warnaserror
dotnet run --project examples/counter/hosts/windows/Counter.csproj -c Release --no-build -- --check
dotnet run --project examples/counter/hosts/windows/Counter.csproj -c Release --no-build -- --rust --check
dotnet run --project examples/counter/hosts/windows/Counter.csproj -c Release --no-build -- --switches --check
dotnet run --project examples/counter/hosts/windows/Counter.csproj -c Release --no-build -- --fields --check
dotnet run --project examples/counter/hosts/windows/Counter.csproj -c Release --no-build -- --rust --fields --check
```

Omit `--check` to keep the window open. The check asks WinUI to move keyboard focus to the middle plus button, invokes it through UI Automation and checks the values, control identity and focus. Manual Tab and Space input remains a separate check.

The same screen reaches WinUI in two ways. Without an option Rust sends commands to controls that C# creates. With `--rust` Rust creates and changes the controls itself through the generated bindings, and C# passes only a panel of its window. Only that path can place a control class of the platform or lend a control to the app. `--switches` shows the [switch screen](native/index.md) on it and checks that the `ToggleSwitch` and the state follow each other.

## Browser

With wasm-pack installed, build the WebAssembly module and serve the example on loopback.

```sh
rustup target add wasm32-unknown-unknown
sh examples/counter/hosts/web/build.sh
python3 -m http.server 4173 --bind 127.0.0.1 --directory target/counter-web
```

Open [the counter](http://127.0.0.1:4173/). The browser creates native HTML buttons and lays out their containers with flexbox. The JavaScript entry point loads the Wasm module and holds the mounted tree until teardown. Rust owns state and event handling.

For a browser regression run, install Playwright in a temporary test directory. The test starts its own loopback server and uses the Wasm output from the build above.

```sh
npm install --prefix target/browser-tests --no-save playwright@1.62.1
target/browser-tests/node_modules/.bin/playwright install chromium
NODE_PATH="$PWD/target/browser-tests/node_modules" node --test examples/counter/hosts/web/check.cjs
```

## Headless

```sh
cargo run --locked -p counter --example headless
```

A standard `button("Save")` uses the UIKit glass configuration on iOS and iPadOS 26 or later and the system button style on earlier versions. Setting a custom background opts out of glass. Styled buttons and pressable surfaces keep their own appearance.

The [example app](../examples/counter/src/lib.rs) uses the `rust-native-kit` package through its `rust_native` library.

```rust
use rust_native::prelude::*;

const GAP: u16 = 12;
const ACTION_SIZE: u16 = 48;
const ACCENT: Color = Color::rgb(47, 85, 230);

fn action(title: &str, accent: bool) -> Button {
    let control = button(title).min_width(ACTION_SIZE).min_height(ACTION_SIZE);
    if accent {
        control
            .background(ACCENT)
            .foreground(Color::WHITE)
            .radius(14)
    } else {
        control
    }
}

#[component]
fn counter(accent: bool) -> impl View {
    let count = state(|| 0);
    row! {
        action("−", accent).on_press(move || count.dec()),
        text(move || count.get().to_string()).min_width(36),
        action("+", accent).on_press(move || count.inc()),
    }
    .gap(GAP)
}

#[screen]
pub fn home() -> impl View {
    col! { counter(false), counter(false), counter(true) }
        .gap(GAP)
        .padding(4)
}
```

The runner presses the second plus button twice in one batch. The labels change from `[0, 0, 0]` to `[0, 2, 0]`. One property runs and one label changes. Control IDs stay stable. Closing the screen releases all state and subscriptions.
