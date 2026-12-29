![GDA · GameDev Architect](assets/branding/banner.svg)

<div align="center">

### Diseña, construye y revisa un nivel 2D o 2.5D con tu agente de IA

[English](README.md) · [Español](README.es.md) · [Claude Directory](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory) · [Sitio web](https://sebakine.github.io/2d-gamedev-architect-skill/) · [29 comandos](docs/commands.md) · [Compatibilidad](docs/compatibility.md) · [Versiones](https://github.com/sebakine/2d-gamedev-architect-skill/releases)

[![Claude Directory](https://img.shields.io/badge/Claude%20Directory-Instalar%20Plugin-d97757)](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory) [![Quality](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml) [![Quality (macOS)](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/macos.yml/badge.svg)](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/macos.yml) [![MIT](https://img.shields.io/badge/license-MIT-6dfada)](LICENSE) ![Rust CLI](https://img.shields.io/badge/Rust-CLI%20%2B%20MCP-e98952) ![Motores](https://img.shields.io/badge/Motores-Godot%204%20%7C%20Unity%20%7C%20Phaser%20%7C%20KAPLAY%20%7C%20Bevy-7461ed)

</div>

---

## ¿GDA sirve para ti?

**GameDev Architect** es una skill de código abierto para agentes de IA. Ayuda a definir el primer nivel jugable, recordar decisiones de diseño y revisar un juego existente. La CLI opcional en Rust permite ejecutar diagnósticos locales e incluye un servidor MCP.

| Objetivo | Por dónde empezar |
|---|---|
| Co-crear un juego nuevo | `/pitch` propone 2–3 alternativas creativas, recomienda motor y dirección visual con evidencia y espera tu aprobación antes de programar. |
| Retomar sin repetir errores | `/resume` lee `docs/STATE.md` (<=30 líneas), la memoria de fallas `docs/LESSONS.md` y el grafo `.gda-index.json`. |
| Revisar código y arte | Panel cruzado de estudio: `/review` y `/qa` combinan `gda analyze` + `gda slop` + inspección de capturas reales del motor. |
| Controlar el contexto | Carga la fase activa y consulta el grafo en lugar de re-escanear el repositorio entero. [Medición y evidencia](docs/quality.md) |
| Comprobar una versión | Registra evidencias y mide tiempos de fotograma con `gda frames`. |

![Flujo de estudio GDA](assets/branding/workflow-es.svg)

---

## Inicio rápido

Elige **un solo método** de instalación y abre la carpeta de tu juego en tu editor de IA (**Claude Code, Antigravity, Cursor, Codex o Windsurf**).

### Paso 1 — Instala GDA

**A · Directorio de plugins de Claude**
Instala directamente desde el **[Directorio Oficial de Plugins de Claude](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory)**, o ejecuta en Claude Code:
```sh
/plugin install gda --marketplace sebakine/2d-gamedev-architect-skill
```

**B · CLI en Rust**
Descarga el binario desde [GitHub Releases](https://github.com/sebakine/2d-gamedev-architect-skill/releases) y agrega su carpeta al PATH, o compila desde la raíz en Windows/Linux/macOS con `cargo install --path . --locked`. Después, abre la carpeta del juego y ejecuta
```sh
gda install --host cursor --root .  # Para Windsurf, cambia cursor por windsurf
gda next .
```

<details>
<summary><b>Más opciones de instalación:</b> Servidor MCP (<code>gda mcp</code>), ZIP sin terminal o Python</summary>

* **Servidor MCP local** (expone 7 herramientas, 69 recursos con 8 plantillas incluidas y 29 prompts en v1.3.0 a Antigravity, Claude Code, Cursor o Codex):
  ```sh
  gda mcp config --host claude
  ```
* **Instalación manual** — Extrae `gda-skills-standalone.zip` directamente en la carpeta de skills de tu editor (o copia las 13 carpetas dentro de `skills/` de un ZIP de plugin en [GitHub Releases](https://github.com/sebakine/2d-gamedev-architect-skill/releases)) de modo que `gda/SKILL.md` quede directamente dentro de:
  * Claude Code → `.claude/skills/` · Codex / Antigravity → `.agents/skills/` · Cursor → `.cursor/skills/` · Windsurf → `.windsurf/skills/`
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

### Paso 3 — Verifica tu proyecto con `gda`

```sh
gda analyze . --strict   # Ciclos, God Objects, señales/recursos rotos en .tscn, GUIDs Unity, PNG/WAV pesados
gda slop . --strict              # Detecta AI-slop de motor (APIs Godot 3, Find/logs en bucle, panics Bevy)
gda graph . --mermaid            # Exporta el grafo de dependencias en Mermaid
gda frames frames.csv 60 --json            # Verifica si el percentil 95 cumple 60 FPS
```

---

## Qué puedes hacer con GDA

| Necesidad | Comando / Herramienta | Qué obtienes |
|---|---|---|
| Co-crear desde una idea inicial | `/pitch` → `/plan` | 2–3 alternativas creativas, elección de motor con evidencia y plan aprobado |
| Lograr arte 2D/2.5D y audio reales | `/art`, `/juice` | Estándar anti-coder-art (normal maps, iluminación, shaders, buses 48 kHz) |
| Diseñar código limpio y mantenible | `/arch` → `/prototype` | Componentes SOLID desacoplados, estados FSM y prueba graybox |
| No repetir errores ya resueltos | `docs/LESSONS.md`, `gda analyze --index` | Memoria de fallas persistente + grafo incremental de dependencias (`.gda-index.json`) |
| Panel cruzado de estudio | `/review`, `/qa`, `/review-loop`, `gda report --sarif` | `Tests ≠ Done`: pruebas + inspección de capturas reales del motor + SARIF |
| Registrar y proteger decisiones | `gda state set`, `gda mcp` | Actualización atómica de `docs/STATE.md` con `--unlock` por clave |

**Guías de motores (5)** · Godot 4 · Unity · Phaser · KAPLAY · Bevy (Rust). `analyze` y `graph` analizan módulos e imports `.rs` vía `syn`, junto con reglas `slop` para Bevy.

**Guías de género incluidas (12):** Platformer · Metroidvania · Roguelike · Top-Down RPG · Tower Defense · Bullet-Hell · Card Game · Farming Sim · Puzzle · Survival · Endless Runner · Visual Novel
**Roles especialistas incluidos (12):** Game Designer · Producer · Gameplay Engineer · Level Designer · Technical Artist · Narrative Designer · QA Engineer · Performance Engineer · Sound Designer · Shader & VFX Artist · Systems Designer · UI/UX Designer

---

## Caso de referencia jugable y proyectos de prueba

- **[Aether Sanctum](showcase/godot-aether-sanctum/docs/GDD.md)** (`showcase/godot-aether-sanctum/`): Vertical slice jugable de 4 cámaras en Godot 4.7 Forward+ (Metroidvania 2D) con arte ilustrado, normal maps Sobel (`CanvasTexture`), sombras `PointLight2D`, ACES HDR bloom, shaders GLSL propios, buses de audio 48 kHz, `5/5` tests headless y `0` hallazgos en `gda validate`, `gda analyze --strict` y `gda slop --strict`.
- Los [proyectos de prueba](TESTING.md) mínimos en `examples/` validan diagnósticos de la CLI y son intencionalmente juegos incompletos.

---

## Agrega GDA a GitHub Actions

Agrega este paso después de descargar el repositorio. Requiere Cargo, Bash y Python 3. Ejecuta `gda analyze` (con `slop`, `index` opcionales y salida SARIF conservada aunque falle).

```yaml
- uses: sebakine/2d-gamedev-architect-skill@v1.3.0
  with:
    root: .
    strict: true
    slop: true
```

Ver [referencia de la Action](docs/action.md) para entradas, caché y salida SARIF.

---

## Preguntas frecuentes (FAQ rápido)

<details>
<summary><b>¿GDA hace un buen videojuego por mí automáticamente?</b></summary>
GDA orienta el diseño y las pruebas. Tú decides qué se siente bien al jugar y qué cambios aceptar.
</details>

<details>
<summary><b>¿Puedo usarlo en un juego que ya empecé?</b></summary>
Sí. Ejecuta <code>gda doctor .</code> para un diagnóstico de solo lectura. Si pides <code>/bootstrap</code>, el agente puede crear documentación.
</details>

<details>
<summary><b>¿Consume demasiados tokens de mi plan de IA?</b></summary>
GDA ahorra contexto en proyectos reales mediante tres pilares: carga de una sola fase (~1.654 tokens de mediana frente a 11.690 con los 29 módulos, ~86 % menos), grafo incremental <code>.gda-index.json</code> para leer solo archivos afectados y memoria de fallas <code>docs/LESSONS.md</code> para no repetir bugs. Ver <a href="docs/evaluation.md">benchmarks y límites</a>.
</details>

<details>
<summary><b>¿Necesito tener Rust o Python instalado?</b></summary>
El plugin funciona sin ambos. La CLI opcional tiene un ejecutable para Windows x64 en v1.2.0. Compilar desde el código fuente requiere Rust y Cargo.
</details>

<details>
<summary><b>¿Con qué editores de IA funciona?</b></summary>
Claude Code, Antigravity, Cursor, Codex y Windsurf. Consulta los <a href="docs/compatibility.md">límites de cada integración</a>.
</details>

---

## Documentación y comunidad

* [Los 29 comandos](docs/commands.md) · [Guía de CLI y MCP](docs/cli.md) · [Rendimiento y FPS](docs/performance.md) · [Evaluación y benchmarks](docs/evaluation.md) · [Línea base de calidad](docs/quality.md) · [Solución de problemas](docs/troubleshooting.md)
* [Reportar un problema](https://github.com/sebakine/2d-gamedev-architect-skill/issues/new/choose) · [Guía de contribución](CONTRIBUTING.md) · [Licencia MIT](LICENSE)
