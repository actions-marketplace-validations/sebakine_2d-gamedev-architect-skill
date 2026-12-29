"""Assemble and verify a private/local distribution candidate under dist/candidate."""
import hashlib
import json
import platform
import re
import shutil
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CANDIDATE = ROOT / "dist/candidate"
TENTATIVE_NEXT_VERSION = "1.3.0"


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(65536), b""):
            digest.update(chunk)
    return digest.hexdigest()


def rustc_host() -> str:
    output = subprocess.check_output(["rustc", "-vV"], cwd=ROOT, text=True)
    for line in output.splitlines():
        if line.startswith("host:"):
            return line.split()[1]
    raise RuntimeError("Could not determine rustc host triple")


def current_version() -> str:
    return re.search(
        r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(encoding="utf8"), re.M
    )[1]


def verify_checksums(candidate_dir: Path) -> list[dict]:
    sums_path = candidate_dir / "SHA256SUMS.txt"
    rows = []
    for raw in sums_path.read_text(encoding="utf8").splitlines():
        if not raw.strip():
            continue
        expected, name = raw.split("  ", 1)
        target = candidate_dir / name
        if not target.is_file():
            raise ValueError(f"Checksum target missing: {name}")
        actual = sha256_file(target)
        if actual != expected:
            raise ValueError(f"Checksum mismatch for {name}: {actual} != {expected}")
        rows.append({"name": name, "sha256": actual, "bytes": target.stat().st_size})
    if not rows:
        raise ValueError("Empty SHA256SUMS.txt")
    return rows


def assemble() -> dict:
    host = rustc_host()
    version = current_version()
    cli_archive = ROOT / f"dist/gda-{host}.zip"
    if not cli_archive.is_file():
        raise FileNotFoundError(f"Missing CLI archive: {cli_archive}")

    plugin_names = [
        "gda-plugin-antigravity.zip",
        "gda-plugin-claude.zip",
        "gda-plugin-codex.zip",
        "gda-plugin-cursor.zip",
        "gda-skills-standalone.zip",
    ]
    sources = [(cli_archive, cli_archive.name, "cli-archive")]
    for name in plugin_names:
        src = ROOT / "dist/plugins" / name
        if not src.is_file():
            raise FileNotFoundError(f"Missing plugin archive: {src}")
        kind = "standalone-skills" if name == "gda-skills-standalone.zip" else "host-plugin"
        sources.append((src, name, kind))

    if CANDIDATE.exists():
        shutil.rmtree(CANDIDATE)
    CANDIDATE.mkdir(parents=True)

    artifact_records = []
    checksum_lines = []
    for src, name, kind in sorted(sources, key=lambda item: item[1]):
        dst = CANDIDATE / name
        shutil.copy2(src, dst)
        digest = sha256_file(dst)
        checksum_lines.append(f"{digest}  {name}")
        artifact_records.append(
            {
                "name": name,
                "kind": kind,
                "bytes": dst.stat().st_size,
                "sha256": digest,
            }
        )

    (CANDIDATE / "SHA256SUMS.txt").write_text("\n".join(checksum_lines) + "\n", encoding="utf8")
    verify_checksums(CANDIDATE)

    # Render a local Scoop candidate manifest using the real Windows archive SHA-256
    # without publishing or committing placeholder hashes.
    local_manifests = []
    if host == "x86_64-pc-windows-msvc":
        win_entry = next(a for a in artifact_records if a["name"] == f"gda-{host}.zip")
        tmpl = (ROOT / "packaging/scoop/gda.json.tmpl").read_text(encoding="utf8")
        rendered = (
            tmpl.replace("{{VERSION}}", TENTATIVE_NEXT_VERSION)
            .replace("{{TAG}}", f"v{TENTATIVE_NEXT_VERSION}")
            .replace("{{ASSET}}", win_entry["name"])
            .replace("{{SHA256}}", win_entry["sha256"])
        )
        if "{{" in rendered or "REPLACE_WITH" in rendered:
            raise ValueError("Unresolved placeholder in local Scoop candidate")
        parsed = json.loads(rendered)
        assert parsed["architecture"]["64bit"]["hash"] == win_entry["sha256"]
        out_scoop = CANDIDATE / "scoop-gda.local.json"
        out_scoop.write_text(json.dumps(parsed, indent=2) + "\n", encoding="utf8")
        local_manifests.append(out_scoop.name)

    manifest = {
        "status": "private_local_candidate",
        "published": False,
        "current_cli_version": version,
        "tentative_next_version": TENTATIVE_NEXT_VERSION,
        "tentative_semver_rationale": (
            "Minor bump (1.3.0) once approved: additive CLI flags, Rust/Bevy analysis, "
            "unified CLI/MCP routing, template resources, and hardened composite action "
            "with backward-compatible state and JSON v1 contracts."
        ),
        "frozen_claude_directory_version": "1.3.4",
        "built_on": {
            "system": platform.system(),
            "arch": platform.machine(),
            "rustc_host": host,
        },
        "artifacts": artifact_records,
        "local_preview_manifests": local_manifests,
        "verification_scope": {
            "verified_locally": [
                f"cli:{host}",
                "plugins:claude,codex,cursor,antigravity",
                "standalone_skills:claude,codex,antigravity,cursor,windsurf,generic",
            ],
            "pending_hosted_or_external": [
                "cli:x86_64-unknown-linux-gnu",
                "cli:aarch64-apple-darwin",
                "channel:scoop_live_install",
                "channel:homebrew_live_install",
                "channel:claude_directory_update",
                "channel:github_release_publication",
            ],
        },
    }
    (CANDIDATE / "candidate-manifest.json").write_text(
        json.dumps(manifest, indent=2) + "\n", encoding="utf8"
    )
    print(
        f"Private candidate assembled in dist/candidate ({len(artifact_records)} archives, "
        f"host={host}, SHA256SUMS.txt verified)"
    )
    return manifest


if __name__ == "__main__":
    assemble()
