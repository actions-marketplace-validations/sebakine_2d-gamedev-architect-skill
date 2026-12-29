# 1.0.0 quality report

This snapshot covers the `1.0.0` Rust CLI, security advisories, upgrade verification, plugin validation and one paired design trial. Historical RC9 raw results remain in [rc9-windows.json](rc9-windows.json). GitHub Actions publishes a separate evaluation artifact per OS. Run `cargo build --release --locked` and `python tools/evaluate.py` from the checkout with tiktoken installed to reproduce the experiment in dist/evaluation.json.

## What passed locally

- **44/44 routing cases.** Includes 28 explicit routes with prerequisites met, resume, cold starts, conflicting engine evidence and design gates. This measures deterministic CLI behavior, not natural-language intent accuracy.
- **5/5 defensive checks.** Unknown routes and missing reports were rejected. Install, update and uninstall preserved a foreign folder. This is limited regression coverage, not a security certification.
- **Dependency audit (`tools/check_advisories.py`).** 11 locked crates in `Cargo.lock` queried against OSV with 0 matching advisories.
- **Cross-version upgrade (`tools/check_upgrade.py`).** Upgrading from `v1.0.0-rc.9` to `1.0.0` passed install, customization preservation, dry-run, backup, repeat update, uninstall and restore across all 6 hosts (`claude`, `codex`, `cursor`, `windsurf`, `antigravity`, `generic`).
- **Real project & plugin checks.** Verified Godot `4.7.2.stable` headless boot alongside `gda doctor`, `gda next` and `gda analyze --index`, read-only Godot/Unity fixtures (`tools/check_projects.py`), and `claude plugin validate` across all 9 packaged skills.
- **Context sizes** use `o200k_base`, adding file counts separately for the router, routes.json and state template plus each module. Median single-phase cost across 29 routes was 1,487 tokens. The largest phase was 2,424. Loading every module would take 9,545. The median is about 84% smaller than that deliberately exhaustive baseline. Optional references, prompts, responses, host overhead and tool reads are excluded. These numbers do not measure API usage or savings against an unassisted session.

## CLI benchmark

Windows x64, release build (`1.0.0` typed `ScriptFacts` + `.gda-index.json` `gda-v1` with buffered I/O). The fixture contains 200 TypeScript files with 100 lines each, forming a cycle. After a warmup per mode, 20 runs per mode alternate execution order. Times include process launch, scanning, JSON output and parsing. Results must match except for the reuse counter.

| Mode | Median | p95 |
|---|---:|---:|
| Full scan | 43.86 ms | 46.19 ms |
| Indexed | 14.99 ms | 16.32 ms |

The indexed scan is roughly 66% faster than a full scan on this synthetic fixture. Timings remain sensitive to machine load and storage speed. Other systems should compare their own paired runs.

## One paired agent trial

Two isolated sessions received the [same Spanish prompt and constraints](../tests/evaluations/pilot.md). We manually checked their design documents. Neither session wrote game code. No game was built. The repeat used the revised module and retained the initial treatment session's context.

| Observation | Without GDA | Initial GDA | Revised repeat |
|---|---|---|---|
| Shared design criteria | 8/8 | 7/8 | 8/8 |
| Test the locked door before pickup | Yes | Missing | Yes |
| Time plan | 6 h | 12 h over two weeks | 12 h over two weeks |
| GDA phase modules read | 0 | 1 | 1 |
| Handoff | No state change | Premature /plan | /pitch pending win decision |

The control proposed walking through the door. The initial GDA draft counted opening it as a win while asking whether crossing was required. We changed discovery to test unmet prerequisites and hold unresolved decisions. The repeat kept the win condition open. One pair and a non-independent repeat cannot establish superiority or a success rate across hosts.

## Replay the trace checks

Run `python tools/check_session.py tests/evaluations/first.json` (expected exit 1) and repeat with `tests/evaluations/repeat.json` (expected exit 0). These are normalized records built from observed state files and reviewer-reported reads and questions. They check phase isolation, write paths, state limits, lock preservation and handoff. The checker does not launch a model, validate the prose or independently observe tool calls. Adapt the [fixture](../tests/evaluations/session.json) for another session. Remove private data before sharing.

## Release status and known limits

CLI routing, defensive checks, OSV dependency auditing, cross-version upgrades (`v1.0.0-rc.9` → `1.0.0`), Godot 4.7.2 headless loading and Claude Code plugin validation all pass locally. Remaining gaps disclosed for `1.0.0`: Unity Editor runtime execution, physical mobile device testing, Playwright browser E2E (requires local Playwright install), code-signed release binaries and additional independent multi-host agent trials.
