# Command line

| Command | What it does |
| --- | --- |
| `rnkit init my-app` | Creates an app |
| `rnkit doctor` | Shows what each platform needs and offers to install it |
| `rnkit devices` | Lists phones, simulators and emulators |
| `rnkit dev ios` | Runs the app and reloads it when you save. See the [keys](../start/run.md#keys-while-rnkit-dev-runs) |
| `rnkit run ios` | Runs the app once |
| `rnkit build ios` | Builds a release |
| `rnkit build ios --ios-device --signed` | Builds and signs for a store. See [Release an app](../start/release-app.md) |
| `rnkit doctor ios --release` | Checks what a store asks for |
| `rnkit dev ios --env dev` | Uses an [environment](../start/settings.md#environments). Works with every command |
| `rnkit test` | Runs tests |
| `rnkit devtools` | Opens [DevTools](../devtools.md) for the running app |
| `rnkit look` | Lists what the running app shows. `--picture screen.jpg` saves a picture |
| `rnkit press "Save"` | Presses a button of the running app and tells what changed |
| `rnkit logs` | Shows what the running app printed |
| `rnkit ai` | Prepares the app for [AI assistants](../start/ai.md) |
| `rnkit target add web` | Adds a platform to an app |
| `rnkit upgrade` | Updates the CLI, the app, the crates of its repository and its native projects together. Use `--check` to see what is behind. See [Upgrade to 0.4](../start/upgrade). |
| `rnkit clean` | Shows what build output takes up, then deletes it after a question |

Add `--help` to any command for its options.

## For editors, scripts and CI

Search the API and read project information from an editor, a script or CI.

```sh
rnkit api button --target ios --common
rnkit api 'GridItems::columns' --json
rnkit api 'PKDrawing.init(data:)' --target ios --native --simulator
rnkit api 'MaterialButton.setChecked' --target android --json
rnkit api 'Button.Flyout' --target windows --native
rnkit api 'WebTransport::new_with_options' --target web
rnkit api --summary
rnkit api --summary --target ios --simulator --json
```

Use `rnkit api --summary` to audit the native catalogs. A target-specific report shows the leading reasons for missing Rust paths. JSON includes `byKind`, `unboundReasons` with an example source line, and a separate `calls` count for methods, constructors, functions, setters, indexed or named access, operators and subscripts. Types, general properties, fields and inheritance rules remain in `rows`. For example, a final class can still have a public constructor even when subclassing is unavailable. A mapping identifies a Rust path. Run a target build and exercise your call to verify it on the chosen OS. Layers overlap, especially Swift and Apple headers or web members and their overloads. Keep their totals separate.

The CLI builds its common index from the public Rust facade. A result can include a Rust signature, conditional compilation settings, matching examples, and the line where the selected host creates a control. For overloaded names, check the owner and declaration. The example links locate the spelling in the examples and do not resolve receiver types.

Native lookup reads the checked-in tables for one target. If the checkout used to build the CLI has moved, point `--kit-path` at a trusted kit checkout. The `--simulator` switch applies the iOS Swift delta. A mapped declaration has a binding in the table. A review result has a candidate that needs an overload check. An unbound declaration carries the generator's reason. Runtime availability still depends on the device, OS and enabled features. The JSON result keeps that status separate. Use `--limit` and the returned `next` offset to page through a search.

When an RNKit app is selected, check `lock.status` in `rnkit api --json` and `rnkit context --json`. A different or ambiguous locked version also produces a warning in the terminal. The CLI describes its own version of the common API. A matching version string cannot identify differences between local checkouts.

A first-page search with no results can return up to three spelling suggestions with source locations. Try `rnkit api Button.on_perss` and then look up `Button::on_press`. Suggestions leave the match count at zero. Native spelling hints use a selective prefix and only include mapped candidates.

## Discover networking calls

```sh
rnkit api ApiRequest::json --common --json
rnkit api GrpcClient::client --target web --common
rnkit api SocketConnection::messages --common
rnkit api QueryCache::query --common
rnkit inspect --target web network --json
```

Networking results include `features`, a link to the `guide`, and the
signature and conditions. Common entry points also include a `usage`
expression. Check the current app's Cargo manifest before using an
optional API. [Network inspection](../devtools.md#network) reads the
debug host's metadata. No profiler session is required.

## Query a project from an editor or CI

```sh
rnkit context --target ios --json
rnkit doctor --json
rnkit doctor --target android --tools --json
rnkit check --target web --locked --json
rnkit build --target web --release --locked --json
rnkit test --locked --filter changing_pages --json
```

- `context` lists the configured targets, the selected host paths, and versions of `rust-native-kit` found in Cargo.lock. Multiple versions are reported together. The scan reads app metadata and file names, skips symbolic links and build output, and bounds the listing at 128 files. It never compiles code. Check `truncated` and the lock's `source` before relying on the results.
- `doctor` validates project settings and reports the tools of each target. Every entry in `checks` has a `name`, a `suggestion` and `required`. `buildsHere` is false for a platform that needs another operating system, and such a platform does not fail the report unless you select it. Add `--tools` to fail on missing tools, or `--install` to install them without a question. Use `--target ios --ios-device` for the device SDK. Tool presence alone cannot establish compiler compatibility or signing readiness.
- On a failed type check, `check --json` can report up to 32 compiler codes, relative source locations and explanation links. The ordinary command shows the compiler's full diagnostic.
- `build --json` reports the target, Rust triple, stage, elapsed time and relative artifact path. Both `check --release` and `build --release` reject active RNKit development dependencies, including indirect ones. Builds that write the same platform host run sequentially.
- `test --json` reports counts for the standard Rust test harness and a separate host build result. Custom harness counts may be unavailable. A filter matching zero standard tests fails with `NO_MATCHING_TESTS`.

These JSON commands emit a single result to stdout. Check the process exit status. Build tools may print progress or diagnostics to stderr.
