![GDA · GameDev Architect](assets/branding/banner.svg)

<div align="center">

[English](README.md)　·　[Español](README.es.md)　·　[Sitio web](https://sebakine.github.io/2d-gamedev-architect-skill/)　·　[29 comandos](docs/commands.md)　·　[Versiones](https://github.com/sebakine/2d-gamedev-architect-skill/releases)

[![Quality](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml) [![MIT](https://img.shields.io/badge/license-MIT-6dfada)](LICENSE) ![Python](https://img.shields.io/badge/Python-3.10%2B-7461ed) ![Rust](https://img.shields.io/badge/Rust-CLI-e98952)

</div>

## De la idea al primer nivel jugable

GDA es una skill abierta para agentes de programación que te ayuda a diseñar, construir y probar videojuegos 2D con **Godot 4, Unity, Phaser y KAPLAY**. Empieza con una decisión concreta, como qué debe lograr el jugador, y termina cada sesión con un documento, una prueba o una tarea que puedes retomar.

| Si necesitas… | Pide al agente | Resultado |
|---|---|---|
| Acotar una idea | `/pitch` → `/plan` | Diseño de una página y dos semanas de tareas |
| Separar controles, físicas y UI | `/arch` | Responsabilidades, estados y eventos |
| Investigar tirones | `/optimize` | Comparación de tiempos de fotograma |
| Verificar una entrega | `/qa` → `/release` | Evidencias de pruebas y bloqueos pendientes |

## Empieza con /gda

[Paquetes locales para Claude Code, Codex, Antigravity y Cursor](docs/plugins.md) · [Descargas](https://github.com/sebakine/2d-gamedev-architect-skill/releases)

Cada ZIP `gda-plugin-*` incluye GDA y ocho especialistas. En Claude Code con el plugin local usa `/gda:gda`. En Codex con las skills cargadas usa `$gda`. La instalación clásica conserva su nombre largo. Elige un método por proyecto.

Para elegir la siguiente fase desde la terminal usa `gda next .`. En un juego existente sin estado te propone un diagnóstico. En un proyecto nuevo empieza por la idea. Con `gda next . /prototype` comprueba los requisitos de diseño antes de programar.

## Instalación rápida

**CLI nativa en Rust.** Descarga el ejecutable de tu plataforma en [Versiones](https://github.com/sebakine/2d-gamedev-architect-skill/releases). Descomprime el ZIP y añade la carpeta al PATH o usa `.\gda.exe` en PowerShell y `./gda` en Linux o macOS. No requiere Python.

```sh
gda hosts --root ../game
gda install --host cursor --root ../game
gda analyze ../game --json
```

Sustituye `../game` por tu proyecto. [Actualización y desinstalación con copia de seguridad](docs/cli.md).

**Sin terminal.** Descarga el ZIP compacto `GDA-*.zip` en [Versiones](https://github.com/sebakine/2d-gamedev-architect-skill/releases), descomprímelo y copia la carpeta `2d-gamedev-architect-skill` dentro del directorio indicado abajo. Abre la raíz del juego en una sesión nueva.

**Con Python 3.10 o superior.** Desde la carpeta que contiene tu proyecto, sustituye `mi-juego` por el nombre de tu carpeta real. El instalador usa la biblioteca estándar y conserva las instalaciones existentes.

```sh
git clone https://github.com/sebakine/2d-gamedev-architect-skill.git
cd 2d-gamedev-architect-skill
python scripts/install.py --host cursor --root ../mi-juego
```

| Editor | Valor de --host | Directorio dentro del juego |
|---|---|---|
| Claude Code | claude | `.claude/skills/` |
| Codex | codex | `.agents/skills/` |
| Cursor | cursor | `.cursor/skills/` |
| Windsurf | windsurf | `.windsurf/skills/` |
| Antigravity | antigravity | `.agents/skills/` |
| Otros | generic | `skills/` |

## Cómo activar GDA en tu agente

Codex y Antigravity comparten instalación. Elige una sola opción. Abre una sesión nueva en tu proyecto y añade tu objetivo al mensaje.

| Agente | Mensaje inicial |
|---|---|
| Claude Code | `/2d-gamedev-architect-skill /pitch` |
| Codex | `$2d-gamedev-architect-skill /review docs/GDD.md` |
| Antigravity | `Usa 2d-gamedev-architect-skill /plan` |
| Cursor | `Usa 2d-gamedev-architect-skill /debug` |

[Instrucciones por agente](docs/installation.md) · [Las 29 rutas](docs/commands.md)

## Primera sesión

Escribe en el chat del agente, no en la terminal:

> Usa GDA /pitch. Quiero crear un plataformas en Godot 4. Tengo seis horas por semana. El personaje debe recuperar una batería y abrir una puerta. Si cae, reinicia la sala.

Si el agente no descubre GDA, indícale la ruta del `SKILL.md` instalado. Busca `docs/GDD.md` y `docs/STATE.md` en tu juego. Confirma el alcance antes de pedir `/plan`. En una sesión nueva, usa `/resume` para recuperar la tarea activa.

Para preparar carpetas en un proyecto nuevo, ejecuta estos comandos desde el repositorio antes de iniciar la primera sesión. Usa `godot`, `unity` o `web`. Phaser y KAPLAY usan `web`.

```sh
python scripts/init_project.py --engine godot --root ../mi-juego
python scripts/doctor.py ../mi-juego
```

## Revisa un juego existente

> Usa GDA /review docs/GDD.md. Comprueba si cargar dos veces el mismo punto de control duplica las llaves. Revisa también las pruebas y deja el código intacto.

GDA compara el diseño con la escena y el código. En `docs/REVIEW.md` separa defectos reproducidos, documentación desactualizada y dudas sin verificar. Tú decides qué cambiar. Si el agente comparte el contexto del autor, el informe identifica la autorrevisión.

## Diagnostica un proyecto existente con Rust

Desde el repositorio, instala la CLI con Cargo. Sustituye la ruta por la raíz de tu juego. El diagnóstico es de solo lectura.

```sh
cargo install --path . --locked
gda doctor ../mi-juego
gda validate ../mi-juego --json
gda routes
```

`doctor` admite juegos sin inicializar. `validate` exige docs/STATE.md y detecta conflictos con el motor. [Guía de la CLI](docs/cli.md)

## Revisión por especialistas

| Ruta | Cuándo usarla |
|---|---|
| `/bootstrap` | Documentar un juego existente sin tocar el código |
| `/drift` | Comparar reglas de diseño con el comportamiento observado |
| `/review-loop` | Revisar una versión con distintas perspectivas, hasta tres rondas |
| `/resolve` | Decidir qué corregir y repetir las pruebas |
| `/audit` | Revisar arquitectura, rendimiento y riesgos de publicación |
| `/lite` | Hacer un cambio pequeño con criterios de aceptación |

> Usa GDA /review-loop para comprobar si el inventario duplica llaves tras dos recargas. Separa las pruebas de jugabilidad y QA. No cambies el código.

Cada revisor guarda un [informe JSON](templates/REVIEW_PROTOCOL.md). Ejecuta `gda report gameplay.json qa.json` para reunirlos. La CLI ordena la evidencia suministrada. El agente debe indicar si compartió contexto con el autor. La decisión final es tuya.

## Revisión de arquitectura

```sh
gda analyze ../mi-juego --markdown > revision.md
gda analyze ../mi-juego --index --json
```

El informe señala ciclos entre scripts, posibles responsabilidades mezcladas y texturas PNG grandes. Añade `GDA-Requires: src/player.ts` en una línea de `docs/GDD.md` para detectar si falta ese archivo. Los avisos requieren revisión. Solo `--index` guarda una caché local de scripts. [Alcance y límites](docs/cli.md#architecture-review).

## Rendimiento con Rust

Desde el repositorio, con Cargo instalado y una captura de tiempos en milisegundos, comprueba si el percentil 95 cumple el objetivo de 60 FPS.

```sh
cargo run --release --locked -- frames frames.csv 60
```

[Formato del CSV y resultados](docs/performance.md) · [Compatibilidad](docs/compatibility.md) · [Solución de problemas](docs/troubleshooting.md)

## Cómo conserva el contexto

El agente consulta un estado de hasta 30 líneas y carga una sola fase. Puede consultar una guía de motor y una de género cuando hacen falta. Las 29 rutas funcionan como instrucciones del chat. La detección automática depende del editor.

## Evaluación reproducible

GDA 1.0.0 superó 44 casos de enrutamiento de la CLI, 5 comprobaciones de protección de archivos y entradas, auditoría OSV de dependencias (0 avisos) y pruebas de actualización desde `v1.0.0-rc.9` en los seis hosts. La comparación de un encargo con y sin GDA reveló una prueba de aceptación ausente que corregimos en `/pitch`. [Resultados, tiempos y límites](docs/quality.md).

## Participa

[Reporta un problema](https://github.com/sebakine/2d-gamedev-architect-skill/issues/new/choose) o envía una pull request desde tu fork. Incluye el motor, los pasos para reproducirlo y las pruebas realizadas. [Guía de contribución](CONTRIBUTING.md) · [Licencia MIT](LICENSE)
