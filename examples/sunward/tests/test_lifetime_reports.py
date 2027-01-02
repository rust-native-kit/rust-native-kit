"""Offline view reports must preserve checker failures and numeric measurements."""
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile
from types import SimpleNamespace
import unittest

from diagnostics.lifetime_report import changes, payload, write_report


class LifetimeReport(unittest.TestCase):
    def test_changes_only_compare_measured_values_after_warmup(self):
        sparse = [1, 10, 25, 50, 100]
        self.assertEqual(changes(sparse, [1, 20, 20, 20, 20]), (0, None))
        self.assertEqual(changes(sparse, [1, 20, 30, 30, 30]), (1, 2))
        self.assertEqual(changes(sparse, [1, 20, 30, 20, 20]), (2, 3))
        self.assertEqual(changes(sparse, [1, 20, 21, 22, 23]), (3, 4))

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.args = SimpleNamespace(
            html=self.root / "lifetime.html", android=None, ios=None, cycles=11,
            after_gc=False, require_collected=False, require_immediate=False,
            max_extra_allocations=None, max_extra_bytes=None,
        )
        self.samples = {n: dict(rust_allocations=10, rust_bytes=40, before_gpu=54, after_gpu=0)
                        for n in range(1, 12)}

    def test_mac_display_metrics_are_optional_for_old_recordings(self):
        series = payload(self.args, self.samples, None, None, None)["series"]
        self.assertNotIn("observers", [s["key"] for s in series])
        for row in self.samples.values():
            row.update(observers=0, frames=30, active_ticks=14, active_us=233333)
        series = payload(self.args, self.samples, None, None, None)["series"]
        values = {s["key"]: s["values"] for s in series}
        self.assertEqual(values["observers"], [0] * 11)
        self.assertEqual(values["active_us"][-1], 233333)

    def contents(self):
        text = self.args.html.read_text(encoding="utf-8")
        marker = '<script id="dataset" type="application/json">'
        return json.loads(text.split(marker)[1].split("</script>")[0])

    def test_failed_byte_budget_returns_error_and_still_produces_chart(self):
        header = ("cycle mode frames ticks before_gpu after_gpu main_worlds render_worlds "
                  "views last_view in_window layers rust_allocations rust_bytes elapsed_ms")
        rows = [header]
        for n in range(1, 12):
            mode = "2D" if n % 2 else "3D"
            rows.append(f"{n} {mode} 8 6 300 0 0 0 0 0 0 0 10 {40 if n < 11 else 80} {n}")
        src = self.root / "mac.tsv"
        src.write_text("\n".join(rows).replace(" ", "\t"))
        check = Path(__file__).resolve().parents[1] / "verify_lifetimes.py"
        p = subprocess.run([sys.executable, "-B", check, "--macos", src, "--cycles", "11",
                            "--max-extra-bytes", "0", "--html", self.args.html],
                           text=True, capture_output=True, timeout=15)
        self.assertNotEqual(p.returncode, 0)
        result = self.contents()
        self.assertIn("rust_bytes increase exceeds 0", result["error"])
        self.assertEqual(result["series"][0]["values"][-2:], [40, 80])
        self.assertEqual(result["bytesLimit"], 0)

    def test_apple_late_close_preserves_its_index_and_final_idle_sample(self):
        self.args.ios = self.root / "trace.json"
        rows = [dict(row, transition=n, wait_frames=10, gpu_release_us=0,
                     wgpu_at_close=0, wgpu_after_10=0) for n, row in self.samples.items()]
        rows[2].update(wgpu_at_close=7, wgpu_after_10=5, gpu_release_us=240000,
                       gpu_release_frame=14, wait_frames=14)
        rows.append(dict(rows[-1], wait_frames=360, rust_bytes=44))
        result = payload(self.args, None, json.dumps(rows), None, "close 3: late GPU drain")
        self.assertEqual(result["issue"], 3)
        self.assertEqual(result["cycles"], list(range(1, 12)))
        values = {s["key"]: s["values"] for s in result["series"]}
        self.assertEqual(values["wgpu_after_10"][2], 5)
        self.assertEqual(values["rust_bytes"][-1], 44)
        with self.assertRaisesRegex(ValueError, "incomplete"):
            payload(self.args, None, json.dumps(rows[:-1]), None, "late GPU drain")

    def test_android_only_uses_checkpoints_from_the_matching_capture(self):
        self.args.android = self.root / "view-qa.tsv"
        self.args.android.write_text("run 1")
        folder = self.root / "android"
        folder.mkdir()
        copy = folder / "view-qa.tsv"
        copy.write_text("run 2")
        samples = {i: self.samples[i] for i in (1, 10, 11)}
        events = []
        for cycle in samples:
            events.extend([dict(event="expired", closed=cycle, workers=1),
                           dict(event="java", java_views=1, java_textures=2),
                           dict(event="gc_requested"),
                           dict(event="java", java_views=0, java_textures=0)])
        records = [dict(cycle=n, pss_kib=n*40, native_alloc_kib=n*20) for n in samples]
        (folder / "checkpoints.json").write_text(json.dumps(records))

        def chart():
            result = payload(self.args, samples, "", events, None)
            return {s["key"]: s["values"] for s in result["series"]}

        self.assertNotIn("pss_kib", chart())
        copy.write_text("run 1")
        self.assertEqual(chart()["native_alloc_kib"], [20, 200, 220])
        self.assertEqual(chart()["java_views_after"], [0, 0, 0])
        self.assertEqual(chart()["java_textures_before"], [2, 2, 2])
        (folder / "checkpoints.json").write_text(json.dumps(records[1:]))
        self.assertNotIn("native_alloc_kib", chart())

    def test_embedded_data_cannot_close_the_script_or_overwrite_a_file(self):
        reason = "bad counter </script><script>unexpected()</script>"
        write_report(self.args, self.samples, "", None, reason)
        rendered = self.args.html.read_text()
        self.assertNotIn(reason, rendered)
        self.assertNotRegex(rendered, re.compile(r"<script\s+src="))
        self.assertEqual(self.contents()["error"], reason)
        with self.assertRaises(FileExistsError):
            write_report(self.args, self.samples, "", None, None)
        self.assertEqual(self.args.html.read_text(), rendered)
        self.samples[11]["rust_bytes"] = 2**53
        with self.assertRaises(ValueError):
            payload(self.args, self.samples, "", None, None)
