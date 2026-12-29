class_name BrazierProp
extends Node2D
## Flickering ancient fire brazier casting warm normal-mapped shadows and rising embers.

const BRAZIER_DIFFUSE := preload("res://assets/textures/brazier.png")
const BRAZIER_NORMAL := preload("res://assets/textures/brazier_n.png")
const LIGHT_TEX := preload("res://assets/textures/light_radial.png")
const PARTICLE_TEX := preload("res://assets/textures/particle_soft.png")

@export var light_scale := 3.15
@export var base_energy := 2.95
@export var cast_shadows := true

var reduced_motion := false
var _light: PointLight2D
var _embers: CPUParticles2D
var _phase := 0.0


func _ready() -> void:
	_phase = fmod(global_position.x * 0.037 + global_position.y * 0.019, TAU)
	var ctex := CanvasTexture.new()
	ctex.diffuse_texture = BRAZIER_DIFFUSE
	ctex.normal_texture = BRAZIER_NORMAL

	var spr := Sprite2D.new()
	spr.texture = ctex
	spr.scale = Vector2(0.56, 0.56)
	spr.offset = Vector2(0.0, -90.0)
	add_child(spr)

	_light = PointLight2D.new()
	_light.texture = LIGHT_TEX
	_light.position = Vector2(0.0, -76.0)
	_light.color = Color(1.0, 0.56, 0.18, 1.0)
	_light.energy = base_energy
	_light.texture_scale = light_scale
	_light.shadow_enabled = cast_shadows
	_light.shadow_filter = PointLight2D.SHADOW_FILTER_PCF5
	_light.shadow_filter_smooth = 1.8
	add_child(_light)

	_embers = CPUParticles2D.new()
	_embers.texture = PARTICLE_TEX
	_embers.position = Vector2(0.0, -76.0)
	_embers.amount = 14
	_embers.lifetime = 1.45
	_embers.direction = Vector2(0.0, -1.0)
	_embers.spread = 28.0
	_embers.gravity = Vector2(0.0, -16.0)
	_embers.initial_velocity_min = 18.0
	_embers.initial_velocity_max = 46.0
	_embers.scale_amount_min = 0.08
	_embers.scale_amount_max = 0.22
	_embers.color = Color(1.0, 0.68, 0.26, 0.85)
	add_child(_embers)


func _process(delta: float) -> void:
	_phase += delta * 6.5
	if reduced_motion:
		_light.energy = base_energy
		_embers.emitting = false
		return
	_embers.emitting = true
	var flicker := sin(_phase) * 0.14 + sin(_phase * 2.37) * 0.09
	_light.energy = base_energy + flicker
	_light.texture_scale = light_scale + flicker * 0.08
