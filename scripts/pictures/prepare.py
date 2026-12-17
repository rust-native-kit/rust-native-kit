"""Make an offline app with two generated pictures and one unlisted file."""
import argparse
import json
from pathlib import Path
import runpy
import shutil
import subprocess


def main():
    src = Path(__file__).resolve().parent
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--targets", default="macos,ios,android,web,windows")
    parser.add_argument("--cli", default="rnkit")
    parser.add_argument("--registry", action="store_true")
    args = parser.parse_args()
    app = args.directory.absolute()
    if app.exists() or app.is_symlink():
        parser.error("Choose an unused folder")
    cmd = [args.cli, "init", str(app), "--name", "offlinepics", "--targets", args.targets]
    if args.registry:
        cmd.append("--registry")
    subprocess.run(cmd, check=True)
    picture = runpy.run_path(str(src.parents[1] / "examples/counter/photos.py"))["picture"]
    files = ["assets/표지/아침 하늘.png", "assets/evening.PNG", "assets/unlisted.png"]
    for index, path in enumerate(files):
        out = app / path
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_bytes(picture(index))
    cfg = app / "Cargo.toml"
    app_table = "[package.metadata.rnkit.app]\n"
    cfg.write_text(cfg.read_text(encoding="utf-8").replace(
        app_table, app_table + "images = " + json.dumps(files[:2], ensure_ascii=False) + "\n", 1
    ), encoding="utf-8")
    shutil.copyfile(src / "app.rs", app / "src/lib.rs")
    shutil.copyfile(src / "ui.rs", app / "tests/ui.rs")
    subprocess.run(["cargo", "generate-lockfile"], cwd=app, check=True)


if __name__ == "__main__":
    main()
