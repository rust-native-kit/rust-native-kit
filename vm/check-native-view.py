#!/usr/bin/env python3
"""Exercise an AppKit switch during hot reload or in a signed OTA update."""
import argparse
import os
from pathlib import Path
import queue
import re
import secrets
import signal
import subprocess
import sys
import tempfile
import threading
import time

KIT = Path(__file__).resolve().parents[1]
COUNTER = KIT / "examples/counter"
SOURCE = """#![forbid(unsafe_code)]
use rust_native::{dev, prelude::*};
mod platform;

#[cfg(target_os = "macos")]
thread_local! {
    static ATTACHMENTS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    static SWITCHES: std::cell::RefCell<Vec<objc2::rc::Retained<objc2_app_kit::NSSwitch>>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

#[api]
fn attachments() -> u32 { ATTACHMENTS.get() }

#[api]
fn probe(action: u32) -> bool {
    SWITCHES.with_borrow(|views| {
        let index = if action == 2 { views.len() - 2 } else { views.len() - 1 };
        let control = &views[index];
        if action != 0 {
            rust_native::macos::perform_click(control);
        }
        control.state() == objc2_app_kit::NSControlStateValueOn
    })
}

#[screen]
pub fn app() -> impl View {
    let on = dev::state("on", 1, || false);
    let count = dev::state("count", 1, || 0_u32);
    let read = state(|| false);
    let mounts = state(|| 0u32);
    col! {
        platform::mark(text(move || format!("A on={} count={} read={} mounts={}", on.get(), count.get(), read.get(), mounts.get()))),
        platform::toggle(
            NativeProp::new("power", move || on.get()),
            NativeEvent::new(move |next| {
                on.set(next);
                count.set(count.get() + 1);
            }),
        ),
        button("Current").on_press(move || { probe(1); }),
        button("Read").on_press(move || { read.set(probe(0)); mounts.set(attachments()); }),
        button("Reset").on_press(move || on.set(false)),
    }
}
"""


def project(app, cli, ota=False):
    subprocess.run([cli, "init", app, "--targets", "macos", "--kit-path", KIT, "--no-ai"],
                   check=True)
    with (app / "Cargo.toml").open("a") as manifest:
        manifest.write("""
[target.'cfg(target_os = "macos")'.dependencies]
objc2 = "0.6"
objc2-app-kit = { version = "0.3.2", default-features = false, features = [
    "std", "NSCell", "NSControl", "NSResponder", "NSSwitch", "NSText", "NSTextField", "NSView"
] }
objc2-foundation = { version = "0.3.2", default-features = false, features = ["std", "NSString"] }

[lints.rust]
unexpected_cfgs = { level = "warn", check-cfg = ['cfg(rnkit_vm_guest)'] }
""")
    if ota:
        # A view alone must trigger compatibility checks, even without #[api].
        (app / "src/platform.rs").write_text((COUNTER / "src/platform.rs").read_text())
        (app / "src/lib.rs").write_text("""#![forbid(unsafe_code)]
use rust_native::prelude::*;
mod platform;

#[screen]
pub fn app() -> impl View {
    let on = state(|| false);
    col! {
        platform::mark(text(move || format!("switch={}", on.get()))),
        platform::toggle(
            NativeProp::new("power", move || on.get()),
            NativeEvent::new(move |next| on.set(next)),
        ),
        button("Store").on_press(move || on.set(false)),
    }
}
""")
        return
    # Keep old AppKit objects alive just for this test. Production code
    # releases them when their controls leave the screen.
    instrumented = (COUNTER / "src/platform.rs").read_text().replace(
        "native(move |mtm| {", "let input = on.clone(); native(move |mtm| {")
    platform = instrumented.replace(
        "let switch = NSSwitch::new(mtm);",
        """let switch = NSSwitch::new(mtm);
            crate::SWITCHES.with_borrow_mut(|v| v.push(switch.clone()));
            let counter = input.session("settings", || std::cell::Cell::new(0u32));
            counter.set(counter.get() + 1);
            crate::ATTACHMENTS.set(counter.get());""")
    (app / "src/platform.rs").write_text(platform)
    (app / "src/lib.rs").write_text(SOURCE)


def verify(app, cli):
    lines = queue.Queue()
    dev = subprocess.Popen([cli, "dev", "macos"], cwd=app, text=True,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT)

    def read():
        for line in dev.stdout:
            print(line.rstrip(), flush=True)
            lines.put(line)
        lines.put(None)

    def ready():
        deadline = time.monotonic() + 180
        while True:
            line = lines.get(timeout=max(0, deadline - time.monotonic()))
            if line is None or any(msg in line for msg in (
                "Hot reload is off", "Using native dev", "Hot reload did not start",
                "Could not update preview", "VM update rejected", "error[E"
            )):
                raise RuntimeError(line)
            found = re.search(r"VM ready #\d+ \(macos, pid (\d+)\)", line)
            if found:
                return found[1]

    def press(button):
        subprocess.run([cli, "press", button, "--target", "macos"], cwd=app, check=True)

    def expect(label):
        deadline = time.monotonic() + 5
        while True:
            tree = subprocess.check_output([cli, "look", "--target", "macos"], cwd=app, text=True)
            if label in tree and "native #" in tree:
                print(label, flush=True)
                return
            if time.monotonic() > deadline:
                raise AssertionError(tree)
            time.sleep(.05)

    try:
        threading.Thread(target=read, daemon=True).start()
        pid = ready()
        expect("A on=false count=0 read=false")
        press("Read")
        expect("A on=false count=0 read=false mounts=1")
        press("Current")
        expect("A on=true count=1 read=false")
        # A sibling is inserted before the switch, so the guest IDs move.
        edited = SOURCE.replace("A on=", "B on=").replace("count.get() + 1", "count.get() + 10")
        edited = edited.replace("platform::toggle(", 'button("Previous").on_press(|| { probe(2); }),\n        platform::toggle(')
        (app / "src/lib.rs").write_text(edited)
        updated = ready()
        assert pid == updated
        expect("B on=true count=1 read=false")
        press("Read")
        expect("B on=true count=1 read=true mounts=2")
        press("Previous")
        press("Reset")
        press("Read")
        expect("B on=false count=1 read=false")
        press("Current")
        expect("B on=true count=11 read=false")
        platform = app / "src/platform.rs"
        platform.write_text(platform.read_text().replace("version = 1", "version = 2"))
        rebuilt = ready()
        assert pid != rebuilt
        expect("B on=true count=11 read=false")
        press("Read")
        expect("B on=true count=11 read=true mounts=1")
    finally:
        if dev.poll() is None:
            dev.send_signal(signal.SIGINT)
            try:
                dev.wait(timeout=10)
            except subprocess.TimeoutExpired:
                dev.kill()
                dev.wait()


