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
# Frozen snapshot hashes for the Claude Official Directory submission (v1.3.1).
FROZEN = {
    "plugins/gda": "1735db7b5cf247f3b29d5ee6c666eea2895a1f7a447d955a73cd01b219966f0b",
    ".claude-plugin": "266dcf57a91d0a50ccb16b2504b327462e7c88a5f085e5f2666ecadb8fd60280",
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
    check(sync_claude_plugin.PLUGIN_VERSION == "1.3.1", "Review the Claude version separately")
    version = re.search(r'^version = "([^"]+)"', text("Cargo.toml"), re.M)[1]
    check(f'version = "{version}"' in text("pyproject.toml"), "Python version mismatch")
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
    # Exercise the existing installer twice in isolated, disposable games.
    with tempfile.TemporaryDirectory() as tmp:
        for host, destination in json.loads(text("adapters/hosts.json")).items():
            check_upgrade.verify(binary, Path(tmp) / host, host, destination)
    for kind, count in (("tools", 7), ("resources", 69), ("prompts", len(routes))):
        request = {"jsonrpc": "2.0", "id": 1, "method": kind + "/list", "params": {}}
        raw = subprocess.check_output([binary, "mcp"], cwd=ROOT, timeout=15,
                                      input=(json.dumps(request) + "\n").encode())
        items = json.loads(raw)["result"][kind]
        check(len(items) == count, f"MCP {kind} count changed")
        if kind == "prompts":
            check({"/" + item["name"] for item in items} == set(routes), "MCP routes differ")
    for doc in ("README.md", "README.es.md", "docs/cli.md"):
        source = text(doc)
        check(re.search(r"7 (tools|herramientas)", source) and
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
