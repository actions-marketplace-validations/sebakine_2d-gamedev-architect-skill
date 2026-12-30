"""Run the same checks on a workstation and on hosted runners."""
import json
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LOG = ROOT / "dist/quality"
STEPS = [
    ("skill", "python scripts/validate_skill.py"),
    ("tokens", "python scripts/measure_tokens.py"),
    ("site", "python scripts/build_site.py"),
    ("plugins", "python tools/package_plugins.py"),
    ("format", "cargo fmt --check"),
    ("clippy", "cargo clippy --locked --all-targets -- -D warnings"),
    ("rust-tests", "cargo test --locked"),
    # Build and package local candidate before Python tests so parity and archive smoke tests run against it.
    ("build", "cargo build --release --locked"),
    ("archive", "python scripts/package_cli.py"),
    ("candidate", "python tools/package_candidate.py"),
    ("python-tests", "python -m unittest discover -s tests -v"),
    ("contracts", "python tools/check_phase0.py"),
    ("evaluation", "python tools/evaluate.py"),
]


def main():
    LOG.mkdir(parents=True, exist_ok=True)
    for name, _ in STEPS:
        (LOG / f"{name}.log").unlink(missing_ok=True)
    results = []
    for name, command in STEPS:
        args = command.split()
        if args[0] == "python":
            args[0] = sys.executable
        print(command, flush=True)
        start = time.monotonic()
        result = subprocess.run(args, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=600)
        (LOG / f"{name}.log").write_bytes(result.stdout)
        results.append(dict(step=name, code=result.returncode, seconds=round(time.monotonic() - start, 3)))
        (LOG / "summary.json").write_text(json.dumps(results, indent=2) + "\n", encoding="utf8")
        if result.returncode:
            sys.stdout.buffer.write(result.stdout)
            return result.returncode
    return 0


if __name__ == "__main__":
    sys.exit(main())
