# metroidvania

Slice: Explore two interconnected rooms, unlock one traversal ability and backtrack through a previously blocked gate. Separate the room/edge connectivity graph and persistent ability flags from scene loading.

- **Progression graph invariants:** Represent rooms as nodes and gates as typed ability-requirement edges. Every newly granted ability must be immediately testable in a safe exit room before risking a checkpoint loss.
- **Backtracking & soft-lock prevention:** Verify reachability from every save point back to a valid exit with the current ability bitmask. Never lock a player behind a one-way drop without a return route or warp.
- **Persistence & transitions:** Commit unlocked shortcuts, collected abilities and defeated bosses atomically on room exit or rest; keep enemy respawn rules explicit per room state.
- **Failure modes to catch:** Reloading before and after acquiring an ability must preserve exact gate states in both traversal directions without duplicating pickups.
- **Engine verification:** Run headless graph-reachability and state-persistence tests in Godot 4 (`RefCounted`), Unity EditMode C#, Bevy ECS `States`/Resources, Phaser or KAPLAY reducers.
