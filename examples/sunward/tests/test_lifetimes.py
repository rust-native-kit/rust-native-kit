"""Small fixtures for the trace checker. No GPU or device is required."""
import json
import unittest

import verify_lifetimes as lifetime
from android.stress import idle_schedule, lifetime_checkpoints, memory_counters


def idle_trace():
    zero = dict.fromkeys((
        "surfaces textures buffers texture_views samplers bind_groups shader_modules "
        "compute_pipelines render_pipelines bind_group_layouts pipeline_layouts "
        "command_encoders command_buffers query_sets external_textures pipeline_caches "
        "render_bundles compute_passes render_passes render_bundle_encoders "
        "main_worlds render_worlds windows screens jobs native_textures"
    ).split(), 0)
    warm = dict(zero, devices=1, queues=1, adapters=1)
    view = dict(created=1, java_views=0, java_textures=0, released=0, live_unreleased=0)
    rows = [
        dict(warm, event="pre_drop", closed=0, main_worlds=1, render_worlds=1,
             textures=28, buffers=66, shader_modules=4),
        dict(warm, event="post_drop"),
        dict(zero, event="callback"),
        dict(zero, event="screen_dropped"),
        dict(event="native_destroyed", native_textures=1),
        dict(event="texture_released", native_textures=0),
        dict(zero, event="expired", workers=1, devices=0, queues=0, adapters=0),
        dict(view, event="java"),
        dict(event="gc_requested", created=1),
        dict(view, event="java"),
    ]
    return [dict({"closed": 1, "elapsed_ms": n + (5000 if n >= 6 else 0)}, **row)
            for n, row in enumerate(rows)]


