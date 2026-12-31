# First Session

Install GDA with **one** method: the [Claude Official Directory](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory), the [standalone ZIP](installation.md), `gda install --host cursor --root ../game`, or `npx skills add sebakine/2d-gamedev-architect-skill --list`.

Open a new session in your game root and describe your idea in plain language:

> *"Use GDA /pitch. I want to build a dark 2D exploration game. I have 8 hours a week and don't know which engine or visual style fits best. Help me plan without coding yet."*

GDA starts with one choice that changes play. Say “choose for me” to receive a short Game Brief with adjustable defaults. A brief stays in chat unless you ask to save it. Approve the build separately. Existing projects keep their engine and approved decisions.

For a larger project, move through `/plan`, `/arch`, `/prototype` (graybox proof), `/art` (production art/lighting/audio pass), `/juice`, and `/qa` (automated tests + real rendered screenshot inspection).

On an **existing game**, start read-only with `/doctor` or run the local Rust CLI (`gda doctor . --full` or `--rescue`, `gda analyze . --strict`, `gda slop . --strict`, `gda assets . --heuristics --json`, `gda audio . --strict`, or `gda next --intent "my game crashes"`).
