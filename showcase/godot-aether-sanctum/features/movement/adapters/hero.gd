class_name HeroActor
extends CharacterBody2D
## Responsive Metroidvania Hero adapter (marker families: input + physics ONLY).

signal jumped
signal wall_jumped
signal dashed
signal landed
signal stepped
signal slashed
signal hit_sentinel(sentinel: Node, knock_dir: float, damage: int, attack_id: int)
signal hurt(hp: int, max_hp: int)
signal died
signal status_changed(hp: int, max_hp: int, dash_ratio: float)

const LOCOMOTION_DOMAIN := preload("res://features/movement/domain/knight_locomotion.gd")
const COMBAT_DOMAIN := preload("res://features/combat/domain/combat_stats.gd")
const HERO_DIFFUSE := preload("res://assets/textures/hero_sheet.png")
const HERO_NORMAL := preload("res://assets/textures/hero_sheet_n.png")
const LIGHT_TEX := preload("res://assets/textures/light_radial.png")
const PARTICLE_TEX := preload("res://assets/textures/particle_soft.png")
const SLASH_TEX := preload("res://assets/textures/slash_quad.png")
const ACTOR_FX_SHADER := preload("res://assets/shaders/actor_fx.gdshader")
const SLASH_SHADER := preload("res://assets/shaders/slash_arc.gdshader")

var locomotion: KnightLocomotion = LOCOMOTION_DOMAIN.new()
var combat: CombatStats = COMBAT_DOMAIN.new(5, 0.90, 0.34, 0.17)
var spawn_position := Vector2(140.0, 560.0)
var reduced_motion := false
var controls_enabled := true

var _sprite: Sprite2D
var _fx_mat: ShaderMaterial
var _slash_sprite: Sprite2D
var _slash_mat: ShaderMaterial
var _slash_area: Area2D
var _hero_light: PointLight2D
var _dust_fx: CPUParticles2D
var _step_timer := 0.0
var _ghost_timer := 0.0
var _hit_flash := 0.0
var _slash_elapsed := 0.0
var _current_attack_id := 0
var _anim_clock := 0.0
var _squash := Vector2.ONE
var _base_scale := Vector2(0.62, 0.62)


func _ready() -> void:
	collision_layer = 2
	collision_mask = 1
	_build_visuals()
	reset_to(spawn_position)


func _build_visuals() -> void:
	var body_shape := CollisionShape2D.new()
	var cap := CapsuleShape2D.new()
	cap.radius = 16.0
	cap.height = 66.0
	body_shape.shape = cap
	body_shape.position = Vector2(0.0, -33.0)
	add_child(body_shape)

	var ctex := CanvasTexture.new()
	ctex.diffuse_texture = HERO_DIFFUSE
	ctex.normal_texture = HERO_NORMAL

	_fx_mat = ShaderMaterial.new()
	_fx_mat.shader = ACTOR_FX_SHADER
	_fx_mat.set_shader_parameter("rim_strength", 0.52)
	_fx_mat.set_shader_parameter("rim_color", Color(0.38, 0.94, 0.96, 1.0))

	_sprite = Sprite2D.new()
	_sprite.texture = ctex
	_sprite.hframes = 4
	_sprite.offset = Vector2(0.0, -88.0)
	_sprite.scale = _base_scale
	_sprite.material = _fx_mat
	add_child(_sprite)

	_slash_mat = ShaderMaterial.new()
	_slash_mat.shader = SLASH_SHADER
	_slash_sprite = Sprite2D.new()
	_slash_sprite.texture = SLASH_TEX
	_slash_sprite.material = _slash_mat
	_slash_sprite.position = Vector2(46.0, -44.0)
	_slash_sprite.scale = Vector2(1.15, 0.96)
	_slash_sprite.visible = false
	_slash_sprite.z_index = 4
	add_child(_slash_sprite)

	_slash_area = Area2D.new()
	_slash_area.collision_layer = 0
	_slash_area.collision_mask = 4
	_slash_area.monitoring = false
	var atk_shape := CollisionShape2D.new()
	var rect := RectangleShape2D.new()
	rect.size = Vector2(96.0, 68.0)
	atk_shape.shape = rect
	atk_shape.position = Vector2(54.0, -42.0)
	_slash_area.add_child(atk_shape)
	add_child(_slash_area)

	_hero_light = PointLight2D.new()
	_hero_light.texture = LIGHT_TEX
	_hero_light.position = Vector2(10.0, -48.0)
	_hero_light.color = Color(0.62, 0.92, 1.0, 1.0)
	_hero_light.energy = 1.72
	_hero_light.texture_scale = 2.25
	_hero_light.shadow_enabled = true
	_hero_light.shadow_filter = PointLight2D.SHADOW_FILTER_PCF5
	_hero_light.shadow_filter_smooth = 1.4
	add_child(_hero_light)

	_dust_fx = CPUParticles2D.new()
	_dust_fx.texture = PARTICLE_TEX
	_dust_fx.emitting = false
	_dust_fx.one_shot = true
	_dust_fx.amount = 10
	_dust_fx.lifetime = 0.36
	_dust_fx.explosiveness = 0.85
	_dust_fx.direction = Vector2(0.0, -1.0)
	_dust_fx.spread = 75.0
	_dust_fx.gravity = Vector2(0.0, 220.0)
	_dust_fx.initial_velocity_min = 45.0
	_dust_fx.initial_velocity_max = 125.0
	_dust_fx.scale_amount_min = 0.16
	_dust_fx.scale_amount_max = 0.34
	add_child(_dust_fx)


