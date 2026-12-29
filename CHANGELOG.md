# Changes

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
