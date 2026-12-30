<div align="center">

<img src="assets/branding/gda.svg" width="76" alt="GDA">
<h1>GameDev Architect</h1>
<strong>Convierte tu asistente de IA en un estudio disciplinado de videojuegos 2D y 2.5D</strong>

[English](README.md) · [Español](README.es.md) · [Instalación](#install) · [Flujo del estudio](#workflow) · [Aether Sanctum](#showcase) · [29 Rutas](docs/commands.md) · [Web](https://sebakine.github.io/2d-gamedev-architect-skill/es.html)

[![Quality](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml) [![macOS](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/macos.yml/badge.svg)](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/macos.yml) [![Security Audit](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/security.yml/badge.svg)](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/security.yml) [![Claude Directory](https://img.shields.io/badge/Claude_Directory-Official-d97757)](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory) [![Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-51d9be)](LICENSE) [![v1.3.0](https://img.shields.io/badge/descargar-v1.3.0-7568df)](https://github.com/sebakine/2d-gamedev-architect-skill/releases/download/v1.3.0/gda-skills-standalone.zip)

</div>

**GDA equipa a tu asistente de programación con un flujo de estudio real, 12 especialistas, memoria persistente del proyecto y un verificador local en Rust** para que tu juego no termine pareciendo un proyecto genérico hecho con IA. Compatible con **Godot 4, Unity, Phaser, KAPLAY y Bevy (Rust)** en **Claude Code, Codex, Antigravity, Cursor y Windsurf**.

![Aether Sanctum en Godot 4. Un caballero salta entre plataformas iluminadas por antorchas en un santuario en ruinas.](assets/showcase/aether-sanctum.png)

*Aether Sanctum · Godot 4.7.2 · Forward+ · Captura de escritorio del [proyecto de referencia](showcase/godot-aether-sanctum) creado y verificado con GDA.*

<a id="workflow"></a>
## Por qué funciona GDA

Casi todos los juegos hechos con IA fallan por lo mismo: un script gigante que hace todo, decisiones olvidadas entre chats, arte plano y regresiones que nadie detecta. GDA evita esto con tres mecanismos:

```mermaid
flowchart LR
  Idea["Idea / Bug"] --> Route["Enrutador de 1 fase<br/>29 rutas · carga 1 módulo"]
  Route --> Studio["12 Especialistas<br/>Diseño · Arte · Código · Audio · QA"]
  Studio --> Memory["Memoria del proyecto<br/>docs/STATE.md + docs/LESSONS.md"]
  Memory --> Rust["CLI local en Rust + MCP<br/>analyze · slop · assets · graph"]
  Rust --> Gate["Compuerta humana<br/>Evidencia jugable en motor"]
```

- **Estudio coordinado de 12 especialistas ([roles](agents)):** Game Designer, Producer, Gameplay Engineer, Technical Artist, Level Designer, Narrative Designer, UI/UX Designer, Systems Designer, Sound Designer, Shader/VFX Artist, Performance Engineer y QA Engineer — convocados solo cuando la fase activa los necesita.
- **Memoria persistente sin quemar tokens ([economía](docs/token-economy.md)):** Carga un único módulo de fase, una guía de motor y una de género por turno. Las decisiones bloqueadas viven en `docs/STATE.md` (`<= 30` líneas) y los errores resueltos en `docs/LESSONS.md` para no repetir fallos.
- **Verificación local sin gastar tokens ([CLI Rust](docs/cli.md)):** Analizador estático sin conexión, grafo de dependencias, detector de anti-patrones de IA, auditores de PNG/WAV y servidor MCP local (**8 herramientas, 70 recursos, 29 prompts**).

<a id="install"></a>
## Instalación

Elige **un solo método** por proyecto y abre una sesión nueva en la raíz de tu juego:

| Método | Ideal para | Cómo empezar |
|---|---|---|
| **[Directorio Oficial de Claude](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory)** | Claude Code, Cowork y Claude apps | Instalación oficial en 1 clic (ciclo de revisión independiente) |
| **[ZIP independiente (v1.3.0)](https://github.com/sebakine/2d-gamedev-architect-skill/releases/download/v1.3.0/gda-skills-standalone.zip)** | Cero dependencias (sin Rust, Python ni Node) | Extrae las 13 carpetas (`gda` + 12 `gda-*`) directamente en la carpeta de skills de tu asistente |
| **[CLI Rust](https://github.com/sebakine/2d-gamedev-architect-skill/releases/tag/v1.3.0) / `skills.sh`** | Flujo en terminal, MCP y actualizaciones limpias | `gda install --host cursor --root .` o vista previa con `npx skills add sebakine/2d-gamedev-architect-skill --list` |

| Asistente | Carpeta destino para el ZIP | Archivo esperado del router | Primera petición |
|---|---|---|---|
| Claude Code | `.claude/skills/` | `.claude/skills/gda/SKILL.md` | `/gda /pitch` |
| Codex | `.agents/skills/` | `.agents/skills/gda/SKILL.md` | `$gda /doctor` |
| Antigravity | `.agents/skills/` | `.agents/skills/gda/SKILL.md` | `Usa GDA /plan` |
| Cursor | `.cursor/skills/` | `.cursor/skills/gda/SKILL.md` | `Usa GDA /debug` |
| Windsurf | `.windsurf/skills/` | `.windsurf/skills/gda/SKILL.md` | `Usa GDA /resume` |

Codex y Antigravity comparten `.agents/skills/`. Las rutas con barra como `/pitch` son instrucciones internas para GDA; los atajos nativos dependen de cada cliente. Consulta la [guía completa de instalación](docs/installation.md), [paquetes de plugins](docs/plugins.md) y [primera sesión](docs/getting-started.md).

## Tu primera revisión

Pega este mensaje en tu asistente dentro de cualquier juego existente:

> Usa GDA /doctor en modo de solo lectura. Identifica el motor y las pruebas de su versión. Sigue lo que ocurre al reiniciar dos veces. Señala un riesgo, el archivo que revisarías y cómo reproducirlo. Indica qué quedó sin verificar.

Por ejemplo, si al reiniciar cada moneda suma dos puntos, suele quedar un evento registrado en la escena anterior. Pide una prueba que cuente una sola respuesta por moneda antes y después de reiniciar dos veces.

<details><summary><b>¿Empiezas un juego desde cero? Copia este prompt de /pitch</b></summary>

> Usa GDA /pitch. Tengo seis horas para crear un juego de plataformas en Godot donde una linterna revela caminos ocultos. Compara dos formas de enseñar la mecánica, recomienda motor y dirección visual con evidencia, define cómo se gana y se pierde y espera mi aprobación antes de programar.

</details>

## ¿Qué puedo pedirle?

| En tus palabras | Ruta | Qué obtienes |
|---|---|---|
| Tengo una idea de juego, ¿por dónde empiezo? | [`/pitch`](modules/01-discovery-gdd.md) | 2–3 opciones concretas, motor/arte con evidencia y compuerta de aprobación |
| ¿Qué puedo terminar este fin de semana? | [`/plan`](modules/02-agile-roadmap.md) | Un hito jugable con recortes explícitos y criterios de aceptación |
| ¿Dónde quedamos? | [`/resume`](modules/11-resume.md) | Decisiones guardadas en `STATE.md` y próxima prueba a correr |
| Mi personaje atraviesa las paredes | [`/debug`](modules/18-debug.md) | Reproducción de causa raíz, revisión de colisiones y registro en `LESSONS.md` |
| Mis sprites se ven planos o tienen bordes blancos | [`/art`](modules/03-art-audio-spec.md) | Traductor visual a ajustes reales: alfa/halos, filtrado e iluminación |
| Los golpes no tienen fuerza | [`/juice`](modules/05-game-feel-juice.md) | Hitstop, anticipación, cámara, sonido y respuesta de impacto |
| El juego da tirones en el móvil | [`/optimize`](modules/17-optimize.md) | Prueba en dispositivo, draw calls/memoria y presupuesto de fotograma |
| ¿Podemos lanzar esta versión en Steam / itch.io? | [`/release`](modules/23-release.md) | Bloqueos, checklists de SteamPipe/butler, evidencia y plan de rollback |

Explora las [29 rutas](docs/commands.md), [5 guías de motores](engines) y [13 guías de géneros](genres).

<a id="showcase"></a>
## Proyectos de referencia (2D Godot 4 + 2.5D Bevy Rust)

### 1. Aether Sanctum · Acción-Plataformas 2D (Godot 4.7.2)

<p><img src="assets/showcase/entrance.png" width="49%" alt="Primera sala y cristal"> <img src="assets/showcase/portal.png" width="49%" alt="Centinela protegiendo el portal"></p>

Abre [project.godot](showcase/godot-aether-sanctum/project.godot) en Godot 4.7.2 para inspeccionar un vertical slice 2D completo (paralaje con iluminación, mapas normales, feedback de combate, rig de audio a 48 kHz y fronteras limpias de dominio/adaptadores). Las [cinco pruebas sin ventana](showcase/godot-aether-sanctum/tests/run_tests.gd) pasan limpias sin fugas al cerrar, y `gda analyze --strict` / `gda slop --strict` terminan con cero hallazgos.

### 2. Solaris Breach · Shooter 2.5D estilo DOOM (Bevy 0.17 · Rust)

<p><img src="assets/showcase/solaris-breach.png" width="49%" alt="Combate 2.5D en pasillos de Solaris Breach contra el Centinela Demoníaco con el Cañón Solar"> <img src="assets/showcase/solaris-portal.png" width="49%" alt="Portal de Extracción desbloqueado en Solaris Breach"></p>

Ejecuta `cargo run --locked` dentro de [showcase/bevy-solaris-breach](showcase/bevy-solaris-breach/README.md) para jugar un shooter 2.5D en primera persona hecho en Rust con HDR Bloom, iluminación dinámica de pasillos, sprites *billboard* 2D sin halos y audio a 48 kHz. Pasa las 5 pruebas deterministas de dominio y ECS (`MinimalPlugins` con `cargo test --locked`), `cargo clippy -- -D warnings` y todas las compuertas estrictas de `gda` (`validate`, `analyze`, `slop`, `assets`) con cero hallazgos.

## CLI local en Rust y servidor MCP

El [CLI opcional en Rust](docs/cli.md) funciona sin conexión y sin dependencias externas en ejecución. Su servidor MCP local expone **8 herramientas, 70 recursos y 29 prompts** (`gda_assets`, el enrutamiento por `intent` en `gda_next` y el recurso `boomer-shooter-25d` requieren compilación de desarrollo hasta la próxima release).

```sh
gda doctor .                  # Evidencia de motor/versión y validación de STATE.md
gda analyze . --strict        # Ciclos de dependencia, God Objects, escenas y señales rotas
gda slop . --strict           # Godot 3 antiguo, input mixto Unity, Find/logs en bucle, unwraps Bevy
gda graph . --mermaid         # Exporta el grafo de scripts (Mermaid, DOT o JSON)
```

**Novedades en rama de desarrollo** (compilando desde fuente con `cargo install --path . --locked`): `gda init --engine <godot|unity|web|bevy> [--layered]` crea una estructura mínima de juego sin Python; `gda assets . --json` audita integridad PNG, presupuestos RGBA8 y heurísticas opcionales de transparencia falsa/halo alfa/paleta; `gda audio . --strict` audita cabeceras WAV, clipping, silencio y frecuencia de muestreo; `gda slop` ya cubre 12 reglas deterministas por motor (incluyendo bucles `requestAnimationFrame` en HTML5 Canvas); y `gda next --intent "el juego se cierra"` mapea frases en español o inglés a la ruta respetando el estado.

[Pruebas por motor](docs/VERSION-SUPPORT.md) · [GitHub Actions](docs/action.md) · [Fluidez FPS](docs/performance.md) · [CLI y MCP](docs/cli.md) · [Solución de problemas](docs/troubleshooting.md) · [FAQ](docs/faq.md) · [Compatibilidad](docs/compatibility.md) · [Hoja de ruta](ROADMAP.md)

## Contribuir y seguridad

[Abre un issue](https://github.com/sebakine/2d-gamedev-architect-skill/issues/new/choose) con la versión del motor y los pasos para reproducir, reporta vulnerabilidades de forma privada según [SECURITY.md](SECURITY.md) o [envía una pull request](CONTRIBUTING.md) con un cambio acotado y una [prueba](TESTING.md).

[Apache-2.0 (Core)](LICENSE) · [Licencia Showcases](showcase/LICENSE-SHOWCASE.md) · [NOTICE](NOTICE) · [sebakine](https://github.com/sebakine)
