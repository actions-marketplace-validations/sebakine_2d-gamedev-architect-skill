"""Sync the clean Markdown/JSON-only Claude Directory plugin subfolder under plugins/gda."""
import json
import shutil
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DST = ROOT / "plugins/gda"

README = """# GDA — GameDev Architect

Guide a 2D or 2.5D game from pitch to release in **Godot 4, Unity, Phaser, KAPLAY, and Bevy (Rust)** with single-phase routing, a compact 30-line state file, and 12 specialist studio roles.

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

Documentation: https://sebakine.github.io/2d-gamedev-architect-skill/
"""

# Replacements applied only to the Claude Directory pure-Markdown plugin copy so
# every phase works offline without invoking external binaries or unshipped scripts.
SANITIZE_RULES: dict[str, list[tuple[str, str]]] = {
    "SKILL.md": [
        (
            " If available use `gda next ROOT` before initialization for a read-only suggestion.",
            "",
        ),
    ],
    "modules/10-start.md": [
        (
            "Run scripts/init_project.py with matching --engine and --root only for requested setup.",
            "Initialize `docs/STATE.md` from `templates/STATE_TEMPLATE.md` with the confirmed engine only when setup is requested.",
        ),
    ],
    "modules/11-resume.md": [
        (
            "Validate state using scripts/validate_state.py on the game root.",
            "Verify `docs/STATE.md` has all required keys from `templates/STATE_TEMPLATE.md` and stays within 30 lines.",
        ),
    ],
    "modules/12-doctor.md": [
        (
            "If the GDA binary is installed, run `gda doctor ROOT --json` using the actual game directory. Read exit 1 as findings and 2 as an input error. Cite marker paths, distinguish missing state from corruption and stop before changing conflicting decisions. If unavailable, inspect root markers and run scripts/doctor.py only when state exists.",
            "Inspect engine root markers and `docs/STATE.md` in read-only mode. Cite marker paths, distinguish missing state from corruption and stop before changing conflicting decisions.",
        ),
        (
            "For technical debt requests run `gda analyze ROOT --json` if available. Treat counts and scripts above 500 lines as leads.",
            "For technical debt requests perform a read-only inventory of project files. Treat file counts and scripts above 500 lines as leads.",
        ),
        (
            "Use `gda analyze ROOT --markdown` for a human report. Keep analysis read-only by default. Use --index only when local caching is requested.",
            "Keep architecture analysis read-only and report findings in structured Markdown.",
        ),
    ],
    "modules/13-review.md": [
        (
            "For GDA-Requires: lines in docs/*.md, use `gda analyze ROOT --json` when available.",
            "For GDA-Requires: lines in docs/*.md, verify each referenced file path directly within the game root.",
        ),
    ],
    "modules/17-optimize.md": [
        (
            "When a GDA source checkout and Cargo are available, run `cargo run --release --locked -- frames frames.csv 60` there with the actual trace path and target FPS. One positive millisecond duration per line, optional frame_ms header. Capture at least 100 steady-state frames. Exit 1 signals a p95 budget miss, 2 invalid input. Without Cargo, sort the durations and use rank ceil(0.95 × count) starting at one. Report p99 and over-budget count even on a pass.",
            "Capture at least 100 steady-state frame durations in milliseconds (one positive duration per line, optional `frame_ms` header). Sort the durations and compute p95 using rank `ceil(0.95 * count)` starting at one against the target FPS budget. Report p95, p99 and over-budget frame count even on a pass.",
        ),
    ],
    "modules/25-drift.md": [
        (
            "Run gda analyze ROOT --json when available to locate missing GDA-Requires paths. Otherwise resolve explicit paths within the game root manually.",
            "Resolve explicit GDA-Requires paths within the game root manually.",
        ),
    ],
    "modules/27-audit.md": [
        (
            "Run read-only gda doctor ROOT --json and gda analyze ROOT --json if available. If not, inspect engine markers, state, changed scenes and tests manually. Do not generate a local index without a request.",
            "Inspect engine markers, state, changed scenes and tests manually in read-only mode.",
        ),
    ],
    "modules/28-bootstrap.md": [
        (
            " Use gda doctor and gda analyze when available.",
            "",
        ),
    ],
    "templates/REVIEW_PROTOCOL.md": [
        (
            "Run gda report FILE1.json FILE2.json for Markdown or append --json for automation. Use explicit files from one revision. Exit 1 means at least one unresolved critical or high finding. Exit 2 means invalid input. A zero exit does not establish coverage. Without the CLI, list reviewers, coverage gaps and all findings sorted by severity manually.",
            "Compile explicit review files from one revision into a single Markdown report listing reviewers, coverage gaps and all findings sorted by severity. Any unresolved critical or high finding blocks ship readiness; zero findings alone does not establish full coverage.",
        ),
    ],
}

FORBIDDEN_PATTERNS = (
    "gda next",
    "gda doctor",
    "gda analyze",
    "gda report",
    "scripts/",
    "cargo run --release",
)


def sanitize_for_claude_directory(rel: str, text: str) -> str:
    for old, new in SANITIZE_RULES.get(rel, []):
        if old not in text:
            raise ValueError(f"Expected sanitize pattern not found in {rel}: {old[:60]!r}")
        text = text.replace(old, new, 1)
    return text


def main() -> None:
    if DST.exists():
        shutil.rmtree(DST)
    (DST / ".claude-plugin").mkdir(parents=True)
    shutil.copy2(ROOT / ".claude-plugin/icon.png", DST / ".claude-plugin/icon.png")
    shutil.copy2(ROOT / "LICENSE", DST / "LICENSE")

    manifest = {
        "name": "gda",
        "version": "1.2.1",
        "author": {"name": "sebakine"},
        "description": "Plan, architect, review, and test 2D and 2.5D games in Godot 4, Unity, Phaser, KAPLAY, and Bevy.",
        "license": "MIT",
        "homepage": "https://sebakine.github.io/2d-gamedev-architect-skill/",
        "repository": "https://github.com/sebakine/2d-gamedev-architect-skill",
        "keywords": ["gamedev", "2d", "godot", "unity", "phaser", "kaplay", "bevy"],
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
        text = sanitize_for_claude_directory(rel, text)
        out.write_text(text, encoding="utf8")

    agents_dst = DST / "agents"
    agents_dst.mkdir(parents=True, exist_ok=True)
    for agent_md in (ROOT / "agents").glob("*.md"):
        shutil.copy2(agent_md, agents_dst / agent_md.name)

    for path in DST.rglob("*"):
        if path.is_file() and path.suffix.lower() in {".md", ".json"}:
            content = path.read_text(encoding="utf8")
            for pat in FORBIDDEN_PATTERNS:
                if pat in content:
                    raise ValueError(f"Forbidden pattern {pat!r} left in {path.relative_to(ROOT)}")

    non_img = sum(
        p.stat().st_size
        for p in DST.rglob("*")
        if p.is_file() and p.suffix.lower() != ".png"
    )
    print(f"plugins/gda synced: non-image size = {non_img} bytes ({non_img / 1024:.1f} KiB)")


if __name__ == "__main__":
    main()
