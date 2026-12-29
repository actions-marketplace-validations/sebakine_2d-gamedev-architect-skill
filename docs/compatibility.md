# Compatibility

## Development candidate (`dist/candidate/`, tentative `v1.3.0`)

This working tree produces a **private, local distribution candidate** under `dist/candidate/` via `python tools/quality.py` (or `python tools/package_candidate.py`). The CLI crate stays at `1.2.0` until an explicit release bump is approved; `1.3.0` is the tentative next minor version because the Phase 1A/1B additions are backward-compatible with existing `docs/STATE.md` and v1 JSON contracts.

- **Verified locally on this workstation:** Windows x64 CLI archive (`gda-x86_64-pc-windows-msvc.zip` extracted and executed in an isolated workspace with zero repo access), four deterministic host plugin ZIPs (`claude`, `codex`, `cursor`, `antigravity`), a root-level standalone skills archive (`gda-skills-standalone.zip` extracted directly into all six host skill folders including Windsurf `.windsurf/skills/`), `SHA256SUMS.txt` verification, `claude plugin validate` on the extracted Claude plugin ZIP, and `tests/test_phase2.py` smoke checks.
- **Pending hosted CI or external verification (do not promise as supported yet):** Linux x64 (`ubuntu-latest`) and macOS ARM64 (`macos-15`) candidate binaries via `.github/workflows/release.yml`, real Scoop/Homebrew live installs (moved to explicit `.tmpl` templates under `packaging/`), interactive host UI sessions, and any future Claude Directory update.
- **State, MCP and analyzer contracts in this build:** [State writes, prompts, Rust/Bevy `syn` parsing, `.gdarc.json` slop controls, RFC-4180 `frames` CSV and SARIF filtering](cli.md) are active locally; 7 read-only templates bring MCP resources to 68. See [local action changes](action.md) before migrating workflows.

## Published CLI and plugin ZIPs 1.2.0

The [published 1.2.0 release](https://github.com/sebakine/2d-gamedev-architect-skill/releases/tag/v1.2.0) provides a Windows x64 executable and four plugin ZIPs with one router and 12 specialists each (no standalone skills ZIP, Linux/macOS binary or public `SHA256SUMS.txt` yet). Other systems currently require a source build (`cargo install --path . --locked`). Scoop and Homebrew are **not** published channels; see [packaging/README.md](../packaging/README.md) and the [installation guide](installation.md).

In the published 1.2.0 binary, Bevy supports project detection, state validation, guidance and basic slop checks while Rust files are excluded from architecture analysis and graphs; MCP templates and unified `prompts/get` routing are in the local development build only.

The Claude Directory package **1.2.3** (`plugins/gda/`, frozen at baseline `384a134`) has its own manifest and curated offline Markdown content. A CLI version does not establish the directory version.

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
