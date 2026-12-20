#!/usr/bin/env python3
"""Exercise native controls, drawing surfaces, MapKit or a signed OTA update."""
import argparse
import json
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


GPU = KIT / "vm/fixtures/gpu"
NATIVE = KIT / "vm/fixtures/native"


def project(app, cli, ota=False, gpu=False, target="macos", map_view=False):
    subprocess.run([cli, "init", app, "--targets", target, "--kit-path", KIT, "--no-ai"],
                   check=True)
    if map_view or target == "android":
        if map_view:
            with (app / "Cargo.toml").open("a") as manifest:
                manifest.write("""
[target.'cfg(target_os = "macos")'.dependencies]
objc2 = "0.6"
objc2-foundation = { version = "0.3.2", default-features = false, features = ["std", "NSGeometry"] }
objc2-core-location = { version = "0.3.2", default-features = false, features = ["std", "CLLocation"] }
objc2-map-kit = { version = "0.3.2", default-features = false, features = [
    "std", "objc2-app-kit", "objc2-core-location", "MKMapView", "MKGeometry",
    "MKAnnotation", "MKPointAnnotation", "MKShape"
] }
""")
        platform = "map.rs" if map_view else "android.rs"
        (app / "src/lib.rs").write_text((NATIVE / "lib.rs").read_text())
        (app / "src/platform.rs").write_text((NATIVE / platform).read_text())
        return
    if gpu:
        if target == "ios":
            # An iPad multitasking scene can decline rotation. Limit this
            # setting to the disposable integration app.
            project_file, = (app / "hosts/ios").glob("*.xcodeproj/project.pbxproj")
            setting = "INFOPLIST_KEY_UISupportedInterfaceOrientations = "
            contents = project_file.read_text()
            assert setting in contents
            project_file.write_text(contents.replace(setting,
                "INFOPLIST_KEY_UIRequiresFullScreen = YES;\n\t\t\t\t" + setting))
        with (app / "Cargo.toml").open("a") as manifest:
            manifest.write("""
[target.'cfg(any(target_os = "macos", target_os = "ios"))'.dependencies]
objc2 = "0.6"
objc2-quartz-core = { version = "0.3.2", default-features = false, features = ["std", "CALayer", "CAMetalLayer"] }
wgpu = { version = "30", default-features = false, features = ["std", "metal", "wgsl"] }
pollster = "0.4"

[target.'cfg(target_os = "macos")'.dependencies]
objc2-app-kit = { version = "0.3.2", default-features = false, features = [
    "std", "NSView", "NSResponder", "NSWindow", "objc2-quartz-core",
    "NSApplication", "NSGestureRecognizer", "NSEvent", "NSGraphicsContext"
] }

[target.'cfg(target_os = "ios")'.dependencies]
block2 = "0.6"
objc2-foundation = { version = "0.3.2", default-features = false, features = ["std", "NSError"] }
objc2-ui-kit = { version = "0.3.2", default-features = false, features = [
    "std", "UIView", "UIResponder", "UIWindow", "objc2-quartz-core", "objc2-core-foundation",
    "UIScene", "UIWindowScene", "UIOrientation", "UIWindowSceneGeometryPreferences",
    "UIWindowSceneGeometryPreferencesIOS", "block2"
] }

[lints.rust]
unexpected_cfgs = { level = "warn", check-cfg = ['cfg(rnkit_vm_guest)'] }
""")
        for file in [GPU / "lib.rs", GPU / "metal.rs"]:
            (app / "src" / file.name).write_text(file.read_text())
        return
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


