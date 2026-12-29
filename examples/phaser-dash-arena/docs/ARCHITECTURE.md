# Architecture — Dash Arena

- `src/player.ts`: Pure dash state transition rules.
- `src/hud.ts`: Pure HUD formatting helpers.
- `src/main.ts`: Composition root with one-way acyclic imports (`main -> player`, `main -> hud`).
