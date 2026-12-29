"""Automated Rust <-> Python parity tests to prevent silent rule divergence."""
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

BASE = Path(__file__).resolve().parents[1]
RUST_BIN = BASE / "target/release" / ("gda.exe" if os.name == "nt" else "gda")
TEMPLATE = (BASE / "templates/STATE_TEMPLATE.md").read_text(encoding="utf8")


class ParityTests(unittest.TestCase):
    def test_schemas_are_valid_json(self):
        for name in ("state.schema.json", "review.schema.json", "gdarc.schema.json"):
            data = json.loads((BASE / "schemas" / name).read_text(encoding="utf8"))
            self.assertIn("$schema", data)
            self.assertIn("title", data)

    def test_state_validation_parity_between_rust_and_python(self):
        if not RUST_BIN.is_file():
            self.skipTest("Release binary not built; run cargo build --release --locked")
        cases = [
            ("valid", TEMPLATE.replace("Engine=undecided", "Engine=godot"), True),
            ("unknown_phase", TEMPLATE.replace("Phase=/pitch", "Phase=/bogus"), False),
            ("unknown_engine", TEMPLATE.replace("Engine=undecided", "Engine=unreal"), False),
            ("unknown_lock", TEMPLATE.replace("Locked=none", "Locked=MissingKey"), False),
            ("duplicate_key", TEMPLATE + "\nEngine=web\n", False),
            (
                "over_30_lines",
                TEMPLATE + "\n" + "\n".join(f"Extra{i}=ok" for i in range(25)),
                False,
            ),
        ]
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "docs").mkdir()
            (root / "project.godot").write_text("config_version=5\n", encoding="utf8")
            state_file = root / "docs/STATE.md"
            for label, content, expected_ok in cases:
                with self.subTest(label=label):
                    state_file.write_text(content, encoding="utf8")
                    py = subprocess.run(
                        [sys.executable, str(BASE / "scripts/validate_state.py"), str(root)],
                        capture_output=True,
                        timeout=15,
                    )
                    rs = subprocess.run(
                        [str(RUST_BIN), "validate", str(root), "--json"],
                        capture_output=True,
                        timeout=15,
                    )
                    self.assertEqual(py.returncode == 0, expected_ok, f"Python mismatch on {label}")
                    self.assertEqual(rs.returncode == 0, expected_ok, f"Rust mismatch on {label}")

    def test_hosts_parity_between_rust_and_python(self):
        if not RUST_BIN.is_file():
            self.skipTest("Release binary not built")
        hosts = json.loads((BASE / "adapters/hosts.json").read_text(encoding="utf8"))
        out = subprocess.check_output([str(RUST_BIN), "hosts"], text=True, timeout=15)
        for host in hosts:
            self.assertIn(f"{host}:", out)


if __name__ == "__main__":
    unittest.main()
