"""Tests of milestone0.py's pure parts: the batch plan, the commands it
builds, the size estimate, the disk checks and the test-log summary."""
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import milestone0 as m0

GB = 1024**3


class PlanTest(unittest.TestCase):
    def test_every_batch_capture_has_a_recording(self):
        for b in m0.BATCHES:
            for name in b.captures:
                self.assertIn(name, m0.CAPTURES, f"{b.name}: {name}")

    def test_batch_names_are_unique_and_captures_not_repeated_within_a_batch(self):
        names = [b.name for b in m0.BATCHES]
        self.assertEqual(len(names), len(set(names)))
        for b in m0.BATCHES:
            self.assertEqual(len(b.captures), len(set(b.captures)), b.name)

    def test_kept_baselines_are_never_in_a_batch(self):
        for b in m0.BATCHES:
            self.assertFalse(set(b.captures) & m0.KEEP, b.name)

    def test_each_scenario_capture_names_an_existing_scenario(self):
        for cap in m0.CAPTURES.values():
            self.assertTrue((m0.SCENARIOS / cap.scenario).is_file(), cap.name)

    def test_the_fix_binaries_run_their_ignored_capture_tests(self):
        ignored = {
            binary
            for b in m0.BATCHES
            for run in b.tests
            if run.include_ignored
            for binary in run.binaries
        }
        self.assertEqual(
            ignored,
            {
                "blocking_and_shoto_symmetry_fixes",
                "command_walk_and_jump_fixes",
                "damage_timer_and_ai_fixes",
                "match_config_and_input_fixes",
                "snapshots",
            },
        )

    def test_no_test_binary_is_run_by_two_batches(self):
        seen = {}
        for b in m0.BATCHES:
            for run in b.tests:
                for binary in run.binaries:
                    key = (run.package, binary)
                    self.assertNotIn(key, seen, f"{key} in {seen.get(key)} and {b.name}")
                    seen[key] = b.name

    def test_every_batch_fits_the_capture_budget_with_the_kept_baselines(self):
        for b in m0.BATCHES:
            need = sum(m0.estimate_capture(m0.CAPTURES[n]) for n in b.captures)
            self.assertLess(need + m0.KEPT_BYTES_ALLOWANCE, m0.CAPTURE_BUDGET, b.name)

    def test_batch_lookup(self):
        self.assertIs(m0.batch(m0.BATCHES[0].name), m0.BATCHES[0])
        with self.assertRaises(KeyError):
            m0.batch("no-such-batch")


class CommandTest(unittest.TestCase):
    def test_data_capture_uses_run_scenario(self):
        cmd = m0.record_command(m0.CAPTURES["cpu-01-run-a"], python="py", captures=Path("caps"))
        self.assertEqual(
            cmd,
            ["py", str(m0.HERE / "run_scenario.py"), str(m0.SCENARIOS / "sf_cpu_01.json"),
             "--out", str(Path("caps") / "cpu-01-run-a")],
        )

    def test_short_names_map_to_their_scenarios(self):
        self.assertEqual(m0.CAPTURES["fight-run-a"].scenario, "sf_fixed_fight_01.json")
        self.assertEqual(m0.CAPTURES["fight-audit-run-b"].scenario, "sf_fixed_fight_audit_01.json")
        self.assertEqual(m0.CAPTURES["move-run-a"].scenario, "sf_move_01.json")
        self.assertEqual(m0.CAPTURES["idle-run-b"].scenario, "sf_idle_scene_01.json")
        self.assertEqual(m0.CAPTURES["round-end-run-a"].scenario, "sf_round_end_01.json")
        self.assertEqual(m0.CAPTURES["round2-run-a"].scenario, "sf_round2_01.json")

    def test_audio_capture_uses_run_audio_probe_with_its_window(self):
        cmd = m0.record_command(m0.CAPTURES["music-03-audio-a"], python="py", captures=Path("caps"))
        self.assertEqual(
            cmd,
            ["py", str(m0.HERE / "run_audio_probe.py"), str(m0.SCENARIOS / "sf_music_03.json"),
             "--out", str(Path("caps") / "music-03-audio-a"), "--hook-window", "7185", "7395"],
        )

    def test_derived_probe_runs_the_derived_scenario(self):
        cap = m0.CAPTURES["prefight-no1900-probe"]
        cmd = m0.record_command(cap, python="py", captures=Path("caps"), derived=Path("d"))
        self.assertEqual(cmd[1], str(m0.HERE / "run_scenario.py"))
        self.assertEqual(cmd[2], str(Path("d") / "prefight-no1900-probe.json"))

    def test_derive_scenario_drops_only_the_named_press(self):
        data = {
            "scenario_id": "x",
            "inputs": [
                {"frame": 1520, "press": "start1", "hold_frames": 12},
                {"frame": 1900, "press": "start1", "hold_frames": 12},
                {"frame": 1900, "press": "p1_right", "hold_frames": 1},
            ],
        }
        out = m0.derive_scenario(data, drop_frame=1900, drop_press="start1")
        self.assertEqual([(e["frame"], e["press"]) for e in out["inputs"]],
                         [(1520, "start1"), (1900, "p1_right")])
        self.assertEqual(len(data["inputs"]), 3, "the original is not changed")
        with self.assertRaises(ValueError):
            m0.derive_scenario(data, drop_frame=1901, drop_press="start1")

    def test_test_commands(self):
        b = m0.Batch(
            name="b", why="", captures=(),
            tests=(m0.TestRun("sf-engine", ("a", "c")),
                   m0.TestRun("sf-engine", ("t",), include_ignored=True)),
        )
        run = ["cargo", "nextest", "run", "--cargo-profile", "suite", "--build-jobs", "4",
               "--color", "never", "--success-output", "immediate", "-p", "sf-engine"]
        self.assertEqual(
            m0.test_commands(b, test_threads=None),
            [
                [*run, "--test", "a", "--test", "c"],
                [*run, "--test", "t", "--run-ignored", "all"],
                [*run, "--test", "state_round_trip"],
            ],
        )
        self.assertEqual(m0.test_commands(b, test_threads=2)[0][-2:], ["--test-threads", "2"])