func reset_to(pos: Vector2) -> void:
	spawn_position = pos
	global_position = pos
	velocity = Vector2.ZERO
	locomotion.reset(1)
	combat.reset()
	controls_enabled = true
	_hit_flash = 0.0
	_current_attack_id = 0
	_slash_sprite.visible = false
	_slash_area.monitoring = false
	_squash = Vector2.ONE
	status_changed.emit(combat.hp, combat.max_hp, locomotion.dash_ready_ratio())


func apply_damage(amount: int, from_x: float) -> bool:
	if locomotion.is_dashing():
		return false
	var knock_dir := 1.0 if global_position.x >= from_x else -1.0
	var res := combat.take_damage(amount, knock_dir)
	if not res.applied:
		return false
	locomotion.velocity = res.knockback
	velocity = res.knockback
	_hit_flash = 1.0
	_squash = Vector2(1.24, 0.78)
	hurt.emit(combat.hp, combat.max_hp)
	status_changed.emit(combat.hp, combat.max_hp, locomotion.dash_ready_ratio())
	if res.dead:
		controls_enabled = false
		died.emit()
	return true


func _physics_process(delta: float) -> void:
	_anim_clock += delta
	combat.tick(delta)

	var active := controls_enabled and combat.is_alive()
	var move_dir := Input.get_axis("move_left", "move_right") if active else 0.0
	var jump_pressed := active and Input.is_action_just_pressed("jump")
	var jump_held := active and Input.is_action_pressed("jump")
	var dash_pressed := active and Input.is_action_just_pressed("dash")
	var attack_pressed := active and Input.is_action_just_pressed("attack")

	var res := locomotion.step(
		delta, move_dir, jump_pressed, jump_held, dash_pressed, is_on_floor(), _detect_wall_dir()
	)
	velocity = res.velocity
	move_and_slide()
	locomotion.velocity = velocity

	_handle_movement_events(delta, res)
	if attack_pressed:
		var atk_id := combat.try_start_attack()
		if atk_id > 0:
			_current_attack_id = atk_id
			_slash_elapsed = 0.0
			_slash_sprite.visible = true
			_slash_area.monitoring = true
			slashed.emit()

	_update_attack(delta, res.facing)
	_update_visuals(delta, res)
	status_changed.emit(combat.hp, combat.max_hp, res.dash_ready_ratio)


func _handle_movement_events(delta: float, res: Dictionary) -> void:
	if res.jumped:
		_squash = Vector2(0.80, 1.24)
		_emit_dust(Color(0.75, 0.88, 0.94, 0.75))
		jumped.emit()
	if res.wall_jumped:
		_squash = Vector2(0.82, 1.22)
		_emit_dust(Color(0.45, 0.94, 0.92, 0.82))
		wall_jumped.emit()
	if res.dashed:
		combat.grant_invuln(KnightLocomotion.DASH_DURATION + 0.06)
		_squash = Vector2(1.28, 0.78)
		_emit_dust(Color(0.32, 0.96, 0.92, 0.85))
		dashed.emit()
	if res.landed:
		_squash = Vector2(1.22, 0.82)
		_emit_dust(Color(0.68, 0.78, 0.84, 0.65))
		landed.emit()
	if res.mode == KnightLocomotion.Mode.RUN and is_on_floor():
		_step_timer -= delta
		if _step_timer <= 0.0:
			_step_timer = 0.25
			stepped.emit()
	else:
		_step_timer = 0.08


