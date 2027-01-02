"""Run instrumented mobile builds without patching the user's game.

The parent rnkit command keeps the trace and validates it even when the
source copy is gone. Only the dedicated diagnostic application is launched.
"""
import argparse
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import time

SDK = Path(__file__).resolve().parents[1]
KIT = SDK.parents[1]
APP = "dev.rnkit.gameqa"


def stage(root, platform):
    """Copy only SDK inputs. Keep dependency paths pointing at the real kit."""
    dest = root / "game"
    dest.mkdir()
    shutil.copy2(KIT / "rust-toolchain.toml", dest)
    for name in ("Cargo.toml", "Cargo.lock"):
        shutil.copy2(SDK / name, dest / name)
    (dest / "diagnostics").mkdir()
    shutil.copy2(SDK / "diagnostics" / f"{platform}_probe.rs", dest / "diagnostics")
    for name in ("gallery", "rules", "mobile", "apple", "android"):
        shutil.copytree(SDK / name, dest / name, ignore=shutil.ignore_patterns(
            "target", "build", ".gradle", ".kotlin", "__pycache__", ".DS_Store",
            "local.properties", "*.keystore", "*.jks", "captures", ".env", ".env.*",
            "key.properties", "keystore.properties",
        ))
    for manifest in dest.rglob("Cargo.toml"):
        original = (SDK / manifest.relative_to(dest)).parent

        def resolve(match):
            actual = (original / match[1]).resolve()
            if actual.is_relative_to(SDK):
                return match[0]
            return "path = " + json.dumps(actual.as_posix(), ensure_ascii=False)

        text = manifest.read_text(encoding="utf-8")
        manifest.write_text(re.sub(r'path\s*=\s*"([^"]+)"', resolve, text), encoding="utf-8")

    if platform == "android":
        # Instrument a private copy of the real backend. Resolve its workspace
        # dependencies from the kit, without modifying the published package.
        backend = KIT / "platforms/android/rnkit-game-android"
        shutil.copytree(backend / "src", dest / "android/src")
        source = (backend / "Cargo.toml").read_text(encoding="utf-8")
        root_manifest = (KIT / "Cargo.toml").read_text(encoding="utf-8")
        workspace = root_manifest.split("[workspace.dependencies]", 1)[1].split("\n[", 1)[0]
        deps = []
        for dep in re.findall(r"^([\w-]+) = \{ workspace = true", source, re.M):
            line = next(line for line in workspace.splitlines() if line.startswith(dep + " = "))
            line = re.sub(r'path = "([^"]+)"',
                          lambda m: "path = " + json.dumps((KIT / m[1]).as_posix()), line)
            deps.append(line)
        with (dest / "Cargo.toml").open("a", encoding="utf-8") as out:
            out.write("\n[workspace.dependencies]\n" + "\n".join(deps) + "\n")
        probe = ('[package]\nname = "rnkit-game-android-probe"\nversion = "0.0.0"\n'
                 'edition = "2024"\npublish = false\n\n[target.' + source.split("[target.", 1)[1])
        (dest / "android/Cargo.toml").write_text(probe, encoding="utf-8")
        demo = dest / "android/demo/Cargo.toml"
        demo.write_text(re.sub(r"^rnkit-game = .*",
                               'rnkit-game-android = { path = "..", package = "rnkit-game-android-probe" }',
                               demo.read_text(), flags=re.M))
        main = dest / "android/demo/src/lib.rs"
        main.write_text(main.read_text().replace("rnkit_game::android::", "rnkit_game_android::"))

    # Do not let git discover an enclosing checkout when applying this patch.
    env = dict(os.environ, GIT_CEILING_DIRECTORIES=str(root.parent))
    for key in ("GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"):
        env.pop(key, None)
    patch = SDK / "diagnostics" / f"{platform}.patch"
    subprocess.run(["git", "apply", str(patch)], cwd=root, env=env, check=True)
    return dest


