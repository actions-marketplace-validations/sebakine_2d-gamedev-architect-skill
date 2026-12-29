<div align="center">

<img src="assets/branding/gda.svg" width="72" alt="GDA">
<h1>GameDev Architect</h1>
<strong>Una skill de IA para desarrollar videojuegos 2D y 2.5D</strong>

[English](README.md) · [Español](README.es.md) · [Instalación](#install) · [Aether Sanctum](#showcase) · [29 rutas](docs/commands.md) · [Web](https://sebakine.github.io/2d-gamedev-architect-skill/es.html)

[![Quality](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml) [![Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-51d9be)](LICENSE) [![v1.3.0](https://img.shields.io/badge/descargar-v1.3.0-7568df)](https://github.com/sebakine/2d-gamedev-architect-skill/releases/download/v1.3.0/gda-skills-standalone.zip)

</div>

**GDA ayuda a tu asistente de programación a diseñar un nivel jugable, diagnosticar errores y revisar una versión del juego.** Usa los archivos del proyecto para recordar las decisiones entre sesiones. Incluye guías de **Godot 4, Unity, Phaser, KAPLAY y Bevy (Rust)**.

![Aether Sanctum en Godot 4. Un caballero salta entre plataformas iluminadas por antorchas en un santuario en ruinas.](assets/showcase/aether-sanctum.png)

*Aether Sanctum · Godot 4.7.2 · Forward+ · Captura de escritorio del [proyecto de referencia](showcase/godot-aether-sanctum).*

<a id="install"></a>
## Instalación

1. **[Descarga el ZIP de la skill](https://github.com/sebakine/2d-gamedev-architect-skill/releases/download/v1.3.0/gda-skills-standalone.zip)** desde la [versión 1.3.0](https://github.com/sebakine/2d-gamedev-architect-skill/releases/tag/v1.3.0). Funciona sin Rust, Python ni Node.
2. Extrae las 13 carpetas directamente en la ubicación indicada dentro de tu juego. Mantén la skill principal junto a sus 12 especialistas.
3. Abre una sesión nueva en la carpeta del juego. Selecciona la skill o indica al asistente el archivo de la tabla.

| Asistente | Archivo después de extraer | Primera petición |
|---|---|---|
| Claude Code | `.claude/skills/gda/SKILL.md` | `/gda /pitch` |
| Codex | `.agents/skills/gda/SKILL.md` | `$gda /doctor` |
| Antigravity | `.agents/skills/gda/SKILL.md` | `Usa GDA /plan` |
| Cursor | `.cursor/skills/gda/SKILL.md` | `Usa GDA /debug` |

Codex y Antigravity comparten una copia. Las rutas con barra son instrucciones para GDA. Los atajos nativos dependen del asistente.

<details><summary><b>Instalación en un comando con el CLI Rust, skills.sh y plugins</b></summary>

Con el [ejecutable gda](https://github.com/sebakine/2d-gamedev-architect-skill/releases/tag/v1.3.0) en PATH, ejecuta esto desde tu juego. Puedes sustituir `cursor` por `claude`, `codex`, `antigravity` o `windsurf`.

```sh
gda install --host cursor --root .
```

Este método instala una skill portátil llamada `2d-gamedev-architect-skill`. Elige un solo método por proyecto.

[Claude Directory](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory) · [skills.sh / Python](docs/installation.md) · [Plugins](docs/plugins.md) · [MCP](docs/cli.md)

</details>

## Tu primera revisión

> Usa GDA /doctor en modo de solo lectura. Identifica el motor y las pruebas de su versión. Sigue lo que ocurre al reiniciar dos veces. Señala un riesgo, el archivo que revisarías y cómo reproducirlo. Indica qué quedó sin verificar.

Por ejemplo, si al reiniciar cada moneda suma dos puntos, podría quedar un evento registrado en la escena anterior. Pide una prueba que cuente una sola respuesta por moneda antes y después de reiniciar dos veces.

<details><summary>¿Empiezas un juego? Copia este mensaje</summary>

> Usa GDA /pitch. Tengo seis horas para crear un juego de plataformas en Godot donde una linterna revela caminos ocultos. Compara dos formas de enseñar la mecánica, define cómo se gana y se pierde y espera mi aprobación antes de programar.

</details>

## ¿Qué puedo pedirle?

| En tus palabras | Ruta | Qué obtienes |
|---|---|---|
| ¿Qué puedo terminar este fin de semana? | [`/plan`](modules/02-agile-roadmap.md) | Un objetivo jugable y qué dejar fuera |
| ¿Dónde quedamos? | [`/resume`](modules/11-resume.md) | Decisiones guardadas y próxima prueba |
| Mi personaje atraviesa las paredes | [`/debug`](modules/18-debug.md) | Pasos para reproducirlo y comprobar colisiones |
| Mis sprites tienen bordes blancos | [`/art`](modules/03-art-audio-spec.md) | Revisión de transparencia, filtrado y atlas |
| Los golpes no tienen fuerza | [`/juice`](modules/05-game-feel-juice.md) | Ajustes de ritmo, sonido y efectos |
| El juego da tirones en el móvil | [`/optimize`](modules/17-optimize.md) | Prueba en dispositivo y presupuesto por fotograma |
| ¿Podemos lanzar esta versión? | [`/release`](modules/23-release.md) | Bloqueos, pruebas y plan de recuperación |

GDA selecciona una de [29 rutas](docs/commands.md) y consulta los [roles](agents) necesarios. El juego guarda decisiones en `docs/STATE.md` y soluciones en `docs/LESSONS.md`. Tú apruebas los cambios y evalúas el resultado en el motor.

<a id="showcase"></a>
## Aether Sanctum

<p><img src="assets/showcase/entrance.png" width="49%" alt="Primera sala y cristal"> <img src="assets/showcase/portal.png" width="49%" alt="Centinela protegiendo el portal"></p>

Abre [project.godot](showcase/godot-aether-sanctum/project.godot) en Godot 4.7.2. Reúne tres cristales y llega al portal. Las [cinco pruebas sin ventana](showcase/godot-aether-sanctum/tests/run_tests.gd) cubren saltos, combate y reinicios. Sigue en revisión un [aviso de audio al cerrar](docs/baseline-96bbd5b.md).

## Diagnóstico local y MCP

El [CLI opcional en Rust](docs/cli.md) revisa dependencias y errores frecuentes. El servidor MCP local ofrece 8 herramientas, 69 recursos y 29 prompts (`gda_assets` requiere compilación de desarrollo).

```sh
gda doctor .
gda analyze . --json
gda slop . --strict
gda graph . --mermaid
```

**Solo en desarrollo.** `gda assets . --json` revisa PNG y `gda next . --intent "el juego se cierra"` sugiere una ruta. Ambas funciones requieren compilar este código. Las descargas 1.3.0 son anteriores a estos cambios.

[Pruebas por motor](docs/VERSION-SUPPORT.md) · [GitHub Actions](docs/action.md) · [FPS](docs/performance.md) · [MCP](docs/cli.md) · [FAQ](docs/faq.md) · [Compatibilidad](docs/compatibility.md)

## Contribuir

[Abre un issue](https://github.com/sebakine/2d-gamedev-architect-skill/issues/new/choose) con la versión del motor y los pasos para reproducir el problema o [envía una pull request](CONTRIBUTING.md) con un cambio concreto y una [prueba](TESTING.md).

[Apache-2.0](LICENSE) · [NOTICE](NOTICE) · [sebakine](https://github.com/sebakine)
