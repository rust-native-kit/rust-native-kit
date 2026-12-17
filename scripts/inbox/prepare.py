"""Create a disposable app that opens the conversation as its first screen."""
import argparse
import shutil
import subprocess
from pathlib import Path


def main():
    here = Path(__file__).resolve().parent
    counter = here.parents[1] / "examples/counter"
    chat = here.parents[1] / "tools/rnkit-build/templates/conversation"
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--cli", default="rnkit")
    parser.add_argument("--targets", default="macos,ios,android,web,windows")
    parser.add_argument("--registry", action="store_true")
    args = parser.parse_args()
    root = args.directory.absolute()
    if root.exists() or root.is_symlink():
        parser.error("Choose a new directory for this test fixture")
    command = [args.cli, "init", str(root), "--name", "rivernotes", "--targets", args.targets]
    if args.registry:
        command.append("--registry")
    subprocess.run(command, check=True)
    shutil.copyfile(chat / "src/screens/inbox.rs", root / "src/inbox.rs")
    shutil.copyfile(counter / "src/photo_source.rs", root / "src/photo_source.rs")
    (root / "src/lib.rs").write_text(
        "mod inbox;\nmod photo_source;\nuse photo_source::photo_urls;\npub use inbox::inbox as app;\n", encoding="utf-8"
    )
    shutil.copyfile(chat / "tests/ui.rs", root / "tests/ui.rs")
    main_dir = root / "hosts/android/src/main"
    if main_dir.exists():
        # Only this local test app can fetch HTTP images from 127.0.0.1.
        manifest = main_dir / "AndroidManifest.xml"
        xml = manifest.read_text(encoding="utf-8")
        if xml.count("<application ") != 1:
            raise ValueError("Expected a single Android application in the new host")
        manifest.write_text(xml.replace(
            "<application ",
            '<uses-permission android:name="android.permission.INTERNET" />\n'
            '    <application android:networkSecurityConfig="@xml/rnkit_local_images" '
        ), encoding="utf-8")
        resource = Path("res/xml/rnkit_local_images.xml")
        (main_dir / resource).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(counter / "hosts/android/src/debug" / resource, main_dir / resource)
    subprocess.run(["cargo", "generate-lockfile"], cwd=root, check=True)
    print(f"Conversation ready at {root}")


if __name__ == "__main__":
    main()
