"""Behavioral corpus for the analyzer, diagnostics and evidence exports."""
from pathlib import Path
import json
import os
import subprocess
import tempfile
import unittest

BASE = Path(__file__).resolve().parents[1]
BIN = BASE / "target/release" / ("gda.exe" if os.name == "nt" else "gda")


@unittest.skipUnless(BIN.is_file(), "Build the release CLI first")
class Analysis(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix="game project ")
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)

    def put(self, name, source):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(source, encoding="utf8")
        return path

    def cli(self, *args, code=0):
        result = subprocess.run([BIN, *args], cwd=self.root, timeout=30, capture_output=True)
        self.assertEqual(result.returncode, code, (args, result.stderr, result.stdout[:500]))
        return json.loads(result.stdout) if code != 2 else result.stderr.decode()

    def test_rust_structure_imports_and_cache(self):
        self.put("Cargo.toml", '[dependencies]\nbevy = "0.15"\n')
        self.put("src/main.rs", "mod player; mod level; fn main() {}")
        self.put("src/player.rs", "pub mod motion; pub struct Player;")
        self.put("src/player/motion.rs", "use super::Player; use crate::level::{Tile, Wall as Block};")
        self.put("src/level/mod.rs", "pub struct Tile; pub struct Wall;")
        graph = self.cli("graph", "--json")
        self.assertEqual(len(graph["rust_mod"]), 3)
        self.assertEqual(graph["rust_use"], [["src/player/motion.rs", "src/level/mod.rs"],
                                             ["src/player/motion.rs", "src/player.rs"]])
        cold = self.cli("analyze", "--index", "--json", "--strict")
        self.assertEqual(cold["script_edges"], 5)
        self.assertEqual(cold["coverage"]["by_extension"], {"rs": 4})
        warm = self.cli("analyze", "--index", "--json")
        self.assertEqual(warm["reused_scripts"], 4)
        self.assertEqual(cold["findings"], [])
        self.put("src/level/mod.rs", "use crate::player::motion;")
        result = self.cli("analyze", "--index", "--json", "--strict", code=1)
        self.assertIn("Dependency cycle", str(result["findings"]))

    def test_real_cli_source(self):
        src = BASE / "src"
        result = self.cli("slop", src, "--strict", "--json")
        self.assertEqual(result["findings"], [])
        graph = self.cli("graph", src, "--json")
        self.assertEqual(len(graph["nodes"]), len(list(src.glob("*.rs"))))
        self.assertIn(["main.rs", "analyze.rs"], graph["rust_mod"])
        self.assertIn(["analyze.rs", "architecture.rs"], graph["rust_use"])

    def test_empty_and_incomplete_coverage(self):
        self.put("unknown.lua", "print('hi')")
        for command in ["graph", "analyze"]:
            self.assertEqual(self.cli(command, "--json")["coverage"]["status"], "no_scripts_analyzed")
        self.put("bad.rs", "fn incomplete(")
        for command in ["graph", "analyze"]:
            coverage = self.cli(command, "--json")["coverage"]
            self.assertEqual(coverage["status"], "partial")
            self.assertEqual(coverage["unparsed"], ["bad.rs"])
        self.put("other.rs", "fn example() {}")
        self.put("large.rs", " " * 4000001)
        for command in ["graph", "analyze"]:
            coverage = self.cli(command, "--json")["coverage"]
            self.assertEqual(coverage["status"], "partial")
            self.assertEqual(coverage["unparsed"], ["bad.rs"])
            self.assertEqual(coverage["oversized"], 1)
        self.cli("analyze", "--strict", "--json", code=1)

    def test_bevy_query_vs_literals_and_unrelated_code(self):
        self.put("main.rs", 'use bevy::prelude::*;\n'
                 'fn main(){println!("ready");}\n'
                 'fn run(q: Query<&Transform>){\n'
                 'let s = r#"println!("ignore"); q.single().unwrap()"#;\n'
                 '/* q.single().unwrap(); */\n'
                 'let p = q.single()\n.unwrap();\n'
                 'println!("{p:?}");\n'
                 '}\n'
                 '#[cfg(test)]\nmod tests {\n'
                 '  use super::*;\n'
                 '  #[test]\n  fn helper(q: Query<&Transform>) {\n'
                 '    let _ = q.single().unwrap();\n'
                 '    println!("test ok");\n'
                 '  }\n}\n')
        self.put("ecs.rs", 'use bevy_ecs::prelude::*;\n'
                 'fn step(q: Query<&Transform>) { let _ = q.get_single().unwrap(); }\n')
        findings = self.cli("slop", "--json", "--fail-on", "error", code=1)["findings"]
        self.assertEqual([(x["file"], x["rule"], x["line"]) for x in findings],
                         [("ecs.rs", "bevy-hot-unwrap", 2),
                          ("main.rs", "bevy-hot-unwrap", 7),
                          ("main.rs", "hot-loop-log", 8)])

    def test_nested_godot_resolves_each_game(self):
        for game in ("one", "two"):
            self.put(game + "/project.godot", "config_version=5")
            self.put(game + "/scenes/game.tscn", '[ext_resource type="Script" path="res://player.gd" id="1"]')
            self.put(game + "/player.gd", 'const Item = preload("res://item.gd")')
            self.put(game + "/item.gd", 'extends Node')
        self.assertEqual(self.cli("analyze", "--json")["findings"], [])
        self.assertEqual(self.cli("graph", "--json")["edges"],
                         [[f"{g}/player.gd", f"{g}/item.gd"] for g in ("one", "two")])
        (self.root / "two/player.gd").unlink()
        issues = self.cli("analyze", "--json")["findings"]
        self.assertTrue(any("two/scenes/game.tscn:1: check missing resource" in f for f in issues))

    def test_responsibilities_separate_components_and_generated_sources(self):
        self.put("split.cs", "class A { AudioSource a; }\nclass B { Rigidbody2D b; }\nclass C { Label c; }")
        self.put("generated.g.cs", "class A { AudioSource a; Rigidbody2D b; Label c; }")
        self.put("auto.cs", "// <auto-generated />\nclass A { AudioSource a; Rigidbody2D b; Label c; }")
        self.put("types.d.ts", "declare const x: { input: InputAction; body: Rigidbody2D; label: Label };")
        self.put("actors.cs", "class A {\n AudioSource a;\n Rigidbody2D b;\n Label c;\n}")
        self.put("game.ts", "this.physics.add();\nthis.input.keyboard;\nthis.sound.play('ok');")
        self.put("ui.ts", "const text = 'this.sound.play() Label Rigidbody2D';")
        self.put("player.gd", "extends CharacterBody2D\nfunc _physics_process(d):\n  Input.get_axis('a','b')\n  move_and_slide()\n  $AudioStreamPlayer.play()\n")
        self.put("clean.gd", "extends CharacterBody2D\n# AudioStreamPlayer\nconst tip = 'Label'\nfunc _physics_process(d):\n  Input.get_axis('a','b')\n  move_and_slide()\n")
        findings = [f for f in self.cli("analyze", "--json")["findings"] if "God Object" in f]
        self.assertEqual([f.split(":")[0] for f in findings], ["actors.cs", "game.ts", "player.gd"])
        self.assertIn('"physics":3', findings[0])
        self.put(".gdarc.json", '{"god_object_threshold":4}')
        self.assertEqual([f for f in self.cli("analyze", "--json")["findings"] if "God Object" in f], [])

    def test_comments_strings_and_braces(self):
        self.put("player.gd", 'func _process(delta):\n  var txt = "yield() print()" # print(delta)\n')
        self.put("actor.cs", 'class A { void Update() {\nvar s="} Debug.Log(1)"; /* } */\n'
                 'GameObject.Find("player");\n} }')
        self.put("expr.cs", 'class B {\n  void Update() => Tick();\n  void Start() { Debug.Log("boot"); }\n}')
        self.put("web.ts", '/* update(){ console.log(0); } */\nconst s = `update(){console.log(1)}`;')
        issues = self.cli("slop", "--json")["findings"]
        self.assertEqual([(i["file"], i["line"]) for i in issues], [("actor.cs", 3)])

    def test_pixel_opt_in_and_severity(self):
        self.put("project.godot", "config_version=5\n")
        self.put("docs/STATE.md", "PPU=16")
        self.assertEqual(self.cli("slop", "--json", "--strict")["warnings"], 0)
        self.put(".gdarc.json", '{"pixel_art":true}')
        result = self.cli("slop", "--json", "--fail-on", "error")
        self.assertEqual(result["warnings"], 1)
        self.cli("slop", "--json", "--fail-on", "warning", code=1)
        self.put(".gdarc.json", '{"pixel_art":true,"slop_rules":{"godot-pixel-filter":"error"}}')
        self.assertEqual(self.cli("slop", "--json", "--fail-on", "error", code=1)["errors"], 1)
        self.put(".gdarc.json", '{"pixel_art":true,"slop_rules":{"godot-pixel-filter":"off"}}')
        self.assertFalse(self.cli("slop", "--strict", "--json")["findings"])
        self.put(".gdarc.json", '{"pixel_art":true}')
        self.put("project.godot", "[rendering]\ntextures/canvas_textures/default_texture_filter = 0")
        self.cli("slop", "--strict", "--json")
        self.put(".gdarc.json", '{"slop_rules":{"nonexistent":"off"}}')
        self.cli("slop", "--json", code=2)

    def test_csv_selection_and_quoting(self):
        args = ("frames", "frames.csv", "60", "--json", "--column", "ms")
        self.put("frames.csv", '\ufeff "ms"\n "12.5"\n')
        self.cli(*args)
        self.put("frames.csv", 'label,"ms"\n"hello, ""player""\ncontinued","12.5"\n')
        self.cli(*args)
        self.cli("frames", "frames.csv", "60", "--column", "ms", "--column", "label", code=2)
        for source in ("frame_ms\n10", "ms,ms\n10,14", 'ms\n"10', 'ms\n"10"oops', 'a,ms\n10'):
            self.put("frames.csv", source)
            self.cli(*args, code=2)

    def test_sarif_omits_resolved_history(self):
        findings = [dict(id=status, severity="high", status=status, summary="test",
                         location="file.gd:1", evidence="trace", action="fix")
                    for status in ("verified", "open", "unverified")]
        report = dict(revision="a", reviewer="qa", scope="level", mode="self-review", findings=findings)
        self.put("review.json", json.dumps(report))
        self.assertEqual(len(self.cli("report", "review.json", "--json", code=1)["findings"]), 3)
        run = self.cli("report", "review.json", "--sarif", code=1)["runs"][0]
        self.assertEqual([r["ruleId"] for r in run["results"]], ["open", "unverified"])
        report["findings"] = findings[:1]
        self.put("review.json", json.dumps(report))
        self.assertEqual(self.cli("report", "review.json", "--sarif")["runs"][0]["results"], [])
