# __NAME__

Start with `__ENTRY__`. __INTRO__
__HOST__
- Run `cargo test` and commit the resulting Cargo.lock.
- Run `rnkit doctor` to check app settings and host resources. Add `--target __FIRST__ --tools` to check for build tools.
- Use `rnkit run __FIRST__` to launch, or `rnkit dev __FIRST__` to watch source edits. __TRY__
- Run `rnkit test --target __FIRST__ --locked` for Rust tests and a host build. To observe the running app, run `rnkit test __SCENARIO__ --target __FIRST__ --locked --json`. The Rust scenario lives in tests/ui.rs.__TOOLS__
- Add another platform with `rnkit target add <target>`. Existing hosts stay editable. Review the added files and refresh Cargo.lock with a regular check before using `--locked`.
- Run `rnkit build __FIRST__` for a release build. Use `--debug` for a debug build and `--locked` in CI. The legacy `rnkit build --target __FIRST__` keeps its original debug default.

For web releases, serve only the generated `target/rnkit/web/release/site` directory. Keep `symbols/` private if you need Wasm function names for debugging. The optional `[profile.rnkit-web]` settings in the app manifest apply only to release builds of this target.

The shared settings live in Cargo.toml. If workspace dependencies use local paths, keep the SDK there or update the paths when moving the project. For versions from a registry, keep the selected SDK crates available to Cargo. Edit native identifiers, permissions and startup code in hosts/. Generated resources in target/ are disposable. Use your own identifiers and signing credentials for distribution.

## Project structure

`src/lib.rs` exports the entry point used by every host. Open `src/app.rs` to see the root screen or tabs. Put each screen in `src/screens/` and register it in `src/screens/mod.rs`.

- `src/router/` holds tab definitions and the application path allowlist.
- `src/components/` holds views shared by screens. Keep a control used by only one screen with that screen.
- `src/theme/` holds shared colors and spacing.
- `assets/` at the project root holds bundled files. List images in Cargo.toml.
- `tests/ui.rs` drives the installed app. Keep unit tests with the Rust module they cover.

The starter creates folders as needed. To add a screen in the routing starter, follow `src/screens/story.rs`, give it a path in `src/router/routes.rs` if it needs one, then push it from a screen or action.

## Opening a screen from an address

To receive `myreader://open/books/42`, add `schemes = ["myreader"]` under
`[package.metadata.rnkit.app]` and rebuild. Call `pages.handle().bind_url("myreader", "open")`
in the screen that owns your `tabs()`. Give the tab root an address with
`.tab_at(...)`, check access and return a route for `/books/42` from `.on_link(...)`.
Declare any additional entitlements in the host. The Windows installer must
register the protocol and pass the URL as one quoted argument to the executable.
Web apps can opt into `rust_native::web::bind_history`. Choose `Address::Fragment`
for a static site, or `Address::Path` when the server handles public document
paths and serves assets from the site root.

## Desktop window sizes

The generated macOS and Windows hosts read the following optional section
of the app's Cargo.toml when you use `rnkit build`, `rnkit run` or `rnkit dev`.

```toml
[package.metadata.rnkit.window]
size = [840, 600]
min_size = [480, 360]
max_size = [1440, 960]
resizable = true
```

Each pair is the width and height of the content in logical units. The OS
adds the title bar and frame. Omit fields to use platform defaults. With
`resizable = false` the user cannot drag the window edges. Child windows
have independent settings through `open_window(...).size(w, h)`,
`.min_size(w, h)`, `.max_size(w, h)` and `.resizable(false)`. Use
`environment().size()` inside a reactive property to read the actual space.
