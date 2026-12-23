"""Exercise a generated reader through a host driver, including failed assertions."""
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
import uuid


def check(cli, manifest, target):
    app = manifest.parent
    ui = app / "tests/ui.rs"
    source = app / "src/screens/reader.rs"
    steps = ui.read_text(encoding="utf-8")
    screen = source.read_text(encoding="utf-8")
    args = ["--manifest-path", manifest, "--target", target, "--locked", "--json"]
    if target in ("ios", "android") and os.environ.get("RNKIT_DEVICE"):
        args.extend(["--device", os.environ["RNKIT_DEVICE"]])
    if target == "web" and os.environ.get("RNKIT_BROWSER"):
        args.extend(["--browser", os.environ["RNKIT_BROWSER"]])

    def observe(name, expected):
        run = subprocess.run([cli, "test", name, *args], stdout=subprocess.PIPE)
        result = json.loads(run.stdout)
        assert (run.returncode == 0) is expected and result["ok"] is expected, result
        assert result["target"] == target and result["host"] == "built", result
        assert result["ui"]["name"] == name, result
        return result

    try:
        selectors = steps
        duplicates = screen
        for label, key in [("Previous page", "previous"), ("Next page", "next")]:
            button = f'button("{label}")'
            assert button in duplicates and button in selectors
            identifier = f'.test_id("reader.{key}")'
            duplicates = duplicates.replace(button, button + identifier + '.accessibility_label("Change page")', 1)
            selectors = selectors.replace(button, 'button("Change page")' + identifier)
        source.write_text(duplicates, encoding="utf-8")
        ui.write_text(selectors + """
#[rnkit_test::ui]
fn ambiguous(app: &App) {
    app.expect_text("1 / 12");
    app.button("Change page").expect_enabled();
}
""", encoding="utf-8")
        good = observe("reader_pages", True)
        assert good["ui"]["status"] == "passed", good
        assert good["ui"]["steps"] == good["ui"]["completed"] == 30, good
        bad = observe("ambiguous", False)
        assert bad["code"] == "AMBIGUOUS" and bad["ui"]["status"] == "failed", bad
        assert bad["ui"]["matches"] == 2 and bad["ui"]["completed"] == 1, bad
        assert bad["ui"]["failedStep"] == {"number": 2, "action": "enabled"}, bad
        print(f"{target} passed 30 steps and rejected an ambiguous selector")
        if target == "macos":
            import tomllib
            # A native window title is also AXStaticText. Only the two labels
            # inside the screen count towards an ambiguous content query.
            config = tomllib.loads(manifest.read_text(encoding="utf-8"))
            title = json.dumps(config["package"]["metadata"]["rnkit"]["app"]["display_name"],
                               ensure_ascii=False)
            ui.write_text(f"""use rnkit_test::ui::App;
#[rnkit_test::ui]
fn title_in_content(app: &App) {{
    app.expect_text({title});
}}
""", encoding="utf-8")
            for copies in (1, 2):
                labels = f"text({title}), " * copies
                changed = screen.replace("col! {", "col! { " + labels, 1)
                assert changed != screen
                source.write_text(changed, encoding="utf-8")
                state = observe("title_in_content", copies == 1)
                if copies == 1:
                    assert state["ui"]["completed"] == 1, state
                else:
                    assert state["code"] == "AMBIGUOUS" and state["ui"]["matches"] == 2, state
            print("macOS counts matching content labels separately from the window title")
    finally:
        source.write_text(screen, encoding="utf-8")
        ui.write_text(steps, encoding="utf-8")



