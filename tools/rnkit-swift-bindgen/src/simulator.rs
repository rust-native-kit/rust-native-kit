//! The simulator omits entire modules and individual declarations. Pin
//! those differences, including simulator-only APIs, instead of maintaining
//! a list of missing frameworks by hand.
use crate::{HEADER, index::Version};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

type Key<'a> = (&'a str, &'a str, &'a str);
type Entries<'a> = BTreeMap<Key<'a>, &'a str>;
const ABSENT: &str = "- absent in simulator";

fn entries<'a>(
    source: &'a str,
    os: &str,
    selected: Option<&BTreeSet<String>>,
) -> Result<(Version, Entries<'a>), String> {
    let mut lines = source.lines();
    if lines.next() != Some(HEADER) {
        return Err("invalid Swift table".into());
    }
    let header = lines
        .next()
        .ok_or("missing Swift target")?
        .split('\t')
        .collect::<Vec<_>>();
    if header.len() != 11
        || header[0] != os
        || header[1] != "platform"
        || header[3] != "swift"
        || header[2].is_empty()
    {
        return Err(format!("expected {os} table"));
    }
    let version = Version::parse(header[2])?;
    let mut rows = Entries::new();
    for row in lines {
        let mut parts = row.splitn(4, '\t');
        let Some(module) = parts.next() else {
            return Err("missing module".into());
        };
        if selected.is_some_and(|s| !s.contains(module)) {
            continue;
        }
        let (Some(kind), Some(usr), Some(tail)) = (parts.next(), parts.next(), parts.next()) else {
            return Err("incomplete Swift declaration".into());
        };
        if !usr.starts_with("s:")
            || tail.matches('\t').count() != 7
            || rows.insert((module, kind, usr), row).is_some()
        {
            return Err(format!("invalid Swift declaration {module}.{usr}"));
        }
    }
    Ok((version, rows))
}

/// The first three columns retain the same identity as the full SDK table.
/// A tombstone only removes an actual device row.
pub fn simulator_delta(device: &str, simulator: &str) -> Result<String, String> {
    let (version, device) = entries(device, "ios", None)?;
    let (sim_version, simulation) = entries(simulator, "ios-sim", None)?;
    if version != sim_version || device.is_empty() || simulation.is_empty() {
        return Err("need nonempty device and simulator tables from the same SDK".into());
    }
    let mut out = format!("{HEADER}\nios-sim\tplatform\t{version}\tswift\t\t\t\t\t\t\t\n");
    for key in device
        .keys()
        .chain(simulation.keys())
        .collect::<BTreeSet<_>>()
    {
        match (device.get(key), simulation.get(key)) {
            (Some(a), Some(b)) if a == b => (),
            (_, Some(row)) => {
                let _ = writeln!(out, "{row}");
            }
            (Some(_), None) => {
                let _ = writeln!(
                    out,
                    "{}\t{}\t{}\t{ABSENT}\t\t\t\t\t\t\t",
                    key.0, key.1, key.2
                );
            }
            _ => unreachable!(),
        }
    }
    Ok(out)
}

/// Materialize only the requested Cargo features.
pub fn simulator_table(
    device: &str,
    delta: &str,
    selected: &BTreeSet<String>,
) -> Result<String, String> {
    let (version, mut device) = entries(device, "ios", Some(selected))?;
    let (sim_version, delta) = entries(delta, "ios-sim", Some(selected))?;
    if version != sim_version {
        return Err("simulator delta belongs to another SDK".into());
    }
    for (key, row) in delta {
        if row.split('\t').nth(3) == Some(ABSENT) {
            if device.remove(&key).is_none() {
                return Err(format!("missing device declaration {}", key.2));
            }
        } else {
            device.insert(key, row);
        }
    }
    let mut out = format!("{HEADER}\nios-sim\tplatform\t{version}\tswift\t\t\t\t\t\t\t\n");
    for row in device.into_values() {
        let _ = writeln!(out, "{row}");
    }
    Ok(out)
}
