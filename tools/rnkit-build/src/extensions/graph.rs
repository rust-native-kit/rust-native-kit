//! Match Cargo's filtered dependency graph to artifacts of the actual target.
//! Only normal edges reachable from the selected host participate. Metadata
//! features alone can include dev-only activations which the compiler omits.
use super::Plan;
use crate::Target;
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

#[derive(Deserialize)]
pub(crate) struct Graph {
    packages: Vec<Package>,
    resolve: Resolution,
}
#[derive(Deserialize)]
struct Package {
    id: String,
    name: String,
    version: String,
    manifest_path: PathBuf,
    source: Option<String>,
    metadata: Value,
}
#[derive(Deserialize)]
struct Resolution {
    root: String,
    nodes: Vec<Node>,
}
#[derive(Deserialize)]
struct Node {
    id: String,
    deps: Vec<Edge>,
}
#[derive(Deserialize)]
struct Edge {
    name: String,
    pkg: String,
    dep_kinds: Vec<Kind>,
}
#[derive(Deserialize)]
struct Kind {
    kind: Option<String>,
}

pub(crate) struct Built {
    features: BTreeMap<String, BTreeSet<String>>,
    host: Option<PathBuf>,
}
impl Built {
    // Always pass --target, even if it matches the build machine. Cargo
    // then separates build script and proc-macro artifacts by directory.
    pub(crate) fn read(
        messages: &[u8],
        triple: &str,
        root: &str,
        extension: Option<&str>,
    ) -> Result<Self> {
        let mut features = BTreeMap::new();
        let mut host = None;
        let mut finished = false;
        for line in messages.split(|c| *c == b'\n').filter(|l| !l.is_empty()) {
            let Ok(item) = serde_json::from_slice::<Value>(line) else {
                continue;
            };
            match item["reason"].as_str() {
                Some("build-finished") => {
                    finished = item["success"] == true;
                    continue;
                }
                Some("compiler-artifact") => (),
                _ => continue,
            }
            let id = item["package_id"]
                .as_str()
                .context("missing artifact package_id")?;
            if item["profile"]["test"] == true
                || !item["target"]["kind"].as_array().is_some_and(|kinds| {
                    kinds.iter().any(|kind| {
                        matches!(
                            kind.as_str(),
                            Some("lib" | "rlib" | "dylib" | "cdylib" | "staticlib" | "bin")
                        )
                    })
                })
            {
                continue;
            }
            let files = item["filenames"]
                .as_array()
                .context("missing artifact filenames")?;
            let targets = files
                .iter()
                .filter_map(Value::as_str)
                .filter(|file| {
                    profile_folder(Path::new(file))
                        .and_then(Path::parent)
                        .is_some_and(|p| p.ends_with(triple))
                })
                .collect::<Vec<_>>();
            if targets.is_empty() {
                continue;
            }
            if id != root
                && item["target"]["kind"]
                    .as_array()
                    .is_some_and(|k| k.iter().all(|v| v == "bin"))
            {
                continue;
            }
            let set: BTreeSet<String> = serde_json::from_value(item["features"].clone())?;
            if let Some(prior) = features.insert(id.to_owned(), set.clone()) {
                ensure!(
                    prior == set,
                    "ambiguous target features for {id} on {triple}"
                );
            }
            if id == root {
                let file = match extension {
                    None => item["executable"].as_str(),
                    Some(ext) => targets
                        .iter()
                        .copied()
                        .find(|p| Path::new(p).extension().is_some_and(|s| s == ext)),
                };
                if let Some(file) = file {
                    host = Some(PathBuf::from(file));
                }
            }
        }
        ensure!(
            finished && features.contains_key(root),
            "Cargo did not report the selected host {root} for {triple}"
        );
        Ok(Self { features, host })
    }
    pub(crate) fn host(self) -> Result<PathBuf> {
        self.host
            .context("Cargo did not produce the expected native host artifact")
    }
}
/// The `<triple>/<profile>` folder of an artifact, also with a custom
/// CARGO_TARGET_DIR. Cargo keeps a library in `deps`, or from 1.100 on in
/// `build/<package>/<hash>/out`.
fn profile_folder(file: &Path) -> Option<&Path> {
    let folder = file.parent()?;
    if folder.ends_with("deps") {
        return folder.parent();
    }
    match folder.ancestors().nth(3) {
        Some(build) if folder.ends_with("out") && build.ends_with("build") => build.parent(),
        _ => Some(folder),
    }
}

