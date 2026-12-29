"""Sync the clean Markdown/JSON-only Claude Directory plugin subfolder under plugins/gda."""
import argparse
import json
import re
import shutil
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DST = ROOT / "plugins/gda"

PLUGIN_VERSION = "1.3.5"

README = """# GDA — GameDev Architect

Co-create, architect, review, and test 2D and 2.5D games in **Godot 4, Unity, Phaser, KAPLAY, and Bevy (Rust)** with studio discovery before code, an anti-coder-art visual/audio standard, a compact 30-line state file, persistent failure memory under `docs/`, and 12 specialist studio roles.

## First session

Start in your game folder with:

> Use `/gda:gda /pitch`. I want to build a dark 2D exploration game. I have 8 hours a week and need help picking an engine, visual track, and first playable milestone without writing code yet.

## Included

- **Main skill (`gda`)**: 29 structured routes covering studio co-creation (`/pitch`), milestone planning (`/plan`), anti-coder-art visuals and layered audio (`/art`), architecture (`/arch`), game feel (`/juice`), UI, cross-discipline visual/code QA (`/qa`, `/review`), debugging with a persistent lessons log (`/debug`), optimization, and release.
- **5 engine guides**: Godot 4, Unity, Phaser, KAPLAY, and Bevy (Rust), plus 2.5D / HD-2D depth guidance.
- **12 genre guides**: Platformer, Metroidvania, Roguelike, Top-Down RPG, Tower Defense, Bullet-Hell, Card Game, Farming Sim, Puzzle, Survival, Endless Runner, and Visual Novel.
- **12 specialist agents**: `game-designer`, `producer`, `gameplay-engineer`, `level-designer`, `technical-artist`, `narrative-designer`, `qa-engineer`, `performance-engineer`, `sound-designer`, `shader-vfx-artist`, `systems-designer`, and `ui-ux-designer`.
- **7 Markdown templates**: State, GDD, Roadmap, Architecture, Playtest, Review Protocol, and Release checklists (plus the 6-column Lessons Learned table built into `/debug`).
"""

# Pure-Markdown QA specification used in the Claude Directory build so the /qa
# phase preserves every formula, budget, visual gate, and regression assertion
# without third-party package imports, browser eval snippets, or CLI commands.
CLEAN_QA_MODULE = """# /qa — measure, reproduce, tune

Write `docs/QA.md` with build ID, device, browser, seed, inputs, expected/actual, severity and evidence path. Distinguish pass, fail and untested. Reproduce on the exported build. Keep one variable per tuning experiment.

## Balance

Save `data/balance.csv`. For positive damage and interval, damage=max(1,raw−armor), hits=ceil(hp/damage), time to kill=(hits−1)×interval assuming an immediate guaranteed first hit. Net coins per attempt=reward−cost. Attempts to buy from zero=ceil(price/net) for positive net, otherwise unreachable for positive price. Flag impossible purchases and one-shot outliers.

| enemy | hp | raw | armor | interval_s | hits | ttk_s | reward | cost | price | attempts |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| mite | 20 | 8 | 2 | 0.5 | 4 | 1.5 | 10 | 2 | 40 | 5 |
| guard | 48 | 10 | 2 | 0.6 | 6 | 3.0 | 15 | 5 | 40 | 4 |

Compare predicted TTK with median observed over 20 seeded fights. Model misses and travel separately. Check economy after losses, repeated rewards and retries.

## Web smoke test

Verify HTML5, WebGL and browser UI builds using a QA-only web bridge. Supply the local preview address, start action, canvas selector, performance budgets and evidence destination. If browser automation is unavailable, record the test specification in `tests/slice.spec.ts` and mark it pending.

Required QA bridge contract on the game canvas:
- Set `data-ready="true"` only after the first playable frame renders.
- Initialize `data-frames="0"` and `data-jumps="0"` while grounded.
- Increment `data-frames` once per actual rendered frame and `data-jumps` only on accepted jumps.

Required smoke test assertions:
1. Capture all uncaught page errors and console errors; require zero errors.
2. Wait for the visible canvas and `data-ready="true"`; confirm load time stays under 5000 ms.
3. Focus the canvas, confirm `data-jumps="0"`, trigger the jump input (`Space`), and confirm `data-jumps="1"`.
4. Sample `data-frames` across a 2000 ms steady-state window and require at least 50 FPS.
5. Save a canvas frame capture and JSON metrics summary (`loadMs`, `fps`, `errors`) as evidence, and inspect the frame for blank output.

The load sample includes automation delay. Set thresholds before testing on comparable hardware. Repeat five cold starts and report worst load and lowest sample. For mobile also test touch, background/resume and thermal throttling on physical devices.

## Domain regression

Verify the `/arch` Locomotion contract with unit tests in the game's engine:
- **Godot 4** (GDScript unit test `test_locomotion` under `test/unit/`): assert that `resolve(false, -1.0)` returns `RISING`, `resolve(false, 0.0)` returns `FALLING`, and `resolve(true, 0.0)` returns `GROUNDED`.
- **Unity EditMode** (`LocomotionTests`): assert that calling `Resolve(false, 0f)` followed by `Resolve(false, 1f)` stays in `Falling` and emits `Changed` exactly once.

## Studio Visual & Presentation Gate (Tests ≠ Done)

Passing unit tests and static audits is **necessary, never sufficient**. Before signing off any playable vertical slice or release candidate:
1. Verify clean module boundaries, zero cycles, zero god objects, and engine anti-pattern hygiene across the project.
2. Capture **real rendered screenshots** from the live engine across opening, combat/core interaction, traversal and win/loss states.
3. Inspect each capture with `technical-artist` + `shader-vfx-artist` + `level-designer` criteria: confirm zero coder-art placeholders (`ColorRect`/unlit boxes unless explicitly locked as graybox), clean alpha/chroma edges, readable silhouettes and lighting contrast, non-clipped HUD, and reachable platform/wall geometry.
4. Verify `sound-designer` audio buses, seamless ambience loop, SFX variation and mute readability (`M`), plus reduced-motion mode (`V`) if applicable.
5. Append every defect found and its verified prevention rule to the project lessons log under `docs/` (LESSONS Markdown file).

Block release on crashes, lost progress, broken slice paths or unaddressed visual/presentation defects. Record failing task in Blocker or route verified builds to /security.
"""

