class_name SanctumFlow
extends RefCounted
## Pure level progression state machine: crystal collection, negative portal gate,
## sentinel tally, win/loss transitions and full reset.

enum State { PLAYING, WON, LOST }

var required_crystals: int
var total_sentinels: int
var state: int = State.PLAYING
var elapsed_sec := 0.0
var defeated_sentinels := 0
var _collected: Dictionary = {}


func _init(p_required_crystals: int = 3, p_total_sentinels: int = 3) -> void:
	required_crystals = maxi(1, p_required_crystals)
	total_sentinels = maxi(0, p_total_sentinels)
	reset()


func reset() -> void:
	state = State.PLAYING
	elapsed_sec = 0.0
	defeated_sentinels = 0
	_collected.clear()


func tick(dt: float) -> void:
	if state == State.PLAYING:
		elapsed_sec += maxf(0.0, dt)


func collect_crystal(crystal_id: String) -> bool:
	if state != State.PLAYING or crystal_id.is_empty() or _collected.has(crystal_id):
		return false
	_collected[crystal_id] = true
	return true


func crystal_count() -> int:
	return _collected.size()


func portal_unlocked() -> bool:
	return _collected.size() >= required_crystals


func try_enter_portal() -> String:
	if state != State.PLAYING:
		return "inactive"
	if not portal_unlocked():
		return "locked"
	state = State.WON
	return "won"


func mark_sentinel_defeated() -> void:
	if state == State.PLAYING:
		defeated_sentinels = mini(total_sentinels, defeated_sentinels + 1)


func mark_hero_defeated() -> bool:
	if state != State.PLAYING:
		return false
	state = State.LOST
	return true
