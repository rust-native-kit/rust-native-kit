#!/usr/bin/env python3
"""Compile the Rust code of the documentation against this checkout.

    python3 scripts/docs.py            every block
    python3 scripts/docs.py --list     the blocks that are left out, with the reason

A block that names something from the text around it gets it from CONTEXT. A
new block needs nothing when it compiles alone. Blocks are counted per page,
so `guide/state.md#2` is the second Rust block of that page.
"""
import argparse
import json
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parent.parent
WORK = ROOT / "target/docs-code"
PRELUDE = "use rust_native::prelude::*;\n"
LANGUAGES = {"ko", "ja", "zh", "es", "pt", "de", "fr", "ru"}
GAME_PRELUDE = "use rnkit_game::prelude::*;\n"
FEATURES = ["canvas", "http", "query", "grpc", "websocket", "network", "crash", "translations"]
PACKAGES = ["rnkit-av", "rnkit-editor", "rnkit-gl", "rnkit-media", "rnkit-output", "rnkit-platform",
            "rnkit-push", "rnkit-raster", "rnkit-scores", "rnkit-store", "rnkit-webview", "rnkit-test"]

VIEW = "#[screen]\nfn {}() -> impl View {{ text(\"\") }}\n"
SCREENS = "".join(VIEW.format(name) for name in ("entry", "chat"))
MESSAGE = 'let note = state(String::new);\n'
STACK = ("let nav = navigation(); let id = 1_u64;\n"
         "let item = |_: &u64| TabItem::new(\"Home\", \"Home\", BarIcon::new(\"home\", \"house\")); let pages = tabs().tab(1_u64, chat());\n")

# items: what stands beside the block. lets: what stands before it in a
# function. each: the block shows several values. fails: it may use `?`.
CONTEXT = {}


def context(key, items="", lets="", each=False, fails=False):
    CONTEXT[key] = {"items": items, "lets": lets, "each": each, "fails": fails}


context("game/index.md#2", "use rust_native::prelude::*;\nstruct Marble;\nimpl Marble { fn new() -> Self { Self } }\n"
        "impl GameScene for Marble { type Command = (); type Event = u32; fn update(&mut self, _: &mut GameContext<Self>) {} }\n"
        "fn progress() -> impl View { text(\"\") }\nfn coupon(_: State<u32>) -> impl View { text(\"\") }\n")
context("guide/api-functions.md#2", "struct Profile { name: String }\nasync fn load_profile(_: u32) -> Result<Profile, String> { Err(String::new()) }\n")
context("guide/api-functions.md#5", "mod api { use super::*; #[api] pub async fn observe_unread(changed: Callback<u64>) -> Result<(), String> { Ok(()) } }\n")
context("guide/av.md#1", fails=True)
context("guide/av.md#2", fails=True)
context("guide/av.md#3", "fn samples_until(_: f64) -> Vec<i16> { vec![] }\n",
        "let pictures = std::iter::empty::<Vec<u8>>(); let seconds = 1_f64;\n", fails=True)
context("guide/controls.md#1", lets="let name = state(String::new);\n")
context("guide/controls.md#2", lets="let agree = state(|| false); let size = state(|| 0); let city = state(|| 0_usize);\n"
        "let day = state(device::today); let time = state(|| (8_u8, 0_u8));\n")
context("guide/crashes.md#1", "async fn send_report(_: crash::CrashReport) -> Result<(), String> { Ok(()) }\n")
context("guide/device.md#2", "use device::Answer;\n", "let opened = state(|| None);\n")
context("guide/dialogs.md#2", VIEW.format("picker"), "let nav = navigation();\n")
context("guide/editor.md#1", "fn canvas_of(_: State<Typed>) -> impl View { view() }\n")
context("guide/fonts.md#1", each=True)
context("guide/gl.md#1", "use serde::{Deserialize, Serialize};\n#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]\nstruct Line;\n"
        "impl Paint { fn new() -> Option<Self> { None } fn render(&mut self, _: &Page, _: i32, _: i32) {} }\n")
