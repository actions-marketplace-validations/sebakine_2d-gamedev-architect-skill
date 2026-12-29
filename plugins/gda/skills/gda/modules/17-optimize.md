# /optimize

Role: performance-engineer. Use agents/performance-engineer.md for the review criteria.

Profile the same scene on target hardware after warmup. Record p50/p95 frame time, draw calls, allocations and memory. Isolate CPU or GPU cost using controlled toggles. Change one bottleneck, repeat and revert regressions. Save docs/PERF.md.

Report evidence and remaining risk. Keep unresolved work in Blocker and set Next to a testable action.

Capture at least 100 steady-state frame durations in milliseconds (one positive duration per line, optional `frame_ms` header). Sort the durations and compute p95 using rank `ceil(0.95 * count)` starting at one against the target FPS budget. Report p95, p99 and over-budget frame count even on a pass.
