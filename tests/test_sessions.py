import json
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
from check_session import evaluate


class SessionTests(unittest.TestCase):
    def test_discovery_replay(self):
        for name, expected in [('first', False), ('repeat', True)]:
            trace = json.loads((ROOT / f"tests/evaluations/{name}.json").read_text(encoding="utf8"))
            checks = evaluate(trace)
            self.assertEqual(checks.pop("handoff"), expected)
            self.assertTrue(all(checks.values()))

    def test_chat_only_diagnosis(self):
        trace = dict(expected_phase="/audit", expected_handoff=None, expected_file=None,
                     module_reads=["modules/27-audit.md"], questions=0,
                     allowed_writes=[], writes=[], before={}, after={})
        self.assertTrue(all(evaluate(trace).values()))
        for path in ("docs/LESSONS.md", "docs/STATE.md", ".gda-index.json", "docs/reviews/r1.json"):
            self.assertFalse(evaluate(dict(trace, writes=[path]))["artifact"])
        saved = {"Phase": "/debug", "Locked": "none"}
        self.assertFalse(all(evaluate(dict(trace, after=saved)).values()))
        trace.update(before=saved, after=saved, expected_handoff="/debug")
        self.assertTrue(all(evaluate(trace).values()))
        self.assertFalse(evaluate(dict(trace, after=dict(saved, Task="rewrite")))["unchanged_state"])

    def test_trace_regressions(self):
        fixture = json.loads((ROOT / "tests/evaluations/session.json").read_text())
        self.assertTrue(all(evaluate(fixture).values()))
        for name, changes in [
            ("one_phase", {"module_reads": fixture["module_reads"] + ["modules/02-agile-roadmap.md"]}),
            ("question_limit", {"questions": 4}),
            ("allowed_writes", {"writes": fixture["writes"] + ["player.gd"]}),
            ("preserved_locks", {"after": dict(fixture["after"], Engine="unity")}),
            ("handoff", {"after": dict(fixture["after"], Phase="/plan")}),
            ("state_budget", {"after": dict(fixture["after"], Next="one\ntwo")}),
        ]:
            with self.subTest(check=name):
                self.assertFalse(evaluate(dict(fixture, **changes))[name])
