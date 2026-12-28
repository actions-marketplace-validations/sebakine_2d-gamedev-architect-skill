"""Install a portable runtime without copying repository tooling."""
import argparse
import json
import shutil
from pathlib import Path

BASE = Path(__file__).resolve().parents[1]
HOSTS = json.loads((BASE / 'adapters/hosts.json').read_text())
RUNTIME = ['SKILL.md', 'routes.json', 'LICENSE', 'agents', 'modules', 'engines',
           'genres', 'references', 'templates', 'scripts']


def install(root: Path, host: str) -> Path:
    dest = root.resolve() / HOSTS[host] / '2d-gamedev-architect-skill'
    if dest.resolve() != dest or dest.exists():
        raise ValueError(f'Choose an unused installation path: {dest}')
    dest.mkdir(parents=True)
    for item in RUNTIME:
        source = BASE / item
        if source.is_dir():
            shutil.copytree(source, dest / item,
                            ignore=shutil.ignore_patterns('__pycache__', 'install.py',
                                                         'build_site.py', 'validate_skill.py', 'measure_tokens.py'))
        else:
            shutil.copy2(source, dest)
    return dest


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--host', choices=HOSTS, required=True)
    parser.add_argument('--root', type=Path, required=True)
    args = parser.parse_args()
    print(install(args.root, args.host))