def verify_ota(app, cli):
    # Compile the host once. Rebuilding it after changing the screens would
    # hide both accidental key changes and missing compatibility checks.
    host = app.parent / "host"
    (host / "src").mkdir(parents=True)
    (host / "Cargo.toml").write_text(f"""
[package]
name = "native-ota-host"
version = "0.1.0"
edition = "2024"
[workspace]
[dependencies]
native-check = {{ path = "../native-check" }}
rust-native-kit = {{ path = "{KIT}/crates/rust-native-kit", features = ["ota"] }}
rnkit-vm-embedded = {{ path = "{KIT}/vm/embedded" }}
rnkit-test = {{ path = "{KIT}/crates/rnkit-test" }}
""")
    (host / "src/main.rs").write_text("""
use rust_native::{Kind, Runtime};

fn main() {
    let app = rust_native::__private::host_entry(None, native_check::app);
    let image = std::fs::read(std::env::args_os().nth(1).unwrap()).unwrap();
    let health = std::rc::Rc::new(std::cell::Cell::new(None));
    let launch = rnkit_vm_embedded::launch(&image, health.clone());
    if std::env::args().nth(2).as_deref() == Some("reject") {
        let reason = launch.unwrap_err();
        assert!(reason.contains("src/platform.rs:toggle@2"), "{reason}");
        assert_eq!(health.get(), None);
        println!("Rejected before mount: {reason}");
        return;
    }
    launch.unwrap();
    let mut ui = Runtime::new(rnkit_test::TestRenderer::default());
    ui.mount(app());
    assert_eq!(health.get(), Some(true));
    let native_count = || ui.renderer().controls().iter().filter(|c| matches!(c.kind, Kind::Native(_))).count();
    assert_eq!(native_count(), 1);
    assert_eq!(ui.renderer().labels(), ["switch=false"]);
    let action = ui.renderer().buttons("OTA").next().unwrap();
    assert!(ui.press(action));
    assert_eq!(ui.renderer().labels(), ["switch=true"]);
    assert_eq!(health.get(), Some(true));
    println!("Mounted the update and ran the new button handler.");
}
""")
    target = Path(os.environ.get("CARGO_TARGET_DIR", host / "target")).resolve()
    subprocess.run(["cargo", "build", "--quiet", "--target-dir", target], cwd=host, check=True)
    binary = target / "debug/native-ota-host"

    def ota(*args):
        subprocess.run([cli, "ota", *args], cwd=app, check=True)

    def key(name):
        path = app.parent / name
        path.touch(mode=0o600, exist_ok=False)
        path.write_bytes(secrets.token_bytes(32))
        public = subprocess.check_output([cli, "ota", "public", "--seed-file", path],
                                         cwd=app, text=True).strip()
        return path, public

    root, public = key("root")
    signer, signing_public = key("signer")
    cert = app.parent / "cert.json"
    app_id = "dev.example.native"
    expires = str(int(time.time()) + 86400)
    ota("authorize", "--app-id", app_id, "--root-seed-file", root, "--signer", signing_public,
        "--epoch", "1", "--expires", expires, "--out", cert)
    common = ["--app-id", app_id, "--root", public, "--target", "macos", "--host-api", "1"]

    def check(version, expected):
        out = app.parent / version
        ota("pack", *common, "--code-version", version, "--signer-seed-file", signer,
            "--certificate", cert, "--expires", expires, "--out", out)
        image, = (out / "patches").glob("*.patch")
        ota("verify", *common, "--installed", "100", "--index", out / "latest.json", "--image", image)
        subprocess.run([binary, image, expected], cwd=host, check=True)

    source = app / "src/lib.rs"
    source.write_text(source.read_text().replace('"Store"', '"OTA"').replace("on.set(false)", "on.set(true)"))
    check("101", "accept")
    platform = app / "src/platform.rs"
    platform.write_text(platform.read_text().replace("version = 1", "version = 2"))
    check("102", "reject")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cli", type=Path, nargs="?", default=KIT / "target/debug/rnkit")
    parser.add_argument("--ota", action="store_true", help="use a headless OTA host on macOS")
    args = parser.parse_args()
    if sys.platform != "darwin":
        sys.exit("This check requires a Mac.")
    binary = args.cli.resolve()
    with tempfile.TemporaryDirectory(prefix="rnkit-native-view-") as directory:
        app = Path(directory).resolve() / "native-check"
        project(app, binary, args.ota)
        if args.ota:
            verify_ota(app, binary)
        else:
            verify(app, binary)
