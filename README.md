<div align="center">

<img src="assets/branding/gda.svg" width="76" alt="GDA">
<h1>GameDev Architect</h1>
<strong>Turn your AI coding agent into a disciplined 2D &amp; 2.5D game studio</strong>

[English](README.md) · [Español](README.es.md) · [Install](#install) · [Studio Flow](#workflow) · [Aether Sanctum](#showcase) · [29 Routes](docs/commands.md) · [Web](https://sebakine.github.io/2d-gamedev-architect-skill/)

[![Quality](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml) [![macOS](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/macos.yml/badge.svg)](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/macos.yml) [![Security Audit](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/security.yml/badge.svg)](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/security.yml) [![Claude Directory](https://img.shields.io/badge/Claude_Directory-Official-d97757)](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory) [![Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-51d9be)](LICENSE) [![v1.3.0](https://img.shields.io/badge/release-v1.3.0-7568df)](https://github.com/sebakine/2d-gamedev-architect-skill/releases/download/v1.3.0/gda-skills-standalone.zip)

</div>

**GDA gives your coding agent a studio workflow, 12 specialist roles, persistent project memory, and a fast local Rust verifier** so your game doesn't end up as fragile, generic AI slop. Supports **Godot 4, Unity, Phaser, KAPLAY, and Bevy (Rust)** across **Claude Code, Codex, Antigravity, Cursor, and Windsurf**.

![Aether Sanctum in Godot 4. A knight jumps between torchlit platforms in a ruined sanctuary.](assets/showcase/aether-sanctum.png)

*Aether Sanctum · Godot 4.7.2 · Forward+ · Desktop capture from the [reference project](showcase/godot-aether-sanctum) built and verified with GDA.*

<a id="workflow"></a>
## Why GDA works

Most AI-generated games fail the same way: one giant script, lost decisions between chats, flat placeholder art, and regressions nobody catches. GDA prevents that with three mechanisms:

```mermaid
flowchart LR
  Idea["Idea / Bug"] --> Route["Single-phase Router<br/>29 routes · 1 module loaded"]
  Route --> Studio["12 Studio Specialists<br/>Design · Art · Code · Audio · QA"]
  Studio --> Memory["Project Memory<br/>docs/STATE.md + docs/LESSONS.md"]
  Memory --> Rust["Local Rust CLI + MCP<br/>analyze · slop · assets · graph"]
  Rust --> Gate["Human Approval Gate<br/>Playable evidence in engine"]
```

- **Coordinated 12-specialist studio ([roles](agents)):** Game Designer, Producer, Gameplay Engineer, Technical Artist, Level Designer, Narrative Designer, UI/UX Designer, Systems Designer, Sound Designer, Shader/VFX Artist, Performance Engineer, and QA Engineer — summoned only when the active phase needs them.
- **Token-lean persistent memory ([economy](docs/token-economy.md)):** Loads a single phase module, engine guide, and genre guide per turn. Locked decisions stay in a `<= 30`-line `docs/STATE.md`, and solved bugs live in `docs/LESSONS.md` so the agent stops repeating mistakes.
- **Zero-token local verification ([Rust CLI](docs/cli.md)):** Offline static analyzer, dependency graph, AI-slop detector, PNG/WAV asset auditors, and local MCP server (**8 tools, 70 resources, 29 prompts**).

<a id="install"></a>
## Install

Choose **one** method per project, then open a fresh agent session in your game root:

| Method | Best for | Setup |
|---|---|---|
| **[Claude Official Directory](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory)** | Claude Code, Cowork &amp; Claude apps | One-click official plugin listing (independent review cadence) |
| **[Standalone ZIP (v1.3.0)](https://github.com/sebakine/2d-gamedev-architect-skill/releases/download/v1.3.0/gda-skills-standalone.zip)** | Zero dependencies (no Rust, Python, or Node) | Extract all 13 folders (`gda` + 12 `gda-*`) directly into your agent's skills folder below |
| **[Rust CLI](https://github.com/sebakine/2d-gamedev-architect-skill/releases/tag/v1.3.0) / `skills.sh`** | Terminal workflow, MCP &amp; repeatable updates | `gda install --host cursor --root .` or preview `npx skills add sebakine/2d-gamedev-architect-skill --list` |

| Agent | Skills folder for Standalone ZIP | Expected router file | First request |
|---|---|---|---|
| Claude Code | `.claude/skills/` | `.claude/skills/gda/SKILL.md` | `/gda /pitch` |
| Codex | `.agents/skills/` | `.agents/skills/gda/SKILL.md` | `$gda /doctor` |
| Antigravity | `.agents/skills/` | `.agents/skills/gda/SKILL.md` | `Use GDA /plan` |
| Cursor | `.cursor/skills/` | `.cursor/skills/gda/SKILL.md` | `Use GDA /debug` |
| Windsurf | `.windsurf/skills/` | `.windsurf/skills/gda/SKILL.md` | `Use GDA /resume` |

Codex and Antigravity share `.agents/skills/`. Slash routes like `/pitch` are routing instructions inside GDA; native shortcuts vary by host. See [full installation](docs/installation.md), [plugin archives](docs/plugins.md), and [first session](docs/getting-started.md).

## Try your first review

Paste this into your agent on any existing game:

> Use GDA /doctor on this game in read-only mode. Identify the engine and version evidence. Trace what happens when I restart twice. Give me one likely risk, the file to inspect and a way to reproduce it. Mark anything you could not verify.

For example, two points per pickup after a restart often means an event listener survived the previous scene. Ask for a test that counts one callback per pickup before and after two restarts.

<details><summary><b>Starting a new game from scratch? Copy this /pitch prompt</b></summary>

> Use GDA /pitch. I have six hours to make a Godot platformer where a lantern reveals hidden platforms. Compare two ways to teach the mechanic, recommend an engine/visual track with evidence, define success and failure, and wait for my approval before writing code.

</details>

## What can I ask?

| In your words | Route | What to expect |
|---|---|---|
| I have a game idea, where do I start? | [`/pitch`](modules/01-discovery-gdd.md) | 2–3 concrete options, engine/art evidence &amp; approval gate |
| What can I finish this weekend? | [`/plan`](modules/02-agile-roadmap.md) | A playable milestone with explicit cuts and acceptance checks |
| Where did we leave off? | [`/resume`](modules/11-resume.md) | Saved `STATE.md` decisions and the next test to run |
| My character goes through walls | [`/debug`](modules/18-debug.md) | Root-cause reproduction, collision checks &amp; `LESSONS.md` log |
| My sprites look flat or have white edges | [`/art`](modules/03-art-audio-spec.md) | Everyday-language visual fixes, alpha/halo, filtering &amp; lighting checks |
| My hits feel weak | [`/juice`](modules/05-game-feel-juice.md) | Hitstop, anticipation, screen-shake, sound &amp; impact feedback |
| The game stutters on phones | [`/optimize`](modules/17-optimize.md) | Device test, draw-call/allocation audit &amp; frame-time budget |
| Can we ship this build to Steam / itch.io? | [`/release`](modules/23-release.md) | Blockers, SteamPipe/butler checklists, evidence &amp; rollback plan |

Browse all [29 routes](docs/commands.md), [5 engine guides](engines), and [13 genre guides](genres).

<a id="showcase"></a>
## Reference showcases (2D Godot 4 + 2.5D Bevy Rust)

### 1. Aether Sanctum · 2D Action-Platformer (Godot 4.7.2)

<p><img src="assets/showcase/entrance.png" width="49%" alt="First chamber and crystal"> <img src="assets/showcase/portal.png" width="49%" alt="Sentinel guarding the portal"></p>

Open [project.godot](showcase/godot-aether-sanctum/project.godot) in Godot 4.7.2 to inspect a complete 2D vertical slice (layered parallax lighting, normal maps, combat feedback, 48 kHz audio bus rig, and clean domain/adapter boundaries). All [five headless suites](showcase/godot-aether-sanctum/tests/run_tests.gd) pass cleanly with zero shutdown leaks, and `gda analyze --strict` / `gda slop --strict` pass with zero findings.

### 2. Solaris Breach · 2.5D DOOM-Style Shooter (Bevy 0.17 · Rust)

<p><img src="assets/showcase/solaris-breach.png" width="49%" alt="Solaris Breach 2.5D corridor combat with Obsidian Demon Sentinel and Solar Pulse Cannon"> <img src="assets/showcase/solaris-portal.png" width="49%" alt="Solaris Breach unsealed Extraction Portal Gate"></p>

Run `cargo run --locked` inside [showcase/bevy-solaris-breach](showcase/bevy-solaris-breach/README.md) to play a 2.5D first-person shooter built in Rust with HDR Bloom, dynamic corridor lighting, zero-halo 2D billboard sprites, and 48 kHz layered audio. All 5 headless domain &amp; `MinimalPlugins` ECS tests (`cargo test --locked`), `cargo clippy -- -D warnings`, and strict `gda validate` / `analyze` / `slop` / `assets` gates pass with zero findings.

## Local Rust CLI and MCP server

The optional [Rust CLI](docs/cli.md) runs offline with zero external runtime dependencies. Its local MCP server exposes **8 tools, 70 resources, and 29 prompts** (`gda_assets`, `gda_next` intent routing, and the `boomer-shooter-25d` resource require a development build until the next release).

```sh
gda doctor .                  # Engine & version evidence + STATE.md check
gda analyze . --strict        # Dependency cycles, God Objects, broken scenes/signals
gda slop . --strict           # Legacy Godot 3, mixed Unity input, hot-loop Find/logs, Bevy unwraps
gda graph . --mermaid         # Export script dependency graph (Mermaid, DOT, or JSON)
```

**Development build additions** (source build via `cargo install --path . --locked`): `gda init --engine <godot|unity|web|bevy> [--layered]` scaffolds a minimal game workspace without Python; `gda assets . --json` audits PNG integrity, RGBA8 budgets, and opt-in fake-transparency/alpha-halo/palette heuristics; `gda audio . --strict` audits WAV headers, clipping, silence, and sample rates; `gda slop` now checks 12 deterministic engine rules (including vanilla HTML5 `requestAnimationFrame` loops); and `gda next --intent "my game crashes"` maps English or Spanish phrases to the state-gated route.

[Engine evidence](docs/VERSION-SUPPORT.md) · [GitHub Actions](docs/action.md) · [Frame pacing](docs/performance.md) · [CLI &amp; MCP](docs/cli.md) · [Troubleshooting](docs/troubleshooting.md) · [FAQ](docs/faq.md) · [Compatibility](docs/compatibility.md) · [Roadmap](ROADMAP.md)

## Contribute &amp; Security

[Open an issue](https://github.com/sebakine/2d-gamedev-architect-skill/issues/new/choose) with your engine version and reproduction steps, report vulnerabilities privately via [SECURITY.md](SECURITY.md), or [submit a pull request](CONTRIBUTING.md) with a focused fix and a [test](TESTING.md).

[Apache-2.0 (Core)](LICENSE) · [Showcase License](showcase/LICENSE-SHOWCASE.md) · [NOTICE](NOTICE) · [sebakine](https://github.com/sebakine)
