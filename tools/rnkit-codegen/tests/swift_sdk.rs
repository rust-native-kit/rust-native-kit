//! Regenerate Rust, Swift, Cargo features and the simulator differences
//! from the checked-in SDKs. Runs on non-Apple hosts without Xcode.
use rnkit_swift_bindgen::{Report, exceptions, manifest, scan, simulator_delta, simulator_table};
use std::{collections::BTreeSet, fs, path::Path};

fn read(name: &str) -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../platforms/apple/rnkit-swift-sdk")
            .join(name),
    )
    .unwrap()
}

fn compare(sdk: &str, expected: &str, actual: &str) {
    if expected != actual {
        let first = expected
            .lines()
            .zip(actual.lines())
            .position(|(a, b)| a != b)
            .unwrap_or_else(|| expected.lines().count().min(actual.lines().count()));
        panic!(
            "{sdk} changed at row {}. Refresh Swift SDK bindings",
            first + 1
        );
    }
}

fn verify(name: &str, table: &str, selected: &BTreeSet<String>) -> Report {
    let skip = exceptions(&read("exceptions.tsv"), name).unwrap();
    let report = scan(table, name, selected, &skip).unwrap();
    compare(name, table, &report.inventory);
    assert!(report.modules.contains_key("PencilKit"));
    let mut entries = 0;
    for (module, code) in &report.modules {
        assert!(code.calls > 0);
        assert_eq!(
            code.calls,
            code.rust.matches("pub unsafe fn ").count(),
            "{module}"
        );
        assert_eq!(code.calls, code.swift.matches("@c(").count(), "{module}");
        assert_eq!(code.calls, code.symbols.len(), "{module}");
        entries += code.calls;
    }
    println!(
        "{name} {} of {} declarations with Rust paths, {} features, {entries} exports",
        report.supported,
        report.declarations,
        report.modules.len()
    );
    report
}

#[test]
#[ignore = "regenerates all three Apple SDK catalogs"]
fn generated_swift_tables_match() {
    let selected = BTreeSet::from(["all".to_owned()]);
    let mac = verify("macos", &read("api-macos.tsv"), &selected);
    let ios = verify("ios", &read("api-ios.tsv"), &selected);
    let delta = read("simulator.tsv");
    let modules = [&ios.inventory, &delta]
        .into_iter()
        .flat_map(|table| table.lines().skip(2))
        .map(|line| line.split_once('\t').unwrap().0.to_owned())
        .collect();
    let simulation = simulator_table(&ios.inventory, &delta, &modules).unwrap();
    let sim = verify("ios-sim", &simulation, &selected);
    compare(
        "simulator.tsv",
        &delta,
        &simulator_delta(&ios.inventory, &simulation).unwrap(),
    );
    compare(
        "Cargo.toml",
        &read("Cargo.toml"),
        &manifest(&mac, &ios, &sim, &selected).unwrap(),
    );
}
