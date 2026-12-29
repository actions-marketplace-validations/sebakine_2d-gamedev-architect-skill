# Testing

Run from the repository root with Python 3.10+.

```sh
python -m pip install PyYAML tiktoken
python scripts/validate_skill.py
python scripts/measure_tokens.py
python -m unittest discover -s tests
python scripts/build_site.py
npm install --no-save --package-lock=false playwright
node tests/e2e/browser.cjs
cargo test --locked
cargo build --release --locked
```

Browser checks require Chrome and Node. Verify filtering, mobile width, logo loading and the absence of retired game links. Run [behavior evaluations](tests/evaluations/scenarios.md) separately. Use the [frame trace guide](docs/performance.md) for the Rust CLI.

## Quality evidence

Run `python tools/evaluate.py` after the release build. See [measurement design and limitations](docs/quality.md). Session replays are part of unittest discovery. The harness uses temporary game roots and writes the report under dist/.
