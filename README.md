![GDA · GameDev Architect](assets/branding/banner.svg)

<div align="center">

[English](README.md)　·　[Español](README.es.md)　·　[Website](https://sebakine.github.io/2d-gamedev-architect-skill/)　·　[23 commands](docs/commands.md)　·　[Releases](https://github.com/sebakine/2d-gamedev-architect-skill/releases)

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

## Quick install

**Without a terminal.** Download the compact `GDA-*.zip` from [Releases](https://github.com/sebakine/2d-gamedev-architect-skill/releases). Extract it and place the `2d-gamedev-architect-skill` folder inside the directory listed below. Open your game root in a new session.

**With Python 3.10+.** Start in the directory containing your game. Replace `my-game` with its actual folder name. The installer uses the standard library and refuses to overwrite an existing installation.

```sh
git clone https://github.com/sebakine/2d-gamedev-architect-skill.git
cd 2d-gamedev-architect-skill
python scripts/install.py --host cursor --root ../my-game
```

| Editor | --host | Directory inside your game |
|---|---|---|
| Cursor | cursor | `.cursor/skills/` |
| Windsurf | windsurf | `.windsurf/skills/` |
| Antigravity | antigravity | `.agents/skills/` |
| Other agents | generic | `skills/` |

## First session

Send this prompt in your agent chat:

> Use GDA /pitch. I have six hours a week for a Godot 4 platformer. The player retrieves a battery and opens a gate. Falling resets the room.

If discovery fails, point the agent to the installed `SKILL.md`. Look for `docs/GDD.md` and `docs/STATE.md` in the game. Confirm the scope before requesting `/plan`. In a new session use `/resume` to recover the active task.

For a new workspace, optionally run these commands from the checkout before your first session. Choose `godot`, `unity` or `web`. Both Phaser and KAPLAY use `web`.

```sh
python scripts/init_project.py --engine godot --root ../my-game
python scripts/doctor.py ../my-game
```

## Measure frame pacing with Rust

From the checkout, use Cargo and a trace of frame times in milliseconds to check whether the 95th percentile fits a 60 FPS budget.

```sh
cargo run --release --locked -- frames frames.csv 60
```

[CSV format and exit codes](docs/performance.md) · [Compatibility](docs/compatibility.md) · [Troubleshooting](docs/troubleshooting.md)

## How context stays small

The agent reads a state file of up to 30 lines and loads one phase at a time. It can consult a single engine and genre guide when needed. The 23 routes are chat instructions. Automatic discovery depends on the editor.

## Contribute

[Report an issue](https://github.com/sebakine/2d-gamedev-architect-skill/issues/new/choose) or submit a pull request from a fork. Include your engine, reproduction steps and checks performed. [Contribution guide](CONTRIBUTING.md) · [MIT license](LICENSE)
