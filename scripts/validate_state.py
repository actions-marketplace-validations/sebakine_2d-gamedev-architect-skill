"""Validate game memory without interpreting its values."""
import json
import sys
from pathlib import Path

BASE = Path(__file__).resolve().parents[1]


def validate(root: Path) -> dict[str, str]:
    docs = root / 'docs'
    state_file = docs / 'STATE.md'
    if docs.is_symlink() or state_file.is_symlink():
        raise ValueError('Refusing symlink at docs/STATE.md')
    lines = state_file.read_text(encoding='utf-8-sig').splitlines()
    if len(lines) > 30:
        raise ValueError('State exceeds 30 lines')
    state: dict[str, str] = {}
    for line in lines:
        key, _, value = line.partition('=')
        if not key.isidentifier() or not value.strip() or key in state:
            raise ValueError(f'Invalid or repeated key: {key}')
        state[key] = value
    keys = (BASE / 'templates/STATE_TEMPLATE.md').read_text().splitlines()
    missing = {line.split('=')[0] for line in keys} - state.keys()
    if missing or state.get('Phase') not in json.loads((BASE / 'routes.json').read_text()):
        raise ValueError(f'Check Phase and missing fields: {sorted(missing)}')
    if state['Engine'] not in {'godot', 'unity', 'web', 'bevy', 'undecided'}:
        raise ValueError('Use godot, unity, web, bevy or undecided and set Framework')
    for key in state['Locked'].split(','):
        if key.strip() != 'none' and key.strip() not in state:
            raise ValueError(f'Unknown lock: {key}')
    return state


if __name__ == '__main__':
    print(validate(Path(sys.argv[1]))['Phase'])
