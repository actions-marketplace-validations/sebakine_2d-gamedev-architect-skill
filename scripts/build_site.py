"""Build the public site from an explicit allowlist."""
import shutil
import json
import re
from pathlib import Path

base = Path(__file__).resolve().parents[1]
out = base / 'dist/public'
out.mkdir(parents=True, exist_ok=True)
for item in ('routes.json', 'assets/branding/gda.svg'):
    (out / item).parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(base / item, out / item)
url = 'https://sebakine.github.io/2d-gamedev-architect-skill/'
repo = 'https://github.com/sebakine/2d-gamedev-architect-skill'
routes = json.loads((base / 'routes.json').read_text())
template = (base / 'site/index.html').read_text(encoding='utf8')
labels = 'Idea|Plan|Arte|Arquitectura|Efectos|Narrativa|Interfaz|Pruebas|Seguridad|Inicio|Reanudar|Diagnóstico|Revisión|Prototipo|Nivel|Equilibrio|Rendimiento|Depuración|Sesión de juego|Refactorización|Guardado|Exportación|Lanzamiento|Revisión iterativa|Divergencias|Resolución|Auditoría|Documentación inicial|Cambio breve'.split('|')
translations = dict(zip(routes, labels, strict=True))


def build_page(lang: str, filename: str) -> None:
    es = lang == 'es'
    page = template
    if es:
        page = re.sub(r' data-es="([^"]*)">[^<]*', r'>\1', page)
        page = page.replace('lang="en"', 'lang="es"').replace('#readme', '/blob/main/README.es.md')
        page = page.replace('href="es.html">Español', 'href="./">English')
    title = ('GDA | Skill de IA para crear videojuegos 2D y 2.5D' if es else
             'GDA | AI agent skill for 2D & 2.5D game development')
    description = ('Diseña, estructura y prueba juegos 2D/2.5D' if es else 'Design, architect and test 2D/2.5D games') + (
        ' en Godot 4, Unity, Phaser, KAPLAY y Bevy (Rust) con 12 especialistas para Claude Code, Codex, Antigravity y Cursor.'
        if es else ' in Godot 4, Unity, Phaser, KAPLAY and Bevy (Rust) with 12 studio specialists for Claude Code, Codex, Antigravity and Cursor.')
    canonical = url + (filename if es else '')
    schema = {'@context': 'https://schema.org', '@type': 'SoftwareSourceCode',
              'name': 'GDA · GameDev Architect', 'url': canonical, 'codeRepository': repo,
              'description': description, 'inLanguage': lang, 'programmingLanguage': ['Python', 'Rust'],
              'license': repo + '/blob/main/LICENSE', 'author': {'@type': 'Person', 'name': 'sebakine'}}
    head = f"""<title>{title}</title>
<meta name="description" content="{description}">
<link rel="canonical" href="{canonical}">
<link rel="alternate" hreflang="en" href="{url}">
<link rel="alternate" hreflang="es" href="{url}es.html">
<meta property="og:title" content="{title}">
<meta property="og:description" content="{description}">
<meta property="og:url" content="{canonical}">
<script type="application/ld+json">{json.dumps(schema, ensure_ascii=False)}</script>"""
    page = re.sub(r'<title>.*?name="description"[^>]+>', lambda _: head, page, flags=re.S)
    cards = []
    for route, path in routes.items():
        label = translations[route] if es else Path(path).stem[3:].replace('-', ' ')
        cards.append(f'<a href="{repo}/blob/main/{path}">{route}<span>{label}</span></a>')
    page = page.replace('<section id="cards">', '<section id="cards">' + '\n'.join(cards))
    if page.count('/blob/main/modules/') != len(routes) or canonical not in page:
        raise ValueError(f'Incomplete static guide: {filename}')
    (out / filename).write_text(page, encoding='utf8')


build_page('en', 'index.html')
build_page('es', 'es.html')
(out / 'sitemap.xml').write_text(f"""<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
<url><loc>{url}</loc></url><url><loc>{url}es.html</loc></url></urlset>""", encoding='utf8')
(out / 'llms.txt').write_text(f"""# GDA — GameDev Architect

> An MIT-licensed SKILL.md workflow, Rust CLI, and local MCP server for 2D & 2.5D game design, architecture, anti-slop audits, and QA.
> Engines: Godot 4, Unity, Phaser, KAPLAY and Bevy (Rust). Specialists: 12 studio roles. Hosts: Claude Code, Codex, Cursor, Gemini CLI and Antigravity.

> Full static AST/lexical analysis covers GDScript (.gd), C# (.cs), JS/TS and Rust/Bevy (.rs via syn), plus 69 local MCP resources (including docs/LESSONS.md failure memory) and a verified Godot 4.7 vertical-slice showcase (showcase/godot-aether-sanctum).

- [Claude Official Directory](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory)
- [English guide]({url})
- [Guía en español]({url}es.html)
- [Install]({repo}/blob/main/docs/installation.md)
- [Commands]({repo}/blob/main/docs/commands.md)
- [Benchmarks and evaluation]({repo}/blob/main/docs/evaluation.md)
- [Quality baseline and limits]({repo}/blob/main/docs/quality.md)
- [Limits]({repo}/blob/main/docs/compatibility.md)
- [Source]({repo})
""", encoding='utf8')
