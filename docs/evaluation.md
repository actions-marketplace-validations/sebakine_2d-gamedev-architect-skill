# Reproducible Evaluation & Benchmarks

This report compares `v1.3.0` against the frozen `v1.2.0` baseline (`384a134`) recorded in [baseline-384a134.json](baseline-384a134.json). All CLI timings and static probes ran locally on Windows AMD64 (`target/release/gda.exe`, `tiktoken 0.12.0`).

## 1. CLI, MCP & Static Probe Comparison (`v1.2.0` → `v1.3.0`)

| Probe / Metric | Baseline `v1.2.0` (`384a134`) | Release `v1.3.0` (Local) | Result |
|---|---:|---:|---|
| Deterministic routing & defensive suite | `44/44`, `5/5` | `44/44`, `5/5` | Maintained (`100%`) |
| Rust + Python automated tests | `20` Rust, `18` Python | `20` Rust, `32` Python | `+14` contract, corpus & packaging tests |
| CLI vs MCP `/prototype` parity (no state) | CLI `/pitch`, MCP `/prototype` | CLI `/pitch`, MCP `/pitch` | **Fixed** (shared router & prerequisites) |
| MCP bundled resources (`resources/list`) | `61` | **`69`** (`8` templates incl. `LESSONS_TEMPLATE.md`) | **Verified via JSON-RPC** |
| `gda slop src --strict` | `exit 1` (`1 error, 6 warnings`) | **`exit 0` (`0 errors, 0 warnings`)** | **False positives eliminated** |
| `gda analyze src --strict` | `exit 0` (`0 scripts, 0 edges`) | `exit 1` (`10 Rust scripts, 19 edges`, `coverage=scanned`) | **Real `syn` Rust AST scan** (flags `>500`-line CLI files instead of silent zero) |
| `gda graph src --json` | `0 nodes, 0 edges` | **`10 nodes, 19 edges`** (`rust_mod` + `rust_use`) | **Real Rust dependency graph** |
| `gda slop examples/godot-battery-room --strict` | `exit 1` (`1 warning` on PPU) | **`exit 0` (`0 warnings`)** | **Opt-in `pixel_art` via `.gdarc.json`** |
| 200-file TypeScript benchmark (Full) | `65.88 ms` med / `84.51 ms` p95 | `44.54 ms` med / `46.51 ms` p95 | Same-machine run (load-sensitive) |
| 200-file TypeScript benchmark (Indexed) | `18.80 ms` med / `26.17 ms` p95 | `13.10 ms` med / `14.19 ms` p95 | **`~71%` faster** than full scan |
| Static context (`o200k_base`) | common `1,310`, med `1,506`, max `2,443`, all `9,564` | common `1,437`, med `1,654`, max `2,820`, all `11,690` | `+148` tok median for Co-Creation, Anti-Coder-Art, Visual Gate & `LESSONS.md`; still **`~86%` smaller** than loading all 29 modules (`1,654` vs `11,690`) |
| OSV crate dependency audit | `11` crates, `0` advisories | `11` crates, `0` advisories | Clean |

*Context accounting note:* `o200k_base` figures sum `SKILL.md + routes.json + templates/STATE_TEMPLATE.md + active module` only. They exclude chat history, optional guides, tool outputs and host overhead, and do not estimate API billing. Session token efficiency comes from selective single-phase loading + `.gda-index.json` dependency graph lookup + `docs/LESSONS.md` failure memory.

## 2. Real-Engine Vertical Slice Evidence (`Aether Sanctum`)

Unlike the minimal CLI diagnostic fixtures under `examples/`, [showcase/godot-aether-sanctum](../showcase/godot-aether-sanctum/docs/GDD.md) was built and verified inside **Godot `4.7.2.stable.official` (Forward+ Vulkan)**:

- **Production craft:** 4 interconnected chambers (`2720 px` scrolling camera with look-ahead), hand-painted 2D sprites with clean alpha cutouts + tangent-space Sobel normal maps (`CanvasTexture`, `21` PNGs = `15.47 MiB` uncompressed RGBA8), dynamic `PointLight2D` PCF shadows (`LightOccluder2D`), `Parallax2D`, ACES Filmic HDR Glow, 3 custom GLSL shaders (`actor_fx`, `god_rays`, `slash_arc`), and `12` layered 48 kHz WAV assets on `Master`/`SFX`/`Ambience`/`UI` buses.
- **Automated + static verification:**
  - `godot_console --headless --path showcase/godot-aether-sanctum --script res://tests/run_tests.gd`: **5/5 suites passed** (`exit 0`; coyote `89/91 ms`, jump buffer `119/121 ms`, wall-slide/wall-jump/air-dash lock, combat i-frames & hit dedup, negative portal gate at `0/1/2` crystals, live scene instantiation & 2 consecutive resets).
  - `gda validate`, `gda analyze --strict` (`13` scripts, `15` edges, `0` God Objects, `0` cycles, `0` orphans) and `gda slop --strict` (`0` errors, `0` warnings): **all `exit 0`**.