context("guide/layout.md#4", "fn preview() -> impl View + SizeExt { view() }\nfn details() -> impl View + SizeExt { view() }\n", each=True)
context("guide/lists.md#2", "async fn fetch() -> Vec<u64> { vec![] }\n")
context("guide/media.md#2", "use rnkit_media::{Media, player};\n")
context("guide/media.md#3", lets=MESSAGE)
context("guide/navigation.md#1", SCREENS + VIEW.format("detail").replace("()", "(_: u64)") + VIEW.format("photo").replace("()", "(_: u64)"), STACK)
context("guide/navigation.md#3", "fn keep() {}\n")
context("guide/navigation.md#4", SCREENS + VIEW.format("detail").replace("()", "(_: u64)"), STACK)
context("guide/navigation.md#5", lets="let go_back = || {};\n")
context("guide/navigation.md#6", SCREENS)
context("guide/navigation.md#7", SCREENS + VIEW.format("diary"))
context("guide/output.md#1", lets=MESSAGE + 'let path = String::new();\n')
context("guide/output.md#2", "fn show(_: Vec<u8>, _: u32, _: u32) {}\n", "let png = vec![];\n", fails=True)
context("guide/parts.md#4", "mod stars { pub use rnkit_example_rating::rating; }\n")
context("guide/push.md#1", "fn save_token(_: Token) {}\n")
context("guide/raster.md#2", lets="let face: rnkit_raster::Face = todo!();\n")
context("guide/scrolling.md#2", lets='let name = "Ada"; let id = 1; let chosen = state(|| 1); let carried = state(|| Some(1));\n')
context("guide/scrolling.md#3", "async fn fetch() -> Vec<String> { vec![] }\n")
context("guide/store.md#1", "mod api { pub async fn unlock(_: Option<rnkit_store::Proof>) -> bool { true } }\n")
context("guide/store.md#2", "mod api { #[super::api] pub async fn deliver(_: rnkit_store::Purchase) {} }\n")
context("guide/text-input.md#3", lets="let password = state(String::new);\n")
context("guide/themes.md#2", "fn resume() {}\nfn pause() {}\n")
context("guide/webview.md#2", lets="let page = rnkit_webview::web_page(); let links = state(String::new);\n")
context("testing.md#8", "use rnkit_test::ui::App;\n")
context("start/first-app.md#2", lets="let count = state(|| 0);\n")

# What this machine cannot compile, or what is no whole program.
SKIP = {
    "guide/api-functions.md#4": "a client that the app has",
    "guide/api-functions.md#6": "needs rusqlite",
    "guide/api-functions.md#7": "a module of the app",
    "guide/api-functions.md#8": "needs chrono",
    "guide/networking.md#2": "tools/rnkit/check-network.cjs compiles this page",
    "guide/networking.md#3": "tools/rnkit/check-network.cjs compiles this page",
    "guide/networking.md#5": "tools/rnkit/check-network.cjs compiles this page",
    "guide/translations.md#1": "reads the locales folder of the app",
    "native/android.md#1": "Android only",
    "native/android.md#2": "Android only",
    "native/android.md#3": "Android only",
    "native/apple.md#1": "iOS only",
    "native/index.md#1": "one part per platform",
    "native/index.md#2": "one part per platform",
    "native/index.md#3": "one part per platform",
    "native/index.md#4": "one part per platform",
    "native/web.md#1": "the web only",
    "swift.md#1": "macOS and iOS only",
}
if sys.platform.startswith("linux"):
    SKIP["game/apps.md#1"] = SKIP["game/index.md#2"] = "no game view on Linux"


def blocks():
    for page in sorted((ROOT / "docs").rglob("*.md")):
        # The notes about how the engine is made are not part of the site.
        # A translation has the code of its English page.
        if {"node_modules", ".vitepress", "i18n"} & set(page.parts) or page.name.endswith(".ko.md") \
                or page.relative_to(ROOT / "docs").parts[0] in LANGUAGES:
            continue
        text = page.read_text(encoding="utf-8")
        found = re.finditer(r"^```rust[^\n]*\n(.*?)^```", text, re.S | re.M)
        for number, match in enumerate(found, 1):
            name = page.relative_to(ROOT / "docs").as_posix()
            yield f"{name}#{number}", text[:match.start()].count("\n") + 1, match[1]


ITEM = re.compile(r"^(pub(\(crate\))? |async )?(fn|struct|enum|impl|mod|static|const|trait|use)\b")


