<p align="center"><img width="110" src="assets/branding/gda.svg" alt="GDA"></p>
<h1 align="center">GDA · GameDev Architect</h1>
<p align="center"><strong>Diseña. Construye. Prueba. Publica.</strong></p>
<p align="center"><a href="https://sebakine.github.io/2d-gamedev-architect-skill/">Website</a> · <a href="docs/commands.md">23 commands</a> · <a href="https://github.com/sebakine/2d-gamedev-architect-skill/releases">Releases</a> · <a href="CONTRIBUTING.md">Contributing</a></p>

[![Quality](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml)
![MIT](https://img.shields.io/github/license/sebakine/2d-gamedev-architect-skill)
![Version](https://img.shields.io/github/v/release/sebakine/2d-gamedev-architect-skill?include_prereleases)

[English](README.md) · **Español** · [Descargar ZIP](https://github.com/sebakine/2d-gamedev-architect-skill/archive/refs/heads/main.zip) · [Sugerencias](https://github.com/sebakine/2d-gamedev-architect-skill/issues)

## Skill de IA para crear videojuegos 2D con Godot 4, Unity y HTML5

Convierte una idea en un nivel jugable con un objetivo claro, una condición de derrota y un reinicio funcional. Esta **skill de desarrollo de videojuegos 2D** guía a tu agente de programación desde el diseño inicial hasta las pruebas y la preparación del lanzamiento.

Puedes usarla en proyectos de Godot 4, Unity y juegos web con Phaser o KAPLAY, incluidos los destinados a móviles. Tú eliges el motor y el editor. La skill aporta instrucciones, ejemplos de código y un inicializador opcional en Python.

Desde el repositorio, instala solo la skill en tu juego con Python 3.10+. Sustituye cursor por windsurf, antigravity o generic.

```sh
python scripts/install.py --host cursor --root ../game
```

[Phaser · Catch](https://sebakine.github.io/2d-gamedev-architect-skill/examples/phaser-arcade/) · [KAPLAY · Tap](https://sebakine.github.io/2d-gamedev-architect-skill/examples/kaplay-mobile/) · [Demo](https://sebakine.github.io/2d-gamedev-architect-skill/#demo) · [Godot](examples/godot-platformer) · [Unity](examples/unity-topdown/README.md)

<img src="assets/phaser-arcade.png" width="220" alt="Phaser Catch"> <img src="assets/kaplay-mobile.png" width="210" alt="KAPLAY Tap">

[Compatibilidad](docs/compatibility.md) · [FAQ](docs/faq.md) · [Roadmap](ROADMAP.md) · [Testing](TESTING.md) · [Docs](docs/commands.md)

## ¿Qué problemas resuelve?

- **El proyecto crece y nunca terminas un nivel.** Planifica dos semanas según tus horas disponibles. Primero prueba una experiencia completa y deja el contenido adicional en una lista de pendientes.
- **Tienes que repetir las decisiones en cada conversación.** El agente guarda motor, resolución, píxeles por unidad, género y sprint en `docs/STATE.md`. Consulta solo el módulo de la fase activa para reducir el consumo de contexto.
- **El personaje controla también el sonido, los menús y la cámara.** Separa responsabilidades mediante componentes, eventos y máquinas de estados fáciles de probar.
- **El juego carga en el navegador pero no responde.** Comprueba con Playwright que el salto se ejecuta, mide los fotogramas renderizados y detecta errores de consola.

## Instalación

1. [Descarga el ZIP](https://github.com/sebakine/2d-gamedev-architect-skill/archive/refs/heads/main.zip), descomprímelo y elimina el sufijo `-main` de la carpeta. También puedes usar Git.

   ```sh
   git clone https://github.com/sebakine/2d-gamedev-architect-skill.git
   ```

2. Copia la carpeta `2d-gamedev-architect-skill` completa, sin los metadatos de Git, en **una** de estas ubicaciones dentro de tu juego.

| Agente | Carpeta de destino |
|---|---|
| Cursor | `.cursor/skills/` |
| Windsurf | `.windsurf/skills/` |
| Antigravity | `.agents/skills/` |
| Otros agentes compatibles con SKILL.md | Directorio de skills configurado en tu editor |

3. Abre la raíz del juego en una sesión nueva. Pide al agente que use la skill por su nombre. Si no la detecta, indica la ruta de `SKILL.md`. Las instrucciones como `/pitch` se escriben en el chat del agente.

### Inicialización opcional con Python 3.10 o superior

Desde la carpeta del repositorio, ejecuta este ejemplo para preparar un proyecto web sin instalar dependencias adicionales.

```sh
python scripts/init_project.py --engine web --root ../escarabajo
```

| Valor de --engine | Componentes | Pruebas |
|---|---|---|
| godot | features | test/unit |
| unity | Assets/Game/Features | Assets/Tests/EditMode |
| web | src/features | tests |

El script crea documentos de diseño, planificación, estado y archivos de datos. Conserva los archivos existentes. Sin `--root` usa el directorio actual. Para Phaser o KAPLAY utiliza `web` y registra el framework en `Framework`. Crea el proyecto ejecutable con tu motor o herramienta de compilación habitual.

## Ejemplo práctico

> Usa 2d-gamedev-architect-skill con /pitch. Tengo seis horas a la semana para un plataformas móvil en Phaser. Un escarabajo recoge una batería y abre una puerta. Si cae, reinicia la sala. Quiero veinte niveles.

El agente prepara un documento de diseño y evalúa la viabilidad. En dos semanas tienes 12 horas. Si reservas tres para integración, quedan nueve para la primera sala. Los otros 19 niveles quedan pendientes hasta validar el primero.

| Fase | Resultado |
|---|---|
| /pitch | Documento de diseño (GDD), victoria y derrota |
| /plan | Sprints semanales y tablero Kanban |
| /art | Pixel art, hojas de sprites, zonas seguras y audio reactivo |
| /arch | Física del salto y máquinas de estados en GDScript y C# |
| /juice | Pausa de impacto, vibración de cámara y partículas |
| /narrative | Diálogos en JSON y misiones en CSV |
| /ui | Interfaz accesible y controles táctiles |
| /qa | Balance de combate y pruebas con GUT, Unity Test Framework y Playwright |
| /security | Integridad de partidas y lista de publicación |

## Cómo retomar el trabajo

```mermaid
flowchart LR
  A[Petición] --> B[Leer estado]
  B --> C[Elegir un módulo]
  C --> D[Crear o probar]
  D --> E[Actualizar estado]
  E --> F[Cerrar fase]
```

El enrutador tiene un presupuesto inferior a 1500 tokens. El estado ocupa hasta 30 líneas de clave=valor. `Locked` identifica las decisiones confirmadas, `Phase` indica la fase y `Next` guarda el siguiente paso. Si el agente conserva los módulos anteriores, inicia una conversación nueva al cambiar de fase. Puedes pedir respuestas en español y mantener los identificadores técnicos estables.

## Pruebas web con Playwright

Si dispones de la integración, proporciona la URL del juego y pide `/qa`. Para ejecutar la prueba localmente, copia el ejemplo TypeScript del [módulo de calidad](modules/08-qa-playwright-balance.md) en `tests/slice.spec.ts`. Añade al canvas de prueba los indicadores de carga, fotogramas y saltos que describe el módulo. Retíralos antes de publicar.

Sirve la compilación web en el puerto 8080 o configura `GAME_URL`. Desde el proyecto con Node.js y npm ejecuta lo siguiente.

```sh
npm install --save-dev @playwright/test @types/node
npx playwright install chromium
npx playwright test tests/slice.spec.ts --workers=1 --reporter=html
npx playwright show-report
```

Revisa la captura y las métricas. Desactiva el salto en una copia de prueba para confirmar que el test falla. Verifica también el rendimiento en móviles físicos.

## Cómo contribuir

[Abre una incidencia](https://github.com/sebakine/2d-gamedev-architect-skill/issues/new) con el motor, dispositivo y pasos para reproducir el problema. Para proponer una mejora, crea un fork y una rama, realiza un cambio concreto y [abre una pull request](https://github.com/sebakine/2d-gamedev-architect-skill/compare) hacia `main`. Explica qué probaste y actualiza ambas guías si cambia el flujo de trabajo. Puedes participar sin permisos de colaborador.

[Licencia MIT](LICENSE).
