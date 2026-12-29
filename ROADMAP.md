# Roadmap

## Shipped (`v1.3.0`)
- 29 single-phase routes, 12 specialist studio roles, 5 engine guides (Godot 4, Unity, Phaser, KAPLAY, Bevy/Rust), and 12 genre guides.
- Persistent `docs/STATE.md` (`<= 30` lines, per-key `Locked` protection) and `docs/LESSONS.md` failure memory.
- Native Rust CLI (`doctor`, `validate`, `next`, `state`, `analyze`, `slop`, `graph`, `watch`, `report`, `frames`, `install/update/uninstall`, `mcp`) with prebuilt x86-64 archives for Windows, Linux, and Intel macOS + `SHA256SUMS.txt`.
- Reference Godot 4.7.2 vertical slice (`showcase/godot-aether-sanctum`) with 5 headless verification suites.
- Official Claude Plugin Directory listing (independent review track).

## Ready on development branch (next release)
- Deterministic read-only PNG auditor (`gda assets` + MCP tool `gda_assets`, SARIF 2.1.0, and opt-in fake-transparency, alpha-halo, and pixel-art palette heuristics).
- Bilingual natural-language phase router (`gda next [ROOT] --intent` and MCP `gda_next.intent`) with Spanish diacritic normalization and 120 bilingual evaluation cases.
- Engine version support matrix (`docs/VERSION-SUPPORT.md`), everyday-language `/art` translator, and SteamPipe / itch.io `/release` checklists.
- Core license migration to **Apache-2.0** with `NOTICE`, security hardening (`report` bounds/SARIF URI encoding, bounded MCP stdio reader, OneDrive-safe Windows asset traversal, non-UTF-8 tolerance), and clean zero-leak Godot headless teardown.

## Next milestones
- Publish verified multi-OS release once the Claude Directory manual review concludes.
- Add a playable reference slice for **Bevy (Rust)** and runtime execution verification in **Unity Editor**.
- Validate mobile export and frame-pacing workflows on physical Android/iOS hardware.
- Expand independent multi-host behavioral evaluations across Claude Code, Codex, Antigravity, and Cursor.