def run_android(game, args, env):
    serial = args.emulator
    adb = [os.environ.get("ADB", "adb"), "-s", serial]

    def read(*command):
        return subprocess.check_output([*adb, *command], text=True, timeout=20).strip()

    def run(*command):
        subprocess.run([*adb, *command], timeout=120, check=True)

    if read("get-state") != "device":
        raise RuntimeError(f"Start the emulator first: {serial}")
    if "arm64-v8a" not in read("shell", "getprop", "ro.product.cpu.abilist").split(","):
        raise RuntimeError("The game host currently needs arm64-v8a")
    app = game / "android/demo"
    if APP not in (app / "Cargo.toml").read_text():
        raise RuntimeError("The diagnostic package ID was not applied")
    # RNKit checks for an app lockfile. Cargo uses the enclosing SDK lockfile.
    # Only the staged workspace has the private probe crate.
    subprocess.run(["cargo", "metadata", "--offline", "--format-version", "1",
                    "--filter-platform", "aarch64-linux-android"], cwd=game, env=env,
                   stdout=subprocess.DEVNULL, check=True)
    shutil.copy2(game / "Cargo.lock", app / "Cargo.lock")
    cache = SDK / "target/lifetime-build/android"
    cache.mkdir(parents=True, exist_ok=True)
    try:
        (app / "target").symlink_to(cache, target_is_directory=True)
    except OSError:
        # Unprivileged Windows builds may lack permission to make a symlink.
        print("Using a temporary Android build cache", flush=True)
    # run-as requires a debuggable Android package. Optimize the Rust code
    # without enabling signing or changing the user's dev profile.
    env.update(CARGO_PROFILE_DEV_OPT_LEVEL="2", CARGO_PROFILE_DEV_DEBUG="0",
               CARGO_PROFILE_DEV_INCREMENTAL="false")
    subprocess.run([args.rnkit, "--manifest-path", app / "Cargo.toml", "build",
                    "android", "--debug", "--locked"], check=True, cwd=game, env=env)
    apk = app / "target/rnkit/android/debug/App.apk"
    run("install", "--no-incremental", "-r", apk)
    run("shell", "am", "force-stop", APP)
    run("shell", "am", "start", "-W", "-n", APP + "/dev.rnkit.app_rnkit_game_host.MainActivity")
    try:
        # Wait for an attached RNKit activity before sending UI input.
        deadline = time.monotonic() + 60
        while APP + "/" not in read("shell", "dumpsys", "window", "displays"):
            if time.monotonic() >= deadline:
                raise RuntimeError("Diagnostic activity did not appear")
            time.sleep(0.2)
        subprocess.run([sys.executable, "-B", SDK / "android/stress.py", "--serial", serial,
                        "--mode", "lifetime", "--cycles", str(args.cycles),
                        "--out", args.out / "android"], check=True)
        shutil.copy2(args.out / "android/view-qa.tsv", args.out / "view-qa.tsv")
    finally:
        run("shell", "am", "force-stop", APP)


def ios_ready(data, cycles):
    return (isinstance(data, list) and bool(data) and isinstance(data[-1], dict) and
            data[-1].get("transition") == cycles and data[-1].get("wait_frames", 0) >= 360)


def ios_device(devices, device):
    ids = [d["udid"] for runtime, group in devices.items() if ".iOS-" in runtime
           for d in group if d["state"] == "Booted"]
    if device == "booted" and len(ids) == 1:
        return ids[0]
    if device not in ids:
        raise RuntimeError("Select a booted iOS simulator by UDID. Available: " + ", ".join(ids))
    return device


def file_version(record):
    # Swift replaces the file atomically. Reading it or reinstalling the app
    # may change access times, which are irrelevant to the sample.
    try:
        info = record.stat()
    except FileNotFoundError:
        return None
    return info.st_ino, info.st_size, info.st_mtime_ns


