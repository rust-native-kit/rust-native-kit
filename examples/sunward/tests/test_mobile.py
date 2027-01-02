"""Exercise the mobile recording setup without a connected device."""
import os
import plistlib
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

from diagnostics import mobile


class MobileTests(unittest.TestCase):
    def setUp(self):
        folder = TemporaryDirectory(prefix="game qa ")
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)

    def test_android_stages_a_separate_debug_app(self):
        original = mobile.SDK / "android/demo/Cargo.toml"
        before = original.read_bytes()
        with patch.dict(os.environ, {"GIT_DIR": "/missing", "GIT_WORK_TREE": "/missing"}):
            game = mobile.stage(self.root, "android")
        self.assertIn(mobile.APP, (game / "android/demo/Cargo.toml").read_text())
        self.assertIn("view-qa.tsv", (game / "diagnostics/android_probe.rs").read_text())
        self.assertIn("android_probe.rs", (game / "android/src/lib.rs").read_text())
        self.assertFalse((game / "android/demo/target").exists())
        self.assertFalse((game / "android/demo/hosts/android/build").exists())
        self.assertNotIn(mobile.APP, (game / "apple/ios.sh").read_text())
        self.assertIn((mobile.KIT / "vendor/game/bevy_shader").as_posix(),
                      (game / "Cargo.toml").read_text())
        self.assertEqual(before, original.read_bytes())

    def test_ipad_can_use_the_whole_portrait_or_landscape_screen(self):
        manifest = plistlib.loads((mobile.SDK / "mobile/Info.plist").read_bytes())
        key = "UISupportedInterfaceOrientations"
        landscape = {"UIInterfaceOrientationLandscapeLeft", "UIInterfaceOrientationLandscapeRight"}
        portrait = {"UIInterfaceOrientationPortrait", "UIInterfaceOrientationPortraitUpsideDown"}
        self.assertEqual(set(manifest[key]), landscape)
        self.assertEqual(set(manifest[key + "~ipad"]), landscape | portrait)
        self.assertIn(2, manifest["UIDeviceFamily"])

    def test_ios_stages_a_separate_bundle(self):
        original = mobile.SDK / "apple/ios.sh"
        before = original.read_bytes()
        game = mobile.stage(self.root, "ios")
        script = (game / "apple/ios.sh").read_text()
        self.assertIn(mobile.APP, script)
        self.assertIn("RNKitLifetime.app", script)
        self.assertIn("libios_lifetime.a", script)
        self.assertTrue((game / "diagnostics/ios_probe.rs").is_file())
        self.assertNotIn(mobile.APP, (game / "android/demo/Cargo.toml").read_text())
        self.assertEqual(before, original.read_bytes())

    def test_selection_requires_one_booted_iphone_or_an_explicit_id(self):
        ios = [{"udid": "A", "state": "Booted"}, {"udid": "B", "state": "Shutdown"}]
        devices = {"SimRuntime.iOS-26": ios,
                   "SimRuntime.tvOS-26": [{"udid": "C", "state": "Booted"}]}
        self.assertEqual(mobile.ios_device(devices, "booted"), "A")
        with self.assertRaises(RuntimeError):
            mobile.ios_device(devices, "B")
        ios[1]["state"] = "Booted"
        with self.assertRaises(RuntimeError):
            mobile.ios_device(devices, "booted")
        self.assertEqual(mobile.ios_device(devices, "B"), "B")

    def test_an_old_trace_does_not_count_as_a_new_sample(self):
        path = self.root / "lifetime.json"
        self.assertIsNone(mobile.file_version(path))
        path.write_bytes(b"[]")
        first = mobile.file_version(path)
        os.utime(path, ns=(1, path.stat().st_mtime_ns))
        self.assertEqual(first, mobile.file_version(path))
        replacement = self.root / "atomic"
        replacement.write_bytes(path.read_bytes())
        os.utime(replacement, ns=(1, path.stat().st_mtime_ns))
        replacement.replace(path)
        self.assertNotEqual(first, mobile.file_version(path))

    def test_wait_for_the_last_close_and_settling_time(self):
        self.assertFalse(mobile.ios_ready([], 100))
        self.assertFalse(mobile.ios_ready([{"transition": 99, "wait_frames": 360}], 100))
        self.assertFalse(mobile.ios_ready([{"transition": 100, "wait_frames": 120}], 100))
        self.assertTrue(mobile.ios_ready([{"transition": 100, "wait_frames": 360}], 100))
