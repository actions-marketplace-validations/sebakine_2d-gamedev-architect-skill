extends SceneTree
## Headless deterministic verification suite for Aether Sanctum (domain + live scene smoke).

const LOCOMOTION_SCRIPT := preload("res://features/movement/domain/knight_locomotion.gd")
const COMBAT_SCRIPT := preload("res://features/combat/domain/combat_stats.gd")
const FLOW_SCRIPT := preload("res://features/level/domain/sanctum_flow.gd")
const SANCTUM_SCENE := preload("res://scenes/sanctum.tscn")

var _failures: Array[String] = []


func _initialize() -> void:
	call_deferred("_run_all")


func _assert_true(cond: bool, msg: String) -> void:
	if not cond:
		_failures.append(msg)


func _run_all() -> void:
	_test_coyote_and_buffer()
	_test_wall_jump_and_dash()
	_test_combat_iframes_and_dedup()
	_test_sanctum_flow_and_negative_gate()
	await _test_live_scene_and_resets()

	if _failures.is_empty():
		print("AETHER_SANCTUM_TESTS_PASSED: 5/5 suites green")
		quit(0)
	else:
		for f in _failures:
			push_error("FAIL: " + f)
		quit(1)


func _test_coyote_and_buffer() -> void:
	# Coyote window: 89 ms passes, 91 ms expires
	var loc_ok: KnightLocomotion = LOCOMOTION_SCRIPT.new()
	loc_ok.step(0.016, 0.0, false, false, false, true, 0)
	loc_ok.step(0.089, 0.0, false, false, false, false, 0)
	var r_ok := loc_ok.step(0.001, 0.0, true, true, false, false, 0)
	_assert_true(r_ok.jumped, "Coyote jump should trigger at 89ms")

	var loc_late: KnightLocomotion = LOCOMOTION_SCRIPT.new()
	loc_late.step(0.016, 0.0, false, false, false, true, 0)
	loc_late.step(0.091, 0.0, false, false, false, false, 0)
	var r_late := loc_late.step(0.001, 0.0, true, true, false, false, 0)
	_assert_true(not r_late.jumped, "Coyote jump must fail at 91ms")

	# Jump buffer: 119 ms triggers on landing, 121 ms expires
	var buf_ok: KnightLocomotion = LOCOMOTION_SCRIPT.new()
	buf_ok.step(0.016, 0.0, true, true, false, false, 0)
	buf_ok.step(0.119, 0.0, false, true, false, false, 0)
	var b_ok := buf_ok.step(0.001, 0.0, false, true, false, true, 0)
	_assert_true(b_ok.jumped, "Jump buffer should trigger at 119ms")

	var buf_late: KnightLocomotion = LOCOMOTION_SCRIPT.new()
	buf_late.step(0.016, 0.0, true, true, false, false, 0)
	buf_late.step(0.121, 0.0, false, true, false, false, 0)
	var b_late := buf_late.step(0.001, 0.0, false, true, false, true, 0)
	_assert_true(not b_late.jumped, "Jump buffer must expire at 121ms")


func _test_wall_jump_and_dash() -> void:
	var loc: KnightLocomotion = LOCOMOTION_SCRIPT.new()
	loc.velocity = Vector2(0.0, 260.0)
	var slide := loc.step(0.016, 1.0, false, false, false, false, 1)
	_assert_true(slide.wall_sliding, "Pressing into right wall while falling must wall-slide")
	_assert_true(slide.velocity.y <= KnightLocomotion.WALL_SLIDE_MAX_FALL + 0.1, "Wall slide caps fall speed")

	var wj := loc.step(0.016, 1.0, true, true, false, false, 1)
	_assert_true(wj.wall_jumped, "Jump during wall contact must wall-jump")
	_assert_true(wj.velocity.x < -300.0 and wj.velocity.y < -500.0, "Wall-jump pushes away and upward")

	var d := loc.step(0.016, 1.0, false, false, true, false, 0)
	_assert_true(d.dashed, "Air dash must trigger once")
	_assert_true(absf(d.velocity.x) >= KnightLocomotion.DASH_SPEED - 1.0, "Dash velocity matches tuning")
	# Advance past dash duration & cooldown while airborne: air dash stays locked until landing
	for _i in range(40):
		loc.step(0.016, 0.0, false, false, false, false, 0)
	var d2 := loc.step(0.016, 1.0, false, false, true, false, 0)
	_assert_true(not d2.dashed, "Second air dash without landing must be denied")


