"""A frame-time result is meaningful only for a complete, correct workload."""

import unittest

from history import N, summarize, validate


def fixture(mode="native", platform="android"):
    ticks = [16_666_667 * i for i in range(N)]
    common = dict(platform=platform, mode=mode, hz=60, width=300, height=192, row=48,
                  cpuMs=10, count=102800, page=100, every=8, warmup=32,
                  warmMaxError=0, errors=[0] * N, bindingErrors=0, tickNs=ticks,
                  elapsedNs=ticks[-1] + 16_666_667, updateNs=[50_000] * N,
                  readyNs=[2_000_000 if i % 8 == 0 else 100_000 for i in range(N)])
    if platform == "android":
        frames = [[t, 2_000_000, 16_666_667, 5_000, 20_000, 0] for t in ticks]
        return dict(common, frames=frames, settled=[0] * N, pssKB=25000, pageBytes=16384)
    return dict(common, settled=[0] * N, residentKB=20000)


class MovingHistory(unittest.TestCase):
    def test_reject_wrong_message_even_with_zero_drift(self):
        bad = fixture()
        bad["bindingErrors"] = 1
        with self.assertRaisesRegex(ValueError, "Wrong message"):
            validate(bad)

    def test_every_scroll_and_draw_counts(self):
        for phase in ("errors", "settled"):
            trial = fixture(platform="ios")
            trial[phase][42] = -0.5
            with self.subTest(phase=phase), self.assertRaises(ValueError):
                validate(trial)
        trial = fixture()
        trial["readyNs"].pop()
        with self.assertRaisesRegex(ValueError, "Missing"):
            validate(trial)

    def test_missing_frames_and_invalid_budgets_are_not_successes(self):
        kit = fixture("rnkit")
        kit["frames"].pop(5)
        kit["frames"][0][2] = 0
        kit["frames"][1][1] = 23_000_000
        kit["frames"][2][5] = 1
        result = summarize([fixture(), kit])
        frames = result["variants"]["rnkit"]["androidFrames"]
        self.assertEqual(frames["reported"], N - 1)
        self.assertEqual(frames["validDeadlines"], N - 2)
        self.assertEqual(frames["withoutMatchingTimestamp"], 1)
        self.assertEqual(frames["droppedByListener"], 1)
        self.assertEqual(frames["exceeded"], 1)
        self.assertAlmostEqual(result["deadlineMissDifferencePP"], 100 / (N - 2), places=3)
        with self.assertRaisesRegex(ValueError, "Repeated frame"):
            validate({**kit, "frames": kit["frames"] * 2})

    def test_frame_stages_have_independent_counts(self):
        trials = [fixture(), fixture("rnkit")]
        for r in trials:
            for frame in r["frames"]:
                frame.extend([4_000_000, 900_000, 60_000, 100_000, 80_000, frame[0]])
            r["frames"][0][6] = -1
        result = summarize(trials)["variants"]["native"]["androidFrames"]
        self.assertEqual(result["gpu"]["n"], N - 1)
        self.assertEqual(result["gpu"]["p95Ms"], 4)
        self.assertEqual(result["commands"]["n"], N)
        self.assertEqual(result["budget"]["p95Ms"], 16.6667)
        with self.assertRaisesRegex(ValueError, "Different frame observers"):
            summarize([fixture(), trials[1]])
        trials[1]["frames"][1].pop()
        with self.assertRaisesRegex(ValueError, "Invalid frame"):
            validate(trials[1])

    def test_winui_checks_motion_and_page_separately(self):
        pair = [fixture(m, "windows") for m in ("native", "rnkit")]
        for r in pair:
            del r["hz"]
            r.update(verified=N + 32, workingSetKB=40_000, scale=1,
                     draws=[1 + int(i % 8 == 0) for i in range(N)], motionNs=[100_000] * N)
        result = summarize(pair)
        self.assertNotIn("hz", result)
        self.assertEqual(result["variants"]["rnkit"]["renderEventsPage"]["max"], 2)
        pair[1]["draws"][16] = 1
        with self.assertRaisesRegex(ValueError, "Missing WinUI rendering events"):
            summarize(pair)

    def test_web_allows_timer_rounding_but_rejects_mixed_browsers(self):
        pair = [fixture(m, "web") for m in ("native", "rnkit")]
        for r in pair:
            del r["hz"]
            r.update(verified=N + 32, peak=9, browser="webkit", version="26.5")
            r["updateNs"][3] = r["readyNs"][3] = 0
        self.assertEqual(summarize(pair)["variants"]["native"]["belowTimerResolution"], 1)
        pair[0]["browser"] = "chromium"
        with self.assertRaisesRegex(ValueError, "browser"):
            summarize(pair)
        pair[1]["verified"] = N + 31
        with self.assertRaisesRegex(ValueError, "Incomplete observations"):
            validate(pair[1])

    def test_phase_counts_and_balanced_launches(self):
        trials = [fixture(m, "macos") for m in ("native", "rnkit", "rnkit", "native")]
        report = summarize(trials)
        self.assertEqual(report["pageReadyP95DifferenceMs"], 0)
        self.assertNotIn("deadlineMissDifferencePP", report)
        for row in report["variants"].values():
            self.assertEqual(row["readyPage"]["n"], 48)
            self.assertEqual(row["readyScroll"]["n"], 336)
            self.assertEqual(row["readyPage"]["p95Ms"], 2)
            self.assertEqual(row["readyScroll"]["p95Ms"], 0.1)
        with self.assertRaisesRegex(ValueError, "order"):
            summarize(trials[:2] * 2)
        with self.assertRaisesRegex(ValueError, "Incomplete"):
            summarize(trials[:3])
        trials[0]["width"] += 1
        with self.assertRaisesRegex(ValueError, "width"):
            summarize(trials)


if __name__ == "__main__":
    unittest.main()
