//! Local API discovery. The common surface is generated from the kit
//! building this CLI. SDK inventories are read only when requested.
mod sdk;
mod suggest;
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    cell::OnceCell,
    collections::BTreeMap,
    path::{Path, PathBuf},
};
use suggest::Suggestions;

/// Prefer the SDK alongside a relocated CLI. Do not search the application's
/// current directory or use it as the source for a native SDK inventory.
pub fn sdk_root() -> Option<PathBuf> {
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|exe| installed_sdk(&exe))
    {
        return Some(dir);
    }
    let checkout = env!("RNKIT_API_CHECKOUT");
    if checkout.is_empty() {
        return None;
    }
    let checkout = PathBuf::from(checkout);
    checkout
        .join("crates/rust-native-kit/Cargo.toml")
        .is_file()
        .then_some(checkout)
}

fn installed_sdk(exe: &Path) -> Option<PathBuf> {
    let bin = exe.parent()?;
    if !bin.ends_with("bin") {
        return None;
    }
    let root = bin.parent()?;
    let stamp = root.join("rnkit-sdk.json");
    if std::fs::metadata(&stamp).ok()?.len() > 4096 {
        return None;
    }
    let info: Value = serde_json::from_slice(&std::fs::read(stamp).ok()?).ok()?;
    (info["schema"] == 1
        && info["version"] == env!("CARGO_PKG_VERSION")
        && root.join("crates/rust-native-kit/Cargo.toml").is_file())
    .then(|| root.to_path_buf())
}

pub const MAX_RESULTS: usize = 50;
pub const MAX_OFFSET: usize = 5000;
pub const TARGETS: [&str; 5] = ["android", "ios", "macos", "web", "windows"];
const COMMON: &str = include_str!(concat!(env!("OUT_DIR"), "/api.json"));

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Scope {
    #[default]
    All,
    Common,
    Native,
}

#[derive(Debug, Clone, Copy)]
pub struct Search<'a> {
    pub query: &'a str,
    pub target: Option<&'a str>,
    pub scope: Scope,
    pub simulator: bool,
    pub limit: usize,
    pub offset: usize,
}

impl<'a> Search<'a> {
    pub fn new(query: &'a str, target: Option<&'a str>) -> Self {
        Self {
            query,
            target,
            scope: Scope::All,
            simulator: false,
            limit: 12,
            offset: 0,
        }
    }
    pub fn validate(self) -> Result<()> {
        ensure!(
            self.target.is_none_or(|t| TARGETS.contains(&t)),
            "unknown target"
        );
        ensure!(
            self.scope != Scope::Native || self.target.is_some(),
            "native search needs a target"
        );
        ensure!(
            !self.simulator || (self.target == Some("ios") && self.scope != Scope::Common),
            "simulator search requires iOS SDK results"
        );
        ensure!(
            (1..=MAX_RESULTS).contains(&self.limit) && self.offset <= MAX_OFFSET,
            "limit must be 1..={MAX_RESULTS} and offset 0..={MAX_OFFSET}"
        );
        ensure!(
            self.query.len() <= 160
                && !self.query.chars().any(char::is_control)
                && !normalize(self.query).is_empty(),
            "enter an API name, up to 160 bytes"
        );
        Ok(())
    }
}

pub struct Catalog {
    root: Option<PathBuf>,
    common: OnceCell<Vec<Value>>,
}

impl Catalog {
    /// Resolve file names only from the trusted CLI installation. Search
    /// strings and application input never choose paths to read.
    pub fn installed() -> Self {
        Self::load(sdk_root())
    }
    pub fn at(root: PathBuf) -> Self {
        Self::load(Some(root))
    }
    fn load(root: Option<PathBuf>) -> Self {
        Self {
            root,
            common: OnceCell::new(),
        }
    }
    /// Count searchable native declarations. Layers can overlap. A mapping
    /// records a Rust path, with no claim that a given OS can run the call.
    pub fn summary(&self, target: Option<&str>, simulator: bool) -> Result<Value> {
        ensure!(
            target.is_none_or(|t| TARGETS.contains(&t)),
            "unknown target"
        );
        ensure!(
            !simulator || target == Some("ios"),
            "simulator summary requires --target ios"
        );
        let root = self
            .root
            .as_deref()
            .context("native API tables require an SDK. Specify --kit-path")?;
        let mut layers = Vec::new();
        for name in TARGETS {
            if target.is_none_or(|t| t == name) {
                sdk::summary::collect(root, name, simulator, &mut layers)?;
            }
        }
        Ok(json!({
            "schema":1,"version":env!("CARGO_PKG_VERSION"),"simulator":simulator,
            "runtime":"unverified","layers":layers,
        }))
    }

