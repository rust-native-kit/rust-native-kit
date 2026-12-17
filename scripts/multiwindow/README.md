# Multiple windows in a generated app

Create a new project named `books`. The probes use the default display name.
The example shares a window number counter explicitly. Each book has its
own page count, draft and navigation stack.

```sh
kit="$PWD"
project="$(mktemp -d)/New Books"
rnkit init "$project" --name books --targets macos,ios,android,windows,web
cp scripts/multiwindow/app.rs "$project/src/lib.rs"
cp scripts/multiwindow/ui.rs "$project/tests/ui.rs"
(cd "$project" && cargo generate-lockfile)
out="$project/target/rnkit"
```

Run `rnkit test book_pages --target <platform> --locked` inside the project.
On the generated iOS and Android hosts, also run
`rnkit test single_scene --target <platform> --device <id> --locked`. These
hosts return `WindowError::Unsupported`. The test verifies the caller can
continue working in the original window.

## macOS

Build with `rnkit build --target macos --release --locked` inside the project.
Run the accessibility probe from the kit checkout in a signed-in session.

```sh
swift scripts/multiwindow/macos.swift "$out/macos/release/App.app"
```

## Windows

From the kit checkout on a signed-in Windows x64 desktop with the .NET 8
desktop SDK, MSVC and WinUI dependencies available, use PowerShell.

```powershell
$work = New-Item -ItemType Directory -Path (Join-Path $env:TEMP ([Guid]::NewGuid().ToString()))
$book = Join-Path $work.FullName 'New Books'
rnkit init $book --name books --targets windows
Copy-Item scripts/multiwindow/app.rs (Join-Path $book 'src/lib.rs')
Copy-Item scripts/multiwindow/ui.rs (Join-Path $book 'tests/ui.rs')
Push-Location $book
try {
    cargo generate-lockfile
    rnkit build --target windows --release --locked
} finally { Pop-Location }
$runner = New-Item -ItemType Directory -Path (Join-Path $work.FullName 'Runner')
Copy-Item scripts/reader/windows/Reader.csproj $runner.FullName
Copy-Item scripts/multiwindow/Books.cs (Join-Path $runner.FullName 'Program.cs')
dotnet run --project $runner.FullName --configuration Release -- (Join-Path $book 'target/rnkit/windows/release/app/App.exe')
```

Both desktop probes create and close a child, try the old handle, open
another, close the initial window, navigate in a third window and check
the process exits cleanly after the last window closes. Only the test
process is targeted.

## Browser

Build with `rnkit build --target web --release --locked` in the project. With
Playwright and the [browser prerequisites](../reader/README.md#browser)
installed, run the following from the kit checkout.

```sh
export NODE_PATH="$PWD/target/browser-tests/node_modules"
node scripts/multiwindow/web.cjs "$out/web/release/site" chromium
node scripts/multiwindow/web.cjs "$out/web/release/site" webkit
node scripts/multiwindow/web.cjs "$out/web/release/site" firefox
```

The test simulates a browser refusing a popup before testing real windows.
It verifies independent Korean drafts, Escape, a surviving nested popup, one
Wasm transfer and cleanup on release of the mounting document. The child
has its own DOM with no opener reference. The Wasm module that created its
controls still runs in the original document.

## Rust

Run `cargo test -p rust-native-kit --test windows` for deterministic
lifecycle and hidden-page coverage. To isolate the cost of installing the
capability, run `cargo run --release -p counter --example region_cost -- --windows`.
The timing probe alternates a renderer with and without a window factory
while mounting and removing component trees. It excludes native layout.

## Verify desktop size constraints

For a second pass in a disposable `books` app, replace its `src/lib.rs`
with [sizing.rs](sizing.rs) and append [window.toml](window.toml) to its
Cargo.toml once. Rebuild with the CLI. Run the same platform probe with
`--sizing` appended after the app path.

The app shows its own content size from `environment()`. The probe resizes
only windows in its test process. Use a desktop with sufficient space for
the 760 × 560 client area. It checks these dimensions in logical units.

| Window | Initial | Minimum | Maximum |
| --- | --- | --- | --- |
| books | 680 × 460 | 520 × 320 | 760 × 560 |
| Flexible | 480 × 360 | 360 × 240 | 600 × 400 |
| Locked | 396 × 296 | Fixed | Fixed |

The first window retains its resized dimensions when the second changes.
The last window must report that interactive resizing is unavailable.
