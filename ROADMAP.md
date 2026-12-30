# Roadmap

## Shipped (`v1.3.0`)
- 29 single-phase routes, 12 specialist studio roles, 5 engine guides (Godot 4, Unity, Phaser, KAPLAY, Bevy/Rust), and 12 genre guides.
- Persistent `docs/STATE.md` (`<= 30` lines, per-key `Locked` protection) and `docs/LESSONS.md` failure memory.
- Native Rust CLI (`doctor`, `validate`, `next`, `state`, `analyze`, `slop`, `graph`, `watch`, `report`, `frames`, `install/update/uninstall`, `mcp`) with prebuilt x86-64 archives for Windows, Linux, and Intel macOS + `SHA256SUMS.txt`.
- Reference Godot 4.7.2 vertical slice (`showcase/godot-aether-sanctum`) with 5 headless verification suites.
- Official Claude Plugin Directory listing (independent review track).

## Ready on development branch (`feat/1.5.0`, pending release approval)
- Second playable reference showcase: **SOLARIS BREACH** (`showcase/bevy-solaris-breach`) — 2.5D DOOM-style boomer shooter in **Bevy 0.17.3 (Rust)** with HDR Bloom, dynamic lighting, zero-halo 2D billboards, 48 kHz audio, 5/5 `MinimalPlugins` + domain tests, and zero findings across strict `validate`/`analyze`/`slop`/`assets`/`audio`.
- Context & workflow optimization (`SKILL.md` `-27.3%`, static common context `1,172` tokens, `default to chat` with `0` unsolicited docs on diagnosis/fixes, single-module enforcement, ADR-backed design prose, and double-click `file://` beginner web craft) validated across controlled 3-way & blind evaluations (`docs/evaluation.md`).
- Dedicated weekly/PR **Security Audit** workflow (`.github/workflows/security.yml`) running OSV dependency checks and zero-`unsafe`/zero-shell-spawn enforcement.
- Deterministic read-only PNG auditor (`gda assets` + MCP tool `gda_assets`, SARIF 2.1.0, opt-in fake-transparency/alpha-halo/palette heuristics), zero-dependency WAV audio auditor (`gda audio` with `NaN`/`Inf` rejection), minimal-default native Rust scaffolder (`gda init --engine ... [--layered]`), 12 deterministic `gda slop` rules (including vanilla HTML5 `requestAnimationFrame` loops & `web-hot-loop-alloc`), HTML `<script src>` awareness in `gda analyze`, 13th genre (`boomer-shooter-25d`, `70` MCP resources), and deepened `references/*.md`.
- Bilingual natural-language phase router (`gda next [ROOT] --intent` and MCP `gda_next.intent`) with Spanish diacritic normalization, `docs/VERSION-SUPPORT.md`, everyday-language `/art` translator, and SteamPipe / itch.io `/release` checklists.
- Hybrid licensing (**Apache-2.0** + `NOTICE` for Core; `showcase/LICENSE-SHOWCASE.md` non-commercial showcase terms), security hardening, zero-leak Godot headless teardown, and reproducible A/B benchmark harness (`tools/ab_benchmark.py`).

## Next milestones
- Publish verified multi-OS release once the Claude Directory manual review concludes.
- Add runtime execution verification in **Unity Editor** and activate **OpenSSF Scorecard** on `main`.
- Validate mobile export and frame-pacing workflows on physical Android/iOS hardware.
- Expand independent multi-host behavioral evaluations across Claude Code, Codex, Antigravity, and Cursor.
