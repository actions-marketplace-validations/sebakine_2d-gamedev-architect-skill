# Architecture Contracts

## Layer Boundaries
- **Domain (`features/*/domain/*.gd`)**: Pure `RefCounted` state machines with zero scene-tree, input, physics, audio, or UI coupling:
  - `KnightLocomotion` (`features/movement/domain/knight_locomotion.gd`)
  - `CombatStats` (`features/combat/domain/combat_stats.gd`)
  - `SanctumFlow` (`features/level/domain/sanctum_flow.gd`)
- **Adapters (`features/*/adapters/*.gd`)**: Thin Godot 4 nodes respecting the strict `<= 2` marker-family rule:
  - `HeroActor` (`input` + `physics`)
  - `SentinelActor` (`physics` only; diegetic HP bar via `_draw()`)
  - `SoundRig` (`audio` only)
  - `SanctumHud` (`ui` only)
  - `SanctumRoot` (`input` only; composition root)
  - `SanctumWorldBuilder`, `BrazierProp`, `AetherCrystalProp`, `SanctuaryPortalProp` (`0` marker families)
- **Dependency Direction**: `SanctumRoot` owns signal wiring; children emit upward signals and never reference sibling adapters.
