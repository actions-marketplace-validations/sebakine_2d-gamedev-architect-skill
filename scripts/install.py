"""Install a portable runtime without copying repository tooling."""
import argparse
import json
import shutil
from pathlib import Path

BASE = Path(__file__).resolve().parents[1]
HOSTS = json.loads((BASE / 'adapters/hosts.json').read_text())
RUNTIME = ['SKILL.md', 'routes.json', 'LICENSE', 'NOTICE', 'docs/VERSION-SUPPORT.md', 'agents', 'modules', 'engines',
           'genres', 'references', 'templates', 'scripts']


def install(root: Path, host: str) -> Path:
    dest = root.resolve() / HOSTS[host] / '2d-gamedev-architect-skill'
    if dest.resolve() != dest:
        raise ValueError(f'Redirected installation path: {dest}')
    excluded = {'__pycache__', 'install.py', 'package_cli.py', 'build_site.py', 'validate_skill.py',
                'measure_tokens.py'}
    files = []
    for item in RUNTIME:
        source = BASE / item
        for file in source.rglob('*') if source.is_dir() else [source]:
            rel = file.relative_to(BASE)
            if file.is_file() and not excluded.intersection(rel.parts):
                files.append(rel)
    if dest.exists():
        for rel in files:
            target = dest / rel
            if (target.resolve() != target or not target.is_file()
                    or target.read_bytes() != (BASE / rel).read_bytes()):
                raise ValueError(f'Existing installation differs at {rel}. Back up before updating.')
        return dest
    dest.mkdir(parents=True)
    for rel in files:
        (dest / rel).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(BASE / rel, dest / rel)
    return dest


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--host', choices=HOSTS, required=True)
    parser.add_argument('--root', type=Path, required=True)
    args = parser.parse_args()
    print(install(args.root, args.host))
