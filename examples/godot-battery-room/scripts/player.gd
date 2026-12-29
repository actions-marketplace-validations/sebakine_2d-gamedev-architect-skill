extends CharacterBody2D

@export var move_speed: float = 180.0
var move_dir: Vector2 = Vector2.ZERO

func set_move_direction(direction: Vector2) -> void:
	move_dir = direction.normalized()

func _physics_process(_delta: float) -> void:
	velocity = move_dir * move_speed
	move_and_slide()
