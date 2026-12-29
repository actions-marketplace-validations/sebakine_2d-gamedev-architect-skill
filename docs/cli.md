# GDA CLI

Install from the repository with `cargo install --path . --locked`. Alternatively run `cargo run --locked -- doctor ../game`. The standalone executable runs locally without Python, an engine or an internet connection. Building from source needs Cargo and its dependencies.

| Command | What it checks |
|---|---|
| `gda doctor ../game` | Identify root markers and check state if present |
| `gda validate ../game --json` | Require state and flag conflicts for CI |
| `gda routes` | Print embedded routes and module paths |
| `gda frames frames.csv 60` | Check the [frame pacing budget](performance.md) |

Omit the directory to inspect the current working directory. Point at one game at a time. GDA reads project.godot, ProjectSettings/ProjectVersion.txt, direct Phaser or KAPLAY dependencies in package.json and docs/STATE.md. It does not execute project code or install packages. A missing marker is a warning. CDN-only games and nested workspaces may need manual identification. Multiple supported markers require review.

The state check enforces the template keys, known phase and engine, valid lock references, unique fields and the 30-line limit. If a conflict appears, confirm the root and reconcile decisions with the project owner before editing. Never infer a successful launch from a passing metadata check.

Exit 0 means no blocking findings, 1 means a failed check, 2 means an invocation or input error. In JSON mode, successful inspections and findings return ok, markers, phase, warnings and errors. Exit 2 writes diagnostics to stderr. Check the exit code before parsing output.
