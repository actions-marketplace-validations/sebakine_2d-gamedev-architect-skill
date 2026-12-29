![GDA · GameDev Architect](assets/branding/banner.svg)

<div align="center">

### Turn a 2D or 2.5D game idea into a playable level — without AI spaghetti code

[English](README.md) · [Español](README.es.md) · [Claude Directory](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory) · [Website](https://sebakine.github.io/2d-gamedev-architect-skill/) · [29 Commands](docs/commands.md) · [Examples](examples/godot-battery-room/docs/GDD.md) · [Releases](https://github.com/sebakine/2d-gamedev-architect-skill/releases)

[![Claude Directory](https://img.shields.io/badge/Claude%20Directory-Install%20Plugin-d97757)](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory) [![Quality](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml) [![MIT](https://img.shields.io/badge/license-MIT-6dfada)](LICENSE) ![Rust CLI](https://img.shields.io/badge/Rust-CLI%20%2B%20MCP-e98952) ![Engines](https://img.shields.io/badge/Engines-Godot%204%20%7C%20Unity%20%7C%20Phaser%20%7C%20KAPLAY%20%7C%20Bevy-7461ed)

</div>

---

## Is GDA for you?

Building a 2D game with AI coding agents usually breaks around **day 3**: the AI forgets your design, mixes engine versions, crams input + physics + UI into an 800-line God Object, and breaks old features when adding new ones.

**GDA (GameDev Architect)** is an open-source **AI agent skill + native Rust CLI + local MCP server** that gives your AI editor a disciplined game studio workflow — whether you are starting from scratch or fixing an existing game.

| Without GDA | With GDA |
|---|---|
| Infinite scope creep — never finishes a level | Scopes a **1-level playable slice in 2 weeks** (`/pitch` → `/plan`) |
| AI forgets decisions across chats | Compact **30-line `docs/STATE.md`** with locked decisions (`/resume`) |
| 800-line `Player` God Objects & broken scenes | Enforces clean architecture (`/arch`) + static **Rust analyzer** (`gda analyze`) |
| Burns huge token windows loading everything | Loads **1 phase + 1 engine + 1 genre** at a time (~84% smaller context) |
| "Trust me, it works" AI answers | Evidence-based reviews (`/review-loop`, `gda report --sarif`) & frame-pacing checks |

![GDA Studio Pipeline](assets/branding/workflow-en.svg)

---

## 60-Second Quickstart

Pick **one** setup method and open your game folder in your AI editor (**Claude Code, Antigravity, Cursor, Codex, or Windsurf**).

### Step 1 — Install GDA

**Option A · Claude Official Directory (1-click in Claude Code, Cowork & Claude apps)**
Install directly from the **[Claude Plugin Directory](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory)**, or run in Claude Code:
```sh
/plugin install gda --marketplace sebakine/2d-gamedev-architect-skill
```

**Option B · Native Rust CLI (Works offline · No Python required)**
Download your platform archive from [Releases](https://github.com/sebakine/2d-gamedev-architect-skill/releases) (or `cargo install --path . --locked`), then run inside your game folder:
```sh
gda install --host cursor --root ../my-game
gda next ../my-game
```

<details>
<summary><b>More install options:</b> MCP Server (<code>gda mcp</code>), ZIP without terminal, or Python</summary>

* **Native MCP Server** (exposes 7 tools, 61 resources & 29 prompts to Antigravity, Claude Code, Cursor or Codex):
  ```sh
  gda mcp config --host claude
  ```
* **No terminal (ZIP)**: Download a `gda-plugin-*.zip` from [Releases](https://github.com/sebakine/2d-gamedev-architect-skill/releases) and extract it into your editor's skills folder:
  * Claude Code: `.claude/skills/` · Codex / Antigravity: `.agents/skills/` · Cursor: `.cursor/skills/` · Windsurf: `.windsurf/skills/`
* **Python 3.10+** (standard library only):
  ```sh
  git clone https://github.com/sebakine/2d-gamedev-architect-skill.git
  cd 2d-gamedev-architect-skill
  python scripts/install.py --host antigravity --root ../my-game
  ```
See [Installation guide](docs/installation.md) and [Plugins guide](docs/plugins.md).

</details>

### Step 2 — Send your first prompt

Open your AI agent chat in your game folder and paste:

> **Starting a new game:**
> `Use GDA /pitch. I have 6 hours a week for a Godot 4 platformer. The player grabs a battery and opens a gate. Falling resets the room.`

> **Joining an existing game:**
> `Use GDA /doctor and /review docs/GDD.md. Check if reloading a checkpoint twice duplicates keys. Leave gameplay code unchanged.`

### Step 3 — Verify your project locally with `gda`

```sh
gda analyze ../my-game --index --strict   # Cycles, God Objects, broken .tscn signals/resources, Unity GUIDs, heavy PNG/WAV
gda slop ../my-game --strict              # Detect engine AI-slop (Godot 3 legacy APIs, hot-loop Find/logs, Bevy panics)
gda graph ../my-game --mermaid            # Export script dependency graph as Mermaid
gda frames frames.csv 60 --json           # Verify p95 frame time fits 60 FPS
```

---

## What you can do with GDA

| Need | Command / Tool | What you get |
|---|---|---|
| Scope a realistic first level | `/pitch` → `/plan` | One-page GDD + 2-week playable roadmap |
| Design clean, testable code | `/arch` → `/prototype` | Decoupled components, FSM transitions & contracts |
| Make movement feel great | `/juice`, `/level`, `/balance` | Coyote time, hitstop, pacing & tuning checklists |
| Audit an existing game | `/doctor`, `/bootstrap`, `/drift` | Read-only diagnostics comparing GDD vs actual scenes |
| Multi-role code review | `/review-loop`, `gda report --sarif` | Isolated specialist reports + GitHub Code Scanning SARIF |
| Catch architecture rot in CI | `gda analyze --strict`, [action.yml](action.yml) | Fails PRs on cycles, God Objects, broken scenes & heavy assets |
| Keep AI state corruption-free | `gda state set`, `gda mcp` | Atomic edits to `docs/STATE.md` enforcing `Locked` keys |

**Supported engines (5):** Godot 4 · Unity · Phaser · KAPLAY · Bevy (Rust) — desktop, web, mobile & 2.5D/HD-2D
**Built-in genre guides (12):** Platformer · Metroidvania · Roguelike · Top-Down RPG · Tower Defense · Bullet-Hell · Card Game · Farming Sim · Puzzle · Survival · Endless Runner · Visual Novel
**Built-in specialist roles (12):** Game Designer · Producer · Gameplay Engineer · Level Designer · Technical Artist · Narrative Designer · QA Engineer · Performance Engineer · Sound Designer · Shader & VFX Artist · Systems Designer · UI/UX Designer

---

## See real reference projects

Explore complete end-to-end examples with `GDD.md`, `ARCHITECTURE.md`, `STATE.md`, `REVIEW.md`, and clean engine scenes/scripts:

* **Godot 4:** [examples/godot-battery-room](examples/godot-battery-room/docs/GDD.md)
* **Phaser (TypeScript):** [examples/phaser-dash-arena](examples/phaser-dash-arena/docs/GDD.md)
* **Unity (C#):** [examples/unity-tile-puzzle](examples/unity-tile-puzzle/docs/GDD.md)

---

## Add GDA to your GitHub CI in 5 lines

```yaml
- uses: sebakine/2d-gamedev-architect-skill@v1.2.0
  with:
    root: .
    strict: true
```

---

## Quick FAQ

<details>
<summary><b>Will GDA make a good game for me automatically?</b></summary>
No AI tool replaces your creative direction. GDA prevents the 90% of technical and scope failures that kill indie games (spaghetti code, broken scenes, forgotten context, endless feature creep) so you reach a playable, polished level much faster.
</details>

<details>
<summary><b>Can I use GDA on a game I already started?</b></summary>
Yes. Run <code>gda doctor .</code> or ask your agent for <code>/doctor</code> or <code>/bootstrap</code>. GDA inspects your existing Godot, Unity, Phaser, KAPLAY or Bevy project in read-only mode before suggesting any changes.
</details>

<details>
<summary><b>Does it burn through my AI token limit?</b></summary>
No — it is specifically engineered to save tokens. GDA reads a ≤30-line <code>docs/STATE.md</code> and loads only 1 phase module at a time (median ~1,487 tokens vs ~9,545 loading everything). See <a href="docs/token-economy.md">Token economy</a>.
</details>

<details>
<summary><b>Do I need Rust or Python installed to use GDA?</b></summary>
No. You can download a precompiled <code>gda</code> binary or a <code>gda-plugin-*.zip</code> directly from <a href="https://github.com/sebakine/2d-gamedev-architect-skill/releases">Releases</a>, or install directly from the Claude Code Marketplace.
</details>

<details>
<summary><b>Which AI editors work with GDA?</b></summary>
Claude Code, Antigravity, Cursor, Codex, Windsurf, and any agent that supports <code>SKILL.md</code> or the Model Context Protocol (<code>gda mcp</code>). See <a href="docs/compatibility.md">Compatibility</a>.
</details>

---

## Documentation & Contribute

* [All 29 commands](docs/commands.md) · [CLI & MCP guide](docs/cli.md) · [Performance & frame pacing](docs/performance.md) · [Quality & benchmarks](docs/quality.md) · [Troubleshooting](docs/troubleshooting.md)
* [Report an issue](https://github.com/sebakine/2d-gamedev-architect-skill/issues/new/choose) · [Contribution guide](CONTRIBUTING.md) · [MIT License](LICENSE)
