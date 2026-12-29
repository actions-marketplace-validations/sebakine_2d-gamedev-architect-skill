class_name SanctumRoot
extends Node2D
## Composition root for Aether Sanctum (marker family: input ONLY).
## Wires multi-chamber world, actors, camera look-ahead/shake, hitstop, audio, and HUD.

const FLOW_DOMAIN := preload("res://features/level/domain/sanctum_flow.gd")
const WORLD_BUILDER := preload("res://features/level/adapters/sanctum_world_builder.gd")
const HERO_SCRIPT := preload("res://features/movement/adapters/hero.gd")
const SENTINEL_SCRIPT := preload("res://features/combat/adapters/sentinel.gd")
const BRAZIER_SCRIPT := preload("res://features/level/adapters/brazier.gd")
const CRYSTAL_SCRIPT := preload("res://features/level/adapters/aether_crystal.gd")
const PORTAL_SCRIPT := preload("res://features/level/adapters/sanctuary_portal.gd")
const SOUND_SCRIPT := preload("res://features/audio/adapters/sound_rig.gd")
const HUD_SCRIPT := preload("res://features/hud/adapters/sanctum_hud.gd")

const WORLD_WIDTH := 2720.0
const WORLD_TOP := -60.0
const WORLD_BOTTOM := 740.0

var flow: SanctumFlow = FLOW_DOMAIN.new(3, 3)
var reduced_motion := false

var hero: HeroActor
var sound_rig: SoundRig
var hud: SanctumHud
var portal: SanctuaryPortalProp
var sentinels: Array[SentinelActor] = []
var crystals: Array[AetherCrystalProp] = []
var braziers: Array[BrazierProp] = []
var _ray_materials: Array[ShaderMaterial] = []
var _camera: Camera2D
var _camera_target := Vector2(180.0, 440.0)
var _shake_trauma := 0.0
var _hitstop_timer := 0.0
var _rng := RandomNumberGenerator.new()


func _ready() -> void:
	_rng.seed = 9001
	WORLD_BUILDER.build_environment(self)
	_ray_materials = WORLD_BUILDER.build_parallax_and_atmosphere(self)
	WORLD_BUILDER.build_architecture(self)
	_build_props_and_actors()
	_build_camera_and_services()
	_wire_signals()
	reset_run()


func _exit_tree() -> void:
	Engine.time_scale = 1.0


func _build_props_and_actors() -> void:
	var brazier_coords := [
		Vector2(272.0, 600.0),
		Vector2(660.0, 600.0),
		Vector2(960.0, 456.0),
		Vector2(1460.0, 600.0),
		Vector2(1892.0, 222.0),
		Vector2(2235.0, 540.0),
		Vector2(2545.0, 540.0),
	]
	for pos in brazier_coords:
		var b: BrazierProp = BRAZIER_SCRIPT.new()
		b.position = pos
		b.z_index = 1
		add_child(b)
		braziers.append(b)

	var crystal_defs := [
		{"id": "crystal_1", "pos": Vector2(455.0, 434.0)},
		{"id": "crystal_2", "pos": Vector2(1265.0, 326.0)},
		{"id": "crystal_3", "pos": Vector2(1985.0, 186.0)},
	]
	for cfg in crystal_defs:
		var c: AetherCrystalProp = CRYSTAL_SCRIPT.new()
		c.crystal_id = cfg["id"]
		c.position = cfg["pos"]
		c.z_index = 2
		add_child(c)
		crystals.append(c)

	portal = PORTAL_SCRIPT.new()
	portal.position = Vector2(2390.0, 540.0)
	portal.z_index = 1
	add_child(portal)

	hero = HERO_SCRIPT.new()
	hero.spawn_position = Vector2(140.0, 598.0)
	hero.z_index = 3
	add_child(hero)

	var sentinel_defs := [
		{"id": "sentinel_1", "pos": Vector2(1060.0, 515.0), "rad": 170.0},
		{"id": "sentinel_2", "pos": Vector2(1315.0, 266.0), "rad": 115.0},
		{"id": "sentinel_3", "pos": Vector2(2210.0, 466.0), "rad": 92.0},
	]
	for s_cfg in sentinel_defs:
		var s: SentinelActor = SENTINEL_SCRIPT.new()
		s.sentinel_id = s_cfg["id"]
		s.patrol_radius = s_cfg["rad"]
		s.position = s_cfg["pos"]
		s.z_index = 3
		s.bind_hero(hero)
		add_child(s)
		sentinels.append(s)


