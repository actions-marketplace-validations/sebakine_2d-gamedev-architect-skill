# First Session

Install GDA with **one** method: the [Claude Official Directory](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory), the [standalone ZIP](installation.md), `gda install --host cursor --root ../game`, `npx skills add sebakine/2d-gamedev-architect-skill --list`, or `python scripts/install.py --host antigravity --root ../game`.

Open a new session in your game root and describe your idea in plain language:

> *"Use GDA /pitch. I want to build a dark 2D exploration game. I have 8 hours a week and don't know which engine or visual style fits best. Help me plan without coding yet."*

GDA brainstorms 2–3 options, recommends an engine and visual/audio track with evidence, and waits for your explicit approval before writing `docs/GDD.md`, `docs/STATE.md`, and `docs/LESSONS.md`. From there, move step by step through `/plan`, `/arch`, `/prototype` (graybox proof), `/art` (production art/lighting/audio pass), `/juice`, and `/qa` (automated tests + real rendered screenshot inspection).

On an **existing game**, start read-only with `/doctor` or run the local Rust CLI (`gda doctor .`, `gda analyze . --strict`, `gda slop . --strict`, and on development builds `gda init --engine godot --root .`, `gda assets . --json`, `gda audio . --strict`, or `gda next --intent "my game crashes"`).
