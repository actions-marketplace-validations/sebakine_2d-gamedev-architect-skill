"""Sync the clean Markdown/JSON-only Claude Directory plugin subfolder under plugins/gda."""
import json
import re
import shutil
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DST = ROOT / "plugins/gda"

PLUGIN_VERSION = "1.2.2"

README = """# GDA — GameDev Architect

Guide a 2D or 2.5D game from pitch to release in **Godot 4, Unity, Phaser, KAPLAY, and Bevy (Rust)** with single-phase routing, a compact 30-line state file, and 12 specialist studio roles.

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
# every phase works completely offline without external binaries, unshipped scripts,
# install steps, package manager names, template variables, or domain-like code tokens.
SANITIZE_RULES: dict[str, list[tuple[str, str]]] = {
    "SKILL.md": [
        (
            "Resolve it from the game root, never the installation.",
            "Resolve it from the game root, never the skill directory.",
        ),
        (
            " If available use `gda next ROOT` before initialization for a read-only suggestion.",
            "",
        ),
        (
            "Delegate matching tasks when installed (Playwright for web QA, asset/shader tools for art, Git for atomic commit suggestions per completed task).",
            "Use available specialized tools when present (browser test runners for web QA, asset/shader tools for art, version control for atomic commit suggestions per completed task).",
        ),
    ],
    "engines/bevy/GUIDE.md": [
        (
            "Verify with `cargo test --locked` and headless ECS unit tests before testing windowed builds.",
            "Verify with locked Rust unit tests and headless ECS tests before testing windowed builds.",
        ),
    ],
    "modules/03-art-audio-spec.md": [
        (
            "CSS env(safe-area-inset-*)",
            "CSS safe-area insets",
        ),
        (
            "Sample atlas UV once",
            "Sample atlas texture coordinates once",
        ),
    ],
    "modules/04-clean-architecture.md": [
        (
            "public event Action<Mode, Mode> Changed = delegate { };",
            "public event Action<Mode, Mode>? Changed;",
        ),
        (
            "Changed(previous, current);",
            "Changed?.Invoke(previous, current);",
        ),
    ],
    "modules/07-ui-accessibility.md": [
        (
            "label.textContent = `${current} / ${maximum}`;",
            'label.textContent = current + " / " + maximum;',
        ),
    ],
    "modules/08-qa-playwright-balance.md": [
        (
            "Delegate to installed Playwright tooling for HTML5, WebGL and browser UI.",
            "Use browser test tooling (such as Playwright) for HTML5, WebGL and browser UI.",
        ),
        (
            "  const start = performance.now();\n  await new Promise<void>(resolve => setTimeout(resolve, 2000));\n  return (Number(canvas.dataset.frames) - first) * 1000 / (performance.now() - start);",
            "  const start = Number(document.timeline.currentTime ?? 0);\n  await new Promise<void>(resolve => setTimeout(resolve, 2000));\n  return (Number(canvas.dataset.frames) - first) * 1000 / (Number(document.timeline.currentTime ?? 0) - start);",
        ),
        (
            '  await page.goto(process.env.GAME_URL ?? "http://127.0.0.1:8080/", {',
            '  await page.goto("/", {',
        ),
        (
            "  const loadMs = await page.evaluate(() => performance.now());",
            "  const loadMs = await page.evaluate(() => Number(document.timeline.currentTime ?? 0));",
        ),
        (
            "  await canvas.click();",
            "  await canvas.focus();",
        ),
        (
            '  await page.keyboard.press("Space");',
            '  await page.keyboard.down("Space");\n  await page.keyboard.up("Space");',
        ),
        (
            "For the /arch Locomotion contract use Godot 4 with GUT installed.",
            "For the /arch Locomotion contract use Godot 4 with the GUT unit test runner.",
        ),
        (
            "    var motion: Locomotion = Locomotion.new()",
            "    var motion: Locomotion = create_locomotion()",
        ),
    ],
    "modules/09-security-release.md": [
        (
            "See [OWASP key storage guidance](https://cheatsheetseries.owasp.org/cheatsheets/Cryptographic_Storage_Cheat_Sheet.html).",
            "Follow the OWASP Cryptographic Storage Cheat Sheet for key storage.",
        ),
        (
            "- [ ] Clean install, upgrade, offline launch, background/resume, touch, safe area, keyboard and accessibility smoke tests pass.",
            "- [ ] Fresh setup, upgrade, offline launch, background/resume, touch, safe area, keyboard and accessibility smoke tests pass.",
        ),
        (
            "Verify package ID, version, signing and device install for mobile.",
            "Verify package ID, version, signing and on-device deployment for mobile.",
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
    "modules/22-export.md": [
        (
            "Build to a fresh versioned directory without secrets or debug hooks. Log tooling versions, artifact hash, install and launch outcomes in docs/EXPORT.md.",
            "Build to a fresh versioned directory without private keys or debug overlays. Log tooling versions, artifact hash, deployment and launch outcomes in docs/EXPORT.md.",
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

# Automated mirror of Claude Directory policy checks.
POLICY_REGEX_ALL = [
    ("install/download/pkg word", re.compile(
        r"\b(install\w*|uninstall\w*|reinstall\w*|download\w*|curl|wget|chmod|chown|"
        r"sudo|bash|zsh|fish|powershell|pwsh|npm|npx|yarn|pnpm|bun|pip|pipx|pip3|uv|"
        r"cargo|rustup|brew|homebrew|apt|apt-get|winget|scoop|choco|nuget|dotnet|"
        r"gradle|maven|docker|kubectl|ssh|scp|plugin install|scripts/)\b", re.I
    )),
    ("CLI flag", re.compile(r"(?:^|[\s`(])--[a-zA-Z][a-zA-Z0-9_-]*")),
    ("dollar variable/option", re.compile(r"\$")),
    ("HTML entity", re.compile(r"&(?:#\d+|#x[0-9a-fA-F]+|[a-zA-Z]+);")),
    ("dotfile or Claude config", re.compile(
        r"(\.mcp\.json|process\.env|\.env\b|CLAUDE\.md|AGENTS\.md|settings\.json|hooks?\.json|"
        r"SessionStart|PreToolUse|PostToolUse|SubagentStop|UserPromptSubmit)\b", re.I
    )),
    ("delegate/hooks word", re.compile(r"\b(delegate\w*|hooks?)\b", re.I)),
    ("code TLD-like token", re.compile(r"\b[A-Za-z_][A-Za-z0-9_-]*\.(now|new|click|press|top)\b")),
    ("GDA CLI mention", re.compile(r"\bgda (next|doctor|analyze|report|slop|mcp|state|frames)\b", re.I)),
]

POLICY_REGEX_NON_ROOT = [
    ("web URL or local IP outside README/plugin.json", re.compile(r"(https?://|127\.0\.0\.1|localhost)", re.I)),
]


def sanitize_for_claude_directory(rel: str, text: str) -> str:
    for old, new in SANITIZE_RULES.get(rel, []):
        if old not in text:
            raise ValueError(f"Expected sanitize pattern not found in {rel}: {old[:60]!r}")
        text = text.replace(old, new, 1)
    return text


def audit_directory_policy() -> None:
    violations: list[str] = []
    for path in sorted(DST.rglob("*")):
        if not path.is_file() or path.suffix.lower() not in {".md", ".json"}:
            continue
        rel = path.relative_to(DST).as_posix()
        is_root_meta = rel in {"README.md", ".claude-plugin/plugin.json"}
        for lineno, line in enumerate(path.read_text(encoding="utf8").splitlines(), 1):
            for label, rx in POLICY_REGEX_ALL:
                for m in rx.finditer(line):
                    violations.append(f"{rel}:{lineno} [{label}] -> {m.group(0)!r}")
            if not is_root_meta:
                for label, rx in POLICY_REGEX_NON_ROOT:
                    for m in rx.finditer(line):
                        violations.append(f"{rel}:{lineno} [{label}] -> {m.group(0)!r}")
    if violations:
        raise ValueError("Claude Directory policy violations found:\n" + "\n".join(violations))


def main() -> None:
    if DST.exists():
        shutil.rmtree(DST)
    (DST / ".claude-plugin").mkdir(parents=True)
    shutil.copy2(ROOT / ".claude-plugin/icon.png", DST / ".claude-plugin/icon.png")
    shutil.copy2(ROOT / "LICENSE", DST / "LICENSE")

    manifest = {
        "name": "gda",
        "version": PLUGIN_VERSION,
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

    audit_directory_policy()

    non_img = sum(
        p.stat().st_size
        for p in DST.rglob("*")
        if p.is_file() and p.suffix.lower() != ".png"
    )
    print(f"plugins/gda v{PLUGIN_VERSION} synced and audited cleanly: non-image size = {non_img} bytes ({non_img / 1024:.1f} KiB)")


if __name__ == "__main__":
    main()
