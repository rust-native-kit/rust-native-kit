"""Archive and installed SDK regressions. No network or compiler needed."""
from argparse import Namespace
import io
import json
import os
import re
from pathlib import Path
import tarfile
import tempfile
import unittest

import kit
import release


class PublicationOrder(unittest.TestCase):
    def test_new_line_moves_every_floor_before_cargo_reads_the_workspace(self):
        self.assertEqual(kit.initial_floors("0.1.6", "0.1.7"), {})
        floors = kit.initial_floors("0.1.7", "0.2.0")
        self.assertIn("rnkit-platform", floors)
        self.assertEqual(set(floors), set(kit.floors()))
        self.assertEqual({item["lowest"] for item in floors.values()}, {"0.2.0"})

    def test_cli_announces_the_release_only_after_the_app_crates(self):
        def package(*deps):
            return {"dependencies": [{"name": name, "path": name} for name in deps]}

        found = {"rnkit": package("rnkit-dev"), "rnkit-dev": package(),
                 "rust-native-kit": package("rnkit-view"), "rnkit-view": package()}
        order = kit.order(found, found)
        self.assertEqual(order[-1], "rnkit")
        self.assertLess(order.index("rnkit-view"), order.index("rust-native-kit"))
        self.assertEqual(kit.order({"rust-native-kit", "rnkit"}, found),
                         ["rust-native-kit", "rnkit"])
        self.assertEqual(kit.order({"rnkit-view"}, found), ["rnkit-view"])

    def test_dependency_on_cli_stops_publication_before_the_first_upload(self):
        found = {"rnkit": {"dependencies": []},
                 "rnkit-dev": {"dependencies": [{"name": "rnkit", "path": "cli"}]}}
        with self.assertRaisesRegex(ValueError, "must publish last"):
            kit.order(found, found)


class InstalledExamples(unittest.TestCase):
    def test_only_runnable_names_in_the_guide(self):
        listing = "".join(f"{case}: test\n" for case in release.SCENARIOS["list-tabs"])
        release.check_scenarios("list-tabs", listing)
        for invalid in ["", listing.replace("list_offset", "offset_ui::list_offset"),
                        listing + "swapping: test\n"]:
            with self.assertRaisesRegex(ValueError, "UI test names"):
                release.check_scenarios("list-tabs", invalid)

    def test_check_release_report(self):
        ui = dict(name="list_offset", status="passed", steps=15, completed=15)
        report = dict(schema=1, ok=True, target="web", stage="complete", release=True, ui=ui)
        release.check_ui(report, "web", "list_offset", 15)
        for change in [dict(release=False), dict(target="ios"), dict(stage="plan"),
                       dict(ui={**ui, "name": "scroll_axes"}), dict(ui={**ui, "completed": 14}),
                       dict(ui={**ui, "completed": 0, "steps": 0})]:
            with self.assertRaisesRegex(ValueError, "did not finish"):
                release.check_ui({**report, **change}, "web", "list_offset", 15)
        report["target"] = "android"
        with self.assertRaisesRegex(ValueError, "test-signed"):
            release.check_ui(report, "android", "list_offset", 15)
        ui["androidTestKey"] = True
        release.check_ui(report, "android", "list_offset", 15)

    def test_no_driver_flags_are_ignored(self):
        def args(**options):
            defaults = dict(ui=True, target=["web"], browser=None, device=None, android_test_key=False)
            return release.driver_args(Namespace(**{**defaults, **options}))

        self.assertIsNone(args(ui=False))
        self.assertEqual(args(target=["windows"]), [])
        self.assertEqual(args(browser="webkit"), ["--browser", "webkit"])
        self.assertEqual(args(target=["ios"], device="Tablet"), ["--device", "Tablet"])
        self.assertEqual(args(target=["android"], device="emulator-5554", android_test_key=True),
                         ["--device", "emulator-5554", "--android-test-key"])
        for invalid in [dict(ui=False, browser="webkit"), dict(target=[]), dict(target=["web", "ios"]),
                        dict(target=["ios"], browser="webkit"), dict(target=["android"], device="phone"),
                        dict(android_test_key=True), dict(device="phone")]:
            with self.assertRaises(ValueError):
                args(**invalid)


