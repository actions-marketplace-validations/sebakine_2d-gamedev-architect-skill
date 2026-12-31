"""Collect one verified matrix run into a fresh private directory. No publication."""
import json
import os
import shutil
import sys
import zipfile
from pathlib import Path

if __package__:
    from . import package_candidate as pkg
else:
    import package_candidate as pkg

PORTABLE = {"gda-skills-standalone.zip"} | {
    f"gda-plugin-{host}.zip" for host in ("antigravity", "claude", "codex", "cursor")
}


def contents(path):
    with zipfile.ZipFile(path) as archive:
        names = archive.namelist()
        if not names or len(names) != len(set(names)):
            raise ValueError("Empty or duplicate archive entries")
        return {name: archive.read(name) for name in names}


def collect(inputs, output, expected_tag=None):
    sources = {}
    seen = set()
    version = pkg.current_version()
    tag = expected_tag if expected_tag is not None else os.environ.get("GITHUB_REF_NAME", "")
    if tag.startswith("v") and tag != f"v{version}":
        raise ValueError(f"Release tag {tag} does not match Cargo.toml version v{version}")
    for folder in sorted(inputs.glob("gda-candidate-*/candidate")):
        manifest = json.loads((folder / "candidate-manifest.json").read_text(encoding="utf8"))
        target = manifest["built_on"]["rustc_host"]
        if target not in pkg.TARGETS or target in seen or manifest["current_cli_version"] != version:
            raise ValueError("Unexpected target or version")
        seen.add(target)
        rows = pkg.verify_checksums(folder)
        cli = f"gda-{target}.zip"
        if {r["name"] for r in rows} != PORTABLE | {cli}:
            raise ValueError("Unexpected package inventory")
        if [{k: item[k] for k in ("name", "sha256", "bytes")} for item in manifest["artifacts"]] != rows:
            raise ValueError("Candidate manifest mismatch")
        with zipfile.ZipFile(folder / cli) as archive:
            if archive.testzip() or ("gda.exe" if "windows" in target else "gda") not in archive.namelist():
                raise ValueError("Invalid CLI archive")
        sources[cli] = folder / cli
        for name in PORTABLE:
            path = folder / name
            data = contents(path)
            if name in sources and contents(sources[name]) != data:
                raise ValueError(f"Different portable payload: {name}")
            # zlib output may vary between runners. Keep the Linux bytes.
            if name not in sources or "linux" in target:
                sources[name] = path
    if seen != set(pkg.TARGETS):
        raise ValueError("Missing build target")
    output.mkdir(parents=True)
    lines = []
    for name, path in sorted(sources.items()):
        shutil.copyfile(path, output / name)
        lines.append(f"{pkg.sha256_file(path)}  {name}\n")
    (output / "SHA256SUMS.txt").write_bytes("".join(lines).encode("ascii"))
    return pkg.verify_checksums(output)


if __name__ == "__main__":
    print(len(collect(Path(sys.argv[1]), Path(sys.argv[2]))), "verified archives")
