# QA Verification Plan

GDA-Requires: tests/run_tests.gd

## Automated Headless Checks
1. **Locomotion boundaries**: Coyote time passes at `89 ms` and fails at `91 ms`; jump buffer fires at `119 ms` and expires at `121 ms`; wall-slide caps fall speed; wall-jump kicks away; single air-dash locked until landing.
2. **Combat integrity**: Attack cooldown enforced, invulnerability frames block follow-up damage, duplicate `attack_id` deduplicated, lethal damage transitions dead state.
3. **Negative portal gate & progression**: Portal refuses entry at `0/3`, `1/3`, `2/3` crystals; unlocks at `3/3` and transitions to `WON`.
4. **Live scene & reset stability**: Instantiates `scenes/sanctum.tscn`, verifies all 3 crystals, 3 sentinels, hero, portal, and 2 consecutive clean resets.

## Static & Rendering Gates
- `gda validate showcase/godot-aether-sanctum`
- `gda analyze showcase/godot-aether-sanctum --strict`
- `gda slop showcase/godot-aether-sanctum --strict`
- Live Forward+ Vulkan visual captures across all 4 chambers before human sign-off.