class Android(unittest.TestCase):
    def test_short_and_long_runs_preserve_the_warm_baseline(self):
        self.assertEqual(lifetime_checkpoints(12), {1, 5, 10, 12})
        self.assertEqual(lifetime_checkpoints(100), {1, 10, 25, 50, 75, 100})
        self.assertEqual(lifetime_checkpoints(305),
                         {1, 10, 25, 50, 75, 100, 200, 300, 305})
        for count in (11, 25, 49, 50, 75, 500, 2000):
            self.assertEqual(max(lifetime_checkpoints(count)), count)

    def test_control_matches_elapsed_time_instead_of_repeating_input(self):
        samples = [
            {"cycle": 1, "elapsed_ms": 13224},
            {"cycle": 10, "elapsed_ms": 49648},
            {"cycle": 20, "elapsed_ms": 91592},
        ]
        self.assertEqual(idle_schedule(samples), [(1, 0), (10, 36424), (20, 78368)])
        for bad in ([], samples[1:], samples[:1], samples[::-1],
                    [samples[0], samples[0]], [samples[0], {"cycle": 2}],
                    [samples[0], {"cycle": 2, "elapsed_ms": 13000}]):
            with self.subTest(samples=bad), self.assertRaises(ValueError):
                idle_schedule(bad)

    def test_heap_allocation_is_separate_from_process_pss(self):
        data = """
          Native Heap    43306 43164 104 38 44052 108468 66760 38629
          Dalvik Heap     6112   500 5388 24 6732   3736  1868  1868
          Native Heap: 43164 44052
            TOTAL PSS: 155482            TOTAL RSS: 226900
               Views: 12              ViewRootImpl: 1
        """
        counters = memory_counters(data)
        self.assertEqual(counters["pss_kib"], 155482)
        self.assertEqual(counters["native_alloc_kib"], 66760)
        self.assertEqual(counters["dalvik_alloc_kib"], 1868)
        self.assertIsNone(memory_counters("Native Heap: 43164 44052")["native_alloc_kib"])

    def test_warm_device_and_released_wrapper_are_allowed(self):
        rows = idle_trace()
        rows[-3].update(java_views=1, java_textures=1, released=1)
        raw = "\n".join(row["event"] + " " + " ".join(
            f"{k}={v}" for k, v in row.items() if k != "event") for row in rows)
        self.assertEqual(lifetime.android(raw, 1), {1: rows[6]})

    def test_android_tracking_storage_must_not_grow(self):
        rows = idle_trace()
        samples = [r for r in rows if r["event"] == "java"]
        for sample in samples:
            sample.update(view_slots=2000, texture_slots=2000, slot_bytes=8)
        self.assertEqual(lifetime.android(json.dumps(rows), 1), {1: rows[6]})
        samples[-1]["view_slots"] *= 2
        with self.assertRaisesRegex(ValueError, "storage changed"):
            lifetime.android(json.dumps(rows), 1)
        for sample in samples:
            sample["view_slots"] = 0
        with self.assertRaisesRegex(ValueError, "insufficient"):
            lifetime.android(json.dumps(rows), 1)

    def test_post_gc_budget_needs_its_own_rust_sample(self):
        rows = idle_trace()
        with self.assertRaisesRegex(ValueError, "missing Rust sample"):
            lifetime.android(json.dumps(rows), 1, after_gc=True)
        rows[6].update(rust_bytes=400, rust_allocations=25)
        rows.append(dict(rows[6], event="gc_settled", created=1, elapsed_ms=5358,
                         rust_bytes=200, rust_allocations=15))
        self.assertEqual(lifetime.android(json.dumps(rows), 1)[1]["rust_bytes"], 400)
        sample = lifetime.android(json.dumps(rows), 1, after_gc=True)[1]
        self.assertEqual((sample["rust_bytes"], sample["rust_allocations"]), (200, 15))
        for key, wrong in (("created", 2), ("closed", 0), ("elapsed_ms", 5357), ("jobs", 1)):
            with self.subTest(key=key), self.assertRaises(ValueError):
                changed = rows[:-1] + [dict(rows[-1], **{key: wrong})]
                lifetime.android(json.dumps(changed), 1, after_gc=True)

    def test_released_wrappers_and_collected_wrappers_are_different(self):
        rows = idle_trace()
        rows[-3].update(java_views=1, java_textures=1, released=1)
        rows[-1]["elapsed_ms"] = 5358
        rows.append(dict(rows[6], event="gc_settled", created=1, elapsed_ms=5358))

        def check():
            return lifetime.android(json.dumps(rows), 1, after_gc=True, require_collected=True)

        self.assertEqual(check(), {1: rows[-1]})
        for field in ("java_views", "java_textures"):
            with self.subTest(field=field):
                rows[-2][field] = 1
                rows[-2]["released"] = rows[-2]["java_textures"]
                # Android may delay collection even if the underlying texture was released.
                lifetime.android(json.dumps(rows), 1, after_gc=True)
                with self.assertRaisesRegex(ValueError, field):
                    check()
                rows[-2].update(java_views=0, java_textures=0, released=0)
        rows[-2]["elapsed_ms"] -= 1
        with self.assertRaisesRegex(ValueError, "early Java"):
            check()
        rows[-2]["java_views"] = 2
        with self.assertRaisesRegex(ValueError, "invalid Java"):
            lifetime.android(json.dumps(rows), 1)
        with self.assertRaisesRegex(ValueError, "require --after-gc"):
            lifetime.android(json.dumps(rows), 1, require_collected=True)

    def test_resources_are_released_at_the_corresponding_phase(self):
        for phase, key, value in (
            ("post_drop", "textures", 1),
            ("post_drop", "bind_groups", 1),
            ("callback", "jobs", 1),
            ("screen_dropped", "screens", 1),
            ("texture_released", "elapsed_ms", 0),
            ("texture_released", "native_textures", 1),
            ("expired", "elapsed_ms", 5000),
            ("expired", "devices", 1),
            ("expired", "workers", 3),
            ("java", "live_unreleased", 1),
        ):
            with self.subTest(phase=phase, key=key):
                rows = idle_trace()
                next(row for row in rows if row["event"] == phase)[key] = value
                with self.assertRaises(ValueError):
                    lifetime.android(json.dumps(rows), 1)

    def test_missing_events_are_detected(self):
        rows = idle_trace()
        for n in range(len(rows)):
            with self.subTest(missing=n), self.assertRaises(ValueError):
                lifetime.android(json.dumps(rows[:n] + rows[n + 1:]), 1)
        # The callback and the release may be in the same clock tick.
        rows[5]["elapsed_ms"] = rows[4]["elapsed_ms"]
        lifetime.android(json.dumps(rows), 1)
        rows[4], rows[5] = rows[5], rows[4]
        with self.assertRaisesRegex(ValueError, "out-of-order"):
            lifetime.android(json.dumps(rows), 1)


