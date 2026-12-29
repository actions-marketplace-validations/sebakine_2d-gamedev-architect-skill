# RC9 quality report

This snapshot covers the CLI and one design task. [Raw local results](rc9-windows.json) include every case and timing. GitHub Actions publishes a separate evaluation artifact per OS. Run `cargo build --release --locked` and `python tools/evaluate.py` from the checkout with tiktoken installed to reproduce the experiment in dist/evaluation.json.

## What passed locally

- 44/44 routing cases. These include 28 explicit routes with prerequisites met, resume, cold starts, conflicting engine evidence and design gates. This measures deterministic CLI behavior, not natural-language intent accuracy.
- 5/5 defensive checks. Unknown routes and missing reports were rejected. Install, update and uninstall preserved a foreign folder. This is limited regression coverage, not a security certification.
- Context sizes use o200k_base, adding file counts separately for the router, routes.json and state template plus each module. Median single-phase cost across 29 routes was 1,487 tokens. The largest phase was 2,424. Loading every module would take 9,545. The median is about 84% smaller than that deliberately exhaustive baseline. Optional references, prompts, responses, host overhead and tool reads are excluded. These numbers do not measure API usage or savings against an unassisted session.

## CLI benchmark

Windows x64, release build. The fixture contains 200 TypeScript files with 100 lines each, forming a cycle. After a warmup per mode, 20 runs per mode alternate execution order. Times include process launch, scanning, JSON output and parsing. The index is warm and written on each indexed run. Results must match except for the reuse counter.

| Mode | Median | p95 |
|---|---:|---:|
| Full scan | 61.77 ms | 74.04 ms |
| Indexed | 59.92 ms | 65.66 ms |

The small median difference is sensitive to machine load. No speed guarantee or timing threshold is implied. File contents are synthetic. Other systems should compare their own paired runs.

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

## Stable release decision

Hold until repeated host trials, real Unity and device checks, and upgrade testing cover supported targets. Unsigned preview binaries and schema validation alone are insufficient evidence of marketplace compatibility.
