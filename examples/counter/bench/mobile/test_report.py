"""Synthetic input checks. No phone or emulator needed."""
from copy import deepcopy
import unittest

from report import MODES, summarize


def trial(mode="rnkit", android=True):
    common = dict(mode=mode, warmup=20, hz=60, readyNs=5, elapsedNs=10, model="unit",
                  cpuMs=4, round=1, frameNs=[10, 16], budgetNs=[10, 10])
    first, last = [1] * 120, [2] * 120
    if android:
        return dict(common, platform="android", feedback="flat", sdk=36, drawNs=first,
                    commitNs=last, gpuNs=[0, 1], commandsNs=[1, 1], layoutNs=[1, 0],
                    drawWorkNs=[0, 1], droppedMetrics=0, pssKB=1000)
    return dict(common, platform="ios", feedback="system", sdk="26.2",
                labelNs=first, tickNs=last, residentKB=1000)


class Reports(unittest.TestCase):
    def test_order_and_thresholds(self):
        rows = [trial(k) for k in MODES]
        rows[1]["commitNs"][-6:] = [40_000_000] * 6
        result = summarize(rows)
        r = result["scenarios"]["flat"]
        self.assertEqual(r["rnkit"]["deadlineMissPct"], 50)
        self.assertEqual(r["rnkit"]["commitMs"]["p95"], 2e-6)
        self.assertEqual(r["rnkit"]["deadlines"][0]["misses"], 1)
        self.assertFalse(result["balancedRounds"])
        self.assertTrue(r["comparison"]["withinOnePeriod"])
        rows[1]["commitNs"][-7] = 40_000_000
        self.assertFalse(summarize(rows)["scenarios"]["flat"]["comparison"]["withinOnePeriod"])

    def test_dropped_and_unknown_have_bounds(self):
        rows = [trial(k) for k in MODES]
        rows[1].update(droppedMetrics=2, budgetNs=[0, 10])
        result = summarize(rows)["scenarios"]["flat"]
        self.assertEqual(result["rnkit"]["deadlineMissPct"], 100)
        self.assertEqual(result["rnkit"]["missPctBounds"], [25, 100])
        self.assertFalse(result["comparison"]["withinOnePoint"])

    def test_display_link_does_not_count_as_android_deadlines(self):
        rows = [trial(k, False) for k in MODES]
        for row in rows:
            row.update(frameNs=[14, 15])
        result = summarize(rows)["scenarios"]["system"]
        self.assertEqual(result["rnkit"]["displayLinkGapsPct"], 50)
        self.assertNotIn("deadlineMissPct", result["rnkit"])
        self.assertNotIn("withinOnePoint", result["comparison"])

    def test_broken_series_cannot_pass(self):
        rows = [trial(k) for k in MODES]
        for override in (dict(feedback="system"), dict(round=2), dict(warmup=2),
                         dict(cpuMs=float("nan")), dict(drawNs=[1]), dict(hz=120),
                         dict(gpuNs=[1]), dict(commitNs=[0] * 120), dict(budgetNs=[0, 0]),
                         dict(model="other"), dict(renderer="other")):
            sample = deepcopy(rows)
            sample[1].update(override)
            with self.subTest(fields=list(override)), self.assertRaises(ValueError):
                summarize(sample)
        for samples in ([], rows[:2], rows * 2):
            with self.assertRaises(ValueError):
                summarize(samples)

    def test_steady_diagnostic_requires_continuous_drawing(self):
        rows = [dict(trial(k), feedback="steady") for k in MODES]
        with self.assertRaisesRegex(ValueError, "continuous"):
            summarize(rows)
        for row in rows:
            for field in ("frameNs", "budgetNs", "commandsNs", "gpuNs", "layoutNs", "drawWorkNs"):
                row[field] *= 360
        result = summarize(rows)["scenarios"]
        self.assertEqual(result["steady"]["rnkit"]["frameCount"], 720)

    def test_incomplete_launch_schedule(self):
        plan = dict(platform="android", variants=["flat", "ripple"], rounds=6)
        rows = [trial(k) for k in MODES]
        with self.assertRaises(ValueError):
            summarize(rows, plan)
        rows += [dict(r, feedback="ripple") for r in rows]
        with self.assertRaises(ValueError):
            summarize(rows, plan)
        rows = [dict(row, round=n) for n in range(1, 7) for row in rows]
        self.assertTrue(summarize(rows, plan)["balancedRounds"])


if __name__ == "__main__":
    unittest.main()
