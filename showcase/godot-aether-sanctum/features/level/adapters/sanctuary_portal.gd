class_name SanctuaryPortalProp
extends Area2D
## Monumental Sanctuary Portal archway switching between dormant sealed basalt and radiant cyan vortex.

signal entered

const PORTAL_OPEN_TEX := preload("res://assets/textures/portal_open.png")
const PORTAL_SEALED_TEX := preload("res://assets/textures/portal_sealed.png")
const PORTAL_NORMAL := preload("res://assets/textures/portal_open_n.png")
const LIGHT_TEX := preload("res://assets/textures/light_radial.png")
const PARTICLE_TEX := preload("res://assets/textures/particle_soft.png")

var reduced_motion := false
var _unlocked := false
var _clock := 0.0
var _reject_pulse := 0.0
var _sprite: Sprite2D
var _open_ctex: CanvasTexture
var _sealed_ctex: CanvasTexture
var _light: PointLight2D
var _vortex_fx: CPUParticles2D


func _ready() -> void:
	collision_layer = 8
	collision_mask = 2
	body_entered.connect(_on_body_entered)

	var col := CollisionShape2D.new()
	var rect := RectangleShape2D.new()
	rect.size = Vector2(94.0, 152.0)
	col.shape = rect
	col.position = Vector2(0.0, -82.0)
	add_child(col)

	_open_ctex = CanvasTexture.new()
	_open_ctex.diffuse_texture = PORTAL_OPEN_TEX
	_open_ctex.normal_texture = PORTAL_NORMAL

	_sealed_ctex = CanvasTexture.new()
	_sealed_ctex.diffuse_texture = PORTAL_SEALED_TEX
	_sealed_ctex.normal_texture = PORTAL_NORMAL

	_sprite = Sprite2D.new()
	_sprite.texture = _sealed_ctex
	_sprite.offset = Vector2(0.0, -186.0)
	_sprite.scale = Vector2(0.76, 0.76)
	add_child(_sprite)

	_light = PointLight2D.new()
	_light.texture = LIGHT_TEX
	_light.position = Vector2(0.0, -124.0)
	_light.color = Color(0.24, 0.94, 0.96, 1.0)
	_light.energy = 0.45
	_light.texture_scale = 3.2
	add_child(_light)

	_vortex_fx = CPUParticles2D.new()
	_vortex_fx.texture = PARTICLE_TEX
	_vortex_fx.position = Vector2(0.0, -110.0)
	_vortex_fx.emission_shape = CPUParticles2D.EMISSION_SHAPE_RECTANGLE
	_vortex_fx.emission_rect_extents = Vector2(44.0, 66.0)
	_vortex_fx.emitting = false
	_vortex_fx.amount = 28
	_vortex_fx.lifetime = 1.6
	_vortex_fx.direction = Vector2(0.0, -1.0)
	_vortex_fx.spread = 35.0
	_vortex_fx.gravity = Vector2(0.0, -28.0)
	_vortex_fx.initial_velocity_min = 18.0
	_vortex_fx.initial_velocity_max = 52.0
	_vortex_fx.scale_amount_min = 0.12
	_vortex_fx.scale_amount_max = 0.34
	_vortex_fx.color = Color(0.32, 0.98, 0.98, 0.85)
	add_child(_vortex_fx)


func set_unlocked(open: bool) -> void:
	_unlocked = open
	_sprite.texture = _open_ctex if open else _sealed_ctex
	_vortex_fx.emitting = open and not reduced_motion
	if open:
		_light.color = Color(0.26, 0.96, 0.98, 1.0)
		_light.energy = 3.1


func pulse_locked_feedback() -> void:
	_reject_pulse = 1.0


func _process(delta: float) -> void:
	_clock += delta * 2.4
	if _reject_pulse > 0.0:
		_reject_pulse = maxf(0.0, _reject_pulse - delta * 2.2)
		_light.color = Color(1.0, 0.56, 0.22, 1.0)
		_light.energy = 0.65 + _reject_pulse * 1.85
		return

	if _unlocked:
		_light.color = Color(0.26, 0.96, 0.98, 1.0)
		_light.energy = 3.1 + (0.0 if reduced_motion else sin(_clock) * 0.38)
		_vortex_fx.emitting = not reduced_motion
	else:
		_light.color = Color(0.32, 0.44, 0.58, 1.0)
		_light.energy = 0.45


func _on_body_entered(body: Node) -> void:
	if body is CharacterBody2D:
		entered.emit()
