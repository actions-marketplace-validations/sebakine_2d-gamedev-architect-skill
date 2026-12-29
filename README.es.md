![GDA · GameDev Architect](assets/branding/banner.svg)

<div align="center">

### Lleva tu idea de videojuego 2D o 2.5D a un nivel jugable — sin código espagueti de IA

[English](README.md) · [Español](README.es.md) · [Claude Directory](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory) · [Sitio web](https://sebakine.github.io/2d-gamedev-architect-skill/) · [29 comandos](docs/commands.md) · [Ejemplos](examples/godot-battery-room/docs/GDD.md) · [Versiones](https://github.com/sebakine/2d-gamedev-architect-skill/releases)

[![Claude Directory](https://img.shields.io/badge/Claude%20Directory-Instalar%20Plugin-d97757)](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory) [![Quality](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml) [![MIT](https://img.shields.io/badge/license-MIT-6dfada)](LICENSE) ![Rust CLI](https://img.shields.io/badge/Rust-CLI%20%2B%20MCP-e98952) ![Motores](https://img.shields.io/badge/Motores-Godot%204%20%7C%20Unity%20%7C%20Phaser%20%7C%20KAPLAY%20%7C%20Bevy-7461ed)

</div>

---

## ¿GDA sirve para ti?

Desarrollar un juego 2D con agentes de IA suele romperse al **día 3**: la IA olvida decisiones de diseño, mezcla versiones del motor, mete controles + físicas + UI en un archivo gigante de 800 líneas y rompe lo que ya funcionaba al agregar una mecánica nueva.

**GDA (GameDev Architect)** es una **skill open-source + CLI nativo en Rust + servidor MCP local** que le da a tu agente de IA un flujo profesional de estudio indie, tanto si empiezas desde cero como si ya tienes un juego avanzado.

| Sin GDA | Con GDA |
|---|---|
| Alcance infinito — nunca terminas un nivel | Acota **1 nivel jugable en 2 semanas** (`/pitch` → `/plan`) |
| La IA olvida decisiones entre sesiones | Memoria compacta de **≤30 líneas (`docs/STATE.md`)** con decisiones bloqueadas (`/resume`) |
| *God Objects* de 800 líneas y escenas rotas | Arquitectura limpia (`/arch`) + **analizador estático en Rust** (`gda analyze`) |
| Quema tokens cargando instrucciones gigantes | Carga **1 fase + 1 motor + 1 género** por turno (~84% menos contexto) |
| Respuestas de "confía en mí, funciona" | Revisiones basadas en evidencia (`/review-loop`, `gda report --sarif`) y control de FPS |

![Flujo de estudio GDA](assets/branding/workflow-es.svg)

---

## Inicio rápido en 60 segundos

Elige **un solo método** de instalación y abre la carpeta de tu juego en tu editor de IA (**Claude Code, Antigravity, Cursor, Codex o Windsurf**).

### Paso 1 — Instala GDA

**Opción A · Directorio Oficial de Claude (1 clic en Claude Code, Cowork y Claude apps)**
Instala directamente desde el **[Directorio Oficial de Plugins de Claude](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory)**, o ejecuta en Claude Code:
```sh
/plugin install gda --marketplace sebakine/2d-gamedev-architect-skill
```

**Opción B · CLI nativo en Rust (Offline · Sin instalar Python)**
Descarga el ZIP de tu sistema en [Versiones](https://github.com/sebakine/2d-gamedev-architect-skill/releases) (o instala con `cargo install --path . --locked`) y ejecuta:
```sh
gda install --host cursor --root ../mi-juego
gda next ../mi-juego
```

<details>
<summary><b>Más opciones de instalación:</b> Servidor MCP (<code>gda mcp</code>), ZIP sin terminal o Python</summary>

* **Servidor MCP local** (expone 7 herramientas, 61 recursos y 29 prompts a Antigravity, Claude Code, Cursor o Codex):
  ```sh
  gda mcp config --host claude
  ```
* **Sin terminal (ZIP)**: Descarga `gda-plugin-*.zip` desde [Versiones](https://github.com/sebakine/2d-gamedev-architect-skill/releases) y descomprímelo en la carpeta de skills de tu editor:
  * Claude Code: `.claude/skills/` · Codex / Antigravity: `.agents/skills/` · Cursor: `.cursor/skills/` · Windsurf: `.windsurf/skills/`
* **Con Python 3.10+** (solo biblioteca estándar):
  ```sh
  git clone https://github.com/sebakine/2d-gamedev-architect-skill.git
  cd 2d-gamedev-architect-skill
  python scripts/install.py --host antigravity --root ../mi-juego
  ```
Ver [Guía de instalación](docs/installation.md) y [Guía de plugins](docs/plugins.md).

</details>

### Paso 2 — Envía tu primer mensaje al agente

En el chat de tu agente dentro de tu proyecto de juego, escribe:

> **Si empiezas un juego nuevo:**
> `Usa GDA /pitch. Tengo 6 horas por semana para un plataformas en Godot 4. El jugador toma una batería y abre una puerta. Si cae, reinicia la sala.`

> **Si ya tienes un juego en marcha:**
> `Usa GDA /doctor y /review docs/GDD.md. Comprueba si cargar un checkpoint dos veces duplica llaves. Deja el código intacto.`

### Paso 3 — Verifica tu proyecto en segundos con `gda`

```sh
gda analyze ../mi-juego --index --strict   # Ciclos, God Objects, señales/recursos rotos en .tscn, GUIDs Unity, PNG/WAV pesados
gda slop ../mi-juego --strict              # Detecta AI-slop de motor (APIs Godot 3, Find/logs en bucle, panics Bevy)
gda graph ../mi-juego --mermaid            # Exporta el grafo de dependencias en Mermaid
gda frames frames.csv 60 --json            # Verifica si el percentil 95 cumple 60 FPS
```

---

## Qué puedes hacer con GDA

| Necesidad | Comando / Herramienta | Qué obtienes |
|---|---|---|
| Acotar un primer nivel realista | `/pitch` → `/plan` | GDD de 1 página + roadmap jugable de 2 semanas |
| Diseñar código limpio y mantenible | `/arch` → `/prototype` | Componentes desacoplados, estados FSM y contratos |
| Lograr buen *Game Feel* | `/juice`, `/level`, `/balance` | *Coyote time*, *hitstop*, ritmo y listas de ajuste |
| Auditar un juego existente | `/doctor`, `/bootstrap`, `/drift` | Diagnóstico de solo lectura comparando GDD vs escenas |
| Revisión por especialistas | `/review-loop`, `gda report --sarif` | Reportes separados por rol + SARIF para GitHub Code Scanning |
| Bloquear mala arquitectura en CI | `gda analyze --strict`, [action.yml](action.yml) | Falla PRs ante ciclos, *God Objects*, escenas rotas y assets pesados |
| Evitar que la IA corrompa el estado | `gda state set`, `gda mcp` | Ediciones atómicas en `docs/STATE.md` respetando claves `Locked` |

**Motores soportados (5):** Godot 4 · Unity · Phaser · KAPLAY · Bevy (Rust) — escritorio, web, móvil y 2.5D/HD-2D
**Guías de género incluidas (12):** Platformer · Metroidvania · Roguelike · Top-Down RPG · Tower Defense · Bullet-Hell · Card Game · Farming Sim · Puzzle · Survival · Endless Runner · Visual Novel
**Roles especialistas incluidos (12):** Game Designer · Producer · Gameplay Engineer · Level Designer · Technical Artist · Narrative Designer · QA Engineer · Performance Engineer · Sound Designer · Shader & VFX Artist · Systems Designer · UI/UX Designer

---

## Proyectos de referencia completos

Mira cómo luce un proyecto real estructurado con GDA (`GDD.md`, `ARCHITECTURE.md`, `STATE.md`, `REVIEW.md` + escenas y scripts limpios):

* **Godot 4:** [examples/godot-battery-room](examples/godot-battery-room/docs/GDD.md)
* **Phaser (TypeScript):** [examples/phaser-dash-arena](examples/phaser-dash-arena/docs/GDD.md)
* **Unity (C#):** [examples/unity-tile-puzzle](examples/unity-tile-puzzle/docs/GDD.md)

---

## Agrega GDA a tu CI en GitHub en 5 líneas

```yaml
- uses: sebakine/2d-gamedev-architect-skill@v1.2.0
  with:
    root: .
    strict: true
```

---

## Preguntas frecuentes (FAQ rápido)

<details>
<summary><b>¿GDA hace un buen videojuego por mí automáticamente?</b></summary>
Ninguna IA reemplaza tu dirección creativa. GDA elimina el 90% de los problemas técnicos y de alcance que matan proyectos indie (código espagueti, escenas rotas, pérdida de contexto, alcance infinito) para que llegues mucho más rápido a un nivel jugable y pulido.
</details>

<details>
<summary><b>¿Puedo usarlo en un juego que ya empecé?</b></summary>
Sí. Ejecuta <code>gda doctor .</code> o pide a tu agente <code>/doctor</code> o <code>/bootstrap</code>. GDA inspecciona tu proyecto Godot, Unity, Phaser, KAPLAY o Bevy en modo solo lectura antes de tocar una sola línea de código.
</details>

<details>
<summary><b>¿Consume demasiados tokens de mi plan de IA?</b></summary>
No, está diseñado justo para ahorrar tokens. Lee un archivo <code>docs/STATE.md</code> de máximo 30 líneas y carga solo 1 módulo de fase por turno (mediana de ~1,487 tokens frente a ~9,545 cargando todo). Ver <a href="docs/token-economy.md">Economía de tokens</a>.
</details>

<details>
<summary><b>¿Necesito tener Rust o Python instalado?</b></summary>
No. Puedes descargar el binario precompilado <code>gda</code> o el ZIP <code>gda-plugin-*.zip</code> directo desde <a href="https://github.com/sebakine/2d-gamedev-architect-skill/releases">Versiones</a>, o instalarlo desde el Marketplace de Claude Code.
</details>

<details>
<summary><b>¿Con qué editores de IA funciona?</b></summary>
Claude Code, Antigravity, Cursor, Codex, Windsurf y cualquier agente compatible con <code>SKILL.md</code> o Model Context Protocol (<code>gda mcp</code>). Ver <a href="docs/compatibility.md">Compatibilidad</a>.
</details>

---

## Documentación y comunidad

* [Los 29 comandos](docs/commands.md) · [Guía de CLI y MCP](docs/cli.md) · [Rendimiento y FPS](docs/performance.md) · [Calidad y benchmarks](docs/quality.md) · [Solución de problemas](docs/troubleshooting.md)
* [Reportar un problema](https://github.com/sebakine/2d-gamedev-architect-skill/issues/new/choose) · [Guía de contribución](CONTRIBUTING.md) · [Licencia MIT](LICENSE)