// Match SDK package identities, not dependency aliases. Protocol crates
// only provide data types and are safe to use without a developer host.
fn development_package(name: &str) -> bool {
    matches!(
        name,
        "rnkit-dev" | "rnkit-live" | "rnkit-inspect" | "rnkit-test" | "rnkit-ui-test"
    )
}

impl Graph {
    pub(crate) fn may_link_tools(&self) -> bool {
        self.packages.iter().any(|p| development_package(&p.name))
    }
    pub(crate) fn require_release(&self, built: &Built) -> Result<()> {
        // Metadata can also include a dev-only or build-time edge. Only
        // inspect artifacts Cargo selected for this very target/profile.
        for p in &self.packages {
            if development_package(&p.name) && built.features.contains_key(&p.id) {
                return Err(crate::DevelopmentDependency(p.name.clone()).into());
            }
        }
        Ok(())
    }
    pub(crate) fn parse(data: &[u8], host_manifest: &Path) -> Result<Self> {
        let graph: Self = serde_json::from_slice(data).context("reading cargo metadata")?;
        let root = graph
            .packages
            .iter()
            .find(|p| p.id == graph.resolve.root)
            .context("missing host package")?;
        ensure!(
            root.manifest_path.canonicalize()? == host_manifest.canonicalize()?,
            "unexpected Cargo root {}",
            root.manifest_path.display()
        );
        Ok(graph)
    }
    pub(crate) fn manifests(&self) -> impl Iterator<Item = &Path> {
        self.packages.iter().map(|p| p.manifest_path.as_path())
    }
    pub(crate) fn root(&self) -> &str {
        &self.resolve.root
    }
    // Follow the package selected for each direct, normal dependency. Names
    // of Rust imports can be aliases and several SDK versions can coexist.
    pub(super) fn package_directory(&self, route: &[&str]) -> Result<&Path> {
        let mut id = self.root();
        for name in route {
            let node = self
                .resolve
                .nodes
                .iter()
                .find(|n| n.id == id)
                .with_context(|| format!("missing Cargo resolution node for {id}"))?;
            let mut packages = self.packages.iter().filter(|p| {
                p.name == *name
                    && node
                        .deps
                        .iter()
                        .any(|d| d.pkg == p.id && d.dep_kinds.iter().any(|k| k.kind.is_none()))
            });
            let package = packages
                .next()
                .with_context(|| format!("missing {name} dependency of {id}"))?;
            ensure!(
                packages.next().is_none(),
                "ambiguous {name} dependency of {id}"
            );
            id = &package.id;
        }
        self.packages
            .iter()
            .find(|p| p.id == id)
            .and_then(|p| p.manifest_path.parent())
            .context("missing adapter package directory")
    }
    /// The host and its normal dependencies, however far away.
    fn reachable(&self) -> BTreeSet<&str> {
        let nodes: BTreeMap<_, _> = self
            .resolve
            .nodes
            .iter()
            .map(|node| (node.id.as_str(), node))
            .collect();
        let mut stack = vec![self.root()];
        let mut visited = BTreeSet::new();
        while let Some(id) = stack.pop() {
            if !visited.insert(id) {
                continue;
            }
            if let Some(node) = nodes.get(id) {
                stack.extend(
                    node.deps
                        .iter()
                        .filter(|dep| dep.dep_kinds.iter().any(|kind| kind.kind.is_none()))
                        .map(|dep| dep.pkg.as_str()),
                );
            }
        }
        visited
    }
    /// Whether the host links a package of this name.
    pub(crate) fn links(&self, name: &str) -> bool {
        let linked = self.reachable();
        self.packages
            .iter()
            .any(|p| p.name == name && linked.contains(p.id.as_str()))
    }
    /// Images of library packages reachable through normal dependencies,
    /// declared under `[package.metadata.rnkit] images`.
    pub(crate) fn images(&self, app: &crate::images::Images) -> Result<crate::images::Images> {
        let mut images = app.clone();
        let visited = self.reachable();
        for package in self
            .packages
            .iter()
            .filter(|p| visited.contains(p.id.as_str()))
        {
            let list = &package.metadata["rnkit"]["images"];
            if list.is_null() {
                continue;
            }
            let paths: Vec<String> = serde_json::from_value(list.clone()).with_context(|| {
                format!(
                    "{} [package.metadata.rnkit] images must be a list of paths",
                    package.manifest_path.display()
                )
            })?;
            let dir = package
                .manifest_path
                .parent()
                .context("missing package directory")?;
            images.package(&package.name, dir, &paths)?;
        }
        for package in self
            .packages
            .iter()
            .filter(|p| visited.contains(p.id.as_str()))
        {
            let list = &package.metadata["rnkit"]["fonts"];
            if list.is_null() {
                continue;
            }
            let paths: Vec<String> = serde_json::from_value(list.clone()).with_context(|| {
                format!(
                    "{} [package.metadata.rnkit] fonts must be a list of paths",
                    package.manifest_path.display()
                )
            })?;
            let dir = package
                .manifest_path
                .parent()
                .context("missing package directory")?;
            for path in &paths {
                images
                    .fonts
                    .add(dir, path, &format!("package {}", package.name))?;
            }
        }
        Ok(images)
    }
    pub(crate) fn candidates(&self) -> bool {
        self.packages
            .iter()
            .any(|p| !p.metadata["rnkit"]["extension"].is_null())
    }
    pub(crate) fn plan(&self, target: Target, built: &Built) -> Result<Plan> {
        let nodes: BTreeMap<_, _> = self
            .resolve
            .nodes
            .iter()
            .map(|node| (node.id.as_str(), node))
            .collect();
        let packages: BTreeMap<_, _> = self.packages.iter().map(|p| (p.id.as_str(), p)).collect();
        let mut plan = Plan::new(target);
        let mut stack = vec![(self.root(), String::new(), false)];
        let mut visited = BTreeSet::new();
        while let Some((id, route, expanded)) = stack.pop() {
            let Some(features) = built.features.get(id) else {
                continue;
            };
            let package = packages
                .get(id)
                .context("missing metadata for built package")?;
            if expanded {
                let spec = &package.metadata["rnkit"]["extension"];
                if !spec.is_null() {
                    for extension in super::packages(spec).with_context(|| {
                        format!(
                            "{} [package.metadata.rnkit.extension] via {route}",
                            package.manifest_path.display()
                        )
                    })? {
                        plan.add(
                            extension,
                            package
                                .manifest_path
                                .parent()
                                .context("missing package directory")?,
                            features,
                            &route,
                            package.source.is_none(),
                        )
                        .with_context(|| {
                            format!("package {} via {route}", package.manifest_path.display())
                        })?;
                    }
                }
                continue;
            }
            if !visited.insert(id) {
                continue;
            }
            let label = format!("{}@{}", package.name, package.version);
            let route = if route.is_empty() {
                label
            } else {
                format!("{route}{label}")
            };
            stack.push((id, route.clone(), true));
            let node = nodes.get(id).context("missing Cargo resolution node")?;
            let mut deps = node
                .deps
                .iter()
                .filter(|dep| dep.dep_kinds.iter().any(|kind| kind.kind.is_none()))
                .collect::<Vec<_>>();
            deps.sort_by_key(|dep| (&dep.name, &dep.pkg));
            for dep in deps.into_iter().rev() {
                stack.push((&dep.pkg, format!("{route} → {}=", dep.name), false));
            }
        }
        plan.validate()?;
        Ok(plan)
    }
}
