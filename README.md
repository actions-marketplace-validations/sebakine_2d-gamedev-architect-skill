<div align="center">

<img src="assets/branding/gda.svg" width="72" alt="GDA">
<h1>GameDev Architect</h1>
<strong>An AI agent skill for 2D and 2.5D game development</strong>

[English](README.md) · [Español](README.es.md) · [Install](#install) · [Aether Sanctum](#showcase) · [29 routes](docs/commands.md) · [Web](https://sebakine.github.io/2d-gamedev-architect-skill/)

[![Quality](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml) [![Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-51d9be)](LICENSE) [![v1.3.0](https://img.shields.io/badge/download-v1.3.0-7568df)](https://github.com/sebakine/2d-gamedev-architect-skill/releases/download/v1.3.0/gda-skills-standalone.zip)

</div>

**GDA helps your coding agent plan a playable level, diagnose bugs and review a build.** It uses your project files to keep track of design decisions between sessions. It includes guides for **Godot 4, Unity, Phaser, KAPLAY and Bevy (Rust)**.

![Aether Sanctum in Godot 4. A knight jumps between torchlit platforms in a ruined sanctuary.](assets/showcase/aether-sanctum.png)

*Aether Sanctum · Godot 4.7.2 · Forward+ · Desktop capture from the [reference project](showcase/godot-aether-sanctum).*

<a id="install"></a>
## Install

1. **[Download the standalone ZIP](https://github.com/sebakine/2d-gamedev-architect-skill/releases/download/v1.3.0/gda-skills-standalone.zip)** from [release 1.3.0](https://github.com/sebakine/2d-gamedev-architect-skill/releases/tag/v1.3.0). No Rust, Python or Node required.
2. Extract all 13 folders directly into the location below, relative to your game. Keep the main skill and its 12 specialists together.
3. Open a new session in the game folder. Select the skill or point the agent to the file below.

| Agent | Expected file after extraction | First request |
|---|---|---|
| Claude Code | `.claude/skills/gda/SKILL.md` | `/gda /pitch` |
| Codex | `.agents/skills/gda/SKILL.md` | `$gda /doctor` |
| Antigravity | `.agents/skills/gda/SKILL.md` | `Use GDA /plan` |
| Cursor | `.cursor/skills/gda/SKILL.md` | `Use GDA /debug` |

Codex and Antigravity share one copy. The slash routes are instructions for GDA. Native shortcuts depend on the host.

<details><summary><b>One command with the Rust CLI, skills.sh and plugin options</b></summary>

With the [released gda executable](https://github.com/sebakine/2d-gamedev-architect-skill/releases/tag/v1.3.0) on PATH, run this in your game folder. Replace `cursor` with `claude`, `codex`, `antigravity` or `windsurf` as needed.

```sh
gda install --host cursor --root .
```

This installs one portable skill called `2d-gamedev-architect-skill`. Choose a single method per project.

[Claude Directory](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory) · [skills.sh / Python](docs/installation.md) · [Plugins](docs/plugins.md) · [MCP](docs/cli.md)

</details>

## Try your first review

> Use GDA /doctor on this game in read-only mode. Identify the engine and version evidence. Trace what happens when I restart twice. Give me one likely risk, the file to inspect and a way to reproduce it. Mark anything you could not verify.

For example, two points per pickup after a restart could mean a listener survived the previous scene. Ask for a test that counts one callback per pickup before and after two restarts.

<details><summary>Starting a new game? Copy this prompt</summary>

> Use GDA /pitch. I have six hours to make a Godot platformer where a lantern reveals hidden platforms. Compare two ways to teach the mechanic, define success and failure, and wait for my approval before writing code.

</details>

## What can I ask?

| In your words | Route | What to expect |
|---|---|---|
| What can I finish this weekend? | [`/plan`](modules/02-agile-roadmap.md) | A milestone with cuts and a playable goal |
| Where did we leave off? | [`/resume`](modules/11-resume.md) | Saved decisions and the next test |
| My character goes through walls | [`/debug`](modules/18-debug.md) | A reproduction and collision checks |
| My sprites have white edges | [`/art`](modules/03-art-audio-spec.md) | Alpha, filtering and atlas checks |
| My hits feel weak | [`/juice`](modules/05-game-feel-juice.md) | Timing, sound and visual feedback |
| The game stutters on phones | [`/optimize`](modules/17-optimize.md) | A device test and frame-time budget |
| Can we ship this build? | [`/release`](modules/23-release.md) | Blockers, evidence and rollback plan |

GDA selects one of [29 routes](docs/commands.md) and brings in the relevant [roles](agents). The game keeps decisions in `docs/STATE.md` and fixes in `docs/LESSONS.md`. You approve changes and judge the result in the engine.

<a id="showcase"></a>
## Aether Sanctum

<p><img src="assets/showcase/entrance.png" width="49%" alt="First chamber and crystal"> <img src="assets/showcase/portal.png" width="49%" alt="Sentinel guarding the portal"></p>

Open [project.godot](showcase/godot-aether-sanctum/project.godot) in Godot 4.7.2. Collect three crystals and reach the portal. The [five headless suites](showcase/godot-aether-sanctum/tests/run_tests.gd) cover jump timing, combat and resets. A [shutdown warning](docs/baseline-96bbd5b.md) remains under review.

## Local diagnostics and MCP

The optional [Rust CLI](docs/cli.md) checks dependencies and common engine mistakes. The local MCP server exposes 8 tools, 69 resources and 29 prompts (`gda_assets` requires a development build).

```sh
gda doctor .
gda analyze . --json
gda slop . --strict
gda graph . --mermaid
```

**Development build only.** `gda assets . --json` checks PNGs and `gda next . --intent "game crashes"` suggests a route. Both require building this checkout. The 1.3.0 downloads predate these additions.

[Engine evidence](docs/VERSION-SUPPORT.md) · [GitHub Actions](docs/action.md) · [FPS](docs/performance.md) · [MCP](docs/cli.md) · [FAQ](docs/faq.md) · [Compatibility](docs/compatibility.md)

## Contribute

[Open an issue](https://github.com/sebakine/2d-gamedev-architect-skill/issues/new/choose) with the engine version and steps to reproduce, or [submit a pull request](CONTRIBUTING.md) with a focused fix and a [test](TESTING.md).

[Apache-2.0](LICENSE) · [NOTICE](NOTICE) · [sebakine](https://github.com/sebakine)
