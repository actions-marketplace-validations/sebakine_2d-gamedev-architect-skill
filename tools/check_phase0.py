"""Read-only checks for distribution boundaries and published metadata."""
import hashlib
import json
import os
import re
import subprocess
import tempfile
import zipfile
from pathlib import Path

import yaml

if __package__:
    from . import check_upgrade, sync_claude_plugin
else:
    import check_upgrade
    import sync_claude_plugin

ROOT = Path(__file__).resolve().parents[1]
# Frozen snapshot hashes for the Claude Official Directory submission (v1.3.5).
FROZEN = {
    "plugins/gda": "0ac4f175d0ebc8a4137bed0bd7262500a1f1efa739cdcd458b2b69a26191b6e6",
    ".claude-plugin": "2ecd92215ea14cd4cf10e894f1bd3ab41e6e7ed9e1dc9561ae5a5c6bcb5d0177",
}


def check(ok, message):
    if not ok:
        raise ValueError(message)


def text(path):
    return (ROOT / path).read_text(encoding="utf8")


def fingerprint(root, folder):
    result = hashlib.sha256()
    paths = (p for p in (root / folder).rglob("*") if p.is_file())
    for name in sorted(p.relative_to(root).as_posix() for p in paths):
        path = root / name
        check(not path.is_symlink(), f"Unexpected link in frozen package: {name}")
        data = path.read_bytes()
        if path.suffix != ".png":
            data = data.replace(b"\r\n", b"\n")
        result.update(name.encode() + b"\0" + hashlib.sha256(data).digest())
    return result.hexdigest()


def check_sources():
    for folder, expected in FROZEN.items():
        check(fingerprint(ROOT, folder) == expected, f"Frozen Claude snapshot changed: {folder}")
    sync_claude_plugin.audit_directory_policy()
    check(sync_claude_plugin.PLUGIN_VERSION == "1.3.5", "Review the Claude version separately")
    version = re.search(r'^version = "([^"]+)"', text("Cargo.toml"), re.M)[1]
    check('license = "Apache-2.0"' in text("Cargo.toml"), "Cargo.toml license mismatch")
    check(f'version = "{version}"' in text("pyproject.toml"), "Python version mismatch")
    check('license = "Apache-2.0"' in text("pyproject.toml"), "pyproject.toml license mismatch")
    check("Apache License" in text("LICENSE") and "Version 2.0" in text("LICENSE"), "LICENSE must be Apache-2.0")
    check("Apache License, Version 2.0" in text("NOTICE"), "NOTICE missing Apache-2.0 header")
    check("NOTICE" in text("runtime-files.txt").splitlines(), "NOTICE missing from runtime-files.txt")
    check('license "Apache-2.0"' in text("packaging/homebrew/gda.rb.tmpl"), "Homebrew license mismatch")
    check('"license": "Apache-2.0"' in text("packaging/scoop/gda.json.tmpl"), "Scoop license mismatch")
    roles = {p.stem for p in (ROOT / "agents").glob("*.md")}
    routes = json.loads(text("routes.json"))
    check(len(roles) == 12 and len(routes) == 29, "Review published role and route counts")
    for path in ("plugin.json", "gemini-extension.json", ".agents/plugins/marketplace.json"):
        manifest = json.loads(text(path))
        if "plugins" in manifest:
            check(manifest["metadata"]["version"] == version, path)
            manifest = manifest["plugins"][0]
        check(manifest["version"] == version, path)
        check("Bevy" in manifest["description"], path)
        if "license" in manifest:
            check(manifest["license"] == "Apache-2.0", f"License mismatch in {path}")
    check(f"{len(roles)} specialist roles" in text("plugin.json"), "Stale role count")
    check("Bevy" in text("SKILL.md").split("---")[1], "Missing Bevy discovery text")
    action = yaml.safe_load(text("action.yml"))
    steps = action["runs"]["steps"]
    expected = {"${{ inputs." + key + " }}" for key in action["inputs"]}
    check(set(steps[-1]["env"].values()) == expected, "Missing action input binding")
    for step in steps:
        check("inputs." not in step.get("run", ""), "Inline action input")
        if "uses" in step:
            check(re.fullmatch(r"[^@]+@[0-9a-f]{40}", step["uses"]), "Unpinned composite step")
    for path in (ROOT / ".github/workflows").glob("*.yml"):
        workflow = yaml.safe_load(text(path))
        for job in workflow["jobs"].values():
            for step in [job, *job.get("steps", [])]:
                action = step.get("uses", "")
                if action and not action.startswith("./"):
                    check(re.fullmatch(r"[^@]+@[0-9a-f]{40}", action), f"Unpinned {action}")
    return version, roles, routes


def check_runtime(version, roles, routes):
    binary = ROOT / "target/release" / ("gda.exe" if os.name == "nt" else "gda")
    check(subprocess.check_output([binary, "--version"], text=True).strip() == f"gda {version}", "CLI version")
    # Exercise the existing installer twice in isolated, disposable games.
    with tempfile.TemporaryDirectory() as tmp:
        for host, destination in json.loads(text("adapters/hosts.json")).items():
            check_upgrade.verify(binary, Path(tmp) / ("Juego á 東京 " + host), host, destination)
    for kind, count in (("tools", 8), ("resources", 69), ("prompts", len(routes))):
        request = {"jsonrpc": "2.0", "id": 1, "method": kind + "/list", "params": {}}
        raw = subprocess.check_output([binary, "mcp"], cwd=ROOT, timeout=15,
                                      input=(json.dumps(request) + "\n").encode())
        items = json.loads(raw)["result"][kind]
        check(len(items) == count, f"MCP {kind} count changed")
        if kind == "prompts":
            check({"/" + item["name"] for item in items} == set(routes), "MCP routes differ")
    for doc in ("README.md", "README.es.md", "docs/cli.md"):
        source = text(doc)
        check(re.search(r"8 (tools|herramientas)", source) and
              re.search(r"69 (resources|recursos)", source) and "29" in source, doc)
    expected = {"skills/gda/SKILL.md"} | {f"skills/gda-{role}/SKILL.md" for role in roles}
    for host in ("claude", "codex", "cursor", "antigravity"):
        with zipfile.ZipFile(ROOT / f"dist/plugins/gda-plugin-{host}.zip") as archive:
            check(archive.testzip() is None, f"Corrupt ZIP for {host}")
            manifests = [n for n in archive.namelist() if n.endswith("plugin.json")]
            check(len(manifests) == 1 and json.loads(archive.read(manifests[0]))["version"] == version, host)
            check({n for n in archive.namelist() if n.endswith("/SKILL.md")} == expected, host)
            for module in routes.values():
                archive.getinfo("skills/gda/" + module)


if __name__ == "__main__":
    check_runtime(*check_sources())
    print("Frozen Claude snapshot, manifests, workflow pins, MCP and four local plugin ZIPs passed")
