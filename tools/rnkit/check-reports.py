"""Integration test for a disposable reader created by the CLI. Requires the Web target."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

exe = Path(sys.argv[1]).resolve()
with tempfile.TemporaryDirectory(prefix="rnkit reports ") as temp:
    app = Path(temp) / "Reader test"
    base = Path(sys.argv[2]).resolve() if len(sys.argv) > 2 else None
    if base:
        # Optional isolated Cargo patches for a local release rehearsal.
        paths = (base / ".cargo/config.toml").read_text().replace('"sources/', '"' + (base/"sources").as_posix() + '/')
        (Path(temp)/".cargo").mkdir()
        (Path(temp)/".cargo/config.toml").write_text(paths)
    subprocess.run([exe, "init", app, "--name", "reader", "--example", "reader", "--targets", "web",
                    *(["--registry"] if base else [])], check=True)
    env = {**os.environ, "CARGO_BUILD_JOBS":"1", "CARGO_PROFILE_DEV_DEBUG":"0", "CARGO_PROFILE_TEST_DEBUG":"0"}

    def report(*args, ok=True):
        result = subprocess.run([exe, *args, "--json"], cwd=app, capture_output=True, env=env)
        assert (result.returncode == 0) == ok, (args, result.stdout[:512], result.stderr[-512:])
        data = json.loads(result.stdout)
        if "ok" in data:
            assert data["ok"] is ok
        return data

    assert report("context")["lock"]["source"] == "missing"
    assert report("build", "--locked", ok=False)["diagnostics"][0]["code"] == "LOCKFILE_MISSING"
    # A dev-only activation in metadata may coexist with the normal build.
    # A transitive request via a renamed optional dependency may not.
    tools = app / "tools/mock-debugger"
    (tools / "src").mkdir(parents=True)
    (tools / "src/lib.rs").write_text("")
    (tools / "Cargo.toml").write_text("""
[package]
name = "mock-debugger"
version = "0.1.0"
edition = "2024"

[dependencies.rust-native-kit]
workspace = true
features = ["live"]
""")
    with (app / "Cargo.toml").open("a") as stream:
        stream.write("""
[dev-dependencies.rust-native-kit]
workspace = true
features = ["live"]

[dependencies.extra]
path = "tools/mock-debugger"
package = "mock-debugger"
optional = true

[features]
tracing = ["dep:extra"]
""")
    subprocess.run(["cargo", "generate-lockfile"], cwd=app, env=env, check=True)
    assert report("doctor", "--tools")["targets"][0]["settingsOK"]
    assert "src/screens/reader.rs" in report("context")["sources"]
    unit = report("test", "--locked", "--filter", "changing_pages")
    assert unit["tests"]["passed"] == 1 and unit["ui"]["status"] == "not_run"
    missing = report("test", "missing_case", "--locked", ok=False)
    assert missing["code"] == "SCENARIO_UNAVAILABLE" and not missing["host"]
    assert missing["ui"]["status"] == "not_run"
    no_test = report("test", "--locked", "--filter", "none_matching", ok=False)
    assert no_test["code"] == "NO_MATCHING_TESTS"
    assert report("check", "--locked")["installed"] == []
    built = report("build", "--locked", "--release")
    assert built["triple"] == "wasm32-unknown-unknown" and built["target"] == "web"
    assert built["artifact"]["path"] == "target/rnkit/web/release/site", built
    site = app / built["artifact"]["path"]
    wasm = (site / "pkg/app_bg.wasm").read_bytes()
    assert b"target_features" in wasm and b"rnkit_live" not in wasm and b"rnkit_inspect" not in wasm
    assert b"mock-debugger" not in wasm and str(app).encode() not in wasm
    assert (site.parent / "symbols/app_bg.wasm").stat().st_size > len(wasm)
    assert str(app) not in json.dumps(built)
    if os.environ.get("RNKIT_CHECK_BROWSER") == "1":
        subprocess.run(["node", "scripts/reader/web.cjs", site], check=True)
        ui = report("test", "reader_pages", "--locked", "--release")
        assert ui["ui"]["status"] == "passed" and ui["ui"]["driver"] == "chromium", ui
        assert ui["ui"]["completed"] == ui["ui"]["steps"] == 30
        scenario = app / "tests/ui.rs"
        original = scenario.read_text(encoding="utf-8")
        try:
            scenario.write_text(original.replace("previous.expect_disabled()", "previous.expect_enabled()"),
                                encoding="utf-8")
            bad = report("test", "reader_pages", "--locked", "--release", ok=False)
            assert bad["ui"]["status"] == "failed" and bad["code"] == "STATE", bad
            assert bad["ui"]["failedStep"] == {"number": 2, "action": "enabled"}
            assert bad["ui"]["completed"] == 1
        finally:
            scenario.write_text(original, encoding="utf-8")
    for verb in ["check", "build"]:
        blocked = report(verb, "--release", "--locked", "--features", "tracing", ok=False)
        assert blocked["diagnostics"][0]["code"] == "DEVELOPMENT_DEPENDENCY", blocked
    assert (site / "pkg/app_bg.wasm").read_bytes() == wasm
    with (app / "src/model.rs").open("a") as stream:
        stream.write('\nfn bad() -> u32 { "private-test-marker" }\n')
    failure = report("check", "--locked", ok=False)
    assert "private-test-marker" not in str(failure)
    assert any(e["code"] == "E0308" and e["file"] == "src/model.rs"
               and e["line"] > 0 and e["column"] > 0 for e in failure["diagnostics"]), failure
    failed = report("build", "--locked", ok=False)
    assert failed["stage"] == "rust" and "private-test-marker" not in str(failed), failed
    assert any(e["code"] == "E0308" for e in failed["diagnostics"])
    (app / "Cargo.toml").write_text("not a manifest")
    assert report("doctor", ok=False)["diagnostics"][0]["code"] == "PROJECT_SETTINGS"
    print("Verified test counts, Rust diagnostics, release artifact and exclusion of development tools")
