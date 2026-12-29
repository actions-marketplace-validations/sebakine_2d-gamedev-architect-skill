"""Create an OS-specific CLI archive from a tested release build."""
import json
import subprocess
import zipfile
from pathlib import Path

host = next(line.split()[1] for line in subprocess.check_output(
    ['rustc', '-vV'], text=True).splitlines() if line.startswith('host:'))
exe = 'gda.exe' if 'windows' in host else 'gda'
binary = Path('target/release') / exe
subprocess.run([str(binary), '--version'], check=True)
packages = json.loads(subprocess.check_output(
    ['cargo', 'metadata', '--locked', '--format-version', '1']))['packages']
Path('dist').mkdir(exist_ok=True)
with zipfile.ZipFile(f'dist/gda-{host}.zip', 'w', zipfile.ZIP_DEFLATED) as archive:
    archive.write(binary, exe)
    archive.write('LICENSE')
    archive.write('templates/REVIEW_PROTOCOL.md', 'REVIEW_PROTOCOL.md')
    archive.write('docs/plugins.md', 'plugins.md')
    archive.write('docs/performance.md', 'performance.md')
    archive.writestr('CLI.md', Path('docs/cli.md').read_text(encoding='utf8').replace('../templates/REVIEW_PROTOCOL.md', 'REVIEW_PROTOCOL.md'))
    for package in packages:
        if package['name'] == 'gda':
            continue
        directory = Path(package['manifest_path']).parent
        notices = sorted(directory.glob('LICENSE*')) + sorted(directory.glob('COPYING*'))
        if not notices:
            raise RuntimeError(package['name'])
        for notice in notices:
            if notice.is_file():
                archive.write(notice, f"licenses/{package['name']}/{notice.name}")
