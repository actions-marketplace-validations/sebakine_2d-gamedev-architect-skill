# Dash Arena — One-Page GDD

- **Goal:** Survive 60 seconds using timed dashes without taking damage.
- **Fail condition:** Reaching 0 HP resets the arena.
- **Negative test:** Triggering dash while `cooldownMs > 0` must not activate a second dash.

GDA-Requires: src/player.ts
GDA-Requires: src/hud.ts
