# GDA CLI

Install from the repository with `cargo install --path . --locked`. Alternatively run `cargo run --locked -- doctor ../game`. The standalone executable runs locally without Python, an engine or an internet connection. Building from source needs Cargo and its dependencies.

| Command | What it checks |
|---|---|
| `gda doctor ../game [--json]` | Identify root markers and check state if present |
| `gda validate ../game [--json]` | Require state and flag conflicts for CI |
| `gda next ../game /prototype` | Recommend a phase using state and prerequisites. [Routing guide](plugins.md) |
| `gda state init\|get\|set ...` | Atomically initialize, read or update `docs/STATE.md` respecting `Locked` keys |
| `gda analyze ../game [--index] [--strict]` | Static dependency/cycle/God Object/asset scan with explicit coverage (`gd`, `cs`, `js`/`ts`/`mjs`/`tsx`, `rs`; configurable via `.gdarc.json`) |
| `gda slop ../game [--json] [--strict \| --fail-on error\|warning]` | Detect GameDev AI-slop anti-patterns (Godot 3 APIs, mixed Unity input, hot-loop Find/logs, FPS-dependent motion, Bevy Query unwraps, opt-in pixel filter) |
| `gda graph ../game [--mermaid\|--dot\|--json]` | Export the local script dependency graph as Mermaid, Graphviz DOT or JSON |
| `gda watch ../game [--interval MS] [--once]` | Continuously watch and re-analyze using `.gda-index.json` when scripts change |
| `gda report a.json b.json [--json\|--sarif]` | Consolidate review evidence to Markdown, JSON or SARIF 2.1.0 |
| `gda frames frames.csv 60 [--json] [--column NAME]` | Check the [frame pacing budget](performance.md) (supports multi-column CSV) |
| `gda mcp` | Start a local JSON-RPC 2.0 MCP server over stdio exposing 7 tools, 69 resources (8 bundled templates) and 29 phase prompts |
| `gda mcp config --host NAME` | Print ready-to-paste MCP server config for `claude`, `cursor`, `antigravity`, `codex` or `generic` |
| `gda completions <bash\|zsh\|powershell>` | Generate shell completion scripts |
| `gda routes` | Print embedded routes and module paths |

Omit the directory to inspect the current working directory. Point at one game at a time. GDA reads project.godot, ProjectSettings/ProjectVersion.txt, direct Phaser or KAPLAY dependencies in package.json, Bevy dependencies in Cargo.toml and docs/STATE.md. It does not execute project code or install packages. A missing marker is a warning. CDN-only games and nested workspaces may need manual identification. Multiple supported markers require review.

The state check enforces the template keys, known phase and engine, valid lock references, unique fields and the 30-line limit. If a conflict appears, confirm the root and reconcile decisions with the project owner before editing. Never infer a successful launch from a passing metadata check.

Exit 0 means no blocking findings, 1 means a failed check, 2 means an invocation or input error. In JSON mode, successful inspections and findings return ok, markers, phase, warnings and errors. Exit 2 writes diagnostics to stderr. Check the exit code before parsing output.

## State and MCP (v1.3.0+)

Existing state files from `1.2.0` need no migration. Run commands in the game directory. With `Locked=Engine,Genre`, the following examples require owner approval.

| Intent | CLI | MCP arguments for `gda_update_state` |
|---|---|---|
| Change the engine once, keep both locks | `gda state set Engine=web --unlock Engine` | `{"updates":{"Engine":"web"},"unlock":["Engine"]}` |
| Remove only the engine lock | `gda state set Locked=Genre --unlock Engine` | `{"updates":{"Locked":"Genre"},"unlock":["Engine"]}` |
| Remove both locks | `gda state set Locked=none --unlock Engine --unlock Genre` | `{"updates":{"Locked":"none"},"unlock":["Engine","Genre"]}` |

Each row starts from the same original state. Every removed lock needs its own authorization. An unlock applies only to that call. Adding protection requires no unlock unless `Locked` itself is protected. Duplicate assignments, unknown unlocks and invalid fields reject the whole update. GDA checks explicit key names. The client remains responsible for obtaining consent.

GDA stages writes beside the state file and rechecks the original before replacing it. Initialization uses a hard link to avoid overwriting an existing state and requires filesystem support for hard links. If interrupted, stop all writers, compare `docs/.STATE.md.pending` with `docs/STATE.md` and preserve both before moving the pending file aside. Read the current state again before retrying. External editors do not participate in this write protocol.

`prompts/get` accepts both `prototype` and `/prototype`. It uses the same state snapshot and prerequisites as `gda next` and `gda_next`. With no confirmed loop it returns the pitch module. Missing scope or contracts selects plan or architecture respectively. Conflicting engine evidence selects doctor. The response keeps one user text message and reports the selected route and reason. Invalid state produces a request error. Use `resources/read` with `gda://module/prototype` to inspect the original instructions without routing.

Discover the eight bundled Markdown templates (including `LESSONS_TEMPLATE.md`) via `resources/list`. Read them by exact filename, for example `gda://template/LESSONS_TEMPLATE.md` or `gda://template/RELEASE_TEMPLATE.md`. Existing module, engine, genre and agent URIs still work. Clients can distinguish builds using resource discovery even before a version bump.

## Install and maintain the bundled skill

