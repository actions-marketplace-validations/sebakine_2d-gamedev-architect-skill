"""Read-only CLI smoke test against pinned, public text files. No engine execution."""
import json
import os
import subprocess
import tempfile
from pathlib import Path
from urllib.request import urlopen

BIN = Path(__file__).resolve().parents[1] / "target/release" / ("gda.exe" if os.name == "nt" else "gda")
SAMPLES = {
    "godot": ("godotengine/godot-demo-projects/64e8cd6dd1495acf1dfa1461d632b9b18abeab0e/2d/platformer",
              ["project.godot", "game.gd", "game_singleplayer.tscn"]),
    "unity": ("Unity-Technologies/2d-techdemos/6593d544df2ea598e51f5cf1d7165d5ed42ceba7",
              ["ProjectSettings/ProjectVersion.txt", "Assets/Tilemap/Brick/Brick.unity",
               "Assets/Tilemap/Brick/Scripts/Ball.cs"])
}


def check(engine, source, names):
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        for name in names:
            file = root / name
            file.parent.mkdir(parents=True, exist_ok=True)
            with urlopen(f"https://raw.githubusercontent.com/{source}/{name}", timeout=30) as response:
                file.write_text(response.read(4_000_001).decode("utf-8-sig"), encoding="utf8")
        before = {p: p.read_bytes() for p in root.rglob("*") if p.is_file()}
        doctor, scan = [json.loads(subprocess.check_output([BIN, cmd, root, "--json"], timeout=20))
                        for cmd in ("doctor", "analyze")]
        assert doctor["markers"][0][0] == engine
        assert scan["scripts"] == scan["scene_assets"] == 1
        assert before == {p: p.read_bytes() for p in root.rglob("*") if p.is_file()}
        print(engine, "recognized one script and one scene, files unchanged")


if __name__ == "__main__":
    for platform, sample in SAMPLES.items():
        check(platform, *sample)
