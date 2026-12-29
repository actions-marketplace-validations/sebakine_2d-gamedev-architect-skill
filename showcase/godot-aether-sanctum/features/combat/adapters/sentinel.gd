class_name SentinelActor
extends CharacterBody2D
## Hovering Ancient Sentinel enemy adapter (marker family: physics ONLY).
## Patrols, detects hero, telegraphs with blazing orange core flare, lunges, and shatters.

signal telegraphed
signal lunged
signal damaged(remaining_hp: int)
signal defeated(sentinel_id: String)
signal struck_hero(hero: Node, source_x: float)

const COMBAT_DOMAIN := preload("res://features/combat/domain/combat_stats.gd")
const SENTINEL_DIFFUSE := preload("res://assets/textures/sentinel_sheet.png")
const SENTINEL_NORMAL := preload("res://assets/textures/sentinel_sheet_n.png")
const LIGHT_TEX := preload("res://assets/textures/light_radial.png")
const PARTICLE_TEX := preload("res://assets/textures/particle_soft.png")
const ACTOR_FX_SHADER := preload("res://assets/shaders/actor_fx.gdshader")

enum AiState { PATROL, TELEGRAPH, LUNGE, RECOVER, DEAD }

@export var sentinel_id := "sentinel_1"
@export var patrol_radius := 150.0
@export var sight_range := 340.0

var combat := CombatStats.new(3, 0.20, 0.50, 0.20)
var ai_state: int = AiState.PATROL
var reduced_motion := false

var _home := Vector2.ZERO
var _patrol_dir := -1.0
var _state_timer := 0.0
var _lunge_dir := -1.0
var _clock := 0.0
var _hit_flash := 0.0
var _target_hero: Node2D

var _sprite: Sprite2D
var _fx_mat: ShaderMaterial
var _core_light: PointLight2D
var _hurt_area: Area2D
var _shatter_fx: CPUParticles2D
var _body_col: CollisionShape2D


func _ready() -> void:
	collision_layer = 4
	collision_mask = 1
	_home = global_position
	_build_visuals()
	reset_sentinel()


func _build_visuals() -> void:
	_body_col = CollisionShape2D.new()
	var circle := CircleShape2D.new()
	circle.radius = 28.0
	_body_col.shape = circle
	add_child(_body_col)

	var ctex := CanvasTexture.new()
	ctex.diffuse_texture = SENTINEL_DIFFUSE
	ctex.normal_texture = SENTINEL_NORMAL

	_fx_mat = ShaderMaterial.new()
	_fx_mat.shader = ACTOR_FX_SHADER
	_fx_mat.set_shader_parameter("rim_strength", 0.30)
	_fx_mat.set_shader_parameter("rim_color", Color(1.0, 0.42, 0.22, 1.0))

	_sprite = Sprite2D.new()
	_sprite.texture = ctex
	_sprite.hframes = 3
	_sprite.frame = 0
	_sprite.scale = Vector2(0.56, 0.56)
	_sprite.material = _fx_mat
	add_child(_sprite)

	_core_light = PointLight2D.new()
	_core_light.texture = LIGHT_TEX
	_core_light.color = Color(1.0, 0.34, 0.18, 1.0)
	_core_light.energy = 1.35
	_core_light.texture_scale = 1.45
	add_child(_core_light)

	_hurt_area = Area2D.new()
	_hurt_area.collision_layer = 0
	_hurt_area.collision_mask = 2
	var area_col := CollisionShape2D.new()
	var area_shape := CircleShape2D.new()
	area_shape.radius = 34.0
	area_col.shape = area_shape
	_hurt_area.add_child(area_col)
	add_child(_hurt_area)

	_shatter_fx = CPUParticles2D.new()
	_shatter_fx.texture = PARTICLE_TEX
	_shatter_fx.emitting = false
	_shatter_fx.one_shot = true
	_shatter_fx.amount = 24
	_shatter_fx.lifetime = 0.62
	_shatter_fx.explosiveness = 0.92
	_shatter_fx.spread = 180.0
	_shatter_fx.gravity = Vector2(0.0, 380.0)
	_shatter_fx.initial_velocity_min = 95.0
	_shatter_fx.initial_velocity_max = 260.0
	_shatter_fx.scale_amount_min = 0.22
	_shatter_fx.scale_amount_max = 0.52
	_shatter_fx.color = Color(1.0, 0.52, 0.20, 0.95)
	add_child(_shatter_fx)


func bind_hero(hero: Node2D) -> void:
	_target_hero = hero


func reset_sentinel() -> void:
	global_position = _home
	velocity = Vector2.ZERO
	combat.reset()
	ai_state = AiState.PATROL
	_patrol_dir = -1.0
	_state_timer = 0.0
	_hit_flash = 0.0
	_sprite.visible = true
	_sprite.frame = 0
	_core_light.enabled = true
	_core_light.energy = 1.35
	_body_col.disabled = false
	_hurt_area.monitoring = true
	queue_redraw()


