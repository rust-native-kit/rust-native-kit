"""Create a standalone app to check native layout and list behavior."""
import argparse
from pathlib import Path
import shutil
import subprocess


LIST_CHECKS = {"edits": "list_edits", "offset": "list_offset", "scroll": "scroll_axes"}


def single_tab_test(tabs, screen):
    # A one-screen app has no tab bar. Run its shared checks immediately.
    checks = (tabs / "tests/steps" / f"{screen}.rs").read_text(encoding="utf-8")
    return checks + f"""
#[rnkit_test::ui]
fn {LIST_CHECKS[screen]}(app: &App) {{
    verify(app);
}}
"""


def main():
    src = Path(__file__).resolve().parent
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--targets", default="macos,ios,android,windows,web")
    parser.add_argument("--cli", default="rnkit")
    parser.add_argument("--screen", choices=("suite", "pages", "insets", *LIST_CHECKS),
                        default="suite", help="Open one screen or the complete four-tab reader")
    parser.add_argument("--registry", action="store_true")
    args = parser.parse_args()
    dest = args.directory.absolute()
    if dest.exists() or dest.is_symlink():
        parser.error("Choose an unused directory")
    command = [args.cli, "init", str(dest), "--name", "reading", "--targets", args.targets]
    if args.registry:
        command.append("--registry")

    if args.screen == "suite":
        command.extend(["--example", "list-tabs"])
    subprocess.run(command, check=True)
    if args.screen != "suite":
        if args.screen in LIST_CHECKS:
            samples = src.parents[1] / "tools/rnkit-build/templates/list-tabs"
            screen = samples / "src/screens" / f"{args.screen}.rs"
            test = single_tab_test(samples, args.screen)
        else:
            screen = src / f"{args.screen}.rs"
            test = (src / f"{args.screen}_ui.rs").read_text(encoding="utf-8")
        shutil.copyfile(screen, dest / "src/lib.rs")
        (dest / "tests/ui.rs").write_text(test, encoding="utf-8")
        with (dest / "Cargo.toml").open("a", encoding="utf-8") as manifest:
            manifest.write("\n[package.metadata.rnkit.window]\nsize = [440, 520]\n")
    subprocess.run(["cargo", "generate-lockfile"], cwd=dest, check=True)


if __name__ == "__main__":
    main()
