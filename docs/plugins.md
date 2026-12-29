# GDA plugin preview

Choose one matching archive from https://github.com/sebakine/2d-gamedev-architect-skill/releases and extract it into a dedicated directory. Keep all nine skill folders together. Use the plugin or the standalone installation in a session to avoid duplicate discovery.

- Claude Code: from the game root run `claude --plugin-dir /path/to/extracted-plugin`. Select `/gda:gda` or a namespaced specialist. Validate locally with `claude plugin validate /path/to/extracted-plugin`. Once published to a marketplace, install in one step with `/plugin install gda --marketplace sebakine/2d-gamedev-architect-skill`.
- Codex: the archive uses the Agent Plugins root manifest. On clients without local plugin loading, copy the nine folders inside skills/ to .agents/skills/ in your game. Invoke `$gda` or `$gda-qa-engineer` from the skill picker.
- Antigravity: use the root plugin.json archive. Validate with `agy plugin validate /path/to/extracted-plugin` where supported. Alternatively place all nine skill folders under .agents/skills/.
- Cursor: use the .cursor-plugin archive with a compatible loader or place all nine skill folders under .cursor/skills/. Ask Agent to use gda with /review and the path to a design document.

Use an empty destination for manual copies. Reload the project after installation. These are local packages, with no marketplace registration or automatic updates. The standalone Rust installer still uses the original long skill name. /gda is a routing instruction inside that skill. Native selection syntax varies by host.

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
