#!/usr/bin/env python3
"""Exercise real screen reloads and API rebuilds in a temporary macOS app."""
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
SOURCE = """use rust_native::{dev, prelude::*};
mod shared;
#[cfg(not(target_arch = "wasm32"))]
mod local;

#[api]
pub fn load() -> u32 {
    shared::amount(4) + local::extra()
}

#[screen]
pub fn app() -> impl View {
    let kept = dev::state("reader:쪽", 1, || 0_u32);
    let tmp = state(|| 0_u32);
    let reply = state(|| None::<String>);
    let start = std::time::Instant::now();
    let now = std::time::SystemTime::now();
    let host = load();
    let screen = shared::amount(4);
    assert!(now.elapsed().is_ok() && start.elapsed().as_secs() < 60);
    button(move || format!("A kept={} tmp={} host={host} screen={screen} reply={}",
        kept.get(), tmp.get(), reply.get().as_deref().unwrap_or("-")))
        .on_press(move || { kept.inc(); tmp.inc(); reply.set(Some("답장".into())); })
}
"""


def verify(app, cli):
    subprocess.run([cli, "init", app, "--targets", "macos", "--kit-path", KIT, "--no-ai"],
                   check=True)
    source, shared, local = (app / "src" / name for name in ["lib.rs", "shared.rs", "local.rs"])
    source.write_text(SOURCE)
    shared.write_text("pub fn amount(x: u32) -> u32 { x + 1 }\n")
    local.write_text("pub fn extra() -> u32 { 0 }\n")
    lines = queue.Queue()
    dev = subprocess.Popen([cli, "dev", "macos"], cwd=app, text=True,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT)

    def read():
        for line in dev.stdout:
            print(line.rstrip(), flush=True)
            lines.put(line)
        lines.put(None)

    def ready(generation, label):
        deadline = time.monotonic() + 180
        while True:
            line = lines.get(timeout=max(0, deadline - time.monotonic()))
            if line is None or any(msg in line for msg in (
                "Hot reload is off", "Using native dev", "Hot reload did not start",
                "Could not update preview", "VM update rejected"
            )):
                raise RuntimeError(line)
            found = re.search(r"VM ready #(\d+) \(macos, pid (\d+)\)", line)
            if found:
                break
        assert int(found[1]) == generation, line
        tree = subprocess.check_output([cli, "look", "--target", "macos"], cwd=app, text=True)
        assert f'"{label}"' in tree, tree
        print(label, flush=True)
        return found[2]

    try:
        threading.Thread(target=read, daemon=True).start()
        first = "A kept=0 tmp=0 host=5 screen=5 reply=-"
        pid = ready(1, first)
        subprocess.run([cli, "press", first, "--target", "macos"], cwd=app, check=True)
        edited = SOURCE.replace("A kept=", "B kept=").replace("kept.inc()", "kept.set(kept.get() + 2)")
        source.write_text(edited)
        assert ready(2, "B kept=1 tmp=1 host=5 screen=5 reply=답장") == pid
        shared.write_text("pub fn amount(x: u32) -> u32 { x + 2 }\n")
        label = "B kept=1 tmp=0 host=6 screen=6 reply=-"
        assert ready(1, label) != pid
        subprocess.run([cli, "press", label, "--target", "macos"], cwd=app, check=True)
        local.write_text("pub fn extra() -> u32 { 10 }\n")
        ready(1, "B kept=3 tmp=0 host=16 screen=6 reply=-")
        source.write_text(edited.replace("local::extra()", "local::extra() + 1"))
        ready(1, "B kept=3 tmp=0 host=17 screen=6 reply=-")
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
    with tempfile.TemporaryDirectory(prefix="rnkit-api-") as directory:
        verify(Path(directory).resolve() / "api-check", binary)