def check_snapshots(cli, args, app, entry, screen):
    """Check baseline selection in a new, disposable profile of the layout fixture."""
    profile = "smoke-" + uuid.uuid4().hex

    def run(expected, completed, *options):
        result = subprocess.run([cli, "test", "note_details", *args, *options], stdout=subprocess.PIPE)
        report = json.loads(result.stdout)
        ok = expected is None
        assert (result.returncode == 0) is ok and report["ok"] is ok, report
        assert report["code"] == expected and report["ui"]["completed"] == completed, report
        if expected == "UI_OPTIONS":
            assert report["host"] is None and "snapshots" not in report["ui"], report
            return
        ui = report["ui"]
        assert report["host"] == "built" and ui["profile"] == profile and ui["steps"] == 5, report
        if not ok:
            assert ui["observed"] == 5 and ui["failedStep"] == {"action":"snapshot","number":completed+1}, report
        first, last = ui["snapshots"]
        assert [first["name"], last["name"]] == ["header", "title"], report
        assert [first["number"], last["number"]] == [2, 5], report
        return report

    def evidence(item, key):
        path = (app / item[key]).resolve()
        assert (app / "target/rnkit/test-results").resolve() in path.parents, path
        data = path.read_bytes()
        assert data.startswith(b"\x89PNG\r\n\x1a\n"), path
        return data

    run("UI_OPTIONS", 0)
    options = ["--snapshots", profile]
    report = run("NO_BASELINE", 1, *options)
    destination = app / "tests/snapshots" / report["target"] / report["ui"]["driver"] / f"profile-{profile}"
    folder = destination / "case-note_details"
    assert not destination.exists()
    folder.mkdir(parents=True)
    references = {}
    try:
        for shot in report["ui"]["snapshots"]:
            assert shot["status"] == "missing" and shot["width"] > 0 and shot["height"] > 0, shot
            path = folder / ("shot-" + shot["name"] + ".png")
            assert app / shot["baseline"] == path
            references[path] = evidence(shot, "actual")
            with path.open("xb") as out:
                out.write(references[path])
        matched = run(None, 5, *options)
        for item in matched["ui"]["snapshots"]:
            assert item["status"] == "matched" and item["changedPixels"] == 0 and "actual" not in item, item
        changed = screen.replace('text("Title")', 'text("Edited")')
        assert changed != screen
        entry.write_text(changed, encoding="utf-8")
        mismatch = run("SNAPSHOT_MISMATCH", 4, *options)
        first, last = mismatch["ui"]["snapshots"]
        assert first["status"] == "matched" and last["status"] == "different" and last["changedPixels"] > 0
        assert evidence(last, "actual") != evidence(last, "expected")
        assert evidence(last, "expected") == references[app / last["baseline"]]
        evidence(last, "diff")
        for path, data in references.items():
            assert path.read_bytes() == data
        print(report["target"], report["ui"]["driver"], "verified capture opt-in, missing references, "
              "repeat match and a real title change", last["changedPixels"], "pixels", flush=True)
    finally:
        entry.write_text(screen, encoding="utf-8")
        for path in references:
            path.unlink(missing_ok=True)
        folder.rmdir()
        destination.rmdir()


