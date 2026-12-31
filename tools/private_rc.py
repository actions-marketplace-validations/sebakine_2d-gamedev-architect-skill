"""Rehearse a host release in an isolated snapshot. Does not publish or sync plugins."""
import argparse
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import zipfile

if __package__:
    from . import package_candidate as pkg, check_phase0
else:
    import package_candidate as pkg
    import check_phase0

ROOT = pkg.ROOT
VERSION_FILES = ("Cargo.toml", "Cargo.lock", "pyproject.toml", "plugin.json",
                 "gemini-extension.json", ".agents/plugins/marketplace.json")


def version_snapshot(stage, old, new):
    for rel in VERSION_FILES:
        path = stage / rel
        data = path.read_text(encoding="utf8")
        if rel.endswith(".json"):
            before, after = f'"version": "{old}"', f'"version": "{new}"'
        else:
            package = 'name = "gda"\n' if rel == "Cargo.lock" else ""
            before, after = package + f'version = "{old}"', package + f'version = "{new}"'
        if data.count(before) != (2 if rel.startswith(".agents/") else 1):
            raise ValueError(f"Unexpected version fields in {rel}")
        path.write_text(data.replace(before, after), encoding="utf8", newline="\n")


def inventory():
    paths = subprocess.check_output(["git", "ls-files", "-co", "--exclude-standard", "-z"], cwd=ROOT, timeout=30)
    result = {}
    for name in sorted(os.fsdecode(paths).split("\0")):
        if not name:
            continue
        path = ROOT / name
        if path.is_symlink() or not path.is_file() or not path.resolve().is_relative_to(ROOT):
            raise ValueError(f"Missing or redirected input: {name}")
        result[name] = pkg.sha256_file(path)
    return result


def verify_archives(folder, version):
    rows = pkg.verify_checksums(folder)
    manifest = json.loads((folder / "candidate-manifest.json").read_text(encoding="utf8"))
    if manifest["published"] or manifest["current_cli_version"] != version:
        raise ValueError("Unexpected candidate identity")
    if rows != [{k: row[k] for k in ("name", "sha256", "bytes")} for row in manifest["artifacts"]]:
        raise ValueError("Manifest and archive checksums disagree")
    for row in rows:
        with zipfile.ZipFile(folder / row["name"]) as z:
            names = z.namelist()
            if z.testzip() or len(names) != len(set(names)):
                raise ValueError(f"Broken archive: {row['name']}")
            if any(n.startswith(("/", "\\")) or ".." in n.split("/") or "\\" in n or ":" in n for n in names):
                raise ValueError("Invalid archive member")
    return rows


def build(version, previous):
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+-rc\.[1-9][0-9]*", version):
        raise ValueError("Expected a prerelease version in the format MAJOR.MINOR.PATCH-rc.N")
    dest = ROOT / "dist" / version
    if dest.exists():
        raise FileExistsError(f"Preserving existing {dest}")
    check_phase0.check_sources()
    initial = inventory()
    base = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True, timeout=15).strip()
    with tempfile.TemporaryDirectory(prefix="gda-rc-") as tmp:
        stage = Path(tmp)
        for name, digest in initial.items():
            target = stage / name
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, target)
            if pkg.sha256_file(target) != digest:
                raise ValueError(f"Input changed: {name}")
        version_snapshot(stage, pkg.current_version(), version)
        staged = {name: pkg.sha256_file(stage / name) for name in initial}
        env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
        env.pop("CARGO_TARGET_DIR", None)
        env.pop("CARGO_BUILD_TARGET", None)

        def run(*args):
            subprocess.run([sys.executable, *args], cwd=stage, env=env, check=True, timeout=900)

        run("tools/quality.py")
        dist = stage / "dist"
        candidate = dist / "candidate"
        evidence = dist / "evidence"
        evidence.mkdir()
        prior = subprocess.check_output([previous, "--version"], cwd=stage, text=True, timeout=15).strip()
        with (evidence / "upgrade.log").open("wb") as log:
            subprocess.run([sys.executable, "tools/check_upgrade.py", previous], cwd=stage,
                           env=env, check=True, stdout=log, timeout=300)
        first = verify_archives(candidate, version)
        for script in ("tools/package_plugins.py", "scripts/package_cli.py", "tools/package_candidate.py"):
            run(script)
        if verify_archives(candidate, version) != first:
            raise ValueError("Repeat packaging changed one or more archives")
        if initial != inventory() or any(pkg.sha256_file(stage / p) != h for p, h in staged.items()):
            raise ValueError("Checkout or staged sources changed during verification")
        check_phase0.check_sources()
        record = dict(version=version, base_commit=base, working_files=initial,
                      staged_versions={p: staged[p] for p in VERSION_FILES},
                      previous=prior, previous_sha256=pkg.sha256_file(previous),
                      frozen=check_phase0.FROZEN, repeat_packaging_identical=True,
                      rustc=subprocess.check_output(["rustc", "-vV"], text=True, timeout=15).strip(),
                      python=sys.version.split()[0])
        (evidence / "inputs.json").write_text(json.dumps(record, indent=2) + "\n", encoding="utf8")
        shutil.copytree(dist / "quality", evidence / "quality")
        shutil.copyfile(dist / "evaluation.json", evidence / "evaluation.json")
        shutil.copytree(candidate, dest)
        shutil.copytree(evidence, dest / "evidence")
        verify_archives(dest, version)
        print("Private candidate verified:", dest)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("version")
    parser.add_argument("--previous", type=Path, required=True)
    args = parser.parse_args()
    build(args.version, args.previous.resolve(strict=True))
