# /juice — implement a feedback layer

Create reusable adapters under Feedback. Subscribe a level-scoped dispatcher to DamageApplied and Landed. Map event intensity to a resource preset, e.g. light hit (35 ms, trauma .18, 4 sparks), heavy hit (65 ms, .4, 10). Deduplicate event IDs per tick. Pass position, normal and intensity by value. Gameplay never waits for presentation.

1. FreezeController owns an unscaled deadline. On impact extend to max(current deadline, now + duration), cap continuous freeze at 90 ms, then require a simulation tick before rearming. Gate local simulation, keep UI, audio and the recovery clock alive. Respect separate pause ownership. In network play freeze presentation only.
2. CameraImpulse accumulates trauma T=clamp(T+impact,0,1). Each unscaled frame set offset to 5 px × T² × two independent smooth noise samples in [−1,1], then T=max(0,T−2.5dt). Compose over the current follow pose, round once for pixel art, reset at zero. Never accumulate offsets.
3. SparkPool leases up to 32 particles for 180 ms, sprays along the normal, then recycles. Drop excess effects and clear on exit.
4. PoseTween cancels the previous visual tween, scales a child about its feet to (1.15, 1/1.15) over 45 ms then eases back to authored scale over 100 ms. Keep collision geometry unchanged.

Bind timers/tweens in engine adapters and dispose handles with the scene. Reduced motion disables shake and deformation, uses a static outline and retains captions. Record presets in `docs/FEEDBACK.md` when requested or tracking presets. Replay ten simultaneous hits, pause during freeze and restart mid-tween. Require baseline camera, full control after resume, no orphan effects and identical damage with effects disabled. Record the tested preset in Next.
