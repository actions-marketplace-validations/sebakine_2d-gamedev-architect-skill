# optimization

Measure before optimizing, isolate one variable at a time and keep a rollback threshold.

- **Frame budgets & percentiles:** At 60 FPS the total budget is `16.67 ms` (`33.33 ms` at 30 FPS). Capture at least 100 steady-state frames after warmup on the weakest target and track p50, p95, p99 and late-frame counts against the target budget.
- **CPU vs GPU isolation:** Toggle rendering-heavy effects (lighting, post-processing, particles, shadows) in a matched trace to separate GPU fill/overdraw bottlenecks from CPU simulation or GC/allocation spikes.
- **High-leverage fixes:** Pre-allocate fixed object pools for bullets, particles and VFX; pack sprites into atlases to cut draw calls; cap transparent full-screen overdraw; eliminate per-frame logging, scene-tree lookups (`Find`) and string allocations inside update loops.
- **Asset budgets:** Audit uncompressed RGBA8 texture residency (`width * height * 4`) and uncompressed WAV sizes against target device RAM; re-measure identical scenes before keeping any optimization.