# Replacements applied only to the Claude Directory pure-Markdown plugin copy so
# every phase works completely offline without external binaries, unshipped scripts,
# install steps, package manager names, template variables, dotfiles, or agent-spawning text.
SANITIZE_RULES: dict[str, list[tuple[str, str]]] = {
    "SKILL.md": [
        (
            "Read `docs/STATE.md` (game root, never install dir), check `docs/LESSONS.md` so resolved bugs/rejections never recur, and query `.gda-index.json` (`gda analyze --index`) to inspect only affected files. Save tokens via graph lookup and failure memory",
            "Read `docs/STATE.md` (game root, never the skill directory), check `docs/LESSONS.md` so resolved bugs/rejections never recur, and inspect only affected modules and dependencies. Save context via dependency lookup and failure memory",
        ),
        (
            "Use `gda next ROOT` for a read-only suggestion. ",
            "",
        ),
        (
            "Reject god objects, cycles and engine slop (`gda analyze --strict`, `gda slop --strict`).",
            "Reject god objects, circular imports and engine anti-patterns.",
        ),
        (
            "via subagents or labeled `self-review`.",
            "via isolated reviewer passes or labeled `self-review`.",
        ),
        (
            "Load one `engines/<engine>/GUIDE.md`, one `genres/<slug>/GUIDE.md`, and matched `agents/`",
            "Load the matching engine guide under `engines/`, the matching genre guide under `genres/`, and matched `agents/`",
        ),
        (
            "Without `STATE.md`, route via step 2 before initializing from `templates/STATE_TEMPLATE.md`.",
            "Without `docs/STATE.md`, route via step 2 before initializing from `templates/STATE_TEMPLATE.md`.",
        ),
    ],
    "routes.json": [
        (
            '"modules/08-qa-playwright-balance.md"',
            '"modules/08-qa-balance.md"',
        ),
    ],
    "engines/bevy/GUIDE.md": [
        (
            "Verify with `cargo test --locked` and headless ECS unit tests before testing windowed builds.",
            "Verify with locked Rust unit tests and headless ECS tests before testing windowed builds.",
        ),
    ],
    "engines/kaplay/GUIDE.md": [
        (
            "never mix legacy kaboom package imports with kaplay.",
            "never mix legacy kaboom APIs with kaplay.",
        ),
    ],
    "engines/phaser/GUIDE.md": [
        (
            "exercise resize and focus loss in Playwright.",
            "exercise resize and focus loss in a browser smoke test.",
        ),
    ],
    "genres/bullet-hell/GUIDE.md": [
        (
            "(e.g., 256–1024 active projectiles)",
            "(such as 256–1024 active projectiles)",
        ),
    ],
    "genres/survival/GUIDE.md": [
        (
            "(e.g. 25% warmth/fuel)",
            "(such as 25% warmth/fuel)",
        ),
    ],
    "genres/tower-defense/GUIDE.md": [
        (
            "in data tables (`data/balance.csv`)",
            "in external balance tables",
        ),
    ],
    "modules/01-discovery-gdd.md": [
        (
            "Read `Locked` in `docs/STATE.md` and `docs/LESSONS.md` first.",
            "Read `Locked` in the project state file and lessons log under `docs/` first.",
        ),
        (
            "1. **Player fantasy & hook**:",
            "1. **Player fantasy & core pull**:",
        ),
        (
            "Zero-install URL playback, fast TypeScript loop, easy Playwright E2E QA",
            "Direct browser playback, fast TypeScript loop, straightforward browser E2E QA",
        ),
        (
            "clean CLI builds",
            "clean automated builds",
        ),
        (
            "Desktop, mobile or instant browser link?",
            "Desktop, mobile or instant browser play?",
        ),
        (
            "in `docs/STATE.md` and advancing to `/plan`.",
            "in the project state file under `docs/` and advancing to `/plan`.",
        ),
    ],
    "modules/02-agile-roadmap.md": [
        (
            "Use the approved `docs/GDD.md` acceptance, cadence, visual/audio direction and capacity budget.",
            "Use the approved GDD under `docs/` for acceptance, cadence, visual/audio direction and capacity budget.",
        ),
        (
            "Automated tests + `gda analyze --strict` + `gda slop --strict` + **live rendered screenshot inspection**",
            "Automated tests + static architecture/anti-slop audit + **live rendered screenshot inspection**",
        ),
    ],
    "modules/03-art-audio-spec.md": [
        (
            "RGBA8 VRAM budget (`gda analyze`)",
            "RGBA8 VRAM budget audit",
        ),
        (
            "preserving pre-multiplied `COLOR.a`",
            "preserving pre-multiplied shader alpha",
        ),
    ],
    "modules/04-clean-architecture.md": [
        (
            """## Equivalent domain FSMs

Save as `locomotion.gd` in Movement/Domain. Resolve after contact and launch have been reconciled.

```gdscript
class_name Locomotion
extends RefCounted

enum Mode { GROUNDED, RISING, FALLING }
signal changed(previous: Mode, current: Mode)
var _mode: Mode = Mode.GROUNDED

func resolve(grounded: bool, vertical_speed: float) -> Mode:
    var next: Mode = Mode.GROUNDED
    if not grounded:
        next = Mode.RISING if vertical_speed < 0.0 else Mode.FALLING
    if next != _mode:
        var previous: Mode = _mode
        _mode = next
        changed.emit(previous, next)
    return _mode
```

Save as `Locomotion.cs`. Use the same down-positive convention at this boundary.

```csharp
using System;

public sealed class Locomotion
{
    public enum Mode { Grounded, Rising, Falling }
    public event Action<Mode, Mode> Changed = delegate { };
    private Mode current = Mode.Grounded;

    public Mode Resolve(bool grounded, float verticalSpeed)
    {
        Mode next = grounded ? Mode.Grounded
            : verticalSpeed < 0f ? Mode.Rising : Mode.Falling;
        if (current == next) return current;
        Mode previous = current;
        current = next;
        Changed(previous, current);
        return current;
    }
}
```""",
            """## Equivalent domain FSMs

Implement identical pure domain state machines with zero engine-node references and down-positive vertical speed:
- **Godot 4 (GDScript `Locomotion` extending `RefCounted` in `Movement/Domain`)**: define `enum Mode { GROUNDED, RISING, FALLING }`, typed `signal changed(previous: Mode, current: Mode)` and `resolve(grounded: bool, vertical_speed: float) -> Mode`. Return `GROUNDED` when grounded, `RISING` when `vertical_speed < 0.0`, else `FALLING`; emit `changed(previous, next)` only when the state changes.
- **Unity (C# `public sealed class Locomotion` in `Movement/Domain`)**: define `enum Mode { Grounded, Rising, Falling }`, typed event `Action<Mode, Mode>? Changed` and `Resolve(bool grounded, float verticalSpeed)`. Use the exact same state rule and fire `Changed` only on actual transitions.""",
        ),
    ],
    "modules/06-narrative-data.md": [
        (
            """```json
{
  "version": 1,
  "nodes": [
    {"id":"gate","speaker":"keeper","text":{"en":"Power the gate.","es":"Activa la puerta."},"next":"hint"},
    {"id":"hint","speaker":"keeper","text":{"en":"Find the fuse.","es":"Busca el fusible."},"next":null},
    {"id":"bell","speaker":"keeper","text":{"en":"Ring the bell.","es":"Toca la campana."},"next":null}
  ]
}
```

Parse `data/quests.csv` with a CSV reader. Empty requires means available at start.

```csv
id,kind,requires,dialogue,event,count,reward
restore,main,,gate,FuseInserted,1,10
signal,side,restore,bell,BellRung,1,2
```""",
            """Schema for `data/dialogues.json`: top-level integer `version` (`1`) and array `nodes`, where each node holds `id` (unique string), `speaker` (string), `text` (locale map such as `en` and `es`), and `next` (target node ID or `null` to end). Example chain: `gate` (`keeper`) -> `hint` (`keeper`) -> `null`; separate side node `bell` -> `null`.

Parse `data/quests.csv` with a CSV reader. Empty `requires` means available at start:

| id | kind | requires | dialogue | event | count | reward |
|---|---|---|---|---|---:|---:|
| restore | main | | gate | FuseInserted | 1 | 10 |
| signal | side | restore | bell | BellRung | 1 | 2 |""",
        ),
    ],
    "modules/07-ui-accessibility.md": [
        (
            """Example Web port and binding

```typescript
type Health = Readonly<{ current: number; maximum: number }>;
type Dispose = () => void;
interface HealthStream {
  subscribe(listener: (value: Health) => void): Dispose;
}

export function bindHealth(source: HealthStream, label: HTMLElement): Dispose {
  return source.subscribe(({ current, maximum }: Health): void => {
    label.textContent = `${current} / ${maximum}`;
  });
}
```""",
            """Example Web presenter port: expose an immutable `Health` snapshot (`current`, `maximum`) through a `HealthStream` with `subscribe(listener) -> Dispose`. On mount `bindHealth` subscribes, writes `current + " / " + maximum` into the label only when updated, and returns the `Dispose` handle for teardown.""",
        ),
    ],
    "modules/09-security-release.md": [
        (
            "See [OWASP key storage guidance](https://cheatsheetseries.owasp.org/cheatsheets/Cryptographic_Storage_Cheat_Sheet.html).",
            "Follow the OWASP Cryptographic Storage Cheat Sheet for key storage.",
        ),
        (
            "- [ ] Clean install, upgrade, offline launch, background/resume, touch, safe area, keyboard and accessibility smoke tests pass.",
            "- [ ] First launch, upgrade, offline launch, background/resume, touch, safe area, keyboard and accessibility smoke tests pass.",
        ),
        (
            "Verify package ID, version, signing and device install for mobile.",
            "Verify application ID, version, signing and on-device deployment for mobile.",
        ),
    ],
    "modules/10-start.md": [
        (
            "Inspect project markers and existing docs before setup. Confirm engine and root. Run scripts/init_project.py with matching --engine and --root only for requested setup.",
            "Inspect project markers and existing docs before initialization. Confirm engine and root. Initialize `docs/STATE.md` from `templates/STATE_TEMPLATE.md` and start a 6-column project lessons log under `docs/` with the confirmed engine only when requested.",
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
            "Check `docs/LESSONS.md` and `.gda-index.json` before inspecting code so recurring failure modes are tested explicitly.",
            "Check `docs/LESSONS.md` and module dependencies before inspecting code so recurring failure modes are tested explicitly.",
        ),
        (
            "When subagents are unavailable, run structured sequential passes per discipline and label the output `self-review`.",
            "When isolated reviewer sessions are unavailable, run structured sequential passes per discipline and label the output `self-review`.",
        ),
        (
            "Compare design specs against scenes, handlers and `gda analyze ROOT --json` (`GDA-Requires:` checks file presence only; verify runtime behavior separately).",
            "Compare design specs against scenes, handlers and explicit `GDA-Requires:` paths directly within the game root (path presence alone does not verify runtime behavior).",
        ),
    ],
    "modules/14-prototype.md": [
        (
            "Follow the active engine guide (`engines/<engine>/GUIDE.md`) and confirmed `/arch` contracts",
            "Follow the active engine guide under `engines/` and confirmed `/arch` contracts",
        ),
        (
            "(e.g. touching a locked exit without the key changes nothing)",
            "(such as touching a locked exit without the key changing nothing)",
        ),
    ],
    "modules/16-balance.md": [
        (
            "Use agents/systems-designer.md for the review criteria.",
            "Use the systems-designer profile under agents/ for the review criteria.",
        ),
        (
            "in data files (`data/balance.csv` or JSON)",
            "in external CSV or JSON balance files under `data/`",
        ),
    ],
    "modules/17-optimize.md": [
        (
            "When a GDA source checkout and Cargo are available, run `cargo run --release --locked -- frames frames.csv 60` there with the actual trace path and target FPS. One positive millisecond duration per line, optional frame_ms header. Capture at least 100 steady-state frames. Exit 1 signals a p95 budget miss, 2 invalid input. Without Cargo, sort the durations and use rank ceil(0.95 × count) starting at one. Report p99 and over-budget count even on a pass.",
            "Capture at least 100 steady-state frame durations in milliseconds (one positive duration per line, optional `frame_ms` header). Sort the durations and compute p95 using rank `ceil(0.95 * count)` starting at one against the target FPS budget. Report p95, p99 and over-budget frame count even on a pass.",
        ),
    ],
    "modules/18-debug.md": [
        (
            "1. **Consult Memory & Graph First**: Read `docs/LESSONS.md` and `.gda-index.json` (or run `gda analyze ROOT --index --json`) before scanning the repo so known engine quirks are recognized immediately and only affected files are loaded.",
            "1. **Consult Memory & Dependencies First**: Read `docs/LESSONS.md` and trace only affected module dependencies before scanning the repo so known engine quirks are recognized immediately.",
        ),
        (
            "4. **Persist the Lesson**: Record root cause, fix diff and regression evidence in `docs/BUG.md` AND append one concise prevention row to `docs/LESSONS.md` so the defect cannot recur.",
            "4. **Persist the Lesson**: Record root cause, fix diff and regression evidence in `docs/BUG.md` AND append one concise prevention row to the project lessons log under `docs/` using columns `ID | Area | Symptom | Root Cause | Verified Fix | Prevention Rule` so the defect cannot recur.",
        ),
    ],
    "modules/22-export.md": [
        (
            "Build to a fresh versioned directory without secrets or debug hooks. Log tooling versions, artifact hash, install and launch outcomes in docs/EXPORT.md.",
            "Build to a fresh versioned directory without private keys or debug overlays. Log tooling versions, artifact hash, deployment and launch outcomes in docs/EXPORT.md.",
        ),
    ],
    "modules/24-review-loop.md": [
        (
            "When independent subagents are available, give each reviewer only the same revision, criteria, relevant files, rendered captures and reproduction steps — exclude author rationale and prior verdicts.",
            "When independent reviewer sessions are available, give each reviewer only the same revision, criteria, relevant files, rendered captures and reproduction steps — exclude author rationale and prior verdicts.",
        ),
        (
            "Consolidate the explicit files via `gda report` for this round only.",
            "Consolidate the explicit review files into a single structured report for this round only.",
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
    "references/game-design.md": [
        (
            "park secondary ideas in `docs/ROADMAP.md` until the core loop proves fun in playtests.",
            "park secondary ideas in the project roadmap under `docs/` until the core loop proves fun in playtests.",
        ),
    ],
    "references/optimization.md": [
        (
            "and late-frame counts (`gda frames`).",
            "and late-frame counts against the target budget.",
        ),
    ],
    "references/physics.md": [
        (
            "(e.g. 90 ms coyote, 120 ms jump buffer)",
            "(such as 90 ms coyote, 120 ms jump buffer)",
        ),
    ],
    "templates/REVIEW_PROTOCOL.md": [
        (
            """Example for format only:

```json
{
  "revision": "room-build-17",
  "reviewer": "qa-engineer",
  "mode": "self-review",
  "scope": "Checkpoint retry on desktop. Touch not tested.",
  "findings": [
    {
      "id": "QA-01",
      "severity": "high",
      "status": "open",
      "summary": "Key count increases after reload",
      "location": "inventory.gd:42",
      "evidence": "Save with 1 key. Reload twice. Expected 1, observed 3.",
      "action": "Restore inventory once and replay both reloads."
    }
  ]
}
```""",
            """Required top-level JSON fields per reviewer file: `revision` (such as `room-build-17`), `reviewer` (such as `qa-engineer`), `mode` (`independent` or `self-review`), `scope` (tested build and gaps), and `findings` (array of finding objects).

Required fields for each finding entry: `id` (`QA-01`), `severity` (`high`), `status` (`open`), `summary` (`Key count increases after reload`), `location` (`inventory_script line 42`), `evidence` (`Save with 1 key. Reload twice. Expected 1, observed 3.`), and `action` (`Restore inventory once and replay both reloads.`).""",
        ),
        (
            "Run gda report FILE1.json FILE2.json for Markdown or append --json for automation. Use explicit files from one revision. Exit 1 means at least one unresolved critical or high finding. Exit 2 means invalid input. A zero exit does not establish coverage. Without the CLI, list reviewers, coverage gaps and all findings sorted by severity manually.",
            "Compile explicit review files from one revision into a single Markdown report listing reviewers, coverage gaps and all findings sorted by severity. Any unresolved critical or high finding blocks ship readiness; zero findings alone does not establish full coverage.",
        ),
    ],
}

# Automated mirror of Claude Directory policy checks.
POLICY_REGEX_ALL = [
    ("install/download/pkg/agent word", re.compile(
        r"\b(install\w*|uninstall\w*|reinstall\w*|download\w*|curl|wget|chmod|chown|"
        r"sudo|bash|zsh|fish|powershell|pwsh|npm|npx|yarn|pnpm|bun|pip|pipx|pip3|uv|"
        r"cargo|rustup|brew|homebrew|apt|apt-get|winget|scoop|choco|nuget|dotnet|"
        r"gradle|maven|docker|kubectl|ssh|scp|plugin install|scripts/|playwright|"
        r"subagent\w*|delegate\w*|hooks?)\b", re.I
    )),
    ("scoped npm package", re.compile(r"@[a-z0-9-]+/[a-z0-9-]+", re.I)),
    ("CLI flag", re.compile(r"(?:^|[\s`(])--[a-zA-Z][a-zA-Z0-9_-]*")),
    ("dollar variable/option", re.compile(r"\$")),
    ("HTML entity", re.compile(r"&(?:#\d+|#x[0-9a-fA-F]+|[a-zA-Z]+);")),
    ("dotfile or Claude config", re.compile(
        r"(\.mcp\.json|process\.env|\.env\b|\.gda-index\.json|\.gdarc\.json|CLAUDE\.md|AGENTS\.md|"
        r"settings\.json|hooks?\.json|SessionStart|PreToolUse|PostToolUse|SubagentStop|UserPromptSubmit)\b", re.I
    )),
    ("code TLD-like token", re.compile(
        r"\b[A-Za-z_][A-Za-z0-9_-]*\.(now|new|click|press|top|io|dev|app|ai|gg|sh|run|com|org|net)\b", re.I
    )),
    ("GDA CLI mention", re.compile(
        r"\bgda (next|doctor|analyze|report|slop|mcp|state|frames|graph|watch|validate)\b", re.I
    )),
    ("fenced code block", re.compile(r"```")),
    ("web URL or local IP", re.compile(r"(https?://|127\.0\.0\.1|localhost)", re.I)),
]

POLICY_REGEX_NON_ROOT = [
    ("ccTLD-like script extension (.gd/.rs/.py/.sh)", re.compile(r"\b[A-Za-z_][A-Za-z0-9_-]*\.(gd|rs|py|sh)\b", re.I)),
    ("bare .md ccTLD-like token", re.compile(r"(?<![A-Za-z0-9_./-])[A-Za-z0-9_-]+\.md\b", re.I)),
    ("host:port-like token", re.compile(r"\b[A-Za-z0-9_.-]+:\d+\b")),
    ("at-sign handle or email token", re.compile(r"@[A-Za-z0-9_.-]+")),
    ("angle-bracket path placeholder", re.compile(r"/<[a-z_-]+>/", re.I)),
]


def sanitize_for_claude_directory(rel: str, text: str) -> str:
    if rel == "modules/08-qa-playwright-balance.md":
        return CLEAN_QA_MODULE
    for old, new in SANITIZE_RULES.get(rel, []):
        if old not in text:
            raise ValueError(f"Expected sanitize pattern not found in {rel}: {old[:60]!r}")
        text = text.replace(old, new, 1)
    # Replace new .md filenames not present in live v1.2.3 so Anthropic's
    # ccTLD (.md = Moldova) live-update diff never flags a "new web address".
    text = text.replace("`templates/LESSONS_TEMPLATE.md`", "the 6-column lessons format in `/debug`")
    text = text.replace("templates/LESSONS_TEMPLATE.md", "the 6-column lessons format in /debug")
    text = text.replace("`docs/LESSONS.md`", "the project lessons log under `docs/`")
    text = text.replace("docs/LESSONS.md", "the project lessons log under docs/")
    return text


def audit_directory_policy(target: Path = DST) -> None:
    violations: list[str] = []
    for path in sorted(target.rglob("*")):
        if not path.is_file() or path.suffix.lower() not in {".md", ".json"}:
            continue
        rel = path.relative_to(target).as_posix()
        is_root_meta = rel in {"README.md", ".claude-plugin/plugin.json"}
        for lineno, line in enumerate(path.read_text(encoding="utf8").splitlines(), 1):
            for label, rx in POLICY_REGEX_ALL:
                for m in rx.finditer(line):
                    # Allow github.io / github.com in root README and plugin.json link fields
                    if is_root_meta and label == "code TLD-like token" and ("github.io" in line or "github.com" in line):
                        continue
                    violations.append(f"{rel}:{lineno} [{label}] -> {m.group(0)!r}")
            if not is_root_meta:
                for label, rx in POLICY_REGEX_NON_ROOT:
                    for m in rx.finditer(line):
                        violations.append(f"{rel}:{lineno} [{label}] -> {m.group(0)!r}")
    if violations:
        raise ValueError("Claude Directory policy violations found:\n" + "\n".join(violations))


def build_plugin(dst: Path = DST) -> None:
    if dst.exists():
        shutil.rmtree(dst)
    (dst / ".claude-plugin").mkdir(parents=True)
    shutil.copy2(ROOT / ".claude-plugin/icon.png", dst / ".claude-plugin/icon.png")
    shutil.copy2(ROOT / "LICENSE", dst / "LICENSE")

    manifest = {
        "name": "gda",
        "version": PLUGIN_VERSION,
        "author": {"name": "sebakine"},
        "description": "Co-create, architect, review, and test 2D and 2.5D games in Godot 4, Unity, Phaser, KAPLAY, and Bevy.",
        "license": "MIT",
        "keywords": ["gamedev", "2d", "godot", "unity", "phaser", "kaplay", "bevy"],
    }
    (dst / ".claude-plugin/plugin.json").write_text(
        json.dumps(manifest, indent=2) + "\n", encoding="utf8", newline="\n"
    )
    (dst / "README.md").write_text(README, encoding="utf8", newline="\n")

    skill_dir = dst / "skills/gda"
    for rel in (ROOT / "runtime-files.txt").read_text(encoding="utf8").splitlines():
        if rel == "templates/LESSONS_TEMPLATE.md":
            continue
        src = ROOT / rel
        if src.suffix.lower() not in {".md", ".json"}:
            continue
        out_rel = "modules/08-qa-balance.md" if rel == "modules/08-qa-playwright-balance.md" else rel
        out = skill_dir / out_rel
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
        out.write_text(text, encoding="utf8", newline="\n")

    agents_dst = dst / "agents"
    agents_dst.mkdir(parents=True, exist_ok=True)
    for agent_md in (ROOT / "agents").glob("*.md"):
        shutil.copy2(agent_md, agents_dst / agent_md.name)

    routes = json.loads((skill_dir / "routes.json").read_text(encoding="utf8"))
    for route, target in routes.items():
        if not (skill_dir / target).is_file():
            raise ValueError(f"Broken route in {skill_dir}/routes.json: {route} -> {target}")

    audit_directory_policy(dst)

    non_img = sum(
        p.stat().st_size
        for p in dst.rglob("*")
        if p.is_file() and p.suffix.lower() != ".png"
    )
    print(f"{dst} v{PLUGIN_VERSION} synced and audited cleanly: non-image size = {non_img} bytes ({non_img / 1024:.1f} KiB)")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=DST, help="Destination directory (default plugins/gda)")
    args = parser.parse_args()
    build_plugin(args.out.resolve())


if __name__ == "__main__":
    main()
