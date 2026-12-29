# Testing

Run from the repository root with Python 3.10+.

```sh
python -m pip install PyYAML tiktoken
python tools/quality.py
npm install --no-save --package-lock=false playwright
node tests/e2e/browser.cjs
```

The same `tools/quality.py` entry point runs on all three Quality CI runners. Use stable Rust with `rustfmt` and `clippy`. The suite builds the CLI, packages the local distribution candidate (`dist/candidate/` with `SHA256SUMS.txt` and `candidate-manifest.json`), runs Rust and Python tests (parity, state/MCP/Action contracts, analyzer/slop corpus, and isolated archive extraction smoke tests), checks ZIP contents and frozen directory metadata, exercises six install destinations in temporary game folders and writes individual logs plus `dist/quality/summary.json`. Cross-version upgrade testing requires a trusted older binary and `tools/check_upgrade.py`.

## Playable Showcase & Diagnostic Fixtures

- **`showcase/godot-aether-sanctum/`**: Full Godot `4.7.2` Forward+ Metroidvania reference slice. With Godot 4 installed, run:
  ```sh
  godot_console --headless --path showcase/godot-aether-sanctum --script res://tests/run_tests.gd
  gda validate showcase/godot-aether-sanctum
  gda analyze showcase/godot-aether-sanctum --strict
  gda slop showcase/godot-aether-sanctum --strict
  ```
- **`examples/`**: Intentionally minimal CLI diagnostic fixtures exercising Godot scene paths, Phaser TypeScript imports and Unity GUIDs. They do not demonstrate playable loops; run the CLI from each fixture root.

Browser checks require Chrome and Node (`node tests/e2e/browser.cjs`). Run [behavior evaluations](tests/evaluations/scenarios.md) separately and see [frame pacing guide](docs/performance.md) for `gda frames`.

## Quality evidence

Run `python tools/evaluate.py` after the release build to regenerate `dist/evaluation.json`. See [benchmarks and evaluation](docs/evaluation.md) and [measurement limits](docs/quality.md). Session replays run under `unittest` discovery.
