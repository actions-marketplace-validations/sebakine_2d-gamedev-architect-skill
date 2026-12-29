class_name CombatStats
extends RefCounted
## Pure deterministic health, invulnerability frames, attack cadence and hit deduplication.

var max_hp: int
var hp: int
var invuln_duration: float
var attack_cooldown_duration: float
var attack_active_duration: float

var invuln_timer := 0.0
var attack_cooldown := 0.0
var attack_active_timer := 0.0
var attack_seq := 0
var _last_hit_attack_id := -1


func _init(
	p_max_hp: int = 5,
	p_invuln: float = 0.85,
	p_atk_cd: float = 0.34,
	p_atk_active: float = 0.16,
) -> void:
	max_hp = maxi(1, p_max_hp)
	invuln_duration = p_invuln
	attack_cooldown_duration = p_atk_cd
	attack_active_duration = p_atk_active
	reset()


func reset() -> void:
	hp = max_hp
	invuln_timer = 0.0
	attack_cooldown = 0.0
	attack_active_timer = 0.0
	attack_seq = 0
	_last_hit_attack_id = -1


func tick(dt: float) -> void:
	invuln_timer = maxf(0.0, invuln_timer - dt)
	attack_cooldown = maxf(0.0, attack_cooldown - dt)
	attack_active_timer = maxf(0.0, attack_active_timer - dt)


func is_alive() -> bool:
	return hp > 0


func is_invulnerable() -> bool:
	return invuln_timer > 0.0


func is_attacking() -> bool:
	return attack_active_timer > 0.0


func try_start_attack() -> int:
	if not is_alive() or attack_cooldown > 0.0:
		return 0
	attack_seq += 1
	attack_cooldown = attack_cooldown_duration
	attack_active_timer = attack_active_duration
	return attack_seq


func grant_invuln(seconds: float) -> void:
	invuln_timer = maxf(invuln_timer, seconds)


func take_damage(amount: int, knock_dir: float, attack_id: int = -1) -> Dictionary:
	if amount <= 0 or not is_alive() or invuln_timer > 0.0:
		return {"applied": false, "dead": not is_alive(), "hp": hp, "knockback": Vector2.ZERO}
	if attack_id > 0 and attack_id == _last_hit_attack_id:
		return {"applied": false, "dead": not is_alive(), "hp": hp, "knockback": Vector2.ZERO}

	if attack_id > 0:
		_last_hit_attack_id = attack_id
	hp = maxi(0, hp - amount)
	invuln_timer = invuln_duration
	var dir := 1.0 if knock_dir >= 0.0 else -1.0
	return {
		"applied": true,
		"dead": hp == 0,
		"hp": hp,
		"knockback": Vector2(dir * 320.0, -230.0),
	}
