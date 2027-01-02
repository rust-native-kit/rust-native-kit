"""Profile trace fixtures. Image verification is tested with real game captures."""
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

import verify_profiles as verify


def sample(scene, interval):
    return dict(
        name=scene, round=1, timing="real_time", mode="replay", maps="reference",
        width_px=800, height_px=480, adapter={}, os="test", arch="test",
        warmup_frames=60, samples=180, frame_time_sum_us=180 * interval,
        frame_ms_p50_p95_p99=[interval / 1000] * 3, main_schedule_ms_p50_p95_p99=[1] * 3,
        mean_fps=1e6 / interval, max_frame_ms=interval / 1000,
        over_60hz=180 if interval > 16_666 else 0,
        over_25ms=180 if interval > 25_000 else 0, over_30hz=0,
    )


class ProfileTests(unittest.TestCase):
    def setUp(self):
        folder = TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.path = Path(folder.name)
        self.rows = [sample(verify.SCENES[0], 10_000), sample(verify.SCENES[1], 25_000)]
        self.report = self.path / "report.json"
        self.summary = self.path / "summary.json"
        self.report.write_text(json.dumps(self.rows))
        self.summary.write_text(json.dumps(self.rows[::-1]))
        self.csv = self.path / "frames.csv"
        self.lines = [",".join(verify.TRACE_HEADER)] + [
            f"{run},{frame},{us},1000" for run, us in [(1, 10_000), (2, 25_000)]
            for frame in range(61, 241)
        ]
        self.csv.write_text("\n".join(self.lines))

    def check(self, **options):
        with patch.object(verify, "check_scene"):
            return verify.check(self.path, {}, **options)

    def test_limits_apply_to_each_scene_and_accept_exact_boundary(self):
        self.assertEqual(len(self.check(min_fps=40, max_p95_ms=25)), 2)
        with self.assertRaisesRegex(ValueError, "mean"):
            self.check(min_fps=40.001)
        with self.assertRaisesRegex(ValueError, "p95"):
            self.check(max_p95_ms=24.999)

    def test_missing_duplicate_and_extra_samples_fail(self):
        for lines in [self.lines[:-1], self.lines + [self.lines[-1]],
                      self.lines[:2] + self.lines[1:], self.lines[::-1]]:
            self.csv.write_text("\n".join(lines))
            with self.assertRaises(ValueError):
                self.check()

    def test_bad_intervals_and_modified_schedules_fail(self):
        for change in ["1,61,-1,1000", "1,61,4294967296,1000", "1,61,10001,1000"]:
            self.csv.write_text("\n".join([self.lines[0], change, *self.lines[2:]]))
            with self.assertRaises(ValueError):
                self.check()
        self.csv.write_text("\n".join(self.lines).replace(",1000\n", ",1700\n"))
        with self.assertRaisesRegex(ValueError, "main_schedule"):
            self.check()

    def test_summary_and_round_must_match_recomputed_values(self):
        for path in [self.report, self.summary]:
            original = path.read_text()
            for key, incorrect in [
                ("max_frame_ms", 42), ("mean_fps", 41), ("over_25ms", 1),
                ("frame_ms_p50_p95_p99", [10, 25, 25]),
            ]:
                rows = json.loads(original)
                rows[0][key] = incorrect
                path.write_text(json.dumps(rows))
                with self.assertRaises(ValueError):
                    self.check()
            path.write_text(original)

    def test_legacy_results_do_not_supply_a_measured_frame_rate(self):
        self.csv.unlink()
        with self.assertRaisesRegex(ValueError, "missing frames.csv"):
            self.check()
        for row in self.rows:
            for key in ["frame_time_sum_us", "mean_fps", "over_25ms"]:
                del row[key]
        for f in [self.summary, self.report]:
            f.write_text(json.dumps(self.rows))
        self.assertEqual(len(self.check()), 2)
        for flags in [{"require_trace": True}, {"min_fps": 20}]:
            with self.assertRaisesRegex(ValueError, "missing frames.csv"):
                self.check(**flags)