def verify_gpu(app, ready, press, expect):
    pid = ready()
    press("Read")
    expect("A lines=0 redo=0 zoom=1 ink=0 first=0 brush=4 mounts=1 cleanups=0")
    press("Draw")
    expect("A lines=1 redo=0 zoom=1 ink=384 first=5136")
    press("Thick")
    press("Draw")
    expect("A lines=2 redo=0 zoom=1 ink=1152 first=5136 brush=8 mounts=1 cleanups=0")
    press("Zoom")
    expect("A lines=2 redo=0 zoom=2 ink=4608 first=12844")
    press("Undo")
    expected = "lines=1 redo=1 zoom=2 ink=1536 first=12844 brush=8"
    expect(f"A {expected} mounts=1 cleanups=0")
    source = app / "src/lib.rs"
    original = source.read_text()
    edited = original.replace('"A {}"', '"B {}"').replace(
        "sheet(NativeProp::new", 'button("Tools"), sheet(NativeProp::new')
    # A duplicate instance must never displace the working editor.
    source.write_text(edited.replace('button("Tools")',
        'sheet(NativeProp::new("paper", || 4_u32), "other".into())'))
    ready(reject=True)
    press("Redo")
    expect("A lines=2 redo=0 zoom=2 ink=4608 first=12844 brush=8 mounts=1 cleanups=0")
    press("Undo")
    expect(f"A {expected} mounts=1 cleanups=0")
    source.write_text(edited)
    updated = ready()
    assert updated == pid
    press("Read")
    expect(f"B {expected} mounts=1 cleanups=0")
    press("Redo")
    expect("B lines=2 redo=0 zoom=2 ink=4608 first=12844")
    press("Undo")
    expect(f"B {expected} mounts=1 cleanups=0")
    # The same key in another document must start with no ink or history.
    source.write_text(original.replace('"A {}"', '"C {}"').replace('"first"', '"second"'))
    changed = ready()
    assert changed == pid
    press("Read")
    expect("C lines=0 redo=0 zoom=1 ink=0 first=0 brush=8 mounts=1 cleanups=1")

    # Keep the contact on its original view. A second save supersedes the
    # first before either guest can snapshot state or install any controls.
    current = source.read_text()
    press("Down")
    expect("C lines=0 redo=0 zoom=1 ink=8 first=5136 brush=8 mounts=1 cleanups=1 pending=1")
    toolbar = current.replace("sheet(NativeProp::new", 'button("Tools"), sheet(NativeProp::new')
    source.write_text(toolbar.replace('"C {}"', '"D {}"'))
    ready(waiting=True)
    press("Move")
    expect("C lines=0 redo=0 zoom=1 ink=512 first=5136 brush=8 mounts=1 cleanups=1 pending=3")
    source.write_text(toolbar.replace('"C {}"', '"E {}"').replace(
        'button("Tools")', 'button("Extra"), button("Tools")'))
    ready(waiting=True)
    press("Up")
    updated = ready()
    assert updated == pid
    press("Read")
    drawn = "lines=1 redo=0 zoom=1 ink=768"
    expect(f"E {drawn} first=5136 brush=8 mounts=1 cleanups=1 pending=0 points=4 size=320x192")
    press("Undo")
    expect("E lines=0 redo=1 zoom=1 ink=0")
    press("Redo")
    expect(f"E {drawn} first=5136")

    # Cancellation drops the partial line and releases the wait too.
    press("Down")
    resized = current.replace('"C {}"', '"F {}"').replace(".width(320)", ".fill_width()")
    source.write_text(resized.replace("\n    }\n}", "\n    }.fill_width()\n}"))
    ready(waiting=True)
    press("Cancel")
    updated = ready()
    assert updated == pid
    press("Read")
    tree = expect(f"F {drawn}")

    partial = "lines=0 redo=1 zoom=1 ink=512"

    def width(tree, active=False):
        expected = partial if active else drawn
        contact = "pending=3 points=0" if active else "pending=0 points=4"
        match = re.search(rf"F {expected} first=(\d+) brush=8 mounts=2 cleanups=2 {contact} size=(\d+)x192", tree)
        assert match, tree
        assert int(match[1]) == int(match[2]) * 16 + 16
        return int(match[2])

    def turn(before, active=False):
        press("Turn")
        deadline = time.monotonic() + 8
        while True:
            time.sleep(.35)
            press("Read")
            after = width(expect(f"F {partial if active else drawn}"), active)
            if after != before:
                print(f"Resized Metal frame from {before} to {after} points", flush=True)
                return after
            if time.monotonic() > deadline:
                raise AssertionError(f"surface stayed at {before} points")
    # Reshape mid-stroke. The existing view must redraw the pending samples
    # and keep the undo/redo stacks separate from the unfinished line.
    before = width(tree)
    press("Undo")
    press("Down")
    press("Move")
    assert width(expect(f"F {partial}"), active=True) == before
    after = turn(before, active=True)
    press("Cancel")
    expect("F lines=0 redo=1 zoom=1 ink=0")
    press("Redo")
    assert width(expect(f"F {drawn}")) == after
    turn(after)
    press("Undo")
    expect("F lines=0 redo=1 zoom=1 ink=0")
    press("Redo")
    width(expect(f"F {drawn}"))


