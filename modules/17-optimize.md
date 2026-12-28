# /optimize

Role: performance-engineer. Use agents/performance-engineer.md for the review criteria.

Profile the same scene on target hardware after warmup. Record p50/p95 frame time, draw calls, allocations and memory. Isolate CPU or GPU cost using controlled toggles. Change one bottleneck, repeat and revert regressions. Save docs/PERF.md.

Report evidence and remaining risk. Keep unresolved work in Blocker and set Next to a testable action.

When a GDA source checkout and Cargo are available, run `cargo run --release --locked -- frames frames.csv 60` there with the actual trace path and target FPS. One positive millisecond duration per line, optional frame_ms header. Capture at least 100 steady-state frames. Exit 1 signals a p95 budget miss, 2 invalid input. Without Cargo, sort the durations and use rank ceil(0.95 × count) starting at one. Report p99 and over-budget count even on a pass.
