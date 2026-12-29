# godot

Bind CharacterBody2D in _physics_process, typed signals and InputMap. Use move_and_slide() with zero arguments after setting velocity in pixels per second. Clear buffered actions on scene change.

Forbidden Godot 3 APIs: never emit KinematicBody2D, yield(), move_and_slide(velocity), TileMap (use TileMapLayer) or string-based .connect("sig", ...). For pixel art set default_texture_filter=0 (Nearest) in project.godot. Never leave print() inside _process/_physics_process.

Verify project.godot and export presets. Run the room headless then test the actual export. Record engine version, input map, units and export target in docs/ARCHITECTURE.md. Verify identical travel over one second at two render rates.