def verify_panel(app, ready, press, expect, android):
    if android:
        base = "pixels=ffffffff/"
        empty, active, saved = [base + color for color in ("ffffffff", "ff00ff00", "ff0000ff")]
    else:
        empty = "37.57,126.98/0.200 pin=none"
        active = "35.16,129.06/0.040 pin=none"
        saved = "35.16,129.06/0.040 pin=35.16,129.06"

    def read(version, content, mounts, cleanups, tool=2):
        # Read from the platform each time. Android posts new frames asynchronously.
        expect(f"{version} {content} tool={tool} mounts={mounts} cleanups={cleanups}", refresh=True)

    source = app / "src/lib.rs"
    original = source.read_text()
    pid = ready()
    read("A", empty, 1, 0, tool=1)
    press("Change")
    read("A", empty, 1, 0)
    press("Down")
    read("A", active, 1, 0)
    extra = ('button("Recreate").on_press(move || report.set(inspect(4)))'
             if android else 'button("Tools").on_press(move || tool.set(3))')
    edited = original.replace('"A {}"', '"B {}"').replace(
        "panel(NativeProp::new", f"{extra}, panel(NativeProp::new")
    source.write_text(edited)
    ready(waiting=True)
    read("A", active, 1, 0)
    press("Up")
    updated = ready()
    assert updated == pid
    read("B", saved, 1, 0)
    if not android:
        # The new screen writes through the retained mount's original reader.
        press("Tools")
        read("B", saved, 1, 0, tool=3)
        press("Change")
        read("B", saved, 1, 0)
    source.write_text(edited.replace(extra,
        'panel(NativeProp::new("main", || 1_u32), "other".into())'))
    ready(reject=True)
    read("B", saved, 1, 0)
    if android:
        # Recreate just this Activity, leaving the emulator settings untouched.
        press("Recreate")
        read("B", saved, 2, 1)

    # Reuse the same key with a different owner. Cancel a second interaction
    # and verify that no provisional state escaped through the pending reload.
    changed = original.replace('"first"', '"second"').replace('"A {}"', '"C {}"')
    source.write_text(changed)
    updated = ready()
    assert updated == pid
    cleanups = 2 if android else 1
    read("C", empty, 1, cleanups)
    press("Down")
    read("C", active, 1, cleanups)
    source.write_text(changed.replace('"C {}"', '"D {}"'))
    ready(waiting=True)
    press("Cancel")
    updated = ready()
    assert updated == pid
    read("D", empty, 1, cleanups)


