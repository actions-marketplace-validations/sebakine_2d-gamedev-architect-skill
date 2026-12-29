# GDA plugin and standalone packages

Choose one matching archive and keep plugin archives separate from standalone skill folders:

- **Host plugin ZIP (`gda-plugin-{claude,codex,cursor,antigravity}.zip`):** Contains a host manifest plus `skills/gda/` and 12 specialist folders under `skills/`. Extract into its **own dedicated plugin directory** (never directly inside `.claude/skills/`, `.agents/skills/` or `.cursor/skills/`, which would create a nested `skills/skills/` path). For a manual skill-only copy from a plugin ZIP, copy only the 13 folders **inside** `skills/` into the host skills directory.
- **Standalone skills ZIP (`gda-skills-standalone.zip`, available in [v1.3.0](https://github.com/sebakine/2d-gamedev-architect-skill/releases/tag/v1.3.0)):** Contains `gda/SKILL.md` and the 12 `gda-<role>/SKILL.md` folders directly at the archive root with no manifest. Extract directly into `.claude/skills/`, `.agents/skills/`, `.cursor/skills/`, `.windsurf/skills/` or `skills/` so `<dest>/gda/SKILL.md` exists immediately.

Use either a plugin loader or a standalone skill copy in one session to avoid duplicate discovery.

- Claude Code: from the game root run `claude --plugin-dir /path/to/extracted-plugin`. Select `/gda:gda` or a namespaced specialist. Validate locally with `claude plugin validate /path/to/extracted-plugin`. The [Claude Directory](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory) has an independent release cycle.
- Codex: the archive uses the Agent Plugins root manifest. On clients without local plugin loading, copy the 13 folders inside skills/ to .agents/skills/ in your game. Invoke `$gda` or `$gda-qa-engineer` from the skill picker.
- Antigravity: use the root plugin.json archive. Validate with `agy plugin validate /path/to/extracted-plugin` where supported. Alternatively place all 13 skill folders under .agents/skills/.
- Cursor: use the .cursor-plugin archive with a compatible loader or place all 13 skill folders under .cursor/skills/. Ask Agent to use gda with /review and the path to a design document.

Use an empty destination for manual copies. Reload the project after installation. Manual copies receive no automatic updates. The standalone Rust installer still uses the original long skill name. /gda is a routing instruction inside that skill. Native selection syntax varies by host.

## Choose a role

| Skill | Default route |
|---|---|
| gda-game-designer | /pitch |
| gda-producer | /plan |
| gda-gameplay-engineer | /arch |
| gda-technical-artist | /art |
| gda-level-designer | /level |
| gda-narrative-designer | /narrative |
| gda-qa-engineer | /qa |
| gda-performance-engineer | /optimize |
| gda-sound-designer | /art |
| gda-shader-vfx-artist | /juice |
| gda-systems-designer | /balance |
| gda-ui-ux-designer | /ui |

Try “Use gda to review my checkpoint reset logic.” Specialists are prompts, not independent processes. A fresh review context depends on your host.

## Local routing

Run `gda next .` in a game directory or `gda next ../game /prototype` for an explicit phase. The CLI prints JSON without editing files or invoking an AI service. It checks project markers, saved state and implementation prerequisites. Invalid state requires repair. Unresolved blockers must be reviewed before acting. A recommendation cannot verify user approval.
