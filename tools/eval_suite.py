"""Automated multi-engine evaluation suite for GDA CLI, MCP, reference examples, and headless Godot."""
import json
import os
import shutil
import subprocess
import tempfile
from pathlib import Path

BASE = Path(__file__).resolve().parents[1]
CLI = BASE / "target/release" / ("gda.exe" if os.name == "nt" else "gda")


def run_json(*args, cwd=BASE, expected=0):
    res = subprocess.run([str(CLI), *args], cwd=cwd, capture_output=True, text=True, timeout=30)
    if res.returncode != expected:
        raise AssertionError(f"{args} exited {res.returncode}: {res.stderr}")
    return json.loads(res.stdout)


def check_examples():
    results = {}
    for name in ("godot-battery-room", "phaser-dash-arena", "unity-tile-puzzle"):
        root = BASE / "examples" / name
        doc = run_json("validate", str(root), "--json")
        scan = run_json("analyze", str(root), "--json", "--strict")
        nxt = run_json("next", str(root))
        results[name] = {
            "validate_ok": doc["ok"],
            "strict_analyze_findings": len(scan["findings"]),
            "next_route": nxt["route"],
        }
    return results


def check_godot_headless():
    godot = shutil.which("godot")
    if not godot:
        return {"available": False, "passed": None}
    root = BASE / "examples/godot-battery-room"
    res = subprocess.run(
        [godot, "--headless", "--path", str(root), "--quit"],
        capture_output=True,
        text=True,
        timeout=30,
    )
    has_err = "ERROR:" in res.stderr or "ERROR:" in res.stdout
    return {"available": True, "exit_code": res.returncode, "passed": res.returncode == 0 and not has_err}


def check_mcp_protocol():
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        run_json("state", "init", "--root", str(root), "--json")
        payload = "\n".join(
            json.dumps(m)
            for m in (
                {"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}},
                {"jsonrpc": "2.0", "id": 2, "method": "tools/list"},
                {
                    "jsonrpc": "2.0",
                    "id": 3,
                    "method": "tools/call",
                    "params": {"name": "gda_next", "arguments": {"root": str(root)}},
                },
            )
        ) + "\n"
        res = subprocess.run(
            [str(CLI), "mcp"], input=payload, capture_output=True, text=True, timeout=20
        )
        assert res.returncode == 0, res.stderr
        msgs = [json.loads(line) for line in res.stdout.splitlines() if line.strip()]
        return {
            "responses": len(msgs),
            "tools": len(msgs[1]["result"]["tools"]),
            "next_ok": not msgs[2]["result"]["isError"],
        }


if __name__ == "__main__":
    report = {
        "version": subprocess.check_output([str(CLI), "--version"], text=True).strip(),
        "examples": check_examples(),
        "godot_headless": check_godot_headless(),
        "mcp": check_mcp_protocol(),
    }
    out = BASE / "dist/eval-suite.json"
    out.parent.mkdir(exist_ok=True)
    out.write_text(json.dumps(report, indent=2) + "\n", encoding="utf8")
    print(json.dumps(report, indent=2))
