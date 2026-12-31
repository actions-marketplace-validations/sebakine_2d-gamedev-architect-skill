"""Notify IndexNow after a successful Pages deployment, only for changed GDA URLs."""
import hashlib
import json
import os
from pathlib import Path
import re
import sys
import time
from urllib.error import HTTPError
from urllib.request import Request, urlopen

HOST = "sebakine.github.io"
BASE = f"https://{HOST}/2d-gamedev-architect-skill/"
PUBLIC = Path("dist/public")
MANIFEST = "page-hashes.json"
BATCH = PUBLIC.parent / "indexnow-batch.json"


def local_file(url):
    if not url.startswith(BASE):
        raise ValueError("URL outside GDA")
    path = url[len(BASE):]
    if not re.fullmatch(r"es\.html|(?:es/)?[a-z0-9-]+/|", path):
        raise ValueError("Unexpected publication path")
    return path + "index.html" if url.endswith("/") else path


def changed(old, new):
    urls = sorted(url for url in old.keys() | new.keys() if old.get(url) != new.get(url))
    for url in urls:
        local_file(url)
    return urls


def prepare(key):
    urls = (PUBLIC / "sitemap.txt").read_text(encoding="utf8").splitlines()
    hashes = {url: hashlib.sha256((PUBLIC / local_file(url)).read_bytes()).hexdigest() for url in urls}
    (PUBLIC / MANIFEST).write_text(json.dumps(hashes, sort_keys=True), encoding="utf8")
    (PUBLIC / f"{key}.txt").write_text(key, encoding="utf8")
    try:
        with urlopen(Request(BASE + MANIFEST, headers={"Cache-Control": "no-cache"}), timeout=12) as res:
            previous = json.load(res)
    except HTTPError as exc:
        if exc.code != 404:
            raise
        previous = {}
    batch = changed(previous, hashes)
    BATCH.write_text(json.dumps(batch), encoding="utf8")
    print(f"IndexNow: {len(batch)} changed pages")


def submit(key):
    urls = json.loads(BATCH.read_text(encoding="utf8"))
    if not urls:
        print("IndexNow: no changes")
        return
    location = BASE + key + ".txt"
    for delay in (0, 5, 15, 30):
        time.sleep(delay)
        try:
            with urlopen(location, timeout=10) as res:
                if res.read(129) == key.encode():
                    break
        except HTTPError as exc:
            if exc.code != 404:
                raise
    else:
        raise RuntimeError("IndexNow verification file not available")
    payload = {"host": HOST, "key": key, "keyLocation": location, "urlList": urls}
    request = Request("https://api.indexnow.org/indexnow", data=json.dumps(payload).encode(),
                      headers={"Content-Type": "application/json; charset=utf-8"})
    with urlopen(request, timeout=30) as res:
        if res.status not in (200, 202):
            raise RuntimeError(f"Unexpected status {res.status}")
        print(f"IndexNow HTTP {res.status} for {len(urls)} URLs")


if __name__ == "__main__":
    key = os.environ["INDEXNOW_KEY"].strip()
    if not re.fullmatch("[a-zA-Z0-9-]{8,128}", key):
        sys.exit("Invalid IndexNow key format")
    {"prepare": prepare, "submit": submit}[sys.argv[1]](key)