Extract the archive for your OS. Run ./gda on Unix or .\\gda.exe in PowerShell from the extracted folder, or put the executable on PATH. On Unix restore the execute bit with `chmod +x gda` if needed. The executable contains the runtime and works offline.

```sh
gda hosts --root ../game
gda install --host cursor --root ../game --dry-run
gda install --host cursor --root ../game
gda update --host cursor --root ../game
gda uninstall --host cursor --root ../game
```

Choose claude, cursor, codex, antigravity, windsurf or generic. Hosts reports CLI names found on PATH and project folders, not account status or GUI availability. Codex and Antigravity share a directory. Removing it affects both. Root defaults to the current directory.

Install refuses conflicting files. Update installs the version embedded in the executable, including older versions if you choose an older binary. Download the desired CLI first. Update and uninstall move the complete old installation, including any custom files, under .gda-backups in the game root. Keep backups private and out of version control. Restore by moving a saved directory back to the original vacant skill path. Neither operation removes the CLI itself.

## Inspect project structure

`gda analyze ../game --json` counts script and scene assets, lists direct npm and Unity package names, flags scripts over `max_lines` (default 500), checks Godot text scene resource paths and signal handlers, validates Unity `.meta` / GUID links and reports a `coverage` object (`status`: `scanned`, `partial` or `no_scripts_analyzed`, `by_extension`, `oversized`, `unparsed`). Findings return exit 0 unless `--strict` is passed. Check UID fallback before concluding a Godot resource is missing. The CLI uses static lexical/AST checks and never runs the game, build scripts or Rust macros. Hidden folders, common build directories and symlinks are skipped. Text files over 4 MB are counted as oversized and skipped for content analysis. Binary `.scn` files are counted only.

## Architecture review

```sh
gda analyze ../game --markdown > review.md
gda analyze ../game --index --json
gda slop ../game --fail-on error --json
```

- **Dependencies and cycles:** JS/TS relative imports, multiline `import`/`export ... from`, `require()`/`import()` and `tsconfig.json` `paths` aliases; Godot `res://` `load`/`preload` and `.tscn` references resolved against the nearest ancestor `project.godot` (supporting nested Godot roots); C# `namespace`/`using` links (nested Unity `Assets/` subfolders require pointing at the Unity game root); and Rust `.rs` static syntax parsed via `syn` (separating structural `mod` declarations in `rust_mod` from `use crate::`/`self::`/`super::` imports in `rust_use`, checking cycles only on `use` edges to avoid artificial module-tree cycles). Dynamic paths, `#[path]` attributes, macro-generated items and inline `#[cfg(test)]` modules are outside static coverage.
- **God Object heuristic:** Flags a declared type (`class`/`struct`/`interface`, or top-level script) matching at least `god_object_threshold` (default 3) of four marker families (`input`, `physics`, `audio`, `ui`) after stripping comments and string literals. Separate classes in one file are counted independently, and generated files (`.g.cs`, `.generated.cs`, `.d.ts` or `// <auto-generated` header) are excluded. Nested helper structs inside a class or dynamic dispatch can still cause misses or noise; always review responsibilities manually before refactoring.
- **AI-slop rules and `.gdarc.json`:** `gda slop` strips comments/strings for GDScript, C# and JS/TS and inspects Rust ASTs for `bevy`/`bevy_ecs` `Query` systems (skipping `#[cfg(test)]` modules and `#[test]` functions). `godot-pixel-filter` is opt-in via `"pixel_art": true` in `.gdarc.json` rather than inferred from `PPU`. Override any rule severity (`off`, `warning`, `error`) in `slop_rules` (see [schemas/gdarc.schema.json](../schemas/gdarc.schema.json)) and gate CI with `--fail-on error`, `--fail-on warning` or `--strict`.
- **Assets and promises:** PNG base memory uses width × height × 4 from the header (default threshold `max_texture_mib`: 16 MiB); uncompressed WAV files are flagged at `max_audio_mib` (default 10 MiB). Add `GDA-Requires: src/player.ts` under `docs/*.md` to verify exact project-relative file presence.
- **Incremental index:** Only `--index` writes `.gda-index.json` (`schema: "gda-v2"`) in the game root. Keep it out of version control. It caches script facts by size and modification time and rebuilds automatically if the schema changes. Assets, documents and graph relationships are checked each run.

## Consolidate review findings

```sh
gda report gameplay.json qa.json > review.md
gda report gameplay.json qa.json --json
gda report gameplay.json qa.json --sarif > review.sarif
```

Pass one file per reviewer for a single revision. See the [evidence format](../templates/REVIEW_PROTOCOL.md). The Rust CLI reads existing evidence locally. It does not launch agents or verify their claims. Keep input files separate from the output. Capture stdout even on exit 1. `--json` and Markdown retain all findings including `verified` history for auditability; `--sarif` emits only unresolved (`open` and `unverified`) findings so verified history does not trigger stale Code Scanning alerts.

| Exit | Meaning |
|---|---|
| 0 | No unresolved critical or high findings in supplied reports |
| 1 | At least one critical or high finding is open or unverified |
| 2 | Invalid input, duplicate reviewer or finding ID, or mixed revisions |

Review coverage manually. A self-review or a partial report can still exit 0. Never publish solely on that basis.
