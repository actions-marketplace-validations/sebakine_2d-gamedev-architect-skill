# Compatibility

## Published distribution

The [1.3.0 release](https://github.com/sebakine/2d-gamedev-architect-skill/releases/tag/v1.3.0) includes three x86-64 CLI archives (Windows, Linux, Intel macOS), four host plugins, one standalone skills archive and SHA256SUMS.txt. See the [installation guide](installation.md) and [packaging notes](../packaging/README.md) for channels and limitations.

The [CLI](cli.md) supports Rust/Bevy static analysis, state-aware prompt routing and MCP with 7 tools / 69 resources in v1.3.0 (8 tools including `gda_assets`, 70 resources including `boomer-shooter-25d`, and 29 prompts in development builds). The Directory channel has its own approval process. The protected submission at `96bbd5b` is 1.3.5. Its presence here does not establish approval or availability.

## Unreleased changes

The working tree retains the published Cargo version. Private candidates use a separate staging directory with a prerelease version and a source fingerprint. The optional bilingual intent selector, PNG audit and consolidated packaging require a development or candidate build. Hosted workflow verification and interactive activation in each editor remain separate from local checks.

## Historical evidence for 1.0.0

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