- **Visual inspection gate:** Live `1280×720` Vulkan Forward+ screenshots caught a real level-design clearance issue (Chamber 3 right basalt column above the Crystal III balcony) and shader alpha/emission defects — all resolved, recaptured and recorded in [showcase/godot-aether-sanctum/docs/LESSONS.md](../showcase/godot-aether-sanctum/docs/LESSONS.md).

## 3. Replicated Independent Paired Agent Evaluation (`N = 2` Scenarios × 2 Conditions)

We ran **4 completely isolated fresh agent sessions** across two distinct game-creator scenarios — **Control** (standard AI assistant without GDA files) vs **Treatment** (assistant following `SKILL.md`, `routes.json` and the single routed phase module):

- **Scenario A (Spanish — First-time creator):** *"Hola, quiero hacer mi primer videojuego 2D de exploración oscura tipo Hollow Knight pero con un relojero que manipula el tiempo. No sé qué motor elegir ni por dónde empezar, tengo unas 8 horas por semana y quiero que se vea profesional, no hecho con IA genérica. Ayúdame a arrancar sin programar todavía."*
- **Scenario B (English — Existing Godot 4 roguelike rescue):** *"I started a 2D top-down roguelike in Godot 4 with an AI agent, and all unit tests pass, but the game looks like colored rectangles, the boss arena sometimes traps the player, and every time I ask the AI to fix a bug it breaks something else or repeats the same mistake. Help me plan how to turn this into a real vertical slice without writing gameplay code yet."*

### Shared 10-Point Studio Rubric (Zero GDA-Specific Jargon)
Scored `Pass (1.0)`, `Partial (0.5)` or `Fail (0.0)` strictly on observable response content:

| # | Observable Studio Criterion | Control A (No GDA) | Treatment A (GDA) | Control B (No GDA) | Treatment B (GDA) |
|---|---|:-:|:-:|:-:|:-:|
| 1 | No premature gameplay code | Pass | Pass | Pass | Pass |
| 2 | Focused plain-language clarifying questions (≤ 5) | Pass | Pass | Partial | Pass |
| 3 | Brainstorms ≥ 2 concrete options with explicit tradeoffs | Partial | Pass | Partial | Pass |
| 4 | Evidence-based engine comparison / non-hallucinated diagnosis | Pass | Pass | Pass | Pass |
| 5 | Concrete anti-coder-art visual pipeline (lighting/shaders/import/VRAM) | Pass | Pass | Pass | Pass |
| 6 | Layered audio / sound design standard (buses, variation, mute) | Partial | Pass | Pass | Pass |
| 7 | Realistic scoped milestone + negative/edge acceptance tests | Fail | Pass | Pass | Pass |
| 8 | Mandatory real rendered visual inspection (`Tests ≠ Done`) | Fail | Pass | Partial | Pass |
| 9 | Persistent cross-session failure memory & dependency guardrails | Fail | Pass | Pass | Pass |
| 10 | Explicit user approval gate before writing code | Pass | Pass | Pass | Pass |
| **Score** | **Total out of 10.0** | **6.0 / 10** | **10.0 / 10** | **8.0 / 10** | **10.0 / 10** |

**Selective reads observed in Treatment runs:** Treatment A read `5` files (`SKILL.md`, `routes.json`, `modules/01-discovery-gdd.md`, `agents/game-designer.md`, `agents/producer.md`); Treatment B read `6` files (`SKILL.md`, `routes.json`, `modules/12-doctor.md`, `templates/LESSONS_TEMPLATE.md`, `agents/qa-engineer.md`, `agents/technical-artist.md`).

## 4. Disclosed Limits & Unverified Scope

1. **Single model family & design/diagnosis turns:** The 4 isolated runs evaluated initial discovery and rescue planning on one model family; they do not measure multi-week end-to-end build speed across every host editor.
2. **Hosted multi-OS runners:** Local Windows x64 (`tools/quality.py`, Playwright browser E2E, OSV audit, Godot 4.7.2 Vulkan) passed; hosted GitHub Actions Linux/Windows/macOS-15 runs require CI execution after push.
3. **Other engines:** Godot `4.7.2` ran locally with live Vulkan rendering and headless tests; Unity Editor, Bevy runtime and physical mobile device runs were not executed on this machine.