func _detect_wall_dir() -> int:
	if not is_on_wall():
		return 0
	var n := get_wall_normal()
	return -1 if n.x > 0.5 else (1 if n.x < -0.5 else 0)


func _update_attack(delta: float, facing: int) -> void:
	_slash_sprite.position.x = 46.0 * float(facing)
	_slash_sprite.flip_h = facing < 0
	_slash_area.scale.x = float(facing)
	if combat.is_attacking():
		_slash_elapsed += delta
		_slash_mat.set_shader_parameter("progress", clampf(_slash_elapsed / combat.attack_active_duration, 0.0, 1.0))
		if _slash_area.monitoring:
			for body in _slash_area.get_overlapping_bodies():
				if body.has_method("receive_hero_slash"):
					hit_sentinel.emit(body, float(facing), 1, _current_attack_id)
	else:
		_slash_sprite.visible = false
		_slash_area.monitoring = false


func _update_visuals(delta: float, res: Dictionary) -> void:
	var facing: int = res.facing
	_sprite.flip_h = facing < 0
	_hero_light.position.x = 12.0 * float(facing)
	if combat.is_attacking():
		_sprite.frame = 3
	elif res.mode in [KnightLocomotion.Mode.DASH, KnightLocomotion.Mode.JUMP, KnightLocomotion.Mode.FALL, KnightLocomotion.Mode.WALL_SLIDE]:
		_sprite.frame = 2
	else:
		_sprite.frame = 1 if res.mode == KnightLocomotion.Mode.RUN else 0

	_squash = _squash.lerp(Vector2.ONE, minf(1.0, delta * 14.0))
	var breath := 1.0 if reduced_motion else (1.0 + sin(_anim_clock * 3.2) * 0.024)
	var tilt := 0.0
	if not reduced_motion:
		if res.mode == KnightLocomotion.Mode.RUN:
			tilt = float(facing) * 0.055 + sin(_anim_clock * 14.0) * 0.035
		elif res.mode == KnightLocomotion.Mode.DASH:
			tilt = float(facing) * 0.14
		elif res.mode == KnightLocomotion.Mode.WALL_SLIDE:
			tilt = -float(facing) * 0.08
	_sprite.scale = Vector2(_base_scale.x * _squash.x, _base_scale.y * _squash.y * breath)
	_sprite.rotation = lerpf(_sprite.rotation, tilt, minf(1.0, delta * 18.0))

	_hit_flash = maxf(0.0, _hit_flash - delta * 5.2)
	_fx_mat.set_shader_parameter("hit_strength", _hit_flash)
	var blink := 0.52 if (combat.is_invulnerable() and not locomotion.is_dashing() and fmod(_anim_clock * 18.0, 1.0) > 0.5) else 1.0
	_sprite.modulate = Color(1.0, 1.0, 1.0, blink)

	var target_e := 2.45 if combat.is_attacking() else (2.25 if locomotion.is_dashing() else 1.72)
	_hero_light.energy = lerpf(_hero_light.energy, target_e, minf(1.0, delta * 14.0))
	if locomotion.is_dashing() and not reduced_motion:
		_ghost_timer -= delta
		if _ghost_timer <= 0.0:
			_ghost_timer = 0.032
			_spawn_afterimage()


func _spawn_afterimage() -> void:
	var host := get_parent()
	if host == null:
		return
	var ghost := Sprite2D.new()
	ghost.texture = HERO_DIFFUSE
	ghost.hframes = 4
	ghost.frame = _sprite.frame
	ghost.flip_h = _sprite.flip_h
	ghost.offset = _sprite.offset
	ghost.scale = _sprite.scale
	ghost.global_position = global_position
	ghost.modulate = Color(0.28, 0.96, 0.95, 0.58)
	ghost.z_index = z_index - 1
	host.add_child(ghost)
	var tw := ghost.create_tween()
	tw.tween_property(ghost, "modulate:a", 0.0, 0.24)
	tw.tween_callback(ghost.queue_free)


func _emit_dust(tint: Color) -> void:
	if reduced_motion:
		return
	_dust_fx.color = tint
	_dust_fx.restart()
	_dust_fx.emitting = true
