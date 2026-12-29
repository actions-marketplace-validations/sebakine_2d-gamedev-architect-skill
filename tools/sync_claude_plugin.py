"""Sync the clean Markdown/JSON-only Claude Directory plugin subfolder under plugins/gda."""
import json
import shutil
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DST = ROOT / "plugins/gda"

README = """# GDA — GameDev Architect

Guide a 2D game from pitch to release in **Godot 4, Unity, Phaser, and KAPLAY** with single-phase routing, a compact 30-line state file, and 8 specialist review roles.

## Install

```text
/plugin install gda --marketplace sebakine/2d-gamedev-architect-skill
```

## First session

Start in your game folder with:

> Use `/gda:gda /pitch`. I have 6 hours a week for a Godot 4 platformer. The player retrieves a battery and opens a gate. Falling resets the room.

## Included

- **Main skill (`gda`)**: 29 structured routes covering discovery, planning, architecture, game feel, UI, QA, optimization, and release.
- **5 engine guides**: Godot 4, Unity, Phaser, KAPLAY, and Bevy (Rust), plus 2.5D / HD-2D depth guidance.
- **12 genre guides**: Platformer, Metroidvania, Roguelike, Top-Down RPG, Tower Defense, Bullet-Hell, Card Game, Farming Sim, Puzzle, Survival, Endless Runner, and Visual Novel.
- **12 specialist agents**: `game-designer`, `producer`, `gameplay-engineer`, `level-designer`, `technical-artist`, `narrative-designer`, `qa-engineer`, `performance-engineer`, `sound-designer`, `shader-vfx-artist`, `systems-designer`, and `ui-ux-designer`.

Documentation and optional local CLI: https://sebakine.github.io/2d-gamedev-architect-skill/
"""


def main() -> None:
    if DST.exists():
        shutil.rmtree(DST)
    (DST / ".claude-plugin").mkdir(parents=True)
    shutil.copy2(ROOT / ".claude-plugin/icon.png", DST / ".claude-plugin/icon.png")
    shutil.copy2(ROOT / "LICENSE", DST / "LICENSE")

    manifest = {
        "name": "gda",
        "version": "1.2.0",
        "author": {"name": "sebakine"},
        "description": "Plan, architect, review, and test 2D games in Godot 4, Unity, Phaser, and KAPLAY.",
        "license": "MIT",
        "homepage": "https://sebakine.github.io/2d-gamedev-architect-skill/",
        "repository": "https://github.com/sebakine/2d-gamedev-architect-skill",
        "keywords": ["gamedev", "2d", "godot", "unity", "phaser", "kaplay"],
    }
    (DST / ".claude-plugin/plugin.json").write_text(
        json.dumps(manifest, indent=2) + "\n", encoding="utf8"
    )
    (DST / "README.md").write_text(README, encoding="utf8")

    skill_dir = DST / "skills/gda"
    for rel in (ROOT / "runtime-files.txt").read_text(encoding="utf8").splitlines():
        src = ROOT / rel
        if src.suffix.lower() not in {".md", ".json"}:
            continue
        out = skill_dir / rel
        out.parent.mkdir(parents=True, exist_ok=True)
        text = src.read_text(encoding="utf8")
        if rel == "SKILL.md":
            text = text.replace("name: 2d-gamedev-architect-skill", 'name: "gda"', 1)
            lines = text.splitlines()
            for idx, line in enumerate(lines):
                if line.startswith("description: ") and not line.startswith('description: "'):
                    val = line[len("description: ") :].replace('"', '\\"')
                    lines[idx] = f'description: "{val}"'
            text = "\n".join(lines) + "\n"
        out.write_text(text, encoding="utf8")

    agents_dst = DST / "agents"
    agents_dst.mkdir(parents=True, exist_ok=True)
    for agent_md in (ROOT / "agents").glob("*.md"):
        shutil.copy2(agent_md, agents_dst / agent_md.name)

    non_img = sum(
        p.stat().st_size
        for p in DST.rglob("*")
        if p.is_file() and p.suffix.lower() != ".png"
    )
    print(f"plugins/gda synced: non-image size = {non_img} bytes ({non_img / 1024:.1f} KiB)")


if __name__ == "__main__":
    main()
