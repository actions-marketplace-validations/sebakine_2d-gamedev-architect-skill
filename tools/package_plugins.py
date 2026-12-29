"""Build local plugin archives without installing or publishing to registries."""
import json
import re
import shutil
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HOSTS = {
    "claude": (".claude-plugin/plugin.json", None),
    "cursor": (".cursor-plugin/plugin.json", None),
    "codex": ("plugin.json", "https://agent-plugins.org/schemas/1.0.0/plugin.schema.json"),
    "antigravity": ("plugin.json", "https://antigravity.google/schemas/v1/plugin.json"),
}
ROLES = {
    "game-designer": ("/pitch", "scope a game idea and its core loop"),
    "producer": ("/plan", "plan the next playable milestone"),
    "gameplay-engineer": ("/arch", "review gameplay components and physics"),
    "technical-artist": ("/art", "define sprites, import and audio settings"),
    "level-designer": ("/level", "design a playable level and retry flow"),
    "narrative-designer": ("/narrative", "design dialogue and quest data"),
    "qa-engineer": ("/qa", "plan regression checks and record evidence"),
    "performance-engineer": ("/optimize", "investigate frame pacing on target hardware"),
    "sound-designer": ("/art", "design adaptive audio buses, SFX variation, and loudness budgets"),
    "shader-vfx-artist": ("/juice", "craft 2D/2.5D shaders, hit-flash, particles, and lighting budgets"),
    "systems-designer": ("/balance", "model progression curves, economies, and combat math"),
    "ui-ux-designer": ("/ui", "design HUD hierarchy, gamepad focus, accessibility, and safe areas"),
}


def build(host: str, target: Path) -> None:
    manifest, schema = HOSTS[host]
    version = re.search(r'^version = "([^"]+)"', (ROOT / 'Cargo.toml').read_text(), re.M)[1]
    metadata = dict(name="gda", version=version, author={"name": "sebakine"},
                    description="Plan, review and test 2D games with GameDev Architect.",
                    license="MIT", homepage="https://sebakine.github.io/2d-gamedev-architect-skill/")
    if schema:
        metadata["$schema"] = schema
    if host == "antigravity":
        metadata["displayName"] = "GDA — GameDev Architect"
        metadata["suggestedPrompts"] = [
            "Use GDA /pitch to scope a 2-week playable Godot 4 platformer level.",
            "Use GDA /doctor and /review docs/GDD.md on my existing 2D game.",
            "Use GDA /arch to decouple input, physics, UI, and audio in my player controller.",
        ]
    path = target / manifest
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(metadata, indent=2) + "\n", encoding="utf8")
    (target / "assets").mkdir()
    shutil.copyfile(ROOT / "assets/branding/gda.svg", target / "assets/icon.svg")
    skill = target / "skills/gda"
    for name in (ROOT / "runtime-files.txt").read_text().splitlines():
        dst = skill / name
        dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(ROOT / name, dst)
    router = skill / "SKILL.md"
    router.write_text(router.read_text(encoding="utf8").replace(
        "name: 2d-gamedev-architect-skill", "name: gda", 1), encoding="utf8")
    shutil.copyfile(ROOT / "LICENSE", target / "LICENSE")
    shutil.copyfile(ROOT / "docs/plugins.md", target / "README.md")
    for role, (phase, task) in ROLES.items():
        assert (skill / "agents" / (role + ".md")).is_file()
        name = "gda-" + role
        folder = target / "skills" / name
        folder.mkdir()
        (folder / "SKILL.md").write_text(f"""---
name: {name}
description: Use this GDA specialist to {task}.
---

Read ../gda/SKILL.md relative to this file. Follow its state protocol and prerequisite
checks before opening a phase. Use the {role} profile at ../gda/agents/{role}.md
and default to {phase} unless the user specifies a route. Resolve all resources
from ../gda/. Apply only that role and one phase. Preserve the requested task.
""", encoding="utf8")


if __name__ == "__main__":
    out = ROOT / "dist/plugins"
    out.mkdir(parents=True, exist_ok=True)
    for key in HOSTS:
        with tempfile.TemporaryDirectory() as folder:
            build(key, Path(folder))
            shutil.make_archive(str(out / ("gda-plugin-" + key)), "zip", folder)
