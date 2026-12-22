#!/usr/bin/env python3
"""Opt-in, interactive Mac check. No fixture paths in the preview executable."""
import argparse
import os
from pathlib import Path
import queue
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time

KIT = Path(__file__).resolve().parents[1]


def verify(work, cli, hybrid=False, profile=False):
    app = work / "reader app"
    subprocess.run([cli, "init", app, "--name", "reader-preview", "--example", "reader", "--targets", "macos",
                    "--kit-path", KIT], check=True)
    source = app / "src/screens/reader.rs"
    original = source.read_text()
    manifest = (app / "Cargo.toml").read_bytes()
    lines = queue.Queue()
    dev = subprocess.Popen([cli, "dev", "--target", "macos"], cwd=app,
                           text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)

    def read():
        for line in dev.stdout:
            print(line.rstrip(), flush=True)
            lines.put(line)
        lines.put(None)

    def wait_for(marker):
        until = time.monotonic() + 180
        while time.monotonic() < until:
            line = lines.get(timeout=max(0, until-time.monotonic()))
            assert line is not None, f"preview closed while waiting for {marker}"
            if (any(error in line for error in ("Using native dev", "VM update rejected",
                                                 "VM update failed", "Build or launch failed"))
                    or ("Could not update preview" in line and marker != "Could not update preview")):
                raise RuntimeError(line)
            if marker in line:
                return line
        raise TimeoutError(marker)

    def capture(name):
        # Direct rustc builds replace the file in deps. Cargo's top-level
        # copy can still point to an older generation.
        wasm = app / "target/rnkit/vm/build/wasm32-unknown-unknown/release/deps/rnkit_vm_guest.wasm"
        if not wasm.is_file():
            # Cargo 1.100 gives each package a folder of its own.
            found = wasm.parents[1].glob("build/rnkit_vm_guest/*/out/rnkit_vm_guest*.wasm")
            wasm = max(found, key=lambda file: file.stat().st_mtime)
        shutil.copyfile(wasm, work / (name + ".wasm"))

    try:
        threading.Thread(target=read, daemon=True).start()
        first = wait_for("VM ready #1")
        pid = re.search(r"pid (\d+)", first).group(1)
        capture("initial")
        lock=(app/"Cargo.lock").read_bytes()
        def inspected():
            result=subprocess.run([cli,"inspect","windows","--target","macos"], cwd=app, text=True, capture_output=True, check=True)
            assert re.search(r"controls [1-9]", result.stdout), result.stdout
        inspected()
        source.write_text(original + "\nfn unfinished(")
        wait_for("Could not update preview")
        added = original.replace('button("Previous page")',
            'button("처음").on_press(move || page.set(1)),\n            button("Previous page")')
        source.write_text(added.replace('move_page(page.get(), 1)', 'move_page(page.get(), 2)'))
        assert f"pid {pid})" in wait_for("VM ready #2")
        capture("added")
        source.write_text(original)
        assert f"pid {pid})" in wait_for("VM ready #3")
        capture("removed")
        retyped = original.replace("1_u32", "7_u16").replace("page.get() <", "u32::from(page.get()) <")
        retyped = re.sub(r"move_page\(page\.get\(\), (-?1)\)", r"move_page(page.get() as u32, \1) as u16", retyped)
        keyed = original.replace("state(|| 1_u32)", 'rust_native::dev::state("page", 1, || 2_u32)')
        moved = keyed.replace("let page", "\n    let page").replace("2_u32", "8_u32")
        changes = [
            ("retyped", retyped),
            ("keyed", keyed),
            ("moved", moved),
            ("version", moved.replace('"page", 1', '"page", 2')),
        ]
        for generation, (name, code) in enumerate(changes, 4):
            source.write_text(code)
            assert f"pid {pid})" in wait_for(f"VM ready #{generation}")
            capture(name)
        rich = """use rust_native::prelude::*;
#[screen]
pub fn reader() -> impl View {
    let draft = rust_native::dev::state("draft", 1, String::new);
    let enabled = state(|| false);
    let level = state(|| 5u16);
    let end = state(|| false);
    let env = environment();
    scroll_view(col! {
        button(text(move || format!("Width {}",env.width() as u32))).label("Width"),
        text(move || format!("{} {} {} {}",draft.get(),enabled.get(),level.get(),end.get()))
            .font_size(17).bold().test_id("summary"),
        text_field().placeholder("Title").value(draft),
        text_area().value(draft).dimensions(200,72),
        switch("visible").value(enabled),
        slider("volume").range(1..=100).value(level),
        progress("progress").value(move ||level.get()),
        button("Reset").background(Color::rgb(50,80,210)).foreground(Color::WHITE)
            .radius(12).height(44).opacity(0.9).on_press(move ||draft.set(String::new())),
        stack!{text("Overlay").at(Alignment::TopStart)}.dimensions(200,50),
    }.align(Align::Start).gap(6).padding(10).border(1,Color::rgb(10,20,30)))
    .viewport(260,220).on_reach_end(move||end.set(true))
}
"""
        pages = """use rust_native::prelude::*;
#[screen]
fn detail() -> impl View {
    let nav = navigation();
    button("Back").on_press(move || nav.back())
}
#[screen]
fn start() -> impl View {
    let nav = navigation();
    button("Open").on_press(move || nav.push(detail()))
}
pub fn reader() -> impl View {
    navigation_stack(start())
}
"""
        restyled=rich.replace("17","20").replace("Reset","Clear")
        for generation, (name, code) in enumerate([("rich",rich),("restyled",restyled.replace(".bold()",".bold().lines(2)")),("pages",pages)], 8):
            if name=="restyled":
                source.write_text(restyled)
                wait_for("Patched macos")
                inspected()
            source.write_text(code)
            assert f"pid {pid})" in wait_for(f"VM ready #{generation}")
            capture(name)
        collection = """use rust_native::prelude::*;
#[screen]
pub fn reader() -> impl View {
    let rows = list(0..80u64).key(|v|*v).row_height(40).render(|v|text(format!("Row {v}")));
    let handle=rows.handle();
    col! {
        button("Append").on_press(move || {handle.append([80]).unwrap();handle.scroll_to_end();}),
        rows.dimensions(220,160),
    }
}
"""
        source.write_text(collection)
        assert f"pid {pid})" in wait_for("VM ready #11")
        capture("collection")
        # Exercise both reasons to use the original compiler calls: an
        # inner attribute and a valid app that shadows the generated module.
        # A subsequent ordinary edit must still work in the same process.
        library = app / "src/lib.rs"
        for generation, header in enumerate((
                "#![forbid(unsafe_code)]", "mod __rnkit_entry {}", ""), 12):
            label = f"Generation {generation}"
            library.write_text(f"""{header}
use rust_native::prelude::*;
pub fn app() -> impl View {{
    button("{label}").on_press(|| println!("Pressed generation {generation}"))
}}
""")
            assert f"pid {pid})" in wait_for(f"VM ready #{generation}")
            subprocess.run([cli, "press", label, "--target", "macos"], cwd=app, check=True)
            if list((app / "target/rnkit/vm").glob("session-*/librnkit_vm_guest.rlib")):
                wait_for(f"Pressed generation {generation}")
        assert (app / "Cargo.toml").read_bytes() == manifest
        assert (app / "Cargo.lock").read_bytes() == lock
    finally:
        if dev.poll() is None:
            dev.send_signal(signal.SIGINT)
            try:
                dev.wait(timeout=10)
            except subprocess.TimeoutExpired:
                dev.kill()
                dev.wait()
    assert dev.returncode == 0
    assert not list((app / "target/rnkit/vm").glob("session-*"))
    env = os.environ.copy()
    if hybrid:
        env["RNKIT_HYBRID_WASM"] = str(work / "initial.wasm")
    subprocess.run(["cargo", "run", "--manifest-path", KIT / "vm/Cargo.toml", "--locked",
                    "--features", "appkit,hybrid" if hybrid else "appkit",
                    "--example", "hot_reload", "--", work], cwd=KIT, env=env, check=True)
    if hybrid:
        subprocess.run(["cargo", "run", "--manifest-path", KIT / "vm/Cargo.toml", "--locked",
                        "--release", "-p", "rnkit-vm-hybrid", "--example", "measure", "--", work],
                       cwd=KIT, env=env, check=True)

    if profile:
        subprocess.run(["cargo", "run", "--manifest-path", KIT / "vm/Cargo.toml", "--locked",
                        "--release", "-p", "rnkit-vm-hybrid", "--features", "sampling",
                        "--example", "profile", "--", work], cwd=KIT, check=True)


if __name__ == "__main__":
    if sys.platform != "darwin":
        sys.exit("This check requires a Mac with a graphical session.")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cli", type=Path, nargs="?", default=KIT / "target/debug/rnkit")
    parser.add_argument("--hybrid", action="store_true",
                        help="replay with the first generation's native functions and compare input timings")
    parser.add_argument("--profile", action="store_true",
                        help="sample the guest functions handling page changes, text edits and scrolling")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="rnkit-vm-check-") as directory:
        verify(Path(directory), args.cli.resolve(), args.hybrid, args.profile)
