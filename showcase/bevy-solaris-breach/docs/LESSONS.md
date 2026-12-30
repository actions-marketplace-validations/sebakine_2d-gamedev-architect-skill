# Lessons Learned

| Date | Area | Symptom / Root Cause | Verified Fix | Prevention Rule |
|---|---|---|---|---|
| 2026-12-29 | Bevy 0.17 ECS | Calling `query.single().unwrap()` panics on state transitions or when 0/2 entities match | Use `let Ok(x) = query.single() else { return; };` and test 0/1/2 entity edge cases | Enforce `gda slop --strict` (`bevy-hot-unwrap`) in every verification run |
| 2026-12-29 | Headless Testing | Running audio/rendering plugins in unit tests breaks CI without GPU/audio hardware | Keep simulation in pure `src/domain/` + `MinimalPlugins` headless ECS tests | Never import `RenderPlugin` or `AudioPlugin` into domain/headless tests |
| 2026-12-29 | 2.5D Sprites | AI-generated sprites often ship with painted checkerboards, solid white backgrounds, or matte fringes | Cut out alpha cleanly with edge color bleed and gate all sprites via `gda assets --strict` | Run `gda assets --strict` with `detect_fake_transparency` and `detect_alpha_halo` enabled |
