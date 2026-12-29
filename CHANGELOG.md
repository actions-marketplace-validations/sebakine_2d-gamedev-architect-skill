# Changes

## 1.2.0

- **Deterministic GameDev AI-slop detector (`gda slop` & MCP tool `gda_slop`)**: Flags Godot 3 legacy APIs (`KinematicBody2D`, `yield()`, `move_and_slide(velocity)`, string `.connect()`), Unity mixed Input Systems and hot-loop `Find`/`FindObjectOfType`, hot-loop debug logging (`print`/`Debug.Log`/`console.log`/`println!`), frame-rate dependent motion without `delta`, Godot pixel-art blur traps, and Bevy `Query::single().unwrap()` panics.
- **Scene & dead-code precision (`gda analyze`)**: Detects broken Godot `.tscn` `[connection]` signal handlers missing from target `.gd` scripts and flags unreferenced orphan scripts.
- **Full 12-specialist AAA studio**: Added `sound-designer`, `shader-vfx-artist`, `systems-designer`, and `ui-ux-designer` (still loaded 1 per turn to preserve token budgets; `gda mcp` now serves 7 tools, 61 resources, and 29 prompts).
- **Bevy (Rust) engine + 2.5D / HD-2D depth**: Added `engines/bevy/GUIDE.md`, automatic `Cargo.toml` Bevy detection, `Engine=bevy` state parity, and `references/25d-depth.md`.
- **Security hardening**: Added prompt-injection data-only boundaries in `SKILL.md`, anti-hallucination rules in all 5 engine guides, symlink rejection in `gda state`, directory/file caps (`MAX_DEPTH=32`, `MAX_FILES=20,000`), and 1 MiB JSON-RPC line limits in `gda mcp`.
- **Ecosystem & visual onboarding**: Added clean `plugins/gda` subfolder for Claude Code Directory (7/7 checks passing), `gemini-extension.json`, Antigravity `plugin.json`, `.agents/plugins/marketplace.json` for Codex, redesigned bilingual READMEs, and an Impeccable/Hallmark-verified landing page.

## 1.1.0

- **Complete MCP server (`gda mcp`)**: Added 56 MCP Resources (`gda://skill`, `gda://routes`, `gda://state`, 29 phase modules, 4 engine guides, 12 genre guides, 8 specialist profiles), 4 URI templates, 29 native MCP Prompts (`prompts/list`, `prompts/get`) and `gda mcp config --host <claude|cursor|antigravity|codex|generic>`.
- **Dependency graph & live watch (`gda graph`, `gda watch`)**: Export local script graphs as Mermaid (`--mermaid`), Graphviz DOT (`--dot`) or JSON (`--json`), and continuously watch projects using `.gda-index.json`.
- **Reusable GitHub Action (`action.yml`)**: Composite Action for running `gda validate`, `gda analyze --index --strict` and optional SARIF report export in any 2D game repository.
- **Analyzer v2 & Unity parity**: Added `tsconfig.json` `baseUrl`/`paths` alias resolution, Unity `.unity`/`.prefab` GUID cross-checking against `Assets/**/*.meta`, uncompressed `.wav` audio budget checks (`max_audio_mib` in `.gdarc.json`), `examples/unity-tile-puzzle/`, and `tools/benchmark_agents.py`.

## 1.0.0

First stable release of GameDev Architect (GDA).

- **Static analyzer & project config (`src/architecture.rs`, `src/analyze.rs`)**: Added a comment- and string-aware lexer (handles `/* ... */`, `//`, `#`, string literals, word-boundary responsibility checks, multiline JS/TS imports), C# `namespace`/`using` cycle detection, Unity orphaned `.meta` detection, `.gdarc.json` per-project configuration (`max_lines`, `max_texture_mib`, `god_object_threshold`, `ignore_dirs`), and `.gda-index.json` (`schema: "gda-v1"`) with automatic legacy rebuild and buffered I/O.
- **CLI & CI/CD (`src/main.rs`, `src/state.rs`, `src/report.rs`)**: Added `gda state init|get|set` with atomic writes and `Locked` key enforcement, `gda analyze --strict` CI gate, `gda report --sarif` (SARIF v2.1.0) and clean Markdown tables, `gda frames --json --column` for multi-column CSV traces, per-subcommand `--help`, and `gda completions <bash|zsh|powershell>`.
- **Local MCP server (`src/mcp.rs`)**: Added `gda mcp` (JSON-RPC 2.0 over stdio) exposing `gda_next`, `gda_doctor`, `gda_read_state`, `gda_update_state`, `gda_analyze` and `gda_report`.
- **Schemas, parity tests, evals, examples & provenance**: Added `schemas/*.schema.json`, `tests/test_parity.py` (Rust↔Python parity), expanded `tests/evaluations/scenarios.md` (12 scenarios) + `tools/eval_suite.py`, reference projects under `examples/godot-battery-room/` and `examples/phaser-dash-arena/`, and SHA-256 checksums + GitHub build provenance attestation in `.github/workflows/release.yml`.
- **Security & dependency audit**: Added `tools/check_advisories.py` (OSV query for `Cargo.lock`, 11 locked crates, 0 advisories).
- **Upgrade & real-project verification**: Added `tools/check_upgrade.py` (verified `v1.0.0-rc.9` → `1.0.0` across all 6 hosts with backup/restore) and `tools/check_projects.py` (read-only Godot/Unity checks), plus local Godot `4.7.2.stable` headless verification.
- **Plugin & marketplace readiness**: Validated `gda-plugin-claude.zip` with `claude plugin validate` (all 9 skills passing) and updated compatibility, quality and bilingual documentation.

## 1.0.0-rc.9

Adds reproducible CLI evaluations, context accounting, paired scan timings and local agent trace checks. Discovery now requires negative tests for gated actions and holds ambiguous win conditions for confirmation.

## 1.0.0-rc.8

Adds six review and maintenance routes, a shared evidence format, and Rust consolidation with severity ordering, revision checks and machine-readable output.

## 1.0.0-rc.7

Local plugin previews for four hosts, eight selectable specialist skills and a read-only Rust phase recommender. Existing directory installations retain their original name.

## 1.0.0-rc.6

Adds local dependency cycle detection, responsibility markers, PNG memory estimates, explicit design references, Markdown reports and opt-in incremental script indexing.

## 1.0.0-rc.5

Native offline skill installation, reversible updates and removal, host discovery and project inventory. CI builds platform archives with license notices.

## 1.0.0-rc.4

Rust CLI with read-only engine detection, state validation, JSON diagnostics and embedded routes. Frame pacing remains available. Python still handles installation and initialization.

## 1.0.0-rc.3

Adds Claude Code and Codex installation targets, shared-directory checks, evidence-based design review, static bilingual pages and machine-readable discovery metadata. Keeps all three CI platforms.

## 1.0.0-rc.2

New GDA identity and bilingual setup instructions. Retires prototype games and adds a dependency-free Rust CLI for frame pacing. The portable ZIP keeps Python setup tools separate from the optional Rust build.

## 1.0.0-rc.1

Introduces GDA branding, 23 routes, eight roles, four engine guides, twelve genre guides, a slim installer, state checks, project diagnostics, two browser games, one Godot room and a Unity scene recipe. Adds bilingual web navigation and CI. Existing games should preserve their state and add Framework=undecided if absent.

## Initial snapshot

Nine design and production phases, a Python initializer and bilingual guides.
