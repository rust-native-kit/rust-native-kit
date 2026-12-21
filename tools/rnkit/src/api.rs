use anyhow::Result;
use clap::Args;
use rnkit_api::{Catalog, Scope, Search};
use rnkit_build::Target;
use serde_json::Value;
use std::path::{Path, PathBuf};

pub(crate) fn lookup(catalog: &Catalog, search: Search<'_>, manifest: &Path) -> Result<Value> {
    let mut response = catalog.search(search)?;
    if let Some(lock) = rnkit_build::sdk_lock(manifest) {
        response["lock"] = lock;
    }
    Ok(response)
}

pub(crate) fn warn_lock(lock: &Value) {
    let version = env!("CARGO_PKG_VERSION");
    match lock["status"].as_str() {
        Some("mismatch") | Some("multiple") => eprintln!(
            "warning: Cargo.lock lists rust-native-kit {}. This CLI describes {version}. Verify the SDK version before using results.",
            lock["versions"]
        ),
        Some("unreadable") => {
            eprintln!("warning: Could not read Cargo.lock. This CLI describes {version}.")
        }
        _ => {}
    }
}

#[derive(Args)]
pub(crate) struct Api {
    /// A component, method, native declaration or Rust name.
    #[arg(required_unless_present = "summary")]
    query: Option<String>,
    /// Count native mappings and gaps per layer. Omit --target for all five.
    #[arg(long, conflicts_with_all = ["query", "common", "limit", "offset"])]
    summary: bool,
    /// Include the binding tables for this target.
    #[arg(long)]
    target: Option<Target>,
    /// Show only native SDK declarations.
    #[arg(long, conflicts_with = "common", requires = "target")]
    native: bool,
    /// Only search the Rust UI facade.
    #[arg(long)]
    common: bool,
    /// Apply the per-member Swift simulator changes for iOS.
    #[arg(long)]
    simulator: bool,
    #[arg(long, default_value_t = 12)]
    limit: usize,
    #[arg(long, default_value_t = 0)]
    offset: usize,
    /// Trusted SDK checkout containing platform inventories.
    #[arg(long)]
    kit_path: Option<PathBuf>,
    #[arg(long)]
    pub(crate) json: bool,
}

impl Api {
    pub(crate) fn execute(self, manifest: &Path) -> Result<()> {
        let catalog = self
            .kit_path
            .map(Catalog::at)
            .unwrap_or_else(Catalog::installed);
        if self.summary {
            let mut summary = catalog.summary(self.target.map(Target::name), self.simulator)?;
            if let Some(lock) = rnkit_build::sdk_lock(manifest) {
                summary["lock"] = lock;
            }
            if self.json {
                println!("{}", serde_json::to_string_pretty(&summary)?);
            } else {
                warn_lock(&summary["lock"]);
                print_summary(&summary);
            }
            return Ok(());
        }
        let query = self
            .query
            .as_deref()
            .expect("query required outside summary");
        let response = lookup(
            &catalog,
            Search {
                query,
                target: self.target.map(Target::name),
                scope: if self.native {
                    Scope::Native
                } else if self.common {
                    Scope::Common
                } else {
                    Scope::All
                },
                simulator: self.simulator,
                limit: self.limit,
                offset: self.offset,
            },
            manifest,
        )?;
        if self.json {
            println!("{}", serde_json::to_string_pretty(&response)?);
            return Ok(());
        }
        warn_lock(&response["lock"]);
        println!("{} matches for {}", response["total"], query);
        for row in response["results"].as_array().expect("API result list") {
            let field = |k: &str| row[k].as_str().unwrap_or_default();
            println!(
                "{}  [{} · {}]",
                field("name"),
                field("layer"),
                field("status")
            );
            if !field("signature").is_empty() {
                println!("  {}", field("signature"));
            }
            for key in ["summary", "usage", "guide"] {
                if !field(key).is_empty() {
                    println!("  {}", field(key));
                }
            }
            if let Some(line) = row["native"]["line"].as_u64() {
                println!(
                    "  adapter {}:{line}",
                    row["native"]["source"].as_str().unwrap_or_default()
                );
            }
            if let Some(conditions) = row["conditions"].as_array() {
                for c in conditions.iter().filter_map(|c| c.as_str()) {
                    println!("  {c}");
                }
            }
            if let Some(paths) = row["paths"].as_array() {
                for path in paths.iter().filter_map(|p| p.as_str()) {
                    println!("  {path}");
                }
            } else if !field("rust").is_empty() {
                println!("  {}", field("rust"));
            }
            if !field("reason").is_empty() {
                println!("  {}", field("reason"));
            }
            if let Some(features) = row["features"].as_array() {
                println!(
                    "  features {}",
                    features
                        .iter()
                        .filter_map(|v| v.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            }
            if !field("cfg").is_empty() {
                println!("  cfg {}", field("cfg"));
            }
            if !field("since").is_empty() {
                println!("  since {}", field("since"));
            }
            println!("  {}:{}", field("source"), row["line"]);
        }
        if let Some(hints) = response["suggestions"].as_array() {
            for row in hints {
                let field = |k: &str| row[k].as_str().unwrap_or_default();
                println!(
                    "Did you mean {}?  [{} · {}:{}]",
                    field("name"),
                    field("layer"),
                    field("source"),
                    row["line"]
                );
            }
        }
        if let Some(offset) = response["next"].as_u64() {
            println!("Continue with --offset {offset}");
        }
        if response["refine_query"] == true {
            println!("Narrow the query to see other matches.");
        }
        Ok(())
    }
}

fn print_summary(report: &Value) {
    let mask = if report["simulator"] == true {
        " (iOS simulator)"
    } else {
        ""
    };
    println!("Native SDK inventories{mask}. A mapped declaration has a Rust path.");
    println!("Layers can overlap. Runtime support is unverified.");
    println!(
        "{:<10} {:<19} {:>8} {:>8} {:>8} {:>8}   {:>13}",
        "Target", "Layer", "Rows", "Mapped", "Review", "Unbound", "Unbound calls"
    );
    for item in report["layers"].as_array().expect("SDK layers") {
        let rows = &item["rows"];
        println!(
            "{:<10} {:<19} {:>8} {:>8} {:>8} {:>8}   {:>13}",
            item["target"].as_str().unwrap(),
            item["layer"].as_str().unwrap(),
            rows["total"].as_u64().unwrap(),
            rows["mapped"].as_u64().unwrap(),
            rows["review"].as_u64().unwrap(),
            rows["unbound"].as_u64().unwrap(),
            if item["calls"]["total"] == 0 {
                "n/a".to_owned()
            } else {
                format!("{}/{}", item["calls"]["unbound"], item["calls"]["total"])
            }
        );
    }
    println!("Unbound calls include only explicit callable kinds. Use --json for the breakdown.");
    if report["layers"].as_array().unwrap().len() <= 3 {
        for item in report["layers"].as_array().unwrap() {
            for reason in item["unboundReasons"]
                .as_array()
                .unwrap()
                .iter()
                .take(3)
                .take_while(|r| r["calls"] != 0)
            {
                println!(
                    "  {} · {} calls · {}",
                    item["layer"].as_str().unwrap(),
                    reason["calls"],
                    reason["reason"].as_str().unwrap()
                );
            }
        }
    }
}
