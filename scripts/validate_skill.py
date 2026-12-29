import json
import re
from pathlib import Path
import yaml

base = Path(__file__).resolve().parents[1]
skill = (base / 'SKILL.md').read_text(encoding='utf8')
meta = yaml.safe_load(skill.split('---')[1])
assert meta['name'] == '2d-gamedev-architect-skill' and meta['description']
routes = json.loads((base / 'routes.json').read_text())
assert len(routes) == len(set(routes.values())) == 29
for route, path in routes.items():
    assert route in skill and route in (base / path).read_text(encoding='utf8').splitlines()[0], route
for path in base.rglob('*.md'):
    parts = path.relative_to(base).parts
    if {'dist', 'target', 'node_modules'}.intersection(parts) or any(p.startswith('.') for p in parts):
        continue
    for link in re.findall(r'\]\(([^)]+)\)', path.read_text(encoding='utf8')):
        if '://' not in link:
            assert (path.parent / link.split('#')[0]).exists(), (path, link)
print('Routes, metadata and local links passed')