func _build_camera_and_services() -> void:
	_camera = Camera2D.new()
	_camera.limit_left = 0
	_camera.limit_right = int(WORLD_WIDTH)
	_camera.limit_top = int(WORLD_TOP)
	_camera.limit_bottom = int(WORLD_BOTTOM)
	_camera.zoom = Vector2(1.06, 1.06)
	_camera.position = hero.global_position + Vector2(90.0, -90.0)
	add_child(_camera)
	_camera.make_current()

	sound_rig = SOUND_SCRIPT.new()
	add_child(sound_rig)

	hud = HUD_SCRIPT.new()
	add_child(hud)


func _wire_signals() -> void:
	hero.jumped.connect(func(): sound_rig.play_cue("jump", -2.0))
	hero.wall_jumped.connect(func(): sound_rig.play_cue("jump", -1.5, 0.09))
	hero.dashed.connect(func():
		sound_rig.play_cue("dash", -1.5)
		_add_trauma(0.18)
	)
	hero.landed.connect(func(): sound_rig.play_cue("land", -4.0))
	hero.stepped.connect(func(): sound_rig.play_cue("footstep", -7.0, 0.12))
	hero.slashed.connect(func(): sound_rig.play_cue("slash", -1.0, 0.08))
	hero.hit_sentinel.connect(_on_hero_hit_sentinel)
	hero.hurt.connect(_on_hero_hurt)
	hero.died.connect(_on_hero_died)
	hero.status_changed.connect(hud.update_hero)

	for s in sentinels:
		s.telegraphed.connect(func(): sound_rig.play_cue("sentinel_charge", -3.0, 0.04))
		s.lunged.connect(func(): sound_rig.play_cue("dash", -3.5, 0.06))
		s.defeated.connect(_on_sentinel_defeated)
		s.struck_hero.connect(_on_sentinel_struck_hero)

	for c in crystals:
		c.collected.connect(_on_crystal_collected)

	portal.entered.connect(_on_portal_entered)


func reset_run() -> void:
	Engine.time_scale = 1.0
	_hitstop_timer = 0.0
	_shake_trauma = 0.0
	flow.reset()
	hero.reset_to(Vector2(140.0, 598.0))
	for s in sentinels:
		s.reset_sentinel()
	for c in crystals:
		c.reset_crystal()
	portal.set_unlocked(false)
	hud.hide_end_screen()
	hud.update_crystals(0, flow.required_crystals)
	hud.update_toggles(sound_rig.muted, reduced_motion)
	hud.show_banner("Aether Sanctum — Gather 3 Crystals to Unseal the Portal", 2.8)
	_camera_target = hero.global_position + Vector2(90.0, -90.0)
	_camera.position = _camera_target


func _process(delta: float) -> void:
	var unscaled_dt := delta / maxf(0.05, Engine.time_scale)
	if _hitstop_timer > 0.0:
		_hitstop_timer -= unscaled_dt
		if _hitstop_timer <= 0.0:
			Engine.time_scale = 1.0

	if Input.is_action_just_pressed("restart"):
		reset_run()
	if Input.is_action_just_pressed("toggle_mute"):
		sound_rig.set_muted(not sound_rig.muted)
		hud.update_toggles(sound_rig.muted, reduced_motion)
	if Input.is_action_just_pressed("toggle_reduced_motion"):
		_set_reduced_motion(not reduced_motion)

	flow.tick(delta)
	_update_camera(unscaled_dt)