class SizeAndDiskTest(unittest.TestCase):
    def test_estimate_grows_with_checkpoints_frames_and_audio(self):
        scen = {"duration_frames": 1000, "observations": {"checkpoints": list(range(100))}}
        data = m0.estimate_bytes(m0.Capture("x", "s.json"), scen)
        self.assertEqual(data, 100 * m0.CHECKPOINT_BYTES + 1000 * m0.FRAME_BYTES)
        audio = m0.estimate_bytes(
            m0.Capture("y", "s.json", tool="audio", args=("--hook-window", "10", "19")), scen)
        self.assertEqual(audio, data + 1000 * m0.AUDIO_FRAME_BYTES + 10 * m0.HOOK_FRAME_BYTES)
        no_wav = m0.estimate_bytes(m0.Capture("z", "s.json", tool="audio", args=("--no-wav",)), scen)
        self.assertLess(no_wav, audio)

    def test_disk_check(self):
        floor, budget = 30 * GB, 60 * GB
        self.assertIsNone(m0.disk_check(free=50 * GB, used=10 * GB, need=5 * GB, floor=floor, budget=budget))
        self.assertIn("floor", m0.disk_check(free=34 * GB, used=0, need=5 * GB, floor=floor, budget=budget))
        self.assertIn("budget", m0.disk_check(free=90 * GB, used=58 * GB, need=3 * GB, floor=floor, budget=budget))


class KeepTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve() / "captures"
        self.root.mkdir()
        patch = mock.patch.object(m0, "CAPTURE_ROOT", self.root)
        patch.start()
        self.addCleanup(patch.stop)
        self.cap = m0.CAPTURES["boot-01-run-a"]

    def capture(self, key):
        folder = self.root / self.cap.name
        folder.mkdir()
        for name in ("frames.tsv", "meta.tsv", "summary.json"):
            (folder / name).write_text("x", encoding="utf-8")
        if key:
            m0.key_file(folder).write_text(key, encoding="utf-8")

    def test_a_kept_capture_comes_back(self):
        self.capture(m0.recording_key(self.cap))
        self.assertTrue(m0.keep(self.cap))
        self.assertFalse(m0.present(self.cap))
        self.assertTrue(m0.restore(self.cap))
        self.assertTrue(m0.present(self.cap))

    def test_a_capture_holds_only_what_was_recorded(self):
        # The tests count and compare the files of two runs.
        self.capture(m0.recording_key(self.cap))
        folder = m0.CAPTURE_ROOT / self.cap.name
        recorded = sorted(p.name for p in folder.iterdir())
        self.assertFalse(any("key" in name for name in recorded))
        m0.keep(self.cap)
        m0.restore(self.cap)
        self.assertEqual(sorted(p.name for p in folder.iterdir()), recorded)

    def test_a_capture_something_else_made_is_not_taken_back(self):
        self.capture("another scenario's key")
        self.assertTrue(m0.keep(self.cap))
        self.assertFalse(m0.restore(self.cap))
        self.assertFalse(m0.present(self.cap))

    def test_a_capture_without_a_key_is_not_kept(self):
        self.capture(None)
        self.assertFalse(m0.keep(self.cap))
        self.assertTrue(m0.present(self.cap))

    def test_the_key_tells_recordings_apart(self):
        # The two runs of one scenario are the same recording made twice.
        a, b = (m0.recording_key(m0.CAPTURES[f"boot-01-run-{r}"]) for r in "ab")
        self.assertEqual(a, b)
        keys = {m0.recording_key(c) for c in m0.CAPTURES.values()}
        distinct = {(c.tool, c.scenario, c.args, c.drop_input) for c in m0.CAPTURES.values()}
        self.assertEqual(len(keys), len(distinct))


class TestLogTest(unittest.TestCase):
    def test_summary_counts_results_and_skips(self):
        log = "\n".join([
            "    Starting 5 tests across 2 binaries (2 tests skipped)",
            "        PASS [   0.006s] (1/5) sf-engine::a x",
            "  stdout ───",
            "    test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 11 filtered out",
            "  stderr ───",
            "    skipping: local captures/ROMs not present",
            "        PASS [  70.000s] (2/5) sf-engine::a y",
            "        PASS [   0.010s] (3/5) sf-engine::b z",
            "        FAIL [   0.054s] (4/5) sf-engine::b w",
            "        PASS [   0.010s] (5/5) sf-engine unit::v",
            "     Summary [  70.100s] 5 tests run: 4 passed, 1 failed, 2 skipped",
            "        FAIL [   0.054s] (4/5) sf-engine::b w",
        ])
        s = m0.summarize(log)
        self.assertEqual((s.passed, s.failed, s.ignored), (4, 1, 2))
        self.assertEqual(s.skips, ["a: skipping: local captures/ROMs not present"])
        self.assertEqual(s.binaries, {"a": (2, 0), "b": (1, 1), "sf-engine": (1, 0)})


if __name__ == "__main__":
    unittest.main()
