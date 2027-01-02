# Commands

All begin with `rnkit game`. Inside a project folder they use that project, otherwise pass `--project PATH`. Add `--help` for all options.

| Command | What it does |
| --- | --- |
| `init NAME` | Makes a project. `--dimension 3d`, `--player`, `--touch`, `--tiles`, `--landscape`, `--multiplayer`, `--hz 120` |
| `add` | Adds the engine to an app |
| `run` | Plays the saved scene. `--pair` opens two players and a server. |
| `studio` | Opens the editor. `--with-game` includes your Rust code, `--check` checks the scene without a window. |
| `level NAME` | Adds a scene. `--from main` copies one, no name lists all. |
| `test` | Runs the tests. `--input-script FILE` plays recorded input. |
| `doctor` | Finds what is missing or wrong. `--target android`, `--json` |
| `build` | Makes an app. `--target macos`, `windows`, `ios`, `ios-sim`, `android` |
| `profile` | Measures pictures |
| `report` | Shows and compares measurements |
| `server` | Starts the server of a multiplayer project |
| `sync` | Updates `Cargo.lock` after a change in `Cargo.toml` |
| `import` | Reads a map of Tiled or LDtk |
| `tiles` | Writes a large tile layer as a file that is read in pieces |

## The tools

The editor and the packager are programs of their own. The first command that needs one installs it from crates.io into `~/.rnkit/tools`. Each version of `rnkit` has its own, so an old project keeps working. Set `RNKIT_HOME` to keep them elsewhere.

## Update

```sh
cargo install rnkit --locked
```

Then change the version of `rnkit-game` in `Cargo.toml` to the same number, and run `rnkit game sync` and `rnkit game test`.