func _update_camera(dt: float) -> void:
	var look_ahead := Vector2(float(hero.locomotion.facing) * 115.0, -92.0)
	var desired := hero.global_position + look_ahead
	desired.x = clampf(desired.x, 580.0, WORLD_WIDTH - 580.0)
	desired.y = clampf(desired.y, 260.0, 465.0)
	_camera_target = _camera_target.lerp(desired, minf(1.0, dt * 6.5))

	var shake_off := Vector2.ZERO
	if _shake_trauma > 0.0 and not reduced_motion:
		_shake_trauma = maxf(0.0, _shake_trauma - dt * 2.4)
		var mag := _shake_trauma * _shake_trauma * 15.0
		shake_off = Vector2(_rng.randf_range(-mag, mag), _rng.randf_range(-mag, mag))
	_camera.position = _camera_target + shake_off


func _set_reduced_motion(enabled: bool) -> void:
	reduced_motion = enabled
	hero.reduced_motion = enabled
	portal.reduced_motion = enabled
	for s in sentinels:
		s.reduced_motion = enabled
	for c in crystals:
		c.reduced_motion = enabled
	for b in braziers:
		b.reduced_motion = enabled
	for mat in _ray_materials:
		mat.set_shader_parameter("motion_scale", 0.0 if enabled else 1.0)
	hud.update_toggles(sound_rig.muted, reduced_motion)


func _add_trauma(amount: float) -> void:
	if not reduced_motion:
		_shake_trauma = minf(1.0, _shake_trauma + amount)


func _trigger_hitstop(seconds: float) -> void:
	if reduced_motion:
		return
	Engine.time_scale = 0.08
	_hitstop_timer = seconds


func _on_hero_hit_sentinel(sentinel: Node, knock_dir: float, damage: int, attack_id: int) -> void:
	if sentinel.receive_hero_slash(knock_dir, damage, attack_id):
		sound_rig.play_cue("hit_enemy", 0.0, 0.08)
		_add_trauma(0.42)
		_trigger_hitstop(0.055)


func _on_sentinel_defeated(_sentinel_id: String) -> void:
	flow.mark_sentinel_defeated()
	sound_rig.play_cue("portal_open", -6.0, 0.05)
	_add_trauma(0.55)


func _on_sentinel_struck_hero(_hero: Node, source_x: float) -> void:
	if flow.state != SanctumFlow.State.PLAYING:
		return
	hero.apply_damage(1, source_x)


func _on_hero_hurt(_hp: int, _max_hp: int) -> void:
	sound_rig.play_cue("damage", 0.0, 0.06)
	_add_trauma(0.52)
	_trigger_hitstop(0.050)


func _on_hero_died() -> void:
	if flow.mark_hero_defeated():
		hud.show_end_screen(false, flow.elapsed_sec, flow.defeated_sentinels, flow.total_sentinels)


func _on_crystal_collected(crystal_id: String) -> void:
	if not flow.collect_crystal(crystal_id):
		return
	sound_rig.play_cue("crystal_chime", -1.0, 0.03)
	_add_trauma(0.24)
	hud.update_crystals(flow.crystal_count(), flow.required_crystals)
	if flow.portal_unlocked():
		portal.set_unlocked(true)
		sound_rig.play_cue("portal_open", 0.0, 0.02)
		_add_trauma(0.48)
		hud.show_banner("All 3 Aether Crystals Resonance Complete — Sanctuary Portal Unsealed!", 3.2)
	else:
		hud.show_banner("Aether Crystal Absorbed (%d/%d)" % [flow.crystal_count(), flow.required_crystals], 1.9)


func _on_portal_entered() -> void:
	var outcome := flow.try_enter_portal()
	if outcome == "won":
		hero.controls_enabled = false
		sound_rig.play_cue("victory", 0.0, 0.01, "UI")
		hud.show_end_screen(true, flow.elapsed_sec, flow.defeated_sentinels, flow.total_sentinels)
	elif outcome == "locked":
		portal.pulse_locked_feedback()
		sound_rig.play_cue("damage", -7.0, 0.04, "UI")
		hud.show_banner(
			"Portal Sealed — Gather %d more Aether Crystal(s)" % [flow.required_crystals - flow.crystal_count()],
			2.0
		)