def module(key, code):
    """The block as a module of its own."""
    has = CONTEXT.get(key, {"items": "", "lets": "", "each": False, "fails": False})
    start = "" if "prelude::*" in code else GAME_PRELUDE if key.startswith("game/") else PRELUDE
    # The modules of the app stand beside the block here.
    code = code.replace("crate::", "self::")
    lines = [line for line in code.split("\n") if line.strip() and not line.startswith(("//", "#[", "use "))]
    if not lines or ITEM.match(lines[0]):
        return f"{start}{has['items']}{code}"
    uses = "".join(line + "\n" for line in code.split("\n") if line.startswith("use "))
    body = "\n".join(line for line in code.split("\n") if not line.startswith("use "))
    parts = [part for part in re.split(r"\n\n|\n(?=\w)", body) if part.strip()] if has["each"] else [body]
    body = "".join("let _ = {\n" + part.rstrip().rstrip(",") + "\n};\n" for part in parts)
    if has["fails"]:
        body = "\n".join(line for line in code.split("\n") if not line.startswith("use "))
        head, tail = "async fn block() -> Result<(), Box<dyn std::error::Error>>", "\nOk(())"
    else:
        head, tail = "fn block(app: &rnkit_test::ui::App)", ""
    return f"{start}{uses}{has['items']}{head} {{\n{has['lets']}{body}{tail}\n}}\n"


def check(names):
    """The errors of every module, by its number."""
    (WORK / "src/lib.rs").write_text(
        "#![allow(unused, dead_code, unreachable_code)]\n" + "".join(f"mod b{n};\n" for n in names), encoding="utf-8")
    result = subprocess.run(["cargo", "check", "--tests", "--message-format=json"], cwd=WORK, stdout=subprocess.PIPE,
                            text=True, encoding="utf-8")
    found, elsewhere = {}, []
    for line in result.stdout.splitlines():
        entry = json.loads(line)
        if entry.get("reason") != "compiler-message" or entry["message"]["level"] != "error":
            continue
        spans = [span["file_name"] for span in entry["message"]["spans"] if span["is_primary"]]
        numbers = [int(m[1]) for m in (re.search(r"src[/\\]b(\d+)\.rs$", name) for name in spans) if m]
        for number in numbers[:1]:
            found.setdefault(number, []).append(entry["message"]["rendered"])
        if not numbers and spans:
            elsewhere.append(entry["message"]["rendered"])
    if result.returncode and not found:
        sys.exit("The code did not compile, and no block is to blame.\n" + "\n".join(elsewhere))
    return found


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--list", action="store_true", help="show the blocks that are left out")
    args = parser.parse_args()
    if args.list:
        for key, reason in SKIP.items():
            print(f"{key:32} {reason}")
        return
    every = list(blocks())
    known = {key for key, _, _ in every}
    stale = sorted((set(SKIP) | set(CONTEXT)) - known)
    if stale:
        sys.exit(f"scripts/docs.py names blocks that are gone: {', '.join(stale)}")

    (WORK / "src").mkdir(parents=True, exist_ok=True)
    crates = {"rust-native-kit": f'{{ path = {json.dumps(str(ROOT / "crates/rust-native-kit"))}, features = {json.dumps(FEATURES)} }}'}
    crates |= {name: f'{{ path = {json.dumps(str(ROOT / "crates" / name))} }}' for name in PACKAGES}
    crates["rnkit-game"] = f'{{ path = {json.dumps(str(ROOT / "crates/rnkit-game"))}, features = ["physics2d", "physics3d", "audio"] }}'
    crates["rnkit-game-online"] = f'{{ path = {json.dumps(str(ROOT / "crates/rnkit-game-online"))} }}'
    crates["rnkit-example-rating"] = f'{{ path = {json.dumps(str(ROOT / "examples/rating"))} }}'
    crates |= {"serde": '{ version = "1", features = ["derive"] }', "serde_json": '"1"'}
    (WORK / "Cargo.toml").write_text(
        '[package]\nname = "docs-code"\nversion = "0.0.0"\nedition = "2024"\npublish = false\n\n[workspace]\n\n[dependencies]\n'
        + "".join(f"{name} = {value}\n" for name, value in crates.items()), encoding="utf-8")
    (WORK / "Cargo.lock").write_bytes((ROOT / "Cargo.lock").read_bytes())

    left = {}
    for number, (key, line, code) in enumerate(every):
        if key not in SKIP:
            left[number] = f"docs/{key.split('#')[0]}:{line}"
            (WORK / f"src/b{number}.rs").write_text(module(key, code), encoding="utf-8")
    total, bad = len(left), {}
    # An unknown name in one module hides the wrong types of all others.
    while found := check(left):
        bad |= {number: (left.pop(number), errors) for number, errors in found.items()}
    for number, (place, errors) in sorted(bad.items()):
        print(f"\n{place} ({every[number][0]}) does not compile\n" + "\n".join(errors))
    print(f"{total - len(bad)} of {total} blocks compile. {len(SKIP)} are left out.")
    if bad:
        sys.exit("Correct the page, or add what the block needs to CONTEXT in scripts/docs.py.")


if __name__ == "__main__":
    main()
