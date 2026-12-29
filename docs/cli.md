# GDA CLI

Install from the repository with `cargo install --path . --locked`. Alternatively run `cargo run --locked -- doctor ../game`. The standalone executable runs locally without Python, an engine or an internet connection. Building from source needs Cargo and its dependencies.

| Command | What it checks |
|---|---|
| `gda doctor ../game [--json]` | Identify root markers and check state if present |
| `gda validate ../game [--json]` | Require state and flag conflicts for CI |
| `gda next ../game /prototype` | Recommend a phase using state and prerequisites. [Routing guide](plugins.md) |
| `gda state init\|get\|set ...` | Atomically initialize, read or update `docs/STATE.md` respecting `Locked` keys |
| `gda analyze ../game [--index] [--strict]` | Lexer-based dependency/cycle/God Object/asset scan (configurable via `.gdarc.json`) |
| `gda slop ../game [--json] [--strict]` | Detect GameDev AI-slop anti-patterns (Godot 3 APIs, mixed Unity input, hot-loop Find/logs, FPS-dependent motion, pixel blur) |
| `gda graph ../game [--mermaid\|--dot\|--json]` | Export the local script dependency graph as Mermaid, Graphviz DOT or JSON |
| `gda watch ../game [--interval MS] [--once]` | Continuously watch and re-analyze using `.gda-index.json` when scripts change |
| `gda report a.json b.json [--json\|--sarif]` | Consolidate review evidence to Markdown, JSON or SARIF 2.1.0 |
| `gda frames frames.csv 60 [--json] [--column NAME]` | Check the [frame pacing budget](performance.md) (supports multi-column CSV) |
| `gda mcp` | Start a local JSON-RPC 2.0 MCP server over stdio exposing 6 tools, 56 resources and 29 phase prompts |
| `gda mcp config --host NAME` | Print ready-to-paste MCP server config for `claude`, `cursor`, `antigravity`, `codex` or `generic` |
| `gda completions <bash\|zsh\|powershell>` | Generate shell completion scripts |
| `gda routes` | Print embedded routes and module paths |

Omit the directory to inspect the current working directory. Point at one game at a time. GDA reads project.godot, ProjectSettings/ProjectVersion.txt, direct Phaser or KAPLAY dependencies in package.json and docs/STATE.md. It does not execute project code or install packages. A missing marker is a warning. CDN-only games and nested workspaces may need manual identification. Multiple supported markers require review.

The state check enforces the template keys, known phase and engine, valid lock references, unique fields and the 30-line limit. If a conflict appears, confirm the root and reconcile decisions with the project owner before editing. Never infer a successful launch from a passing metadata check.

Exit 0 means no blocking findings, 1 means a failed check, 2 means an invocation or input error. In JSON mode, successful inspections and findings return ok, markers, phase, warnings and errors. Exit 2 writes diagnostics to stderr. Check the exit code before parsing output.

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

`gda analyze ../game --json` counts script and scene assets, lists direct npm and Unity package names, flags scripts over 500 lines and checks Godot text scene resource paths. Findings are review prompts and return exit 0. Check UID fallback before concluding a resource is missing. The CLI uses lexical checks and never runs the game. Hidden folders, common build directories and symlinks are skipped. Text files over 4 MB are counted but skipped for content analysis. Binary .scn files are counted only.

## Architecture review

```sh
gda analyze ../game --markdown > review.md
gda analyze ../game --index --json
```

- Cycle reports show a chain of resolved local paths. The scanner recognizes common one-line relative JS/TS imports, require calls and Godot res:// load/preload references. Aliases, C# symbol resolution, dynamic paths, block comments and multiline expressions can cause omissions or false positives.
- Three or more input, physics, audio and UI marker families in one script trigger a possible God Object finding with the first matching lines. Review responsibilities before refactoring.
- PNG base memory uses width × height × 4 from the header. Individual estimates of at least 16 MiB are flagged. This omits compression, mipmaps, device formats and runtime residency.
- Add a separate line `GDA-Requires: src/player.ts` to a Markdown document under docs/. Use exact project-relative paths with forward slashes. Missing or excluded files trigger a location-specific review. This checks presence, not gameplay behavior.
- Only --index writes .gda-index.json in the game root. Keep this local metadata out of version control. It caches script facts by size and modification time, and rebuilds automatically if the index schema changes. After restoring timestamps or editing the index, omit --index for a clean scan. Assets, documents and graph relationships are checked each run.

## Consolidate review findings

```sh
gda report gameplay.json qa.json > review.md
gda report gameplay.json qa.json --json
```

Pass one file per reviewer for a single revision. See the [evidence format](../templates/REVIEW_PROTOCOL.md). The Rust CLI reads existing evidence locally. It does not launch agents or verify their claims. Keep input files separate from the output. Capture stdout even on exit 1.

| Exit | Meaning |
|---|---|
| 0 | No unresolved critical or high findings in supplied reports |
| 1 | At least one critical or high finding is open or unverified |
| 2 | Invalid input, duplicate reviewer or finding ID, or mixed revisions |

Review coverage manually. A self-review or a partial report can still exit 0. Never publish solely on that basis.
