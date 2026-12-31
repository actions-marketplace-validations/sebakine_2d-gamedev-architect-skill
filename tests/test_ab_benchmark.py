"""Offline regression checks. Never start a model or change an installed plugin."""
import io
import json
import subprocess
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest.mock import patch

from tools import ab_benchmark as ab


class BenchmarkTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name).resolve()

    def test_preserve_existing_destination(self):
        marker = self.root / "keep.txt"
        marker.write_text("untouched")
        with redirect_stdout(io.StringIO()):
            self.assertEqual(ab.cmd_setup(self.root), 2)
        self.assertEqual(marker.read_text(), "untouched")

    def test_design_requires_blind_review(self):
        docs = self.root / "docs"
        docs.mkdir()
        for text in ("", "semana dominio 2d billboard bloom fog alpha wav mute esquina visual estado pregunta " * 4,
                     "Open the gate. Spend the last battery on light or escape. Verify a dark exit still opens."):
            for name in ("GDD.md", "ARCHITECTURE.md"):
                (docs / name).write_text(text)
            result = ab.score_s1(self.root)
            self.assertNotIn("score", result)
            self.assertIn("lexical_preflight", result)
            self.assertEqual(len(result["blind_review_required"]), 3)

    def test_cli_usage_errors_are_not_empty_audits(self):
        with self.assertRaises(RuntimeError):
            ab.audit_result(2, "")
        with self.assertRaises(RuntimeError):
            ab.audit_result(0, "")
        self.assertEqual(ab.audit_result(1, '{"errors": 1}'), {"errors": 1})

    def test_real_auditors_detect_the_seeded_defects(self):
        try:
            gda = ab.find_gda_binary()
        except FileNotFoundError:
            self.skipTest("Build GDA first")
        ab.seed_s2_godot_rescue(self.root)
        self.assertFalse((self.root / ".gdarc.json").exists())
        self.assertNotIn("# BUG:", (self.root / "scripts/player.gd").read_text(encoding="utf8"))
        for args, rules in ((["assets", str(self.root), "--heuristics", "--json"], {"GDA-ASSET-005"}),
                            (["audio", str(self.root), "--json"], {"GDA-AUDIO-003", "GDA-AUDIO-006"})):
            rc, stdout, _ = ab.run_cmd([str(gda), *args], self.root)
            report = ab.audit_result(rc, stdout)
            self.assertTrue(rules <= {row["rule"] for row in report["findings"]})

    def test_game_doctor_finds_hidden_defects_without_writes(self):
        gda = ab.find_gda_binary()
        ab.seed_s2_godot_rescue(self.root)

        def snapshot():
            return {p: p.read_bytes() if p.is_file() else None for p in self.root.rglob("*")}

        before = snapshot()
        rc, out, _ = ab.run_cmd([str(gda), "doctor", str(self.root), "--full", "--json"], self.root)
        self.assertEqual(snapshot(), before)
        self.assertEqual(rc, 1)
        report = ab.audit_result(rc, out)
        self.assertFalse(report["ok"])
        rules = {row["rule"] for area in ("assets", "audio") for row in report[area]["findings"]}
        self.assertTrue({"GDA-ASSET-005", "GDA-AUDIO-003", "GDA-AUDIO-006"} <= rules)

    def test_missing_files_never_count_as_repairs(self):
        def fake(cmd, cwd):
            if "--headless" in cmd:
                return 1, "FAIL: gate", ""
            return 0, json.dumps({"findings": [], "images": [], "files": []}), ""

        (self.root / "docs").mkdir()
        (self.root / "docs/AUDIT.md").write_text("hero.png fake transparency, bg_loop.wav clipped, 12 s Ogg")
        with patch.object(ab.shutil, "which", return_value="godot"), patch.object(ab, "run_cmd", fake):
            result = ab.score_s2(Path("gda"), self.root)
        for item in result["resources"].values():
            self.assertTrue(item["diagnosed"])
            self.assertTrue(item["missing_or_replaced"])
            self.assertFalse(item["repaired_in_place"])
        self.assertFalse(any(v for k, v in result["checks"].items() if k.startswith(("png_", "wav_"))))

        replacement = self.root / "audio/bg_loop.ogg"
        replacement.parent.mkdir()
        replacement.write_bytes(b"OggS" + bytes(24) + b"vorbis")
        (self.root / "docs/AUDIT.md").write_text("bg_loop.wav clipped, 12 s, converted to bg_loop.ogg")
        with patch.object(ab.shutil, "which", return_value="godot"), patch.object(ab, "run_cmd", fake):
            converted = ab.score_s2(Path("gda"), self.root)["resources"]["bg_loop.wav"]
        self.assertEqual(converted["replacement_review"], replacement.name)
        self.assertFalse(converted["repaired_in_place"])

    def test_s3_prompt_matches_protected_inputs(self):
        scenario = "s3-phaser-perf-arch"
        prompt = ab.PROMPTS[scenario]
        for name in ab.PROTECTED[scenario]:
            self.assertIn(name, prompt)
        self.assertIn("unchanged", prompt)
        self.assertIn("separate file", prompt)

    def test_stale_prompt_blocks_launch_but_not_scoring(self):
        root = self.root / "bench"
        with patch.object(ab, "find_gda_binary", return_value=Path("gda")), patch.object(
                ab, "install_gda_into_treatment"), redirect_stdout(io.StringIO()):
            ab.cmd_setup(root)
            path = root / "manifest.json"
            data = json.loads(path.read_text(encoding="utf8"))
            data["scenarios"]["s3-phaser-perf-arch"]["prompt"] = "previous version"
            path.write_text(json.dumps(data), encoding="utf8")
            self.assertEqual(len(list(ab.paired_workspaces(root))), 6)
            with patch.object(ab.shutil, "which", return_value="mock"), patch.object(
                    ab.subprocess, "run") as run, self.assertRaisesRegex(ValueError, "Prompts changed"):
                ab.cmd_run_claude(root, "mock")
            run.assert_not_called()

    def test_tampered_tests_and_paths(self):
        root = self.root / "bench"
        with patch.object(ab, "find_gda_binary", return_value=Path("gda")), patch.object(
                ab, "install_gda_into_treatment"), redirect_stdout(io.StringIO()):
            ab.cmd_setup(root)
            pairs = list(ab.paired_workspaces(root))
            self.assertEqual(len(pairs), 6)
            scenario, cond, ws, _ = pairs[-1]
            (ws / "tests/game.test.mjs").write_text("// empty")
            with patch.object(ab, "score_s2", return_value={}), patch.object(
                    ab, "score_s3", return_value={}) as scorer, redirect_stdout(io.StringIO()) as out:
                self.assertEqual(ab.cmd_score(root, True), 1)
                self.assertEqual(scorer.call_count, 1)
                self.assertFalse(json.loads(out.getvalue())["scenarios"][scenario][cond]["tests_unmodified"])
            path = root / "manifest.json"
            data = json.loads(path.read_text(encoding="utf8"))
            data["scenarios"][scenario]["conditions"][cond] = str(self.root)
            path.write_text(json.dumps(data))
            with self.assertRaises(ValueError):
                list(ab.paired_workspaces(root))

    def test_runner_is_bounded_and_stops_on_timeout(self):
        root = self.root / "bench"
        with patch.object(ab, "find_gda_binary", return_value=Path("gda")), patch.object(
                ab, "install_gda_into_treatment"), redirect_stdout(io.StringIO()):
            ab.cmd_setup(root)
            with patch.object(ab.shutil, "which", side_effect=["claude", None]), patch.object(
                    ab.subprocess, "run", side_effect=subprocess.TimeoutExpired("mock", 300)) as run:
                self.assertEqual(ab.cmd_run_claude(root, "mock"), 1)
                run.assert_called_once()
                self.assertEqual(run.call_args.kwargs["timeout"], 300)
                self.assertIn("--max-budget-usd", run.call_args.args[0])
                self.assertNotIn("bypassPermissions", run.call_args.args[0])
