"""Checks for the Android two-view experiment and its single-remount control."""
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from android.view_report import comparison, write_report


class ViewReportTests(unittest.TestCase):
    def setUp(self):
        self.trial = [
            dict(cycle=1, elapsed_ms=3000, views=["800x400"], native_alloc_kib=340, threads=3),
            dict(cycle=10, elapsed_ms=7000, views=["800x400"], native_alloc_kib=351, threads=3),
        ]
        self.control = [
            dict(self.trial[0], reference_cycle=1, target_ms=0, elapsed_ms=6000),
            dict(self.trial[0], reference_cycle=10, target_ms=4000, elapsed_ms=10070,
                 native_alloc_kib=338),
        ]

    def test_control_uses_its_own_baseline_and_keeps_actual_jitter(self):
        result = comparison(self.trial, self.control)
        self.assertEqual(result["cycles"], [1, 10])
        self.assertEqual(result["times"], [0, 4000])
        self.assertEqual(result["actual"], [0, 4070])
        self.assertEqual(result["series"][0]["trial"], [340, 351])
        self.assertEqual(result["series"][0]["control"], [340, 338])

    def test_incomplete_or_unrelated_control_is_rejected(self):
        with self.assertRaisesRegex(ValueError, "Missing paired"):
            comparison(self.trial, self.control[:-1])
        for key, value in [("cycle", 10), ("reference_cycle", 9), ("target_ms", 4001),
                           ("elapsed_ms", 6000), ("views", ["400x200"])]:
            with self.subTest(key=key), self.assertRaises(ValueError):
                comparison(self.trial, [self.control[0], dict(self.control[1], **{key: value})])

    def test_only_shared_integer_measurements_are_embedded(self):
        self.trial[0]["threads"] = None
        self.assertEqual([s["key"] for s in comparison(self.trial, self.control)["series"]],
                         ["native_alloc_kib"])
        for invalid in [True, -1, 2**53, "</script>"]:
            self.trial[0]["native_alloc_kib"] = invalid
            with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                comparison(self.trial, self.control)

    def test_report_does_not_embed_arbitrary_fields_or_overwrite_data(self):
        self.control[0]["extra"] = "<script>malicious()</script>"
        with TemporaryDirectory() as tmp:
            html = Path(tmp) / "compare.html"
            write_report(self.trial, self.control, html)
            text = html.read_text()
            data = json.loads(text.split('type="application/json">')[1].split("</script>")[0])
            self.assertEqual(data["cycles"], [1, 10])
            self.assertNotIn("malicious", text)
            with self.assertRaises(FileExistsError):
                write_report(self.trial, self.control, html)
