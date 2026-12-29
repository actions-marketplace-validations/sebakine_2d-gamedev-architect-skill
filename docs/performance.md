# Frame pacing with Rust

Build the optional GDA CLI from a repository checkout with stable Rust and Cargo. Cargo resolves the dependencies in Cargo.lock. Plugin skills work independently of the CLI.

```sh
cargo build --release --locked
cargo run --release --locked -- frames frames.csv 60
cargo run --release --locked -- frames frames.csv 60 --column cpu_ms --json
```

Export one column of elapsed milliseconds per rendered frame, or a multi-column CSV and select the target column with `--column NAME` (default `frame_ms`). Use a decimal point and one positive finite duration per row. UTF-8 BOM, RFC-4180 quoted fields (including escaped `""` and multiline quoted text in other columns) and custom single-column headers with `--column` are supported. A short synthetic input for checking the parser:

```csv
frame_ms
15.7
16.2
24.8
```

At 60 FPS the budget is 16.6667 ms. These three rows produce a nearest-rank p95 of 24.8 ms and exit code 1. Exit 0 means p95 fits the budget. Exit 2 indicates malformed arguments, invalid data or file access failure. The count over budget includes every late frame.

Capture at least 100 frames after warmup on the target device. Repeat the same route with the same build settings before and after a single change. Report p50, p95, p99 and late frame count together. This measures supplied frame times and cannot identify the cause of a spike on its own.
