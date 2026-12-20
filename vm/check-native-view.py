#!/usr/bin/env python3
"""Exercise a registered AppKit switch, including late input from a removed view."""
from pathlib import Path
import queue
import re
import signal
import subprocess
import sys
import tempfile
import threading
import time

KIT = Path(__file__).resolve().parents[1]
COUNTER = KIT / "examples/counter"
SOURCE = """use rust_native::prelude::*;
mod platform;

#[cfg(target_os = "macos")]
thread_local! {
    static SWITCHES: std::cell::RefCell<Vec<objc2::rc::Retained<objc2_app_kit::NSSwitch>>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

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
    col! {
        text(move || format!("A on={} count={} read={}", on.get(), count.get(), read.get())),
        platform::toggle(
            NativeProp::new("power", move || on.get()),
            NativeEvent::new(move |next| {
                on.set(next);
                count.set(count.get() + 1);
            }),
        ),
        button("Current").on_press(move || { probe(1); }),
        button("Read").on_press(move || read.set(probe(0))),
        button("Reset").on_press(move || on.set(false)),
    }
}
""".replace("dev::state", "rust_native::dev::state")


def project(app, cli):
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
    # Keep old AppKit objects alive just for this test. Production code
    # releases them when their controls leave the screen.
    platform = (COUNTER / "src/platform.rs").read_text().replace(
        "let switch = NSSwitch::new(mtm);",
        "let switch = NSSwitch::new(mtm); crate::SWITCHES.with_borrow_mut(|v| v.push(switch.clone()));")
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
        expect("B on=true count=1 read=true")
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
    finally:
        if dev.poll() is None:
            dev.send_signal(signal.SIGINT)
            try:
                dev.wait(timeout=10)
            except subprocess.TimeoutExpired:
                dev.kill()
                dev.wait()


if __name__ == "__main__":
    if sys.platform != "darwin":
        sys.exit("This check requires a Mac with a graphical session.")
    binary = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else KIT / "target/debug/rnkit"
    with tempfile.TemporaryDirectory(prefix="rnkit-native-view-") as directory:
        app = Path(directory).resolve() / "native-check"
        project(app, binary)
        verify(app, binary)
