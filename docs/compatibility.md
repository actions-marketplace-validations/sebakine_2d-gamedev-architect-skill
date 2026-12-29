# Compatibility

| Target | Evidence |
|---|---|
| Rust CLI (`1.0.0`) | `cargo test --locked`, 44/44 routing cases, 5/5 safety checks, 0/11 OSV advisories |
| Cross-version upgrade | `tools/check_upgrade.py` (`v1.0.0-rc.9` → `1.0.0`) passed on all 6 host targets |
| Python installer | Unit tests across all 6 host targets and token budget checks |
| Godot 4 | Verified with Godot `4.7.2.stable` headless boot + `doctor`, `next`, `analyze --index` |
| Unity | Verified read-only via `tools/check_projects.py` (Unity Editor runtime not executed locally) |
| Web (Phaser / KAPLAY) | Verified via CLI markers, fixtures and unit tests (Playwright E2E requires local install) |
| Claude Code plugin | `claude plugin validate` passed for all 9 skills (`gda:gda` + 8 specialists) |
| Codex / Antigravity / Cursor | Local ZIP plugin manifests packaged; native CLI validators depend on host availability |
| Mobile | Guidance only; physical device tests pending |

Claude Code, Codex, Cursor, Windsurf and Antigravity use directory adapters or local plugin packages. Automatic discovery and independent role execution depend on the host. GDA provides one skill with 29 internal routes. See [installation and invocation](installation.md) and [plugins](plugins.md).
