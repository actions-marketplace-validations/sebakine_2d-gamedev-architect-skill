import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

BASE = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(BASE / 'scripts'))
from install import HOSTS, install
from init_project import initialize
from validate_state import validate


class Runtime(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name).resolve()

    def test_engines(self):
        for engine in ('godot', 'web', 'unity'):
            game = self.root / engine
            initialize(game, engine)
            file = game / 'docs/GDD.md'
            file.write_text('keep')
            self.assertEqual(initialize(game, engine), 0)
            self.assertEqual(file.read_text(), 'keep')
            self.assertEqual(validate(game)['Engine'], engine)
            with self.assertRaises(ValueError):
                initialize(game, 'unity' if engine == 'web' else 'web')

    def test_install(self):
        for host in HOSTS:
            root = self.root / host
            dest = install(root, host)
            expected = (BASE / 'runtime-files.txt').read_text().splitlines()
            actual = [p.relative_to(dest).as_posix() for p in dest.rglob('*') if p.is_file()]
            self.assertCountEqual(expected, actual)
            self.assertEqual(install(root, host), dest)
            for script, args in [('init_project', ['--engine', 'web', '--root', root]),
                                 ('doctor', [root]), ('validate_state', [root])]:
                subprocess.run([sys.executable, dest / 'scripts' / (script + '.py'), *args],
                               check=True)

    def test_shared_install(self):
        dest = install(self.root, 'codex')
        self.assertEqual(dest, install(self.root, 'antigravity'))
        self.assertEqual(dest.parent, self.root / '.agents/skills')
        self.assertEqual(install(self.root, 'claude').parent, self.root / '.claude/skills')
        marker = dest / 'SKILL.md'
        marker.write_text('custom')
        with self.assertRaises(ValueError):
            install(self.root, 'codex')
        self.assertEqual(marker.read_text(), 'custom')

    def test_invalid_memory(self):
        initialize(self.root, 'web')
        file = self.root / 'docs/STATE.md'
        original = file.read_text()
        for suffix in ['Phase=/arch', 'invalid', 'A=value\n' * 31]:
            file.write_text(original + suffix)
            with self.assertRaises(ValueError):
                validate(self.root)