def verify(app, cli, gpu=False, simulator=None, emulator=None, map_view=False):
    target = "android" if emulator else "ios" if simulator else "macos"
    device = ["--device", emulator or simulator] if emulator or simulator else []
    launched_pid = None
    lines = queue.Queue()
    dev = subprocess.Popen([cli, "dev", target, *device], cwd=app, text=True,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT)

    def read():
        for line in dev.stdout:
            print(line.rstrip(), flush=True)
            lines.put(line)
        lines.put(None)

    def ready(*, reject=False, waiting=False):
        nonlocal launched_pid
        deadline = time.monotonic() + (45 if reject or waiting else 420 if gpu else 180)
        kept = duplicate = False
        while True:
            try:
                line = lines.get(timeout=max(0, deadline - time.monotonic()))
            except queue.Empty as e:
                event = "duplicate key rejection" if reject else "VM startup"
                raise TimeoutError(f"Timed out waiting for {event} on {target}") from e
            if line is None or any(msg in line for msg in (
                "Hot reload is off", "Using native dev", "Hot reload did not start",
                "Could not update preview", "VM update rejected", "error[E", "panicked at",
                "VM unavailable", "VM update failed", "VM mount failed",
            )):
                raise RuntimeError(line)
            if waiting and "Waiting for the native interaction to finish" in line:
                return
            if reject:
                kept |= "Keeping the last working screen" in line
                duplicate |= "duplicate native view key" in line
                if kept and duplicate:
                    return
            launched = re.search(r"Launched [\w.-]+: (\d+) on ", line)
            if launched:
                launched_pid = launched[1]
            found = re.search(rf"VM ready #\d+ \({target}(?:, pid (\d+))?\)", line, re.I)
            if found:
                assert not reject, "invalid view was installed"
                assert not waiting, "the current view was detached during a stroke"
                pid = found[1] or launched_pid
                if emulator:
                    pid = subprocess.check_output(
                        ["adb", "-s", emulator, "shell", "pidof", "dev.rnkit.app_" + app.name],
                        text=True).strip()
                    assert pid.isdigit(), f"unexpected Android process ID {pid!r}"
                    print(f"Android process {pid}", flush=True)
                assert pid, "missing process ID"
                return pid

    def press(button):
        subprocess.run([cli, "press", button, "--target", target], cwd=app, check=True)

    def expect(label, *, refresh=False):
        deadline = time.monotonic() + 5
        while True:
            if refresh:
                press("Read")
            tree = subprocess.check_output([cli, "look", "--target", target], cwd=app, text=True)
            # The human-readable tree abbreviates long labels. Keep the
            # document summary and contact data in separate text views.
            labels = " ".join(re.findall(r'text #\d+ "([^"]*)"', tree)) if gpu or map_view else tree
            if label in labels and "native #" in tree:
                print(labels if gpu else label, flush=True)
                return labels
            if time.monotonic() > deadline:
                raise AssertionError(tree)
            time.sleep(.05)

    try:
        threading.Thread(target=read, daemon=True).start()
        if emulator or map_view:
            return verify_panel(app, ready, press, expect, bool(emulator))
        if gpu:
            return verify_gpu(app, ready, press, expect)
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


def signing_keys(app, cli):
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
    subprocess.run([cli, "ota", "authorize", "--app-id", app_id, "--root-seed-file", root, "--signer", signing_public,
        "--epoch", "1", "--expires", expires, "--out", cert], cwd=app, check=True)
    return app_id, public, signer, cert, expires


