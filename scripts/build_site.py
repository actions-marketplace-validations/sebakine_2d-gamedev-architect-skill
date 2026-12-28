"""Build the public site from an explicit allowlist."""
import shutil
from pathlib import Path

base = Path(__file__).resolve().parents[1]
out = base / 'dist/site'
out.mkdir(parents=True, exist_ok=True)
for item in ('assets/workflow.mp4', 'routes.json', 'assets/branding/gda.svg', 'examples/phaser-arcade/index.html',
             'examples/kaplay-mobile/index.html'):
    (out / item).parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(base / item, out / item)
shutil.copy2(base / 'site/index.html', out / 'index.html')