def run_ios(game, args, env):
    def simctl(*command):
        return subprocess.check_output(["xcrun", "simctl", *command], text=True, timeout=90).strip()

    devices = json.loads(simctl("list", "devices", "booted", "-j"))["devices"]
    device = ios_device(devices, args.simulator)
    if APP not in (game / "apple/ios.sh").read_text():
        raise RuntimeError("The diagnostic bundle ID was not applied")
    base = Path(env.get("CARGO_TARGET_DIR", SDK / "target")).resolve()
    env.update(CARGO_TARGET_DIR=str(base), GAME_PROFILE="play", RNKIT_IOS_TARGET="sim")
    env.setdefault("CLANG_MODULE_CACHE_PATH", str(SDK / "target/clang"))
    subprocess.run(["bash", "apple/ios.sh"], cwd=game, env=env, check=True)
    simctl("install", device, base / "aarch64-apple-ios-sim/play/RNKitLifetime.app")
    data = Path(simctl("get_app_container", device, APP, "data"))
    record = data / "Documents/lifetime.json"
    # The simulator preserves Documents across installs. Never consume an old
    # trace even when the previous run used the same number of cycles.
    previous = file_version(record)
    flags = ["--early-close"] if args.early_close else []
    if args.auto_clock:
        flags.append("--auto-clock")
    simctl("launch", "--terminate-running-process", device, APP,
           "--reopen", "--cycles", str(args.cycles), *flags)
    progress = 0
    deadline = time.monotonic() + 120
    try:
        while time.monotonic() < deadline:
            time.sleep(0.5)
            version = file_version(record)
            if version is None or version == previous:
                continue
            previous = version
            raw = record.read_bytes()  # The Swift writer uses atomic replacement.
            rows = json.loads(raw)
            if len(rows) <= progress:
                continue
            progress = len(rows)
            deadline = time.monotonic() + 120
            (args.out / "lifetime.json").write_bytes(raw)
            print(f"iOS: {rows[-1]['transition']}/{args.cycles} closes", flush=True)
            if ios_ready(rows, args.cycles):
                if args.auto_clock and any(row.get("auto_clock") != 1 for row in rows):
                    raise RuntimeError("The iOS probe did not exercise the automatic display link")
                return
        raise RuntimeError("No new iOS samples for 120 seconds")
    finally:
        subprocess.run(["xcrun", "simctl", "terminate", device, APP], check=False, timeout=30)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--emulator")
    source.add_argument("--simulator")
    parser.add_argument("--rnkit", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--cycles", type=int, required=True)
    parser.add_argument("--early-close", action="store_true")
    parser.add_argument("--auto-clock", action="store_true")
    args = parser.parse_args()
    if args.early_close and not args.simulator:
        parser.error("--early-close requires --simulator")
    if args.auto_clock and not args.simulator:
        parser.error("--auto-clock requires --simulator")
    if args.emulator is not None and not re.fullmatch(r"emulator-[0-9]+", args.emulator):
        parser.error("Specify a running, dedicated Android emulator, for example emulator-5554")
    if not 11 <= args.cycles <= 2000:
        parser.error("cycles must be in 11..2000")
    args.out = args.out.resolve()
    if not args.out.is_dir() or any(args.out.iterdir()):
        parser.error("Use an empty output directory")
    args.rnkit = args.rnkit.resolve(strict=True)
    env = dict(os.environ)
    if env.get("RUSTUP_TOOLCHAIN"):
        env["RUSTUP_TOOLCHAIN"] = "1.97.1"
    platform = "android" if args.emulator else "ios"
    (SDK / "target").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="lifetime-src-", dir=SDK / "target") as folder:
        game = stage(Path(folder), platform)
        if args.emulator:
            run_android(game, args, env)
        else:
            run_ios(game, args, env)


if __name__ == "__main__":
    try:
        main()
    except (OSError, RuntimeError, ValueError, subprocess.SubprocessError) as error:
        raise SystemExit(str(error)) from error
