class_name KnightLocomotion
extends RefCounted
## Pure deterministic 2D Metroidvania locomotion: coyote, jump buffer,
## variable jump cut, wall-slide, wall-jump, and directional air/ground dash.

const MAX_SPEED := 360.0
const GROUND_ACCEL := 2600.0
const GROUND_DECEL := 2900.0
const AIR_ACCEL := 1950.0
const AIR_DECEL := 1150.0
const GRAVITY := 1520.0
const FALL_GRAVITY := 2120.0
const MAX_FALL := 860.0
const JUMP_VELOCITY := -620.0
const JUMP_CUT_MULT := 0.46
const COYOTE_SEC := 0.090
const BUFFER_SEC := 0.120

const WALL_SLIDE_MAX_FALL := 175.0
const WALL_JUMP_X := 410.0
const WALL_JUMP_Y := -595.0
const WALL_LOCK_SEC := 0.110

const DASH_SPEED := 860.0
const DASH_DURATION := 0.160
const DASH_COOLDOWN := 0.420

enum Mode { IDLE, RUN, JUMP, FALL, WALL_SLIDE, DASH }

var velocity := Vector2.ZERO
var facing := 1
var coyote_timer := 0.0
var buffer_timer := 0.0
var wall_lock_timer := 0.0
var dash_timer := 0.0
var dash_cooldown := 0.0
var dash_dir := 1
var air_dash_available := true
var was_on_floor := false
var mode: int = Mode.IDLE


func reset(start_facing: int = 1) -> void:
	velocity = Vector2.ZERO
	facing = 1 if start_facing >= 0 else -1
	coyote_timer = 0.0
	buffer_timer = 0.0
	wall_lock_timer = 0.0
	dash_timer = 0.0
	dash_cooldown = 0.0
	dash_dir = facing
	air_dash_available = true
	was_on_floor = false
	mode = Mode.IDLE


func is_dashing() -> bool:
	return dash_timer > 0.0


func dash_ready_ratio() -> float:
	if dash_timer > 0.0:
		return 0.0
	if dash_cooldown <= 0.0:
		return 1.0 if air_dash_available else 0.35
	return clampf(1.0 - (dash_cooldown / DASH_COOLDOWN), 0.0, 1.0)


func step(
	dt: float,
	input_dir: float,
	jump_pressed: bool,
	jump_held: bool,
	dash_pressed: bool,
	on_floor: bool,
	wall_dir: int,
) -> Dictionary:
	var jumped := false
	var wall_jumped := false
	var dashed := false
	var landed := on_floor and not was_on_floor

	if on_floor:
		coyote_timer = COYOTE_SEC
		air_dash_available = true
	else:
		coyote_timer = maxf(0.0, coyote_timer - dt)

	if jump_pressed:
		buffer_timer = BUFFER_SEC
	else:
		buffer_timer = maxf(0.0, buffer_timer - dt)

	dash_cooldown = maxf(0.0, dash_cooldown - dt)
	wall_lock_timer = maxf(0.0, wall_lock_timer - dt)

	if absf(input_dir) > 0.05 and wall_lock_timer <= 0.0 and dash_timer <= 0.0:
		facing = 1 if input_dir > 0.0 else -1

	if dash_pressed and dash_timer <= 0.0 and dash_cooldown <= 0.0 and (on_floor or air_dash_available):
		dash_timer = DASH_DURATION
		dash_cooldown = DASH_COOLDOWN
		if not on_floor:
			air_dash_available = false
		if absf(input_dir) > 0.05:
			dash_dir = 1 if input_dir > 0.0 else -1
		elif not on_floor and wall_dir != 0:
			dash_dir = -wall_dir
		else:
			dash_dir = facing
		facing = dash_dir
		velocity = Vector2(dash_dir * DASH_SPEED, 0.0)
		dashed = true

	var wall_sliding := false
	if dash_timer > 0.0:
		dash_timer = maxf(0.0, dash_timer - dt)
		velocity = Vector2(dash_dir * DASH_SPEED, 0.0)
		if dash_timer <= 0.0:
			velocity.x *= 0.55
		mode = Mode.DASH
	else:
		if wall_lock_timer <= 0.0:
			var target_x := input_dir * MAX_SPEED
			var accel := GROUND_ACCEL if on_floor else AIR_ACCEL
			var decel := GROUND_DECEL if on_floor else AIR_DECEL
			var rate := accel if absf(input_dir) > 0.05 else decel
			velocity.x = move_toward(velocity.x, target_x, rate * dt)

		var grav := FALL_GRAVITY if velocity.y > 0.0 else GRAVITY
		if not on_floor:
			velocity.y = minf(velocity.y + grav * dt, MAX_FALL)
		elif velocity.y > 0.0:
			velocity.y = 0.0

		var pressing_into_wall := wall_dir != 0 and signf(input_dir) == float(wall_dir)
		if not on_floor and wall_dir != 0 and velocity.y > 0.0 and (pressing_into_wall or absf(input_dir) < 0.05):
			wall_sliding = true
			velocity.y = minf(velocity.y, WALL_SLIDE_MAX_FALL)

		if buffer_timer > 0.0:
			if coyote_timer > 0.0:
				velocity.y = JUMP_VELOCITY
				coyote_timer = 0.0
				buffer_timer = 0.0
				jumped = true
			elif not on_floor and wall_dir != 0:
				velocity.x = -float(wall_dir) * WALL_JUMP_X
				velocity.y = WALL_JUMP_Y
				facing = -wall_dir
				wall_lock_timer = WALL_LOCK_SEC
				buffer_timer = 0.0
				wall_jumped = true
				wall_sliding = false

		if not jump_held and velocity.y < -120.0:
			velocity.y *= JUMP_CUT_MULT

		if wall_sliding:
			mode = Mode.WALL_SLIDE
		elif not on_floor:
			mode = Mode.JUMP if velocity.y < 0.0 else Mode.FALL
		elif absf(velocity.x) > 18.0:
			mode = Mode.RUN
		else:
			mode = Mode.IDLE

	was_on_floor = on_floor
	return {
		"velocity": velocity,
		"jumped": jumped,
		"wall_jumped": wall_jumped,
		"dashed": dashed,
		"landed": landed,
		"wall_sliding": wall_sliding,
		"facing": facing,
		"mode": mode,
		"dash_ready_ratio": dash_ready_ratio(),
	}
