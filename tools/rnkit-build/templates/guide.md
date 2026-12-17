# __NAME__

__INTRO__
__HOST__
## Run it

```sh
rnkit dev __FIRST__
```

Leave it running, change `__ENTRY__` and save. The open app follows.

On a phone, run `rnkit dev ios` or `rnkit dev android` and pick a device.__TOOLS__

| Press | To |
| --- | --- |
| `r` | reload |
| `R` | restart |
| `d` | open DevTools |
| `q` | quit |

## Where things are

__PLACES__
- `Cargo.toml` holds the app's name, icon, images and permissions.
- `hosts/` has a small native project for each platform.
- `tests/ui.rs` drives the running app.
- `AGENTS.md` teaches AI assistants how to write this app, and `.mcp.json` lets them see it while `rnkit dev` runs.

## More commands

```sh
rnkit doctor               # show which tools are missing
rnkit target add android   # add a platform
cargo test                 # run the tests that need no screen
rnkit test __SCENARIO__ --target __FIRST__
rnkit build __FIRST__      # make a release build
```

## Learn more

- [Build your first app](https://rust-native-kit.github.io/rust-native-kit/start/first-app)
- [State, layout, lists and navigation](https://rust-native-kit.github.io/rust-native-kit/guide/state)
- [Permissions and app settings](https://rust-native-kit.github.io/rust-native-kit/guide/permissions)
