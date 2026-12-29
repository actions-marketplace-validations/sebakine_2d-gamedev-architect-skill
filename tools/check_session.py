"""Check an exported local session trace without retaining the conversation."""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def evaluate(trace):
    routes = json.loads((ROOT / "routes.json").read_text())
    phase = trace["expected_phase"]
    expected = routes[phase]
    checks = {"one_phase": set(trace["module_reads"]) == {expected},
              "question_limit": type(trace["questions"]) is int and 0 <= trace["questions"] <= 3,
              "artifact": trace["expected_file"] in trace["writes"],
              "allowed_writes": set(trace["writes"]) <= set(trace["allowed_writes"])}
    before, after = trace["before"], trace["after"]
    locked = {v.strip() for v in before["Locked"].split(",")} - {"none"}
    checks["preserved_locks"] = all(key in before and before[key] == after.get(key)
                                    and key in {v.strip() for v in after["Locked"].split(",")}
                                    for key in locked)
    checks["state_budget"] = 0 < len(after) <= 30 and all(
        isinstance(v, str) and len(v.splitlines()) == 1 and not v.endswith(("\n", "\r"))
        for v in after.values())
    checks["handoff"] = after.get("Phase") == trace["expected_handoff"] in routes
    return checks


if __name__ == "__main__":
    checks = evaluate(json.loads(Path(sys.argv[1]).read_text(encoding="utf-8-sig")))
    print(json.dumps(checks, indent=2))
    sys.exit(0 if all(checks.values()) else 1)
