# bevy

Structure gameplay as pure ECS Plugins with small Components, Resources and typed Events. Run physics and fixed movement in `FixedUpdate` using `Time<Fixed>`, and visual interpolation or UI updates in `Update`. Model screen/game phases with `States` and `OnEnter`/`OnExit` cleanup.

Forbidden Bevy AI-slop patterns: never unwrap `Query::single()` or `Option` in hot gameplay systems (use `let Ok(...) = ... else { return; };`), never mutate `Transform` in `Update` without `time.delta_secs()`, and never leave `println!()` inside frame systems. Separate rendering bundles from simulation logic so unit tests run headless with `MinimalPlugins`.

Verify with `cargo test --locked` and headless ECS unit tests before testing windowed builds. Record Bevy version, schedule ordering and input mapping in `docs/ARCHITECTURE.md`.
