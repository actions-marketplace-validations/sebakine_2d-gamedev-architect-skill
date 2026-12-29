"""Query OSV for public crates.io package names and versions from Cargo.lock (Python 3.11+)."""
import json
import tomllib
from pathlib import Path
from urllib.request import Request, urlopen


def check():
    packages = tomllib.loads((Path(__file__).resolve().parents[1] / "Cargo.lock").read_text())["package"]
    external = [item for item in packages if item.get("source")]
    if not external or any(item["source"] != "registry+https://github.com/rust-lang/crates.io-index"
                           for item in external):
        raise ValueError("Review sources before sending any package metadata")
    queries = [{"package": {"name": p["name"], "ecosystem": "crates.io"}, "version": p["version"]}
               for p in external]
    request = Request("https://api.osv.dev/v1/querybatch", json.dumps({"queries": queries}).encode(),
                      {"Content-Type": "application/json"})
    with urlopen(request, timeout=30) as response:
        results = json.load(response)["results"]
    alerts = 0
    for package, result in zip(external, results, strict=True):
        if "error" in result or result.get("next_page_token"):
            raise ValueError("Incomplete advisory response")
        for advisory in result.get("vulns", []):
            alerts += 1
            print(package["name"], package["version"], advisory["id"])
    print(f"OSV checked {len(queries)} locked dependencies, {alerts} matching advisories")
    return int(alerts > 0)


if __name__ == "__main__":
    raise SystemExit(check())
