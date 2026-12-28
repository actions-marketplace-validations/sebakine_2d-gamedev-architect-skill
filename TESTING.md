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
godot --headless --path examples/godot-platformer --quit-after 5
```

Browser checks require Chrome, Node and access to jsDelivr. They check page loads, filter behavior, rendered canvas and errors. Verify wins and losses manually. For Unity follow [the scene recipe](examples/unity-topdown/README.md). Run [behavior evaluations](tests/evaluations/scenarios.md) separately. Never count an unavailable engine as passing.
