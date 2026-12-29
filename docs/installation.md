# Install GDA in an existing game

For manual setup see [plugin ZIPs](plugins.md). The Python installer requires a source checkout. From the source checkout run one command matching your host. Replace ../game with your game root.

```sh
python scripts/install.py --host claude --root ../game
python scripts/install.py --host codex --root ../game
python scripts/install.py --host antigravity --root ../game
python scripts/install.py --host cursor --root ../game
```

The final folder is always 2d-gamedev-architect-skill. It must contain SKILL.md directly. Open a fresh project session.

| Agent | First message |
|---|---|
| Claude Code | `/2d-gamedev-architect-skill /pitch` |
| Codex | `$2d-gamedev-architect-skill /review docs/GDD.md` |
| Antigravity | `Use 2d-gamedev-architect-skill /plan` |
| Cursor | `Use 2d-gamedev-architect-skill /debug` |

- [Claude Code](https://code.claude.com/docs/en/skills) uses `.claude/skills/`. The first command selects GDA. Add your idea after /pitch.
- [Codex](https://developers.openai.com/codex/skills/) reads `.agents/skills/`. In CLI or IDE type $ to select the skill or use /skills. The review example assumes you already have a design document.
- [Antigravity](https://antigravity.google/docs/skills/) shares the Codex directory. Ask the workspace agent to plan a confirmed level.
- [Cursor](https://cursor.com/docs/context/skills) uses `.cursor/skills/`. Give Agent the steps to reproduce the problem. If your project already discovers the shared copy, avoid duplicates.

## Verify or update

Ask GDA to /resume. Confirm it reads the game's docs/STATE.md and identifies the next action. For a new game use /pitch first. If discovery fails, point directly to the installed SKILL.md.

Identical files can be reused. For a changed installation, back up the old folder outside the discovery path, install again and compare customizations. Preserve the game's docs folder. For Windsurf use --host windsurf. For other hosts generic installs into skills/.
