# Frame pacing with Rust

Build the optional GDA CLI from a repository checkout with stable Rust and Cargo. Cargo resolves the dependencies in Cargo.lock. The compact skill ZIP works independently.

```sh
cargo build --release --locked
cargo run --release --locked -- frames frames.csv 60
```

Export a single column of elapsed milliseconds per rendered frame. Use a decimal point, one duration per line and an optional header. A short synthetic input for checking the parser:

```csv
frame_ms
15.7
16.2
24.8
```

At 60 FPS the budget is 16.6667 ms. These three rows produce a nearest-rank p95 of 24.8 ms and exit code 1. Exit 0 means p95 fits the budget. Exit 2 indicates malformed arguments, invalid data or file access failure. The count over budget includes every late frame.

Capture at least 100 frames after warmup on the target device. Repeat the same route with the same build settings before and after a single change. Report p50, p95, p99 and late frame count together. This measures supplied frame times and cannot identify the cause of a spike on its own.