func _test_combat_iframes_and_dedup() -> void:
	var c: CombatStats = COMBAT_SCRIPT.new(3, 0.25, 0.30, 0.15)
	var atk1 := c.try_start_attack()
	_assert_true(atk1 == 1, "First attack starts with seq 1")
	_assert_true(c.try_start_attack() == 0, "Attack rejected during cooldown")

	var hit1 := c.take_damage(1, 1.0, 77)
	_assert_true(hit1.applied and hit1.hp == 2, "First hit applies damage")
	var hit_iframe := c.take_damage(1, 1.0, 78)
	_assert_true(not hit_iframe.applied, "Hit during invulnerability rejected")

	c.tick(0.30)
	var hit_dup := c.take_damage(1, 1.0, 77)
	_assert_true(not hit_dup.applied, "Duplicate attack_id must be deduplicated")
	var hit2 := c.take_damage(2, -1.0, 79)
	_assert_true(hit2.applied and hit2.dead and hit2.hp == 0, "Lethal hit marks dead")


func _test_sanctum_flow_and_negative_gate() -> void:
	var flow: SanctumFlow = FLOW_SCRIPT.new(3, 3)
	_assert_true(flow.try_enter_portal() == "locked", "Portal must stay locked at 0/3 crystals")
	_assert_true(flow.collect_crystal("crystal_1"), "Collect crystal 1")
	_assert_true(not flow.collect_crystal("crystal_1"), "Duplicate crystal ignored")
	_assert_true(flow.try_enter_portal() == "locked", "Portal must stay locked at 1/3")
	_assert_true(flow.collect_crystal("crystal_2"), "Collect crystal 2")
	_assert_true(flow.try_enter_portal() == "locked", "Portal must stay locked at 2/3")
	_assert_true(flow.collect_crystal("crystal_3"), "Collect crystal 3")
	_assert_true(flow.portal_unlocked(), "Portal unlocks at 3/3")
	_assert_true(flow.try_enter_portal() == "won", "Entering unsealed portal wins")
	flow.reset()
	_assert_true(flow.state == SanctumFlow.State.PLAYING and flow.crystal_count() == 0, "Reset clears flow")


func _test_live_scene_and_resets() -> void:
	var scene: SanctumRoot = SANCTUM_SCENE.instantiate()
	root.add_child(scene)
	await process_frame
	await physics_frame

	_assert_true(scene.hero != null, "Hero spawned")
	_assert_true(scene.sentinels.size() == 3, "3 Sentinels spawned")
	_assert_true(scene.crystals.size() == 3, "3 Aether Crystals spawned")
	_assert_true(scene.portal != null, "Sanctuary Portal spawned")
	_assert_true(scene.flow.try_enter_portal() == "locked", "Live scene portal starts sealed")

	# Two consecutive clean resets after mutating state
	scene.flow.collect_crystal("crystal_1")
	scene.hero.apply_damage(1, 0.0)
	scene.reset_run()
	await process_frame
	_assert_true(scene.flow.crystal_count() == 0 and scene.hero.combat.hp == 5, "First reset restores full state")

	scene.flow.collect_crystal("crystal_1")
	scene.flow.collect_crystal("crystal_2")
	scene.flow.collect_crystal("crystal_3")
	scene.reset_run()
	await process_frame
	_assert_true(scene.flow.crystal_count() == 0 and not scene.flow.portal_unlocked(), "Second consecutive reset clean")

	scene.sound_rig.stop_all()
	scene.queue_free()
	await process_frame
	await process_frame
