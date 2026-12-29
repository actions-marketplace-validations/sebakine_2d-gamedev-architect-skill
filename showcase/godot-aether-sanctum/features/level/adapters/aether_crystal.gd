class_name AetherCrystalProp
extends Area2D
## Collectible bioluminescent Aether Crystal with dynamic cyan glow and shatter chime burst.

signal collected(crystal_id: String)

const CRYSTAL_DIFFUSE := preload("res://assets/textures/crystal.png")
const CRYSTAL_NORMAL := preload("res://assets/textures/crystal_n.png")
const LIGHT_TEX := preload("res://assets/textures/light_radial.png")
const PARTICLE_TEX := preload("res://assets/textures/particle_soft.png")

@export var crystal_id := "crystal_1"

var reduced_motion := false
var _is_collected := false
var _clock := 0.0
var _sprite: Sprite2D
var _light: PointLight2D
var _burst: CPUParticles2D


func _ready() -> void:
	collision_layer = 8
	collision_mask = 2
	body_entered.connect(_on_body_entered)

	var col := CollisionShape2D.new()
	var shape := CircleShape2D.new()
	shape.radius = 30.0
	col.shape = shape
	add_child(col)

	var ctex := CanvasTexture.new()
	ctex.diffuse_texture = CRYSTAL_DIFFUSE
	ctex.normal_texture = CRYSTAL_NORMAL

	_sprite = Sprite2D.new()
	_sprite.texture = ctex
	_sprite.scale = Vector2(0.46, 0.46)
	add_child(_sprite)

	_light = PointLight2D.new()
	_light.texture = LIGHT_TEX
	_light.color = Color(0.24, 0.96, 0.92, 1.0)
	_light.energy = 1.95
	_light.texture_scale = 1.9
	add_child(_light)

	_burst = CPUParticles2D.new()
	_burst.texture = PARTICLE_TEX
	_burst.emitting = false
	_burst.one_shot = true
	_burst.amount = 22
	_burst.lifetime = 0.65
	_burst.explosiveness = 0.95
	_burst.spread = 180.0
	_burst.gravity = Vector2(0.0, -40.0)
	_burst.initial_velocity_min = 60.0
	_burst.initial_velocity_max = 185.0
	_burst.scale_amount_min = 0.16
	_burst.scale_amount_max = 0.42
	_burst.color = Color(0.38, 1.0, 0.96, 0.96)
	add_child(_burst)


func reset_crystal() -> void:
	_is_collected = false
	_sprite.visible = true
	_light.enabled = true
	monitoring = true


func _process(delta: float) -> void:
	if _is_collected:
		return
	_clock += delta * 2.8
	var bob := 0.0 if reduced_motion else sin(_clock) * 6.0
	_sprite.position.y = bob
	_light.energy = 1.95 + (0.0 if reduced_motion else sin(_clock * 1.6) * 0.24)


func _on_body_entered(body: Node) -> void:
	if _is_collected or not body is CharacterBody2D:
		return
	_is_collected = true
	_sprite.visible = false
	_light.enabled = false
	set_deferred("monitoring", false)
	if not reduced_motion:
		_burst.restart()
		_burst.emitting = true
	collected.emit(crystal_id)
