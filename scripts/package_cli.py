"""Create a deterministic OS-specific CLI archive from a tested release build."""
from collections import Counter
import hashlib
import json
import subprocess
import zipfile
from pathlib import Path

ZIP_EPOCH = (2026, 1, 1, 0, 0, 0)


def write_bytes(archive: zipfile.ZipFile, name: str, data: bytes, mode: int = 0o644) -> None:
    info = zipfile.ZipInfo(name, date_time=ZIP_EPOCH)
    info.compress_type = zipfile.ZIP_DEFLATED
    info.external_attr = mode << 16
    archive.writestr(info, data)


host = next(
    line.split()[1]
    for line in subprocess.check_output(["rustc", "-vV"], text=True).splitlines()
    if line.startswith("host:")
)
exe = "gda.exe" if "windows" in host else "gda"
binary = Path("target/release") / exe
subprocess.run([str(binary), "--version"], check=True)
packages = json.loads(
    subprocess.check_output(["cargo", "metadata", "--locked", "--format-version", "1"])
)["packages"]
Path("dist").mkdir(exist_ok=True)
out = Path(f"dist/gda-{host}.zip")
with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as archive:
    write_bytes(archive, exe, binary.read_bytes(), 0o755)
    write_bytes(archive, "LICENSE", Path("LICENSE").read_bytes())
    write_bytes(archive, "NOTICE", Path("NOTICE").read_bytes())
    write_bytes(archive, "REVIEW_PROTOCOL.md", Path("templates/REVIEW_PROTOCOL.md").read_bytes())
    write_bytes(archive, "docs/VERSION-SUPPORT.md", Path("docs/VERSION-SUPPORT.md").read_bytes())
    write_bytes(archive, "plugins.md", Path("docs/plugins.md").read_bytes())
    write_bytes(archive, "performance.md", Path("docs/performance.md").read_bytes())
    cli_doc = Path("docs/cli.md").read_text(encoding="utf8").replace(
        "../templates/REVIEW_PROTOCOL.md", "REVIEW_PROTOCOL.md"
    )
    write_bytes(archive, "CLI.md", cli_doc.encode("utf8"))
    counts = Counter(p["name"] for p in packages)
    for package in sorted(packages, key=lambda item: (item["name"], item["version"])):
        if package["name"] == "gda":
            continue
        folder = package["name"]
        if counts[folder] > 1:
            folder += "-" + package["version"]
        directory = Path(package["manifest_path"]).parent
        notices = sorted(directory.glob("LICENSE*")) + sorted(directory.glob("COPYING*"))
        if not notices:
            raise RuntimeError(package["name"])
        for notice in notices:
            if notice.is_file():
                write_bytes(archive, f"licenses/{folder}/{notice.name}", notice.read_bytes())

digest = hashlib.sha256(out.read_bytes()).hexdigest()
print(f"{digest}  {out.as_posix()}")