def verify_store_build(app, cli, target):
    app_id, public, signer, cert, expires = signing_keys(app, cli)
    with (app / "Cargo.toml").open("a") as manifest:
        if target == "ios":
            manifest.write("""
[target.'cfg(target_os = "ios")'.dependencies]
objc2-ui-kit = { version = "0.3.2", default-features = false, features = [
    "std", "UIAccessibilityIdentification", "UIControl", "UILabel", "UIResponder", "UISwitch", "UIView"
] }
objc2-foundation = { version = "0.3.2", default-features = false, features = ["std", "NSString"] }
""")
        manifest.write(f"""
[package.metadata.rnkit.ota]
app_id = "{app_id}"
root = "{public}"
host_api = 1
code_version = 100
[package.metadata.rnkit.ota.feeds]
{target} = "https://example.org/updates"
""")
    source = app / "src/lib.rs"
    shared = app / "src/shared.rs"
    shared.write_text("pub fn amount() -> u32 { 7 }\n")
    source.write_text(source.read_text().replace("#[screen]", """
mod shared;
#[api]
fn amount() -> u32 { shared::amount() }
#[api]
fn unused() -> u32 { 8 }
#[screen]""").replace("let on =", "let _ = amount(); let on ="))
    subprocess.run([cli, "build", target], cwd=app, check=True)
    record = app / "target/rnkit/ota/hosts" / target / "100.json"
    saved = record.read_bytes()
    info = json.loads(saved)
    assert len(info["apis"]) == 2 and len(info["views"]) == 1
    assert any(":unused#" in key for key in info["apis"])
    assert ":toggle@1#" in info["views"][0]

    def ota(*args, error=None):
        result = subprocess.run([cli, "ota", *args], cwd=app, text=True,
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        print(result.stdout, end="")
        if error is not None:
            assert result.returncode != 0 and error in result.stdout
        else:
            result.check_returncode()
            assert f"Matched {target} store build 100." in result.stdout

    def pack(version, error=None):
        out = app.parent / version
        # Incompatible candidates must fail before even reading the signing key.
        key = signer if error is None else app.parent / "absent-key"
        ota("pack", "--target", target, "--code-version", version, "--certificate", cert,
            "--expires", expires, "--signer-seed-file", key, "--out", out, error=error)
        assert out.exists() == (error is None)
        return out

    source.write_text(source.read_text().replace('"Store"', '"OTA"'))
    out = pack("101")
    image, = (out / "patches").glob("*.patch")
    verify = ["verify", "--target", target, "--index", out / "latest.json", "--image", image]
    ota(*verify)
    # The second build lacks a factory. Verify the signed bytes against both.
    other = app.parent / "older.json"
    other.write_text(json.dumps(dict(info, code_version=99, views=[])))
    ota(*verify, "--store-build", record, "--store-build", other, error="platform.rs:toggle@1")
    shared.write_text("pub fn amount() -> u32 { 9 }\n")
    pack("102", "lib.rs:amount")
    shared.write_text("pub fn amount() -> u32 { 7 }\n")
    view = app / "src/platform.rs"
    view.write_text(view.read_text().replace("version = 1", "version = 2"))
    pack("103", "platform.rs:toggle@2")
    assert record.read_bytes() == saved
    print("Store build checks passed.")


def verify_ota(app, cli, gpu=False):
    # Compile the host once. Rebuilding it after changing the screens would
    # hide both accidental key changes and missing compatibility checks.
    host = app.parent / "host"
    (host / "src").mkdir(parents=True)
    renderer = ('objc2-app-kit = { version = "0.3.2", default-features = false, '
                'features = ["std", "NSView", "NSWindow", "NSButton", "NSTextField"] }'
                if gpu else f'rnkit-test = {{ path = "{KIT}/crates/rnkit-test" }}')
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
{renderer}
""")
    (host / "src/main.rs").write_text("""
mod check;

fn main() {
    let app = rust_native::__private::host_entry(None, native_check::app);
    let image = std::fs::read(std::env::args_os().nth(1).unwrap()).unwrap();
    let health = std::rc::Rc::new(std::cell::Cell::new(None));
    let launch = rnkit_vm_embedded::launch(&image, health.clone());
    let expected = std::env::args().nth(2).unwrap();
    if expected != "accept" {
        let reason = launch.unwrap_err();
        assert_eq!(reason, format!("api functions changed: {expected}"));
        assert_eq!(health.get(), None);
        println!("Rejected before mount: {reason}");
        return;
    }
    launch.unwrap();
    check::verify(app(), &health);
}
""")
    (host / "src/check.rs").write_text((GPU / "ota.rs").read_text() if gpu else """
use rust_native::{Kind, Runtime, View};

pub fn verify(view: impl View, health: &std::cell::Cell<Option<bool>>) {
    let mut ui = Runtime::new(rnkit_test::TestRenderer::default());
    ui.mount(view);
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

    app_id, public, signer, cert, expires = signing_keys(app, cli)
    common = ["--app-id", app_id, "--root", public, "--target", "macos", "--host-api", "1"]

    def check(version, expected):
        out = app.parent / version
        ota("pack", *common, "--code-version", version, "--signer-seed-file", signer,
            "--certificate", cert, "--expires", expires, "--out", out)
        image, = (out / "patches").glob("*.patch")
        ota("verify", *common, "--installed", "100", "--index", out / "latest.json", "--image", image)
        subprocess.run([binary, image, expected], cwd=host, check=True)

    source = app / "src/lib.rs"
    if gpu:
        source.write_text(source.read_text().replace('"Draw"', '"OTA Draw"').replace("4_u32", "8_u32"))
        platform, missing = source, "src/lib.rs:sheet@2"
    else:
        source.write_text(source.read_text().replace('"Store"', '"OTA"').replace("on.set(false)", "on.set(true)"))
        platform, missing = app / "src/platform.rs", "src/platform.rs:toggle@2"
    check("101", "accept")
    if gpu:
        # Host code shares a package mark. Use a screen with no #[api] calls
        # so the missing view must be the only reason for rejection.
        source.write_text(source.read_text().split("#[screen]")[0] + """
#[screen]
pub fn app() -> impl View {
    sheet(NativeProp::new("paper", || 8_u32), "first".into())
}
""")
    platform.write_text(platform.read_text().replace("version = 1", "version = 2"))
    check("102", missing)


def simulator_check(directory, binary, udid):
    devices = json.loads(subprocess.check_output(["xcrun", "simctl", "list", "devices", "booted", "-j"]))
    if not any(device["udid"] == udid for group in devices["devices"].values() for device in group):
        sys.exit("Choose the UDID of a booted iOS simulator.")
    app = directory / ("metal-" + secrets.token_hex(6))
    project(app, binary, gpu=True, target="ios")
    # Each run owns a disposable simulator app. Never replace the developer's app.
    bundle = "dev.rnkit." + app.name
    container = ["xcrun", "simctl", "get_app_container", udid, bundle, "app"]
    if subprocess.run(container, capture_output=True).returncode == 0:
        sys.exit("Temporary app identifier is already installed.")
    try:
        verify(app, binary, gpu=True, simulator=udid)
    finally:
        if subprocess.run(container, capture_output=True).returncode == 0:
            subprocess.run(["xcrun", "simctl", "uninstall", udid, bundle], check=True)


def emulator_check(directory, binary, serial):
    adb = ["adb", "-s", serial]
    if (not re.fullmatch(r"emulator-\d+", serial) or
            subprocess.check_output([*adb, "shell", "getprop", "ro.kernel.qemu"], text=True).strip() != "1"):
        sys.exit("Choose the serial of a running Android emulator.")
    app = directory / ("pad" + secrets.token_hex(6))
    project(app, binary, gpu=True, target="android")
    package = "dev.rnkit.app_" + app.name
    gradle = (app / "hosts/android/build.gradle").read_text()
    if f"applicationId '{package}'" not in gradle:
        sys.exit("Unexpected Android application ID.")

    def installed():
        packages = subprocess.check_output([*adb, "shell", "pm", "list", "packages", package], text=True)
        return f"package:{package}" in packages.splitlines()

    if installed():
        sys.exit("Temporary app identifier is already installed.")
    try:
        verify(app, binary, gpu=True, emulator=serial)
    finally:
        if installed():
            subprocess.run([*adb, "uninstall", package], check=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cli", type=Path, nargs="?", default=KIT / "target/debug/rnkit")
    parser.add_argument("--ota", action="store_true", help="verify signed updates on a fixed macOS host")
    fixture = parser.add_mutually_exclusive_group()
    fixture.add_argument("--store-build", nargs="?", const="macos", choices=["macos", "ios"],
                         help="check OTA against a linked native release")
    fixture.add_argument("--gpu", action="store_true", help="read frames from Metal or an Android TextureView")
    fixture.add_argument("--map", action="store_true", help="test a macOS MKMapView")
    device = parser.add_mutually_exclusive_group()
    device.add_argument("--simulator", metavar="UDID", help="run --gpu on a booted iOS simulator")
    device.add_argument("--emulator", metavar="SERIAL", help="run --gpu on a booted Android emulator")
    args = parser.parse_args()
    if (args.simulator or args.emulator) and (not args.gpu or args.ota):
        parser.error("a mobile device requires --gpu without --ota")
    if args.store_build and args.ota:
        parser.error("run --store-build separately from --ota")
    if args.map and args.ota:
        parser.error("--map requires a live preview")
    if not args.emulator and sys.platform != "darwin":
        sys.exit("This check requires a Mac.")
    binary = args.cli.resolve()
    with tempfile.TemporaryDirectory(prefix="rnkit-native-view-") as directory:
        root = Path(directory).resolve()
        if args.emulator:
            emulator_check(root, binary, args.emulator)
            sys.exit(0)
        if args.simulator:
            simulator_check(root, binary, args.simulator)
            sys.exit(0)
        app = root / "native-check"
        project(app, binary, args.ota or bool(args.store_build), args.gpu,
                target=args.store_build or "macos", map_view=args.map)
        if args.store_build:
            verify_store_build(app, binary, args.store_build)
        elif args.ota:
            verify_ota(app, binary, args.gpu)
        else:
            verify(app, binary, args.gpu, map_view=args.map)
