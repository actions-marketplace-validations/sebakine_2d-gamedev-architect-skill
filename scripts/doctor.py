"""Read-only checks for a game directory."""
import shutil
import sys
from pathlib import Path
from validate_state import validate

root = Path(sys.argv[1])
state = validate(root)
print('Current phase:', state['Phase'], 'Next:', state['Next'])
checks = {'godot': ('project.godot', 'godot'), 'unity': ('Assets', 'Unity'),
          'web': ('package.json', 'node'), 'bevy': ('Cargo.toml', 'cargo')}
if state['Engine'] in checks:
    marker, command = checks[state['Engine']]
    print(marker, 'present' if (root / marker).exists() else 'not detected')
    print(command, shutil.which(command) or 'not on PATH')
for name in ('GDD', 'ROADMAP', 'ARCHITECTURE'):
    print(name, 'found' if (root / f'docs/{name}.md').is_file() else 'pending')
