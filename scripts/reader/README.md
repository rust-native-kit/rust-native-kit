# Check the generated Reader

Create the unchanged twelve-page starter with `rnkit init reader --targets macos,ios,android,windows,web`
or use the project from the [package rehearsal](../../docs/release.md).
Run the appropriate host build with `--release --locked` in that project.
From the kit repository, set `out` to the absolute path of the app's
`target/rnkit` directory. Use dedicated test devices. Each runner checks the
current page and both navigation buttons at both ends of a 1 → 12 → 1 round trip.

## Browser

Use Playwright and its browsers as in the [browser workflow](../../.github/workflows/ci.yml).
Each invocation serves the generated site on a temporary loopback port.

```sh
export NODE_PATH="$PWD/target/browser-tests/node_modules"
node scripts/reader/web.cjs "$out/web/release/site" chromium
node scripts/reader/web.cjs "$out/web/release/site" webkit
node scripts/reader/web.cjs "$out/web/release/site" firefox
```

For a load comparison, retain a second build of the same reader.
`node scripts/reader/load.cjs "$baseline" "$out/web/release/site" 20`
alternates fresh Chromium contexts and checks a subsequent page change.
See [performance notes](../../docs/benchmarks.md).

## macOS

Run in an interactive desktop session with Accessibility access for the runner.

```sh
swift scripts/reader/macos.swift "$out/macos/release/App.app"
```

## iPhone and iPad simulators

Use Xcode and the `xcodeproj` Ruby gem on Apple Silicon. Set `UDID` to a
booted simulator's identifier. The runner is a separate XCTest project.
Repeat the test on each screen size.

```sh
kit="$PWD"
xcrun simctl install "$UDID" "$out/ios/release/products/App.app"
(
  cd "$(mktemp -d)"
  ruby "$kit/scripts/reader/ios.rb" &&
  xcodebuild -project Reader.xcodeproj -scheme ReaderTests -configuration Release \
    -destination "platform=iOS Simulator,id=$UDID" -derivedDataPath "$PWD/build" \
    -parallel-testing-enabled NO ARCHS=arm64 test
)
```

## Android

Select an ARM64 emulator with `SERIAL`. Sign a separate copy using a disposable
test key. Keep the original output intact. The following assumes an existing
Android debug keystore and SDK Build Tools 36.0.0. The driver starts the
reader, sends taps at button centers from the accessibility tree and stops the
test package. Run it without other UI automation on that device.

```sh
tools="$ANDROID_HOME/build-tools/36.0.0"
apk="$out/android/release/App.apk"
test_apk="$(mktemp -d)/reader.apk"
"$tools/zipalign" -c -P 16 4 "$apk"
"$tools/apksigner" sign --ks "$HOME/.android/debug.keystore" --ks-key-alias androiddebugkey \
  --ks-pass pass:android --key-pass pass:android --out "$test_apk" "$apk"
"$tools/apksigner" verify "$test_apk"
adb -s "$SERIAL" install -r "$test_apk"
python3 scripts/reader/android.py "$SERIAL"
```

## Windows

Use an interactive Windows desktop, .NET 8 Desktop and the x64 SDK.
The runner finds controls belonging to its own WinUI process via UI Automation.

```powershell
$OutputPath = Join-Path $ProjectPath 'target\rnkit\windows\release\app\App.exe'
dotnet run --project scripts/reader/windows/Reader.csproj --configuration Release -- "$OutputPath"
```
