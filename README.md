![GDA · GameDev Architect](assets/branding/banner.svg)

<div align="center">

[English](README.md)　·　[Español](README.es.md)　·　[Website](https://sebakine.github.io/2d-gamedev-architect-skill/)　·　[29 commands](docs/commands.md)　·　[Releases](https://github.com/sebakine/2d-gamedev-architect-skill/releases)

[![Quality](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml) [![MIT](https://img.shields.io/badge/license-MIT-6dfada)](LICENSE) ![Python](https://img.shields.io/badge/Python-3.10%2B-7461ed) ![Rust](https://img.shields.io/badge/Rust-CLI-e98952)

</div>

## From a game idea to a playable level

GDA is an open-source AI agent skill for 2D game development with **Godot 4, Unity, Phaser and KAPLAY**. Start with a concrete player goal. Leave each session with a design decision, a test result or a task you can resume.

| Goal | Ask for | Deliverable |
|---|---|---|
| Scope your first level | `/pitch` → `/plan` | One-page design and two weekly sprints |
| Separate input, physics and UI | `/arch` | Component contracts, states and events |
| Investigate stutter | `/optimize` | Before and after frame times |
| Review a build | `/qa` → `/release` | Test evidence and release blockers |

## Start with /gda

[Local packages for Claude Code, Codex, Antigravity and Cursor](docs/plugins.md) · [Downloads](https://github.com/sebakine/2d-gamedev-architect-skill/releases)

Each `gda-plugin-*` ZIP contains GDA and eight specialists. Use `/gda:gda` in Claude Code with the local plugin or `$gda` in Codex with the skills loaded. The classic installation retains the long skill name. Pick one installation method per project.

Run `gda next .` to suggest a phase. Existing games without state start with diagnostics. New projects start with discovery. Use `gda next . /prototype` to check design prerequisites before implementation.

## Quick install

**Native Rust CLI.** Download your platform archive from [Releases](https://github.com/sebakine/2d-gamedev-architect-skill/releases). Extract it and add the folder to PATH or use `.\gda.exe` in PowerShell and `./gda` on Linux or macOS. No Python required.

```sh
gda hosts --root ../game
gda install --host cursor --root ../game
gda analyze ../game --json
```

Replace `../game` with your project path. [Update, uninstall and restore](docs/cli.md).

**Without a terminal.** Download the compact `GDA-*.zip` from [Releases](https://github.com/sebakine/2d-gamedev-architect-skill/releases). Extract it and place the `2d-gamedev-architect-skill` folder inside the directory listed below. Open your game root in a new session.

**With Python 3.10+.** Start in the directory containing your game. Replace `my-game` with its actual folder name. The installer uses the standard library and reuses matching files and stops on conflicting changes.

```sh
git clone https://github.com/sebakine/2d-gamedev-architect-skill.git
cd 2d-gamedev-architect-skill
python scripts/install.py --host cursor --root ../my-game
```

| Editor | --host | Directory inside your game |
|---|---|---|
| Claude Code | claude | `.claude/skills/` |
| Codex | codex | `.agents/skills/` |
| Cursor | cursor | `.cursor/skills/` |
| Windsurf | windsurf | `.windsurf/skills/` |
| Antigravity | antigravity | `.agents/skills/` |
| Other agents | generic | `skills/` |

## Invoke GDA in your agent

Codex and Antigravity share an installation. Choose one option and open a fresh project session. Add your goal after the route.

| Agent | First message |
|---|---|
| Claude Code | `/2d-gamedev-architect-skill /pitch` |
| Codex | `$2d-gamedev-architect-skill /review docs/GDD.md` |
| Antigravity | `Use 2d-gamedev-architect-skill /plan` |
| Cursor | `Use 2d-gamedev-architect-skill /debug` |

[Host setup and troubleshooting](docs/installation.md) · [All 29 routes](docs/commands.md)

## First session

Send this prompt in your agent chat:

> Use GDA /pitch. I have six hours a week for a Godot 4 platformer. The player retrieves a battery and opens a gate. Falling resets the room.

If discovery fails, point the agent to the installed `SKILL.md`. Look for `docs/GDD.md` and `docs/STATE.md` in the game. Confirm the scope before requesting `/plan`. In a new session use `/resume` to recover the active task.

For a new workspace, optionally run these commands from the checkout before your first session. Choose `godot`, `unity` or `web`. Both Phaser and KAPLAY use `web`.

```sh
python scripts/init_project.py --engine godot --root ../my-game
python scripts/doctor.py ../my-game
```

## Review an existing game

> Use GDA /review docs/GDD.md. Check whether loading a checkpoint twice duplicates keys. Inspect the tests and leave gameplay code unchanged.

GDA compares the design with scene logic. In `docs/REVIEW.md` it separates reproduced defects, stale requirements and unverified claims. You decide what to change. A reviewer sharing the author's context labels the result a self-review.

## Inspect an existing game with Rust

Install the CLI from the checkout with Cargo. Substitute your game root below. Diagnostics are read-only.

```sh
cargo install --path . --locked
gda doctor ../my-game
gda validate ../my-game --json
gda routes
```

`doctor` accepts games without GDA state. `validate` requires docs/STATE.md and flags engine conflicts. [CLI guide](docs/cli.md)

## Specialist review

| Route | When to use it |
|---|---|
| `/bootstrap` | Document an existing game without changing code |
| `/drift` | Compare design rules with observed behavior |
| `/review-loop` | Review one revision from multiple perspectives over at most three rounds |
| `/resolve` | Choose fixes and rerun tests |
| `/audit` | Check architecture, performance and release risks |
| `/lite` | Make a bounded change with acceptance criteria |

> Use GDA /review-loop to check if reloading twice duplicates inventory keys. Separate gameplay and QA evidence. Leave code unchanged.

Each reviewer writes a [JSON report](templates/REVIEW_PROTOCOL.md). Run `gda report gameplay.json qa.json` to combine the evidence. The agent must identify shared-context reviews. You decide what to change.

## Architecture review

```sh
gda analyze ../my-game --markdown > review.md
gda analyze ../my-game --index --json
```

Find local script cycles, mixed responsibilities and large PNG textures. Add `GDA-Requires: src/player.ts` on its own line in `docs/GDD.md` to flag a missing file. Findings need human review. Only `--index` writes a local script cache. [Detection limits](docs/cli.md#architecture-review).

## Measure frame pacing with Rust

From the checkout, use Cargo and a trace of frame times in milliseconds to check whether the 95th percentile fits a 60 FPS budget.

```sh
cargo run --release --locked -- frames frames.csv 60
```

[CSV format and exit codes](docs/performance.md) · [Compatibility](docs/compatibility.md) · [Troubleshooting](docs/troubleshooting.md)

## How context stays small

The agent reads a state file of up to 30 lines and loads one phase at a time. It can consult a single engine and genre guide when needed. The 29 routes are chat instructions. Automatic discovery depends on the editor.

## Reproducible evaluation

GDA 1.0.0 passed 44 CLI routing cases, five defensive checks, OSV dependency auditing (0 advisories) and cross-version upgrade checks from `v1.0.0-rc.9` across all six hosts. A paired design trial surfaced a missing acceptance test that led to a change in `/pitch`. [Results, timings and limits](docs/quality.md).

## Contribute

[Report an issue](https://github.com/sebakine/2d-gamedev-architect-skill/issues/new/choose) or submit a pull request from a fork. Include your engine, reproduction steps and checks performed. [Contribution guide](CONTRIBUTING.md) · [MIT license](LICENSE)
