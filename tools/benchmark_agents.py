"""Opt-in benchmark harness for tests/evaluations/scenarios.md across agent hosts."""
import argparse
import json
import re
import shutil
import subprocess
import tempfile
import time
from pathlib import Path

BASE = Path(__file__).resolve().parents[1]
SCENARIOS_MD = BASE / "tests/evaluations/scenarios.md"


def parse_scenarios():
    rows = []
    for line in SCENARIOS_MD.read_text(encoding="utf8").splitlines():
        m = re.match(r"^\|\s*(\d+)\s*\|\s*([^|]+)\|\s*([^|]+)\|\s*([^|]+)\|", line)
        if m:
            rows.append(
                {
                    "id": int(m.group(1)),
                    "engine": m.group(2).strip(),
                    "prompt": m.group(3).strip(),
                    "expected": m.group(4).strip(),
                }
            )
    return rows


def run_live(host: str, scenario: dict, workdir: Path):
    exe = shutil.which(host)
    if not exe:
        return {"status": "skipped", "reason": f"{host} not on PATH"}
    cmd = (
        [exe, "-p", f"Use 2d-gamedev-architect-skill {scenario['prompt']}"]
        if host == "claude"
        else [exe, "exec", f"$2d-gamedev-architect-skill {scenario['prompt']}"]
    )
    start = time.perf_counter()
    res = subprocess.run(cmd, cwd=workdir, capture_output=True, text=True, timeout=120)
    return {
        "status": "ok" if res.returncode == 0 else "error",
        "exit_code": res.returncode,
        "elapsed_s": round(time.perf_counter() - start, 2),
        "output_chars": len(res.stdout),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--host", choices=("claude", "codex"), default="claude")
    parser.add_argument("--dry-run", action="store_true", help="Parse scenarios without invoking LLMs")
    parser.add_argument("--limit", type=int, default=0, help="Limit number of scenarios to run")
    args = parser.parse_args()

    scenarios = parse_scenarios()
    if args.limit > 0:
        scenarios = scenarios[: args.limit]
    results = []
    for sc in scenarios:
        if args.dry_run:
            results.append({**sc, "status": "dry-run"})
        else:
            with tempfile.TemporaryDirectory() as tmp:
                results.append({**sc, **run_live(args.host, sc, Path(tmp))})
    report = {"host": args.host, "dry_run": args.dry_run, "count": len(results), "results": results}
    out = BASE / "dist/agent-benchmark.json"
    out.parent.mkdir(exist_ok=True)
    out.write_text(json.dumps(report, indent=2) + "\n", encoding="utf8")
    print(json.dumps({"host": args.host, "count": len(results), "dry_run": args.dry_run}))


if __name__ == "__main__":
    main()