    pub fn search(&self, search: Search<'_>) -> Result<Value> {
        search.validate()?;
        let mut results = Results::new(search);
        let query = normalize(search.query);
        if search.scope != Scope::Native {
            for entry in self.entries(search.target) {
                let name = entry["name"].as_str().unwrap();
                let short = name.rsplit("::").next().unwrap();
                let full = normalize(name);
                let score = if full == query || normalize(entry["path"].as_str().unwrap()) == query
                {
                    if name == search.query { 0 } else { 1 }
                } else if normalize(short) == query {
                    3
                } else if full.starts_with(&query) {
                    8
                } else if full.contains(&query) {
                    18
                } else {
                    continue;
                };
                results.push(score, || common_result(entry, search.target));
            }
        }
        let mut tables = Vec::new();
        if search.scope != Scope::Common
            && let Some(target) = search.target
        {
            sdk::search(
                self.root.as_deref().context(
                    "native API tables require an SDK. Specify --kit-path or use --common",
                )?,
                search,
                target,
                &query,
                &mut results,
                &mut tables,
            )?;
        }
        let mut response = results.finish(search, tables);
        if search.offset == 0
            && response["total"] == 0
            && let Some(mut hints) = Suggestions::new(search.query, search.limit)
        {
            if search.scope != Scope::Native {
                for entry in self.entries(search.target) {
                    let name = entry["name"].as_str().unwrap();
                    let (owner, field) = name.rsplit_once("::").unwrap_or(("", name));
                    hints.offer(owner, field, true, || common_result(entry, search.target));
                }
            }
            if search.scope != Scope::Common
                && let Some(target) = search.target
                && let Some(root) = &self.root
            {
                sdk::suggest(root, search, target, &mut hints)?;
            }
            let list = hints.finish();
            if !list.is_empty() {
                response["suggestions"] = Value::Array(list);
            }
        }
        Ok(response)
    }

    fn entries<'a>(&'a self, target: Option<&'a str>) -> impl Iterator<Item = &'a Value> {
        self.common
            .get_or_init(|| serde_json::from_str(COMMON).expect("built-in API list"))
            .iter()
            .filter(move |entry| {
                if target == Some("web")
                    && entry["conditions"].as_array().is_some_and(|conditions| {
                        conditions
                            .iter()
                            .any(|cfg| cfg == r#"#[cfg(not(target_family = "wasm"))]"#)
                    })
                {
                    return false;
                }
                let src = entry["source"].as_str().unwrap();
                if src.starts_with("crates/rnkit-task/src/")
                    && let Some(platform) = target
                {
                    let web = platform == "web";
                    return !((web && src.ends_with("native.rs"))
                        || (!web && src.ends_with("browser.rs")));
                }
                true
            })
    }
}

fn common_result(entry: &Value, target: Option<&str>) -> Value {
    let mut result = entry.clone();
    result["layer"] = json!("common");
    result["status"] = json!("public");
    if let Some(platform) = target
        && let Some(control) = result.get("native").and_then(|n| n.get(platform)).cloned()
    {
        result["native"] = control;
    }
    result
}

fn normalize(value: &str) -> String {
    value
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

// Keep only one requested prefix even when a short query matches tens
// of thousands of names. The input and tie order are deterministic.
struct Results {
    capacity: usize,
    total: usize,
    entries: BTreeMap<(u8, usize), Value>,
}
impl Results {
    fn new(s: Search<'_>) -> Self {
        Self {
            capacity: s.offset + s.limit,
            total: 0,
            entries: BTreeMap::new(),
        }
    }
    fn push(&mut self, score: u8, build: impl FnOnce() -> Value) {
        let key = (score, self.total);
        self.total += 1;
        if self.entries.len() == self.capacity {
            if self
                .entries
                .last_key_value()
                .is_some_and(|(k, _)| *k <= key)
            {
                return;
            }
            self.entries.pop_last();
        }
        self.entries.insert(key, build());
    }
    fn finish(self, search: Search<'_>, tables: Vec<Value>) -> Value {
        let next = search.limit + search.offset;
        let more = self.total > next;
        let page = self
            .entries
            .into_values()
            .skip(search.offset)
            .collect::<Vec<_>>();
        json!({
            "schema":1,"version":env!("CARGO_PKG_VERSION"),"query":search.query,
            "target":search.target,"simulator":search.simulator,
            "offset":search.offset,"total":self.total,
            "next":(more&&next<=MAX_OFFSET).then_some(next),
            "refine_query":more&&next>MAX_OFFSET,"catalogs":tables,
            "results":page
        })
    }
}

#[cfg(test)]
mod tests;
