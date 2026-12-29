# phaser

Bind Scene update and scene-scoped events. Use elapsed milliseconds divided by 1000 for manual motion. Dispose keyboard handlers on shutdown.

Forbidden Phaser AI-slop patterns: never emit Phaser 2 APIs (game.physics.arcade, sprite.body.velocity without Phaser 3 ArcadePhysics). Never leave console.log() inside update(). Always clamp delta after tab blur so players do not tunnel through walls.

Check asset base URLs under a subpath and exercise resize and focus loss in a browser smoke test. Record engine version, input map, units and export target in docs/ARCHITECTURE.md. Verify identical travel over one second at two render rates.
