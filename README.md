<p align="center"><img width="110" src="assets/branding/gda.svg" alt="GDA"></p>
<h1 align="center">GDA · GameDev Architect</h1>
<p align="center"><strong>Design. Build. Playtest. Ship.</strong></p>
<p align="center"><a href="https://sebakine.github.io/2d-gamedev-architect-skill/">Website</a> · <a href="docs/commands.md">23 commands</a> · <a href="https://github.com/sebakine/2d-gamedev-architect-skill/releases">Releases</a> · <a href="CONTRIBUTING.md">Contributing</a></p>

[![Quality](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml)
![MIT](https://img.shields.io/github/license/sebakine/2d-gamedev-architect-skill)
![Version](https://img.shields.io/github/v/release/sebakine/2d-gamedev-architect-skill?include_prereleases)

**English** · [Español](README.es.md) · [Download ZIP](https://github.com/sebakine/2d-gamedev-architect-skill/archive/refs/heads/main.zip) · [Issues](https://github.com/sebakine/2d-gamedev-architect-skill/issues)

## AI agent skill for Godot 4, Unity and HTML5

Turn a game idea into one playable level with a clear goal, a way to lose and a working restart. This open-source **2D game development skill** guides your AI coding agent through game design, sprint planning, clean architecture, testing and release review.

Use it with Godot 4, Unity or HTML5 games built with Phaser or KAPLAY, including mobile targets. Keep your current editor and engine. The skill supplies instructions, typed examples and an optional Python initializer.

From a checkout, install only the runtime in your game with Python 3.10+. Replace cursor with windsurf, antigravity or generic.

```sh
python scripts/install.py --host cursor --root ../game
```

[Phaser · Catch](https://sebakine.github.io/2d-gamedev-architect-skill/examples/phaser-arcade/) · [KAPLAY · Tap](https://sebakine.github.io/2d-gamedev-architect-skill/examples/kaplay-mobile/) · [Demo](https://sebakine.github.io/2d-gamedev-architect-skill/#demo) · [Godot](examples/godot-platformer) · [Unity](examples/unity-topdown/README.md)

<img src="assets/phaser-arcade.png" width="220" alt="Phaser Catch"> <img src="assets/kaplay-mobile.png" width="210" alt="KAPLAY Tap">

[Compatibility](docs/compatibility.md) · [FAQ](docs/faq.md) · [Roadmap](ROADMAP.md) · [Testing](TESTING.md) · [Docs](docs/commands.md)

## What problems does it solve?

- **Too many features?** Budget a two-week vertical slice before committing to more levels.
- **Repeating decisions in every chat?** Keep the engine, resolution, pixels per unit, genre and sprint on disk. Load just one module per phase.
- **One player script handles everything?** Separate physics, input, combat, audio and UI using components, events and finite state machines.
- **A Web build opens but ignores controls?** Test accepted jumps, rendered frames and browser errors with Playwright.

## Try a platformer

After installation, ask your agent:

> Use 2d-gamedev-architect-skill /pitch. I have six hours a week for a mobile Phaser platformer. A beetle retrieves a battery and opens a gate. Falling resets the room. I want twenty levels.

Expect a short game design document and a feasibility check. With 12 hours and 25% reserved for integration, you have nine hours for the first room. The other 19 levels go into the backlog.

| Route | Result |
|---|---|
| /pitch | Game design document (GDD) and win/loss criteria |
| /plan | Weekly sprints and Kanban board |
| /art | Pixel art grids, sprite sheets and reactive audio |
| /arch | Jump physics and GDScript/C# state machines |
| /juice | Hitstop, camera shake and particles |
| /narrative | JSON dialogue and CSV quests |
| /ui | Accessible HUD and touch controls |
| /qa | Combat balance, GUT, Unity Test Framework and Playwright tests |
| /security | Save integrity and release checklist |

## Installation

[Download the ZIP](https://github.com/sebakine/2d-gamedev-architect-skill/archive/refs/heads/main.zip), extract it and remove the `-main` suffix from the folder name. Or clone the repository.

```sh
git clone https://github.com/sebakine/2d-gamedev-architect-skill.git
```

Copy the entire `2d-gamedev-architect-skill` directory except Git metadata into one of the following project directories. Preserve the folder name and relative paths. Open the game root in a fresh session.

| Host | Parent directory | Invocation |
|---|---|---|
| [Cursor](https://cursor.com/docs/context/skills) | `.cursor/skills/` | Ask Agent to use the skill by name |
| [Windsurf](https://docs.windsurf.com/windsurf/cascade/skills) | `.windsurf/skills/` | Ask Cascade to use the skill by name |
| [Antigravity](https://antigravity.google/docs/skills/) | `.agents/skills/` | Ask the workspace agent to use the skill by name |
| Other SKILL.md agents | configured skill root | Point to SKILL.md and specify the game root |

Route words are instructions for the skill. Hosts need not register nine slash commands. If discovery differs in your version, explicitly reference the installed SKILL.md. Avoid attaching the entire directory to chat.

From the repository root with Python 3.10+ and no external dependencies

```sh
python scripts/init_project.py --engine web --root ../beetle
```

Or from a game root after installing in .agents/skills

```powershell
python .agents/skills/2d-gamedev-architect-skill/scripts/init_project.py --engine godot --root .
```

## Generated workspace

The default root is the working directory. Create the engine project using its editor or bundler. The CLI supplies source organization and planning data. Run it before editing state or ensure Engine already matches.

| --engine | Feature root | Test root |
|---|---|---|
| godot | features | test/unit |
| unity | Assets/Game/Features | Assets/Tests/EditMode |
| web | src/features | tests |

Each feature separates Domain, Application and Adapters. Initial files include state, GDD, roadmap, dialogue, quests, balance and architecture notes. Existing files are preserved. A conflicting state engine or incompatible recognized editor marker stops initialization. Empty directories disappear from Git clones, so rerun initialization after checkout. Import root data into the target's packaged resources during the build.

## Progressive context

```mermaid
flowchart LR
  A[User intent] --> B[SKILL.md]
  B --> C{Game state exists?}
  C -->|No| D[STATE_TEMPLATE.md]
  D --> E[docs/STATE.md]
  C -->|Yes| E
  E --> F[Choose one phase]
  F --> G[One module and relevant excerpts]
  G --> H[Write project artifacts]
  H --> I[Update state and close phase]
```

```mermaid
sequenceDiagram
  participant A as Agent
  participant S as Game state
  participant Q as QA module
  participant P as Playwright
  A->>S: Read decisions and current task
  A->>Q: Load only /qa
  A->>P: Send URL, controls and budgets
  P-->>A: Return metrics and evidence
  A->>S: Save blocker or release route
  Note over A: End context before switching modules
```

Router budget stays below 1,500 tokens. State has at most 30 key=value lines. Split at the first equals sign. Locked lists confirmed key names separated by commas. Engine uses the CLI values. Framework distinguishes Phaser and KAPLAY. Phase selects the active route. Next captures the immediate action or queued return route. The host controls retention. Start a new conversation at phase boundaries if context eviction is unavailable.

## Multilingual workflow

Keep paths, state keys and event identifiers stable. Localize plans for the developer and dialogue for the player. Store translations by locale and test fallback text.

- English — “Use 2d-gamedev-architect-skill /pitch. I have eight hours per week for a mobile puzzle game.”
- Español — “Usa 2d-gamedev-architect-skill con /plan. Tengo el diseño aprobado y quiero probar un nivel en Android.”
- Português — “Use 2d-gamedev-architect-skill com /qa. Verifique a versão Web e registre as falhas.”

Start with /pitch and /plan. Define /arch contracts before implementation. Select /art, /juice, /narrative or /ui as needed. Use /qa for measurements and /security for release review. Git integration proposes atomic commits for accepted tasks.

## Playwright integration

If Playwright tooling is available, delegate the QA build URL and /qa acceptance criteria. For repeatable local runs save the TypeScript test from [the QA module](modules/08-qa-playwright-balance.md) as `tests/slice.spec.ts` in the game. Instrument the QA canvas with the documented readiness, rendered frame and accepted jump counters. Remove these hooks before shipping.

From a Node project install the [Playwright test runner](https://playwright.dev/docs/intro) and browser. Serve the exported Web build on loopback port 8080 using the game's server with its required headers.

```sh
npm install --save-dev @playwright/test @types/node
npx playwright install chromium
npx playwright test tests/slice.spec.ts --workers=1 --reporter=html
npx playwright show-report
```

Set GAME_URL to override the address. Review the screenshot and metrics. Disable jump acceptance in a test fixture to verify that the input check fails. Use physical devices for native mobile performance.

## Maintenance

Keep route names and files synchronized. Measure router tokens after edits. Run initialization twice per engine in temporary directories and verify user edits survive. Exercise FSM and browser tests when contracts change. [MIT license](LICENSE).

## Contributions

[Report an issue](https://github.com/sebakine/2d-gamedev-architect-skill/issues/new) with your engine, device and reproduction steps. To suggest a fix, fork the project, create a branch, make one focused change and [open a pull request](https://github.com/sebakine/2d-gamedev-architect-skill/compare) against `main`. Include test results and update both guides for workflow changes. No collaborator access is required.
