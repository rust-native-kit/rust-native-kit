//! What Cargo.toml says about the app that runs: its identifier, version,
//! environment and variables.
//!
//! ```toml
//! [package.metadata.rnkit.app]
//! id = "com.example.notes"
//! build = 14
//!
//! [package.metadata.rnkit.vars]
//! SERVER_URL = "https://api.example.com"
//!
//! [package.metadata.rnkit.env.dev]
//! id_suffix = ".dev"
//! vars = { SERVER_URL = "http://127.0.0.1:8080" }
//! ```
//!
//! `rnkit dev --env dev` starts the app with the second table. A screen that
//! runs in the interpreter reads the values of the installed app.

/// One fact of the build. The build tool passes them to the compiler, and a
/// plain `cargo test` has none.
#[rnkit_macros::builtin]
fn fact(name: String) -> Option<String> {
    option_env!("RNKIT_APP")?
        .split('\u{1e}')
        .filter_map(|entry| entry.split_once('\u{1f}'))
        .find(|(key, _)| *key == name)
        .map(|(_, value)| value.to_owned())
}
fn known(name: &str) -> Option<String> {
    fact(name.to_owned()).filter(|value| !value.is_empty())
}

/// The identifier of the app on this platform, with the suffix of its
/// environment. None for an app that leaves `id` out of Cargo.toml.
pub fn id() -> Option<String> {
    known("id")
}
/// The `version` of the package.
pub fn version() -> String {
    known("version").unwrap_or_default()
}
/// The `build` of Cargo.toml, which counts the uploads to a store.
pub fn build() -> Option<u32> {
    known("build")?.parse().ok()
}
/// The environment that `--env` chose.
pub fn environment() -> Option<String> {
    known("env")
}
/// A value under `vars`. The environment replaces those of the app. Everyone
/// who has the app can read it, so it is no place for a secret.
pub fn var(name: &str) -> Option<String> {
    fact(format!("${name}"))
}
