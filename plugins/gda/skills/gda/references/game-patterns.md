# game-patterns

Isolate deterministic simulation rules from engine nodes, rendering and UI so gameplay stays testable and refactorable.

- **Composition & ECS boundaries:** Prefer small single-responsibility components (or pure ECS Components/Resources/Systems in Bevy) over deep inheritance hierarchies. One type owns one mutable concern (movement, health, inventory, level flow).
- **Explicit FSM transitions:** Model mutually exclusive modes (`Grounded/Rising/Falling`, `Ready/Playing/Won/Lost`) as explicit state machines with guarded transitions and entry/exit cleanup, never tangled boolean flags.
- **Command queues & domain events:** Capture raw input edges into commands consumed at fixed tick boundaries. Emit immutable domain events *after* state updates complete; bind UI/audio presenters on enter and disconnect on exit. Replay twice to catch duplicate subscriptions.
- **Versioned persistence:** Serialize bounded primitive records with an explicit schema version and atomic temp-file swap; migrate saves only on copies and keep verified backups intact.
