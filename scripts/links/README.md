# Opening links in a new project

From the kit checkout, use a development CLI or an installed preview SDK. Put
the project outside the workspace. The fixture uses Cargo's offline cache,
the [linked screens](../../examples/counter/src/links.rs) and a separate
[14-step UI test](ui.rs). It requests the scheme `rnkit-routebook`.

```sh
cargo build --locked -p rnkit-cli
export PATH="$PWD/target/debug:$PATH"
kit="$PWD"
project="$(mktemp -d)/Route Book"
python3 scripts/links/fixture.py "$kit/target/debug/rnkit" "$project"
out="$project/target/rnkit"
```

For each installed platform, run `rnkit test linked_pages --target <platform>
--locked --json` in the new project. Pass `--device <id>` for a particular
simulator or emulator. For the external activation checks below, build the
same app with `rnkit build --target <platform> --locked --release`. Each native
test checks opening `rnkit-routebook://open/diary/42/%EB%B4%84` from a stopped
app, opening the chat tab in the running app, then returning to the retained
photo. Reopening a link, using a different host, encoding a slash or asking
for an unknown page must leave a single Back step to the entry. Use a test
desktop and dedicated simulators. The tests close the running test app.

## macOS

Run in the signed-in user's session with Accessibility access for the runner.

```sh
swift scripts/links/macos.swift "$out/macos/release/App.app"
```

## iPhone and iPad

Use a booted Apple Silicon simulator, Xcode and the `xcodeproj` Ruby gem.
Repeat with each `UDID`. XCTest inspects the application while the Python
runner sends URLs using `simctl openurl`.

```sh
runner="$(mktemp -d)"
(
  cd "$runner" &&
  ruby "$kit/scripts/reader/ios.rb" "$kit/scripts/links/Links.swift" &&
  xcodebuild -project Reader.xcodeproj -scheme ReaderTests -configuration Release \
    -destination "platform=iOS Simulator,id=$UDID" -derivedDataPath "$runner/build" \
    -parallel-testing-enabled NO ARCHS=arm64 build-for-testing
)
python3 scripts/links/ios.py "$UDID" "$runner" "$out/ios/release/products/App.app"
```

## Android

Install the debug APK with `rnkit run --target android --device "$SERIAL" --locked`,
or install a separately signed release APK on the test emulator. Close other
apps claiming the same scheme. The runner checks a rotation after switching
tabs, restores the initial rotation setting and stops the fixture.

```sh
python3 scripts/links/android.py "$SERIAL"
```

## Windows

Build the test in a disposable directory with the .NET 8 desktop SDK, then
run it from the interactive x64 desktop. Set `$project` to the generated
Windows project's absolute path. This exercises WinUI AppLifecycle through
an executable argument. Installer registration of the URI protocol is a
separate distribution step. No registry changes are necessary for this test.

```powershell
$runner = New-Item -ItemType Directory -Path (Join-Path $env:TEMP ([Guid]::NewGuid().ToString()))
Copy-Item scripts/reader/windows/Reader.csproj $runner.FullName
Copy-Item scripts/links/Links.cs (Join-Path $runner.FullName 'Program.cs')
dotnet run --project $runner.FullName --configuration Release -- (Join-Path $project 'target/rnkit/windows/release/app/App.exe')
```

## Browser

Use the [Playwright setup](../reader/README.md#browser). Start
`rnkit run --target web --release --locked --no-open` in the generated project.
In another terminal set `RNKIT_PREVIEW` to the printed loopback origin, then run
`RNKIT_BROWSER=chromium node --test scripts/links/web.cjs` here. Repeat with
WebKit. Stop the preview afterwards. The test opens a nested document URL
directly, checks a reload, and navigates through browser history. The
[counter history tests](../../examples/counter/hosts/web/check-history.cjs)
also cover fragment routing, single-entry history and listener cleanup.

## Generated routing starter

Run this separately from the custom scheme fixture. Use the same [Playwright setup](../reader/README.md#browser).
From the kit checkout, create a disposable app and start its web VM.

```sh
kit="$PWD"
export RNKIT_NOTES_APP="$(mktemp -d)/fieldnotes"
rnkit init "$RNKIT_NOTES_APP" --example routing --targets web --kit-path "$kit"
echo "$RNKIT_NOTES_APP"
(cd "$RNKIT_NOTES_APP" && rnkit dev web --no-open)
```

In a second terminal, set `RNKIT_PREVIEW` to the loopback URL printed by the CLI.
Run `node --test scripts/links/routing.cjs` from the kit checkout.
Repeat with `RNKIT_BROWSER=webkit`. Run both against the release bundle as well.
Use an HTTP server that serves `index.html` for public routes and leaves assets
unchanged. The test covers direct links, reload, malformed paths, retained tab
stacks, query and fragment preservation, and how many history entries are created.

### Text entry, presentation and live edits

Stop the previous server. In the first terminal, replace only the disposable
app's story screen and UI test. Include any other desired targets in the
initial `--targets` list or add them with `rnkit target add`.

```sh
cp scripts/links/notes.rs "$RNKIT_NOTES_APP/src/screens/story.rs"
cp scripts/links/notes-ui.rs "$RNKIT_NOTES_APP/tests/ui.rs"
(cd "$RNKIT_NOTES_APP" && cargo generate-lockfile && rnkit dev web --no-open)
```

In the second terminal, export `RNKIT_NOTES_APP` with the same absolute directory
and update `RNKIT_PREVIEW` with the new URL. Run `node --test scripts/links/notes.cjs`.
It edits a literal, inserts a working button, and checks the document identity,
Korean text, scroll offset and navigation history. It only edits an exact copy
of the fixture and restores it after the test. Run the browsers sequentially.
For the shared release check, run `rnkit test story_notes --target web --release --locked`
in the app. Substitute the selected platform and device as needed.

## UIKit navigation in the routing starter

Run the same test on an iPhone and a regular-width iPad simulator. This checks
the system Back button on the detail navigation bar, programmatic Back, and
a link opened from the other tab. The fixture uses the ID `dev.rnkit.rnotes`.
Use a dedicated simulator and set `UDID` to its booted simulator ID.

```sh
kit="$PWD"
work="$(mktemp -d)"
rnkit init "$work/rnotes" --name rnotes --targets ios --example routing --kit-path "$kit"
(cd "$work/rnotes" && rnkit run ios --device "$UDID" --release)
sh scripts/links/routing-ios.sh "$UDID"
```
