"""Build a link-capable app through the normal generated host entry points."""
import argparse
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]
SCHEME = "rnkit-routebook"


def create(cli, dest):
    subprocess.run([str(cli), "init", str(dest), "--name", "routebook",
                    "--targets", "macos,ios,android,windows,web"], check=True)
    manifest = dest / "Cargo.toml"
    text = manifest.read_text(encoding="utf-8")
    marker = "[package.metadata.rnkit.app]\n"
    assert text.count(marker) == 1
    manifest.write_text(text.replace(marker, marker + f'schemes = ["{SCHEME}"]\n'), encoding="utf-8")
    scenario = Path(__file__).with_name("ui.rs")
    (dest / "tests/ui.rs").write_text(scenario.read_text(encoding="utf-8"), encoding="utf-8")
    source = ROOT / "examples/counter/src/links.rs"
    (dest / "src/links.rs").write_text(source.read_text(encoding="utf-8"), encoding="utf-8")
    (dest / "src/lib.rs").write_text("""use rust_native::prelude::*;

mod links;

pub fn app() -> impl View {
    links::links(Box::new(|tabs| {
        tabs.bind_url("rnkit-routebook", "open");
        #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
        {
            use rust_native::web::{Address, History, bind_history};
            bind_history(tabs, History::Details, Address::Path).unwrap();
        }
    }))
}
""", encoding="utf-8")
    subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=dest, check=True)


if __name__ == "__main__":
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("cli", type=Path)
    args.add_argument("destination", type=Path)
    opts = args.parse_args()
    create(opts.cli.resolve(), opts.destination.resolve())