class LocalRelease(unittest.TestCase):
    def test_catalog_summary_requires_complete_and_consistent_sources(self):
        counts = dict(mapped=3, review=0, unbound=1, total=4)
        row = dict(target="ios", rows=counts, calls=counts, byKind={"method": counts},
                   unboundReasons=[dict(calls=1, rows=1)])
        report = dict(version="1", schema=1, runtime="unverified", simulator=True,
                      layers=[dict(row, layer="swift"), dict(row, layer="apple")])
        release.verify_catalog(report, "1", simulator=True)
        with self.assertRaisesRegex(ValueError, "Incompatible"):
            release.verify_catalog(report, "1")
        report["layers"][0]["unboundReasons"] = []
        with self.assertRaisesRegex(ValueError, "gap breakdown"):
            release.verify_catalog(report, "1", simulator=True)
        report["layers"].pop(0)
        with self.assertRaisesRegex(ValueError, "Missing SDK layers"):
            release.verify_catalog(report, "1", simulator=True)

    def setUp(self):
        scratch = tempfile.TemporaryDirectory(prefix="rnkit test ")
        self.addCleanup(scratch.cleanup)
        self.base = Path(scratch.name)
        self.sdk = self.base / "SDK"
        release.write(self.sdk / "bin/rnkit", "locally verified CLI")
        release.write(self.sdk / "support/kit.rs", "// 한글\n")
        release.write_inventory(self.sdk, {
            "schema": 1, "host": "aarch64-apple-darwin",
            "cliSha256": release.fingerprint(self.sdk / "bin/rnkit"),
        })

    def test_quickstart_examples_are_in_the_archive(self):
        files = release.sdk_inputs()
        docs = (release.ROOT / "docs/sdk.md").read_text(encoding="utf-8")
        for target in re.findall(r"\]\(([^)]+)\)", docs):
            path = target.partition("#")[0]
            if path and "://" not in path:
                self.assertIn(path, files, "Broken link in the installed README")
        for name in ("pages", "insets"):
            self.assertIn(f"scripts/layout/{name}.rs", files)
            self.assertIn(f"scripts/layout/{name}_ui.rs", files)
        for name in (
            "scripts/pictures/app.rs", "scripts/pictures/ui.rs", "scripts/pictures/prepare.py",
            "scripts/layout/prepare.py", "scripts/inbox/prepare.py",
            "examples/counter/src/photo_source.rs", "examples/counter/photos.py",
            "examples/counter/hosts/android/src/debug/res/xml/rnkit_local_images.xml",
        ):
            self.assertIn(name, files)
        self.assertFalse(any("__pycache__" in path or path.endswith(".pyc") for path in files))

    def test_large_inventory_does_not_prevent_cli_discovery(self):
        for number in range(100):
            release.write(self.sdk / f"support/file-{number}.rs", "fn example() {}")
        release.write_inventory(self.sdk, {
            "schema": 1, "host": "aarch64-apple-darwin",
            "cliSha256": release.fingerprint(self.sdk / "bin/rnkit"),
        })
        self.assertGreater((self.sdk / "rnkit-files.json").stat().st_size, 4096)
        self.assertLessEqual((self.sdk / "rnkit-sdk.json").stat().st_size, 4096)
        self.assertEqual(release.inspect_bundle(self.sdk)["schema"], 1)
        release.write(self.sdk / "rnkit-files.json", "{}")
        with self.assertRaisesRegex(ValueError, "altered SDK file inventory"):
            release.inspect_bundle(self.sdk)

    def paired(self, name, host, text="// 한글\n", version="0.1.0-dev"):
        source = self.base / name
        binary = source / ("bin/rnkit.exe" if host.endswith("windows-msvc") else "bin/rnkit")
        release.write(binary, "CLI for " + host)
        release.write(source / "support/kit.rs", text)
        release.write_inventory(source, {
            "schema": 1, "host": host, "version": version, "packagesSha256": "3" * 64,
            "cliSha256": release.fingerprint(binary),
        })
        archive = self.base / (name + ".tar.gz")
        release.write_bundle(source, archive)
        self.write_checksum(archive)
        return archive

    def write_checksum(self, archive):
        release.write(self.base / (archive.name + ".sha256"), release.fingerprint(archive) + "  " + archive.name)

    def test_compare_installed_sources_across_hosts(self):
        mac = self.paired("mac", "aarch64-apple-darwin")
        win = self.paired("win", "x86_64-pc-windows-msvc")
        report = release.compare_sdks([mac, win])
        self.assertEqual(report["commonFiles"], 1)
        self.assertEqual(report["commonSha256"], release.compare_sdks([win, mac])["commonSha256"])
        self.assertNotEqual(*[b["cliSha256"] for b in report["builds"]])
        with self.assertRaisesRegex(ValueError, "Repeated host"):
            release.compare_sdks([mac, mac])
        with self.assertRaisesRegex(ValueError, "Different SDK version"):
            release.compare_sdks([mac, self.paired("older", "x86_64-pc-windows-msvc", version="0.0.1")])
        with self.assertRaisesRegex(ValueError, "support/kit.rs"):
            release.compare_sdks([mac, self.paired("other", "x86_64-pc-windows-msvc", text="// different")])

    def test_archive_checks_both_layers_of_hashes(self):
        archive = self.paired("mac", "aarch64-apple-darwin")
        release.write(self.base / "mac" / "support/kit.rs", "// unexpected")
        archive.unlink()
        release.write_bundle(self.base / "mac", archive)
        with self.assertRaisesRegex(ValueError, "checksum"):
            release.archive_source(archive)
        self.write_checksum(archive)
        with self.assertRaisesRegex(ValueError, "inventory mismatch"):
            release.archive_source(archive)

    def test_bundle_reproducible_when_local_metadata_changes(self):
        first = self.base / "a.tgz"
        second = self.base / "b.tgz"
        release.write_bundle(self.sdk, first)
        os.utime(self.sdk / "bin/rnkit", (1, 2))
        release.write_bundle(self.sdk, second)
        self.assertEqual(first.read_bytes(), second.read_bytes())
        with tarfile.open(first) as stream:
            entries = stream.getmembers()
            self.assertEqual([e.name for e in entries], [
                "rnkit/bin/rnkit", "rnkit/rnkit-files.json", "rnkit/rnkit-sdk.json", "rnkit/support/kit.rs",
            ])
            self.assertEqual([e.mode for e in entries], [0o755, 0o644, 0o644, 0o644])
            self.assertTrue(all(e.mtime == 0 and e.uid == 0 for e in entries))

    def test_installed_files_checked_before_execution(self):
        self.assertEqual(release.inspect_bundle(self.sdk)["schema"], 1)
        source = self.sdk / "support/kit.rs"
        release.write(source, "// changed")
        with self.assertRaisesRegex(ValueError, "altered SDK file support"):
            release.inspect_bundle(self.sdk)
        source.unlink()
        with self.assertRaisesRegex(ValueError, "Missing"):
            release.inspect_bundle(self.sdk)

    def test_extra_file_is_detected(self):
        release.write(self.sdk / "unlisted.rs", "")
        with self.assertRaisesRegex(ValueError, "Unexpected SDK files"):
            release.inspect_bundle(self.sdk)

    def package(self, extra=None, link=False, manifest_name="rnkit-unit"):
        name = "rnkit-unit"
        version = "0.1.0-dev"
        prefix = f"{name}-{version}"
        directory = self.base / "archives"
        directory.mkdir(exist_ok=True)
        path = directory / (prefix + ".crate")
        with tarfile.open(path, "w:gz") as out:
            def add(member, text):
                data = text.encode()
                entry = tarfile.TarInfo(prefix + "/" + member)
                entry.size = len(data)
                out.addfile(entry, io.BytesIO(data))
            add("Cargo.toml", f'[package]\nname="{manifest_name}"\nversion="{version}"\n')
            add("Cargo.lock", "version = 4\n")
            if link:
                entry = tarfile.TarInfo(prefix + "/link")
                entry.type = tarfile.SYMTYPE
                entry.linkname = "Cargo.toml"
                out.addfile(entry)
            if extra:
                add(extra, "")
        manifest = {"schema": 1, "version": version, "packages": {
            name: {"bytes": path.stat().st_size, "sha256": release.fingerprint(path)}}}
        release.write(directory / "packages.json", json.dumps(manifest))
        return path

    def test_normalized_packages_get_relative_paths(self):
        archive = self.package()
        working = self.base / "verification"
        paths = release.unpack(archive.parent, working)
        self.assertEqual(paths["rnkit-unit"].as_posix(), "sources/rnkit-unit-0.1.0-dev")
        config = release.read(working / ".cargo/config.toml")
        self.assertEqual(config["patch"]["crates-io"]["rnkit-unit"]["path"], paths["rnkit-unit"].as_posix())

    def test_archive_corruption_detected_before_extraction(self):
        archive = self.package()
        data = bytearray(archive.read_bytes())
        data[-1] ^= 1
        archive.write_bytes(data)
        with self.assertRaisesRegex(ValueError, "Checksum"):
            release.unpack(archive.parent, self.base / "verification")

    def test_unexpected_member_rejected(self):
        for i, args in enumerate([dict(extra="../outside"), dict(extra="a\\outside"),
                                  dict(extra="x:outside"), dict(link=True)]):
            with self.subTest(args=args):
                archive = self.package(**args)
                with self.assertRaisesRegex(ValueError, "Unexpected archive member"):
                    release.unpack(archive.parent, self.base / str(i))

    def test_metadata_cannot_substitute_another_package(self):
        archive = self.package(manifest_name="rnkit-other")
        with self.assertRaisesRegex(ValueError, "Cargo manifest"):
            release.unpack(archive.parent, self.base / "verification")

    @unittest.skipIf(os.name == "nt", "Symlinks can require Windows developer mode")
    def test_symlinks_are_never_followed(self):
        (self.sdk / "link").symlink_to(self.sdk / "bin/rnkit")
        with self.assertRaisesRegex(ValueError, "symbolic link"):
            release.inspect_bundle(self.sdk)
        with self.assertRaisesRegex(ValueError, "symbolic link"):
            release.write_bundle(self.sdk, self.base / "test.tar.gz")


if __name__ == "__main__":
    unittest.main()
