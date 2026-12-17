# rnkit

The command line of [Rust Native Kit](https://github.com/rust-native-kit/rust-native-kit). It creates an app, runs it on your devices with hot reload, and builds it for iOS, Android, macOS, Windows and the web.

```sh
cargo install rnkit

rnkit init my-app
cd my-app
rnkit dev web      # or ios, android, macos, windows
```

Save a file while `rnkit dev` runs, and the open app shows the change.

| Command | What it does |
| --- | --- |
| `rnkit init my-app` | Create an app and choose its platforms |
| `rnkit doctor` | Show which platform tools are missing and offer to install them |
| `rnkit devices` | List phones, simulators and emulators |
| `rnkit dev ios` | Run the app and reload it after each save |
| `rnkit run android` | Build and open the app once |
| `rnkit build web` | Build the app for release |
| `rnkit test` | Run the tests of the app |
| `rnkit devtools` | Inspect the running app |
| `rnkit upgrade` | Update the CLI and the kit of an app |

Run `rnkit help` for the rest. The [quick start](https://rust-native-kit.github.io/rust-native-kit/start/quick-start) lists the tools that each platform needs.

## License

Licensed under either of [Apache License 2.0](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-APACHE) or [MIT](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-MIT), at your option.