class Apple(unittest.TestCase):
    def test_mac_display_callback_is_released_and_playback_fits_the_interval(self):
        header = ("cycle mode frames ticks before_gpu after_gpu main_worlds render_worlds "
                  "views last_view in_window layers rust_allocations rust_bytes elapsed_ms "
                  "observers active_us active_ticks")
        row = "1 2D 10 5 300 0 0 0 0 0 0 0 100 512 320"

        def verify(fields):
            return lifetime.macos((header + "\n" + row + " " + fields).replace(" ", "\t"), 1)

        self.assertEqual(verify("0 66700 4")[1]["active_ticks"], 4)
        with self.assertRaisesRegex(ValueError, "observers=1"):
            verify("1 66700 4")
        for fields in ("0 66700 5", "0 -1 4", "0 400000 4", "0 66700 -1"):
            with self.subTest(fields=fields), self.assertRaisesRegex(ValueError, "playback"):
                verify(fields)
        header += " game_us"
        self.assertEqual(verify("0 66700 4 50000")[1]["game_us"], 50000)
        with self.assertRaisesRegex(ValueError, "60 Hz"):
            verify("0 66700 4 32000")

    def test_macos_alternates_scenes_and_releases_native_objects(self):
        header = ("cycle mode frames ticks before_gpu after_gpu main_worlds render_worlds "
                  "views last_view in_window layers rust_allocations rust_bytes elapsed_ms")
        first = "1 2D 8 6 300 0 0 0 0 0 0 0 100 512 10"
        last = "2 3D 8 6 380 0 0 0 0 0 0 0 100 512 20"

        def verify(row):
            data = "\n".join((header, first, row)).replace(" ", "\t")
            return lifetime.macos(data, 2)

        self.assertEqual(verify(last)[2]["rust_bytes"], 512)
        for field, value in (("mode", "2D"), ("cycle", "1"), ("before_gpu", "0"),
                             ("views", "1"), ("layers", "1"), ("after_gpu", "1"),
                             ("elapsed_ms", "9")):
            fields = last.split()
            fields[header.split().index(field)] = value
            with self.subTest(field=field), self.assertRaises(ValueError):
                verify(" ".join(fields))

    def test_game_must_run_and_every_close_must_release_resources(self):
        row = dict(transition=1, opened=1, ticks=2, no_ticks=0, layers_seen=1,
                   subviews_seen=2, main_worlds=0, render_worlds=0, wgpu_owned=0,
                   wgpu_owned_sum=0, root_views=0, subviews=0, metal_layers=0, wait_frames=10)
        final = dict(row, wait_frames=360)
        self.assertEqual(lifetime.apple(json.dumps([row, final]), 1), {1: final})
        for key in ("ticks", "render_worlds", "wgpu_owned", "root_views", "metal_layers"):
            with self.subTest(key=key), self.assertRaises(ValueError):
                changed = dict(row, **{key: 0 if key == "ticks" else 1})
                lifetime.apple(json.dumps([changed, final]), 1)

    def test_ios_automatic_clock_detaches_before_close_returns(self):
        row = dict(transition=1, opened=1, ticks=2, no_ticks=0, layers_seen=1,
                   subviews_seen=2, main_worlds=0, render_worlds=0, wgpu_owned=0,
                   wgpu_owned_sum=0, root_views=0, subviews=0, metal_layers=0, wait_frames=10,
                   auto_clock=1, during_close=0, at_return=0, after_one=0, after_idle=0,
                   extra_ticks=0)
        final = dict(row, wait_frames=360)
        self.assertEqual(lifetime.apple(json.dumps([row, final]), 1), {1: final})
        for key in ("during_close", "at_return", "after_one", "after_idle", "extra_ticks"):
            with self.subTest(field=key), self.assertRaisesRegex(ValueError, key):
                lifetime.apple(json.dumps([dict(row, **{key: 1}), final]), 1)
        del final["after_idle"]
        with self.assertRaisesRegex(ValueError, "incomplete game clock"):
            lifetime.apple(json.dumps([row, final]), 1)

    def test_immediate_and_settled_gpu_ownership_are_distinct(self):
        row = dict(transition=1, opened=1, ticks=2, no_ticks=0, layers_seen=1,
                   subviews_seen=2, main_worlds=0, render_worlds=0, wgpu_owned=0,
                   wgpu_owned_sum=0, root_views=0, subviews=0, metal_layers=0, wait_frames=10,
                   before_gpu=320, dimension=2, active_frames=5, creating_pipelines=12,
                   wgpu_at_close=34, gpu_release_frame=2)
        final = dict(row, wait_frames=360)
        data = json.dumps([row, final])
        self.assertEqual(lifetime.apple(data, 1), {1: final})
        with self.assertRaisesRegex(ValueError, "wgpu_at_close"):
            lifetime.apple(data, 1, require_immediate=True)
        delayed = dict(row, wgpu_after_10=3, gpu_release_frame=85,
                       gpu_release_us=1_405_000, wait_frames=85)
        with self.assertRaisesRegex(ValueError, "released by callback 85"):
            lifetime.apple(json.dumps([delayed, dict(delayed, wait_frames=360)]), 1)
        with self.assertRaisesRegex(ValueError, "invalid GPU release time"):
            bad = dict(row, wgpu_after_10=0, gpu_release_us=0)
            lifetime.apple(json.dumps([bad, dict(bad, wait_frames=360)]), 1)
        for key, value in (("before_gpu", 0), ("dimension", 3), ("active_frames", 0),
                           ("gpu_release_frame", 11), ("gpu_release_frame", 0),
                           ("wgpu_at_close", 0), ("wgpu_owned", 1), ("wait_frames", 11)):
            with self.subTest(key=key), self.assertRaises(ValueError):
                lifetime.apple(json.dumps([dict(row, **{key: value}), final]), 1)
