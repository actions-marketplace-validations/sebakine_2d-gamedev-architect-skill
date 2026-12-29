![GDA · GameDev Architect](assets/branding/banner.svg)

<div align="center">

### Plan, build and review a playable 2D or 2.5D level with your AI coding agent

[English](README.md) · [Español](README.es.md) · [Claude Directory](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory) · [Website](https://sebakine.github.io/2d-gamedev-architect-skill/) · [29 Commands](docs/commands.md) · [Compatibility](docs/compatibility.md) · [Releases](https://github.com/sebakine/2d-gamedev-architect-skill/releases)

[![Claude Directory](https://img.shields.io/badge/Claude%20Directory-Install%20Plugin-d97757)](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory) [![Quality](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml) [![Quality (macOS)](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/macos.yml/badge.svg)](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/macos.yml) [![MIT](https://img.shields.io/badge/license-MIT-6dfada)](LICENSE) ![Rust CLI](https://img.shields.io/badge/Rust-CLI%20%2B%20MCP-e98952) ![Engines](https://img.shields.io/badge/Engines-Godot%204%20%7C%20Unity%20%7C%20Phaser%20%7C%20KAPLAY%20%7C%20Bevy-7461ed)

</div>

---

## Is GDA for you?

**GameDev Architect** is an open-source skill for AI coding agents. It helps you define a first playable level, record design decisions and review an existing game. The optional Rust CLI runs local diagnostics and includes an MCP server.

| Goal | Start here |
|---|---|
| Co-create a new game | `/pitch` brainstorms 2–3 creative options, recommends an engine and visual track with evidence, and waits for your approval before coding. |
| Resume & avoid repeat bugs | `/resume` reads `docs/STATE.md` (<=30 lines), `docs/LESSONS.md` failure memory and the `.gda-index.json` dependency graph. |
| Review code & visuals | Cross-discipline Studio Gate: `/review` and `/qa` combine `gda analyze` + `gda slop` + live rendered screenshot inspection. |
| Control context | Load one active phase and consult the dependency graph instead of rescanning the repo. [Measurement & evidence](docs/quality.md) |
| Check a build | Record review evidence and measure frame times with `gda frames`. |

![GDA Studio Pipeline](assets/branding/workflow-en.svg)

---

## Quickstart

Pick **one** setup method and open your game folder in your AI editor (**Claude Code, Antigravity, Cursor, Codex, or Windsurf**).

### Step 1 — Install GDA

**A · Claude Plugin Directory**
Install directly from the **[Claude Plugin Directory](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory)**, or run in Claude Code:
```sh
/plugin install gda --marketplace sebakine/2d-gamedev-architect-skill
```

**B · Rust CLI**
Download a prebuilt CLI archive from [GitHub Releases](https://github.com/sebakine/2d-gamedev-architect-skill/releases) and add its directory to PATH, or build from source on Windows/Linux/macOS with `cargo install --path . --locked`. Then open your game folder and run
```sh
gda install --host cursor --root .  # For Windsurf, replace cursor with windsurf
gda next .
```

<details>
<summary><b>More install options:</b> MCP Server (<code>gda mcp</code>), ZIP without terminal, or Python</summary>

* **Native MCP Server** (exposes 7 tools, 69 resources including 8 bundled templates & 29 prompts in v1.3.0 to Antigravity, Claude Code, Cursor or Codex):
  ```sh
  gda mcp config --host claude
  ```
* **Manual skills** — Extract `gda-skills-standalone.zip` directly into your host's skills folder (or copy the 13 folders inside `skills/` from a host plugin ZIP from [GitHub Releases](https://github.com/sebakine/2d-gamedev-architect-skill/releases)) so `gda/SKILL.md` sits directly inside:
  * Claude Code → `.claude/skills/` · Codex / Antigravity → `.agents/skills/` · Cursor → `.cursor/skills/` · Windsurf → `.windsurf/skills/`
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
gda analyze . --strict   # Cycles, God Objects, broken .tscn signals/resources, Unity GUIDs, heavy PNG/WAV
gda slop . --strict              # Detect engine AI-slop (Godot 3 legacy APIs, hot-loop Find/logs, Bevy panics)
gda graph . --mermaid            # Export script dependency graph as Mermaid
gda frames frames.csv 60 --json           # Verify p95 frame time fits 60 FPS
```

---

## What you can do with GDA

| Need | Command / Tool | What you get |
|---|---|---|
| Co-create from a rough idea | `/pitch` → `/plan` | 2–3 creative options, evidence-based engine choice & approved milestone plan |
| Craft real 2D/2.5D art & audio | `/art`, `/juice` | Anti-coder-art pipeline (normal maps, lighting, shaders, 48 kHz audio buses) |
| Design clean, testable code | `/arch` → `/prototype` | Decoupled SOLID components, FSM transitions & graybox mechanics proof |
| Never repeat resolved bugs | `docs/LESSONS.md`, `gda analyze --index` | Persistent failure memory + incremental dependency graph (`.gda-index.json`) |
| Cross-discipline Studio Gate | `/review`, `/qa`, `/review-loop`, `gda report --sarif` | `Tests ≠ Done`: automated checks + live rendered screenshot audit + SARIF |
| Track & lock decisions | `gda state set`, `gda mcp` | Atomic `docs/STATE.md` updates with per-key `--unlock` protection |

**Engine guides (5)** · Godot 4 · Unity · Phaser · KAPLAY · Bevy (Rust). `analyze` and `graph` parse `.rs` static `mod`/`use` graphs via `syn`, paired with Bevy `slop` rules.

**Built-in genre guides (12):** Platformer · Metroidvania · Roguelike · Top-Down RPG · Tower Defense · Bullet-Hell · Card Game · Farming Sim · Puzzle · Survival · Endless Runner · Visual Novel
**Built-in specialist roles (12):** Game Designer · Producer · Gameplay Engineer · Level Designer · Technical Artist · Narrative Designer · QA Engineer · Performance Engineer · Sound Designer · Shader & VFX Artist · Systems Designer · UI/UX Designer

---

## Playable Reference Showcase & Test Fixtures

- **[Aether Sanctum](showcase/godot-aether-sanctum/docs/GDD.md)** (`showcase/godot-aether-sanctum/`): Verified 4-chamber Godot 4.7 Forward+ 2D Metroidvania vertical slice with hand-painted sprites, Sobel normal maps (`CanvasTexture`), dynamic `PointLight2D` shadows, ACES HDR bloom, custom GLSL shaders, layered 48 kHz WAV buses, `5/5` headless tests, and `0` findings under `gda validate`, `gda analyze --strict` and `gda slop --strict`.
- The minimal [test fixtures](TESTING.md) under `examples/` exercise CLI diagnostics and are intentionally incomplete game projects.

---

## Add GDA to GitHub Actions

Add this step after checkout. Requires Cargo, Bash and Python 3. Runs `gda analyze` (with optional `slop`, `index`, and preserved SARIF output on failure).

```yaml
- uses: sebakine/2d-gamedev-architect-skill@v1.3.0
  with:
    root: .
    strict: true
    slop: true
```

See [Action reference](docs/action.md) for all inputs, caching and SARIF outputs.

---

## Quick FAQ

<details>
<summary><b>Will GDA make a good game for me automatically?</b></summary>
GDA guides design and testing. You judge how the game feels and decide which changes to accept.
</details>

<details>
<summary><b>Can I use GDA on a game I already started?</b></summary>
Yes. Run <code>gda doctor .</code> for a read-only check. Asking for <code>/bootstrap</code> can create missing documentation.
</details>

<details>
<summary><b>Does it burn through my AI token limit?</b></summary>
GDA saves context across real multi-session projects through three mechanisms: single-phase loading (~1,654 median tokens vs 11,690 for all 29 modules, ~86% smaller), the incremental <code>.gda-index.json</code> dependency graph so agents inspect only affected files, and <code>docs/LESSONS.md</code> failure memory to stop repeating bugs. See <a href="docs/evaluation.md">benchmarks &amp; limits</a>.
</details>

<details>
<summary><b>Do I need Rust or Python installed to use GDA?</b></summary>
The plugin works without either. The optional CLI has a Windows x64 binary in v1.2.0. Building from source requires Rust and Cargo.
</details>

<details>
<summary><b>Which AI editors work with GDA?</b></summary>
Claude Code, Antigravity, Cursor, Codex and Windsurf. See <a href="docs/compatibility.md">integration limits</a>.
</details>

---

## Documentation & Contribute

* [All 29 commands](docs/commands.md) · [CLI & MCP guide](docs/cli.md) · [Performance & frame pacing](docs/performance.md) · [Evaluation & benchmarks](docs/evaluation.md) · [Quality baseline](docs/quality.md) · [Troubleshooting](docs/troubleshooting.md)
* [Report an issue](https://github.com/sebakine/2d-gamedev-architect-skill/issues/new/choose) · [Contribution guide](CONTRIBUTING.md) · [MIT License](LICENSE)
