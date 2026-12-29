"""Generate an offline PNG corpus in disposable directories. No image libraries."""
import json
from pathlib import Path
import struct
import subprocess
import tempfile
import unittest
import zipfile
import zlib

from tools.evaluate import BASE, CLI


def chunk(tag, payload):
    return struct.pack(">I", len(payload)) + tag + payload + struct.pack(">I", zlib.crc32(tag + payload))


def png(w=1, h=1, mode=6, depth=8, raw=b"\0\x10\x20\x30\xff", extras=b"", interlace=0):
    header = struct.pack(">IIBBBBB", w, h, depth, mode, 0, 0, interlace)
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + extras
            + chunk(b"IDAT", zlib.compress(raw)) + chunk(b"IEND", b""))


def solid(w, h):
    return png(w, h, 2, raw=(b"\0" + b"\x11\x22\x33" * w) * h)


class Assets(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(prefix="assets á ")
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)

    def put(self, name, data):
        path = self.root / name
        path.parent.mkdir(exist_ok=True, parents=True)
        path.write_bytes(data)

    def config(self, **settings):
        self.put(".gdarc.json", json.dumps(settings).encode())

    def scan(self, *args, code=0):
        proc = subprocess.run([CLI, "assets", ".", *args], cwd=self.root, capture_output=True, timeout=10)
        self.assertEqual(proc.returncode, code, (proc.stderr, proc.stdout[:500]))
        if code == 2:
            self.assertTrue(proc.stderr)
            return
        return json.loads(proc.stdout)

    def test_pixel_corpus(self):
        expected = {}
        for mode, channels in [(4, 2), (6, 4)]:
            for depth in (8, 16):
                maximum = (1 << depth) - 1
                for alpha in (0, 1, maximum // 2, maximum - 1, maximum):
                    name = f"rgba-{mode}-{depth}-{alpha}.png"
                    raw = bytes(1 + (channels - 1) * (depth // 8)) + alpha.to_bytes(depth // 8, "big")
                    self.put(name, png(mode=mode, depth=depth, raw=raw))
                    expected[name] = (True, False, int(alpha == 0), int(0 < alpha < maximum))
        for depth in (1, 2, 4, 8):
            for index in (0, 1):
                name = f"palette-{depth}-{index}.PNG"
                extras = chunk(b"PLTE", b"\0\0\0\xff\xff\xff") + chunk(b"tRNS", b"\0")
                self.put(name, png(mode=3, depth=depth, raw=bytes([0, index << (8-depth)]), extras=extras))
                expected[name] = (False, True, int(index == 0), 0)
        for mode, channels in [(0, 1), (2, 3)]:
            for value in (0, 1):
                name = f"key-{mode}-{value}.png"
                self.put(name, png(mode=mode, raw=b"\0" + bytes([value])*channels,
                                   extras=chunk(b"tRNS", bytes(2*channels))))
                expected[name] = (False, True, int(value == 0), 0)
        # 2x2 Adam7 passes 1, 6, 7 each start with filter byte zero.
        self.put("interlaced.png", png(2, 2, raw=bytes(5) + bytes(4) + b"\xff" + bytes(9), interlace=1))
        expected["interlaced.png"] = (True, False, 3, 0)
        before = {f.name: f.read_bytes() for f in self.root.iterdir()}
        report = self.scan("--strict", "--json")
        self.assertEqual(report, self.scan("--json", "--strict"))
        self.assertEqual(report["decoded"], len(expected))
        self.assertEqual(report["png_rgba8_bytes"], (len(expected) + 3)*4)
        self.assertEqual([i["file"] for i in report["images"]], sorted(expected))
        for image in report["images"]:
            actual = tuple(image[k] for k in ("alpha_channel", "trns", "transparent_pixels", "partial_pixels"))
            self.assertEqual(actual, expected[image["file"]], image)
            self.assertEqual(image["has_transparency"], sum(actual[2:]) > 0)
        self.assertTrue(report["ok"])
        self.assertEqual(before, {f.name: f.read_bytes() for f in self.root.iterdir()})

    def test_bad_images_do_not_hide_good_ones(self):
        valid = png()
        for i, bad in enumerate([b"", b"not png", valid[:24], valid[:-12], valid[:-1],
                                 valid[:-2]+b"\0\0", png(raw=b"\0"), png(raw=b"\x05"+bytes(4)),
                                 png(w=0), png(w=2**31-1, h=2**31-1), png(w=65537),
                                 png(extras=chunk(b"acTL", struct.pack(">II", 1, 0)))]):
            self.put(f"bad{i}.png", bad)
        self.put("ok.png", valid)
        report = self.scan("--json", code=1)
        self.assertEqual(report["errors"], 12, report)
        self.assertEqual([(f["file"], f["rule"]) for f in report["findings"] if f["severity"] == "info"],
                         [("ok.png", "GDA-ASSET-004")])
        self.assertEqual({f["rule"] for f in report["findings"] if f["severity"] == "error"},
                         {"GDA-ASSET-001", "GDA-ASSET-011", "GDA-ASSET-012"})
        self.assertEqual(report["decoded"], 1)
        self.assertEqual(report["png_rgba8_bytes"], 4)

    def test_limits_and_exact_budget(self):
        self.put("a.png", solid(512, 512))
        self.config(max_texture_mib=1, assets={"max_total_mib": 1, "max_decode_bytes": 1048576})
        self.assertTrue(self.scan("--json", "--strict")["ok"])
        self.put("b.png", solid(513, 512))
        self.config(max_texture_mib=1, assets={"max_total_mib": 1})
        result = self.scan("--json", code=1)
        self.assertEqual([r["rule"] for r in result["findings"]], ["GDA-ASSET-002", "GDA-ASSET-010"])
        self.config(assets={"max_decode_bytes": 1048575})
        self.assertEqual(self.scan("--json", code=1)["decoded"], 0)
        self.put("c.png", png(depth=16, raw=bytes(9)))
        self.config(assets={"max_decode_bytes": 4})
        self.assertEqual(self.scan("--json", code=1)["decoded"], 0)

    def test_profiles_strict_and_sarif(self):
        self.put("sprites/á #.png", solid(3, 4))
        self.put("sprites/ui/bg.png", solid(3, 4))
        self.put("sprites2/ok.png", solid(3, 4))
        profiles = {"sprites": {"power_of_two": True, "multiple_of": 4}, "sprites/ui": {}}
        self.config(assets={"profiles": profiles})
        result = self.scan("--json")
        self.assertEqual(result["warnings"], 1)
        self.assertTrue(result["ok"])
        self.assertFalse(self.scan("--strict", "--json", code=1)["ok"])
        profiles["sprites"]["require_transparency"] = True
        self.config(assets={"profiles": profiles})
        report = self.scan("--sarif", code=1)
        self.assertEqual(report["version"], "2.1.0")
        results = report["runs"][0]["results"]
        self.assertEqual([r["level"] for r in results], ["error", "warning"])
        self.assertEqual(results[0]["locations"][0]["physicalLocation"]["artifactLocation"]["uri"],
                         "sprites/%C3%A1%20%23.png")

    def test_scope_and_usage(self):
        for folder in [".godot", "Library", "target", "cache", "node_modules"]:
            self.put(folder + "/x.png", b"bad")
        self.put("other.jpeg", b"ignored")
        self.config(ignore_dirs=["cache"])
        self.assertEqual(self.scan("--json")["png_files"], 0)
        self.scan("--sarif", "--json", code=2)
        self.scan("--write", code=2)
        for config in [{"max_decode_bytes": 0}, {"max_decode_bytes": 268435457}, {"unknown": True},
                       {"profiles": {"../outside": {}}}, {"profiles": {".": {"multiple_of": 0}}},
                       {"profiles": {"dir": {"power_of_two": 1}}}]:
            self.config(assets=config)
            self.scan("--json", code=2)

    def test_package_license_entries(self):
        manifest = BASE / "dist/candidate/candidate-manifest.json"
        if not manifest.is_file():
            self.skipTest("Run tools/quality.py to produce local archives")
        for item in json.loads(manifest.read_text(encoding="utf8"))["artifacts"]:
            if item["kind"] != "cli-archive":
                continue
            path = manifest.parent / item["name"]
            with zipfile.ZipFile(path) as archive:
                names = archive.namelist()
                self.assertEqual(len(set(names)), len(names))
                self.assertTrue(any(s.startswith("licenses/png/") for s in names))