def check_fixture(cli, manifest, target, fixture, *, browser=None, device=None):
    """Only use a disposable app. Restore the original files even on a failed check."""
    app = manifest.parent
    files = Path(__file__).resolve().parents[2] / "scripts" / fixture
    screen = (files / "app.rs").read_text(encoding="utf-8")
    steps = (files / "ui.rs").read_text(encoding="utf-8")
    entry = app / "src/lib.rs"
    ui = app / "tests/ui.rs"
    original_screen = entry.read_bytes()
    original_scenario = ui.read_bytes()
    args = ["--manifest-path", manifest, "--target", target, "--locked", "--json"]
    if device and target in ("android", "ios"):
        args += ["--device", device]
    if browser and target == "web":
        args += ["--browser", browser]

    def expect(name, code, completed, action=None):
        run = subprocess.run([cli, "test", name, *args], stdout=subprocess.PIPE)
        report = json.loads(run.stdout)
        if name == "submit_entry" and target == "android" and int(report["ui"]["version"]) < 30:
            # AccessibilityNodeInfo.ACTION_IME_ENTER arrived in API 30.
            code, completed, action = "UNSUPPORTED", 5, "submit"
        good = code is None
        assert (run.returncode == 0) is good and report["ok"] is good, report
        assert report["target"] == target, report
        assert report["host"] == "built" and report["code"] == code, report
        result = report["ui"]
        assert result["name"] == name and result["completed"] == completed, report
        if not good:
            expected_status = "unsupported" if code == "UNSUPPORTED" else "failed"
            assert result["status"] == expected_status, report
            assert result["failedStep"] == {"number": completed+1, "action": action}, report
            assert result["matches"] == {"AMBIGUOUS": 2, "MISSING": 0}.get(code, 1), report
        else:
            assert result["steps"] == completed and result["status"] == "passed", report
        assert b"fixture-private" not in run.stdout, "test value leaked into report"
        print(target, name, result["status"], code or "OK", completed, "completed", flush=True)
        return result.get("measurements", [])

    try:
        entry.write_text(screen, encoding="utf-8")
        if fixture == "layout":
            ui.write_text(steps + """
#[rnkit_test::ui]
fn wrong_spacing(app: &App) {
    app.element("note.cover").within(2).expect_height(36);
    app.element("note.title").expect_right_of("note.cover", 21);
}

#[rnkit_test::ui]
fn missing_anchor(app: &App) {
    app.element("note.title").expect_right_of("note.none", 0);
}
""", encoding="utf-8")
            observed = expect("note_layout", None, 13)
            assert [m["number"] for m in observed] == [1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 13], observed
            assert [m["expected"] for m in observed] == [196, 32, 88, 36, 96, 36, 10, 12, 24, 10, 12], observed
            tolerance = 2 if target == "macos" else 1
            for m in observed:
                assert m["tolerance"] == tolerance and abs(m["actual"] - m["expected"]) <= tolerance, m
            # The offset of the outer accessibility frame cancels out.
            assert abs(observed[8]["actual"] - observed[7]["actual"] - 12) <= 1, observed
            assert abs(observed[-1]["actual"] - observed[7]["actual"]) <= 1, observed
            mismatch = expect("wrong_spacing", "LAYOUT", 1, "measure")
            assert len(mismatch) == 2 and mismatch[1]["kind"] == "right_of", mismatch
            assert abs(mismatch[1]["actual"] - observed[7]["actual"]) <= 1, mismatch
            assert not expect("missing_anchor", "MISSING", 0, "measure")
            if os.environ.get("RNKIT_CHECK_SNAPSHOTS") == "1":
                check_snapshots(cli, args, app, entry, screen)
            entry.write_text((files / "fill.rs").read_text(encoding="utf-8"), encoding="utf-8")
            ui.write_text((files / "fill_ui.rs").read_text(encoding="utf-8"), encoding="utf-8")
            stretch = expect("fill_bounds", None, 26)
            assert [m["expected"] for m in stretch] == [
                 248, 32, 192, 32, 80, 52, 80, 32, 248, 28, 0, 64,
                 228, 32, 192, 32, 80, 52, 228, 28, 0, 64, 248, 32
            ], stretch
            assert abs(stretch[0]["actual"] - stretch[12]["actual"] - 20) <= 1, stretch
            assert abs(stretch[0]["actual"] - stretch[-2]["actual"]) <= 1, stretch
            entry.write_text((files / "viewport.rs").read_text(encoding="utf-8"), encoding="utf-8")
            ui.write_text((files / "viewport_ui.rs").read_text(encoding="utf-8"), encoding="utf-8")
            viewport = expect("list_viewport", None, 19)
            assert [m["expected"] for m in viewport] == [
                264, 248, 264, 216, 200, 216, 264, 248, 264
            ], viewport
            # Account for a scrollbar while still requiring the cells to resize.
            for wide, narrow in [(2, 5), (8, 5)]:
                assert abs(viewport[wide]["actual"] - viewport[narrow]["actual"] - 48) <= 2, viewport
            tabs = files.parents[1] / "tools/rnkit-build/templates/list-tabs"
            single_tab_test = runpy.run_path(str(files / "prepare.py"))["single_tab_test"]
            for stem, name, count in [("edits", "list_edits", 45), ("offset", "list_offset", 14)]:
                entry.write_bytes((tabs / "src/screens" / f"{stem}.rs").read_bytes())
                ui.write_text(single_tab_test(tabs, stem), encoding="utf-8")
                gaps = expect(name, None, count)
                if stem == "offset":
                    assert [m["expected"] for m in gaps] == [8, 40, 88, 8, 88, 8, 56], gaps
                else:
                    assert [m["expected"] for m in gaps] == [
                        8, 8, 0, 0, 8, 0, 0, 0, 8, 64, 72, 8, 0, 8, 0
                    ], gaps
                    if target == "web":
                        subprocess.run(["node", files / "check-edits.cjs",
                                        app / "target/rnkit/web/debug/site", browser or "chromium"],
                                       cwd=app, check=True)
            entry.write_bytes((tabs / "src/screens/scroll.rs").read_bytes())
            ui.write_text(single_tab_test(tabs, "scroll") + """
#[rnkit_test::ui]
fn not_scrollable(app: &App) {
    app.expect_text("Top");
    app.element("vertical-status").scroll_down();
}
""", encoding="utf-8")
            assert not expect("scroll_axes", None, 14)
            assert not expect("not_scrollable", "UNSUPPORTED", 1, "scroll")

            entry.write_bytes((files / "insets.rs").read_bytes())
            ui.write_bytes((files / "insets_ui.rs").read_bytes())
            insets = expect("content_insets", None, 39)
            assert len(insets) == 36
            assert [m["actual"] for m in insets[:9]] == [m["actual"] for m in insets[-9:]], insets

            entry.write_bytes((files / "pages.rs").read_bytes())
            ui.write_bytes((files / "pages_ui.rs").read_bytes())
            pages = expect("bounded_pages", None, 48)
            assert [m["expected"] for m in pages] == [
                value for margin in [0, 0, 12, 12, 0, 0, 0]
                for value in [284 - 2 * margin, 40, 284 - 2 * margin, 280 - 2 * margin, 0]
            ], pages

            # Embed the modules so the disposable app never overwrites a
            # developer's existing src/screens/edits.rs or creates a second test crate.
            def suite(*, test):
                root = tabs / ("tests" if test else "src")
                body = (root / ("ui.rs" if test else "app.rs")).read_text(encoding="utf-8")
                if not test:
                    modules = (root / "screens/mod.rs").read_text(encoding="utf-8")
                    body = f"mod screens {{\n{modules}\n}}\n{body}"
                screens = ("edits", "offset", "scroll")
                for stem in screens if test else (*screens, "list"):
                    module = stem + "_ui" if test else stem
                    declaration = f"mod {module};"
                    if test:
                        declaration = f'#[path = "steps/{stem}.rs"]\n{declaration}'
                    assert body.count(declaration) == 1, declaration
                    source = (root / ("steps" if test else "screens") / f"{stem}.rs").read_text(encoding="utf-8")
                    body = body.replace(declaration, f"mod {module} {{\n{source}\n}}")
                return body

            entry.write_text(suite(test=False), encoding="utf-8")
            ui.write_text(suite(test=True), encoding="utf-8")
            assert len(expect("list_edits", None, 45)) == 15
            fixed = expect("list_offset", None, 15)
            assert [m["expected"] for m in fixed] == [8, 40, 88, 8, 88, 8, 56], fixed
            assert not expect("scroll_axes", None, 15)
            gaps = expect("reading_positions", None, 95)
            assert [m["expected"] for m in gaps[-5:]] == [104, 56, 56, 56, 104], gaps
            return
        ui.write_text(steps + """
#[rnkit_test::ui]
fn wrong_draft(app: &App) {
    let title = app.field("note.title");
    title.fill("fixture-private");
    title.expect_value("other");
}
#[rnkit_test::ui]
fn other_editor(app: &App) {
    app.field("note.title").fill("fixture-private");
    app.field("note.body").expect_focused();
}
#[rnkit_test::ui]
fn missing_editor(app: &App) {
    app.expect_text("Draft");
    app.field("note.missing").expect_unfocused();
}
#[rnkit_test::ui]
fn ambiguous_field(app: &App) {
    app.expect_text("Draft");
    app.field("note.title").fill("fixture-private");
}
""", encoding="utf-8")
        expect("edit_entry", None, 23)
        expect("submit_entry", None, 17)
        expect("editor_focus", None, 10 if target in ("ios", "android") else 6)
        if target == "web":
            subprocess.run(["node", files / "check-submit.cjs",
                            app / "target/rnkit/web/debug/site", browser or "chromium"],
                           cwd=app, check=True)
        expect("wrong_draft", "STATE", 1, "value")
        expect("other_editor", "STATE", 1, "focused")
        expect("missing_editor", "MISSING", 1, "unfocused")
        duplicate = screen.replace('test_id("note.body")', 'test_id("note.title")')
        assert duplicate != screen
        entry.write_text(duplicate, encoding="utf-8")
        expect("ambiguous_field", "AMBIGUOUS", 1, "fill")
    finally:
        try:
            entry.write_bytes(original_screen)
        finally:
            ui.write_bytes(original_scenario)


if __name__ == "__main__":
    check(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(), sys.argv[3])
    for fixture in ("fields", "layout"):
        if os.environ.get(f"RNKIT_CHECK_{fixture.upper()}") == "1":
            check_fixture(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(), sys.argv[3],
                          fixture, browser=os.environ.get("RNKIT_BROWSER"), device=os.environ.get("RNKIT_DEVICE"))