func receive_hero_slash(knock_dir: float, damage: int, attack_id: int) -> bool:
	if ai_state == AiState.DEAD:
		return false
	var res := combat.take_damage(damage, knock_dir, attack_id)
	if not res.applied:
		return false
	_hit_flash = 1.0
	velocity = Vector2(knock_dir * 260.0, -45.0)
	damaged.emit(combat.hp)
	queue_redraw()
	if res.dead:
		ai_state = AiState.DEAD
		_sprite.visible = false
		_core_light.enabled = false
		_body_col.disabled = true
		_hurt_area.monitoring = false
		if not reduced_motion:
			_shatter_fx.restart()
			_shatter_fx.emitting = true
		defeated.emit(sentinel_id)
	else:
		ai_state = AiState.RECOVER
		_state_timer = 0.34
	return true


func _physics_process(delta: float) -> void:
	_clock += delta
	combat.tick(delta)
	_hit_flash = maxf(0.0, _hit_flash - delta * 5.8)
	_fx_mat.set_shader_parameter("hit_strength", _hit_flash)

	if ai_state == AiState.DEAD:
		return

	var hover_y := _home.y + (0.0 if reduced_motion else sin(_clock * 2.6 + _home.x * 0.01) * 10.0)
	match ai_state:
		AiState.PATROL:
			_sprite.frame = 0
			_core_light.color = Color(1.0, 0.34, 0.18, 1.0)
			_core_light.energy = 1.35
			velocity.x = lerpf(velocity.x, _patrol_dir * 92.0, minf(1.0, delta * 5.0))
			velocity.y = (hover_y - global_position.y) * 5.0
			if global_position.x < _home.x - patrol_radius:
				_patrol_dir = 1.0
			elif global_position.x > _home.x + patrol_radius:
				_patrol_dir = -1.0
			_sprite.flip_h = _patrol_dir > 0.0
			if _hero_in_sight():
				ai_state = AiState.TELEGRAPH
				_state_timer = 0.52
				_lunge_dir = 1.0 if _target_hero.global_position.x >= global_position.x else -1.0
				_sprite.flip_h = _lunge_dir > 0.0
				telegraphed.emit()
		AiState.TELEGRAPH:
			_sprite.frame = 1
			_core_light.color = Color(1.0, 0.68, 0.18, 1.0)
			_core_light.energy = 2.65
			velocity = velocity.lerp(Vector2(-_lunge_dir * 34.0, (hover_y - global_position.y) * 4.0), minf(1.0, delta * 8.0))
			_state_timer -= delta
			if _state_timer <= 0.0:
				ai_state = AiState.LUNGE
				_state_timer = 0.36
				velocity = Vector2(_lunge_dir * 450.0, 0.0)
				lunged.emit()
		AiState.LUNGE:
			_sprite.frame = 2
			_sprite.flip_h = _lunge_dir > 0.0
			_core_light.color = Color(1.0, 0.22, 0.16, 1.0)
			_core_light.energy = 2.85
			velocity.y = 0.0
			_state_timer -= delta
			if _state_timer <= 0.0 or is_on_wall():
				ai_state = AiState.RECOVER
				_state_timer = 0.62
		AiState.RECOVER:
			_sprite.frame = 0
			_core_light.energy = lerpf(_core_light.energy, 1.15, minf(1.0, delta * 6.0))
			velocity = velocity.lerp(Vector2(0.0, (hover_y - global_position.y) * 4.5), minf(1.0, delta * 6.0))
			_state_timer -= delta
			if _state_timer <= 0.0:
				ai_state = AiState.PATROL

	move_and_slide()

	for body in _hurt_area.get_overlapping_bodies():
		if body == _target_hero:
			struck_hero.emit(body, global_position.x)


func _hero_in_sight() -> bool:
	if _target_hero == null or not is_instance_valid(_target_hero):
		return false
	var diff := _target_hero.global_position - global_position
	return absf(diff.x) <= sight_range and absf(diff.y) <= 130.0


func _draw() -> void:
	if ai_state == AiState.DEAD or combat.hp >= combat.max_hp:
		return
	var bar_w := 56.0
	var bar_h := 6.0
	var origin := Vector2(-bar_w * 0.5, -62.0)
	draw_rect(Rect2(origin - Vector2(2.0, 2.0), Vector2(bar_w + 4.0, bar_h + 4.0)), Color(0.06, 0.08, 0.12, 0.88))
	var ratio := float(combat.hp) / float(combat.max_hp)
	draw_rect(Rect2(origin, Vector2(bar_w * ratio, bar_h)), Color(0.98, 0.34, 0.24, 1.0))
