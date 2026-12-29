class_name SanctumWorldBuilder
extends RefCounted
## Pure world geometry, parallax, volumetric god-rays, and LightOccluder2D builder (0 marker families).

const BG_FAR_TEX := preload("res://assets/textures/bg_far.png")
const BG_MID_TEX := preload("res://assets/textures/bg_mid.png")
const BG_MID_NORMAL := preload("res://assets/textures/bg_mid_n.png")
const PLATFORM_TEX := preload("res://assets/textures/platform_slab.png")
const PLATFORM_NORMAL := preload("res://assets/textures/platform_slab_n.png")
const BLOCK_TEX := preload("res://assets/textures/stone_block.png")
const BLOCK_NORMAL := preload("res://assets/textures/stone_block_n.png")
const PARTICLE_TEX := preload("res://assets/textures/particle_soft.png")
const WHITE_QUAD_TEX := preload("res://assets/textures/slash_quad.png")
const GOD_RAYS_SHADER := preload("res://assets/shaders/god_rays.gdshader")

const WORLD_WIDTH := 2720.0


static func build_environment(root: Node2D) -> void:
	var mod := CanvasModulate.new()
	mod.color = Color(0.32, 0.38, 0.52, 1.0)
	root.add_child(mod)

	var env := Environment.new()
	env.background_mode = Environment.BG_CANVAS
	env.tonemap_mode = Environment.TONE_MAPPER_ACES
	env.glow_enabled = true
	env.glow_normalized = true
	env.glow_intensity = 0.82
	env.glow_strength = 1.12
	env.glow_bloom = 0.24
	env.glow_hdr_threshold = 0.90
	env.glow_blend_mode = Environment.GLOW_BLEND_MODE_ADDITIVE

	var we := WorldEnvironment.new()
	we.environment = env
	root.add_child(we)


static func build_parallax_and_atmosphere(root: Node2D) -> Array[ShaderMaterial]:
	var unshaded := CanvasItemMaterial.new()
	unshaded.light_mode = CanvasItemMaterial.LIGHT_MODE_UNSHADED

	var far_p := Parallax2D.new()
	far_p.scroll_scale = Vector2(0.18, 0.06)
	far_p.repeat_size = Vector2(1280.0, 0.0)
	far_p.repeat_times = 3
	far_p.z_index = -30
	var far_spr := Sprite2D.new()
	far_spr.texture = BG_FAR_TEX
	far_spr.centered = false
	far_spr.position = Vector2(-120.0, -40.0)
	far_spr.scale = Vector2(1.06, 1.10)
	far_spr.material = unshaded
	far_spr.modulate = Color(0.88, 0.93, 1.0, 1.0)
	far_p.add_child(far_spr)
	root.add_child(far_p)

	var mid_p := Parallax2D.new()
	mid_p.scroll_scale = Vector2(0.46, 0.18)
	mid_p.repeat_size = Vector2(1280.0, 0.0)
	mid_p.repeat_times = 3
	mid_p.z_index = -18
	var mid_ctex := CanvasTexture.new()
	mid_ctex.diffuse_texture = BG_MID_TEX
	mid_ctex.normal_texture = BG_MID_NORMAL
	var mid_spr := Sprite2D.new()
	mid_spr.texture = mid_ctex
	mid_spr.centered = false
	mid_spr.position = Vector2(-60.0, -24.0)
	mid_spr.scale = Vector2(1.04, 1.08)
	mid_spr.modulate = Color(0.86, 0.90, 0.98, 0.95)
	mid_p.add_child(mid_spr)
	root.add_child(mid_p)

	var ray_mats: Array[ShaderMaterial] = []
	var ray_positions := [
		Vector2(220.0, 310.0),
		Vector2(1080.0, 300.0),
		Vector2(1840.0, 300.0),
		Vector2(2390.0, 290.0),
	]
	for pos in ray_positions:
		var rmat := ShaderMaterial.new()
		rmat.shader = GOD_RAYS_SHADER
		rmat.set_shader_parameter("shaft_color", Color(0.28, 0.90, 0.88, 0.22))
		ray_mats.append(rmat)
		var spr := Sprite2D.new()
		spr.texture = WHITE_QUAD_TEX
		spr.position = pos
		spr.scale = Vector2(3.4, 5.4)
		spr.material = rmat
		spr.z_index = -8
		root.add_child(spr)

	var spores := CPUParticles2D.new()
	spores.texture = PARTICLE_TEX
	spores.position = Vector2(1360.0, 300.0)
	spores.emission_shape = CPUParticles2D.EMISSION_SHAPE_RECTANGLE
	spores.emission_rect_extents = Vector2(1320.0, 320.0)
	spores.amount = 65
	spores.lifetime = 5.5
	spores.gravity = Vector2(6.0, -8.0)
	spores.initial_velocity_min = 6.0
	spores.initial_velocity_max = 22.0
	spores.scale_amount_min = 0.08
	spores.scale_amount_max = 0.22
	spores.color = Color(0.45, 0.96, 0.94, 0.42)
	spores.z_index = -4
	root.add_child(spores)

	return ray_mats


static func build_architecture(root: Node2D) -> void:
	var geo := Node2D.new()
	geo.name = "Architecture"
	root.add_child(geo)

	var slab_ctex := CanvasTexture.new()
	slab_ctex.diffuse_texture = PLATFORM_TEX
	slab_ctex.normal_texture = PLATFORM_NORMAL

	var block_ctex := CanvasTexture.new()
	block_ctex.diffuse_texture = BLOCK_TEX
	block_ctex.normal_texture = BLOCK_NORMAL

	# Continuous floor spanning Chambers 1-3 (y=600) + elevated Sanctuary Dais (y=540)
	_add_stone_run(geo, slab_ctex, 0.0, 600.0, 2120.0, 136.0, true)
	_add_stone_run(geo, slab_ctex, 2120.0, 540.0, 620.0, 196.0, true)
	_add_stone_slab(geo, slab_ctex, Vector2(2095.0, 570.0), Vector2(120.0, 54.0), false)

	# Outer stone boundary walls
	_add_block_column(geo, block_ctex, -40.0, -60.0, 80.0, 760.0, true)
	_add_block_column(geo, block_ctex, WORLD_WIDTH - 40.0, -60.0, 80.0, 760.0, true)

	# Chamber 1: Entry Antechamber crystal ledge
	_add_stone_slab(geo, slab_ctex, Vector2(455.0, 492.0), Vector2(210.0, 54.0), true)

	# Chamber 2: Sunken Sentinel Hall bridges + elevated shrine
	_add_stone_slab(geo, slab_ctex, Vector2(960.0, 480.0), Vector2(210.0, 54.0), true)
	_add_stone_slab(geo, slab_ctex, Vector2(1265.0, 386.0), Vector2(250.0, 54.0), true)

	# Chamber 3: Basalt Chimney (wall-jump pillars flush with high balcony + stepping slabs)
	_add_block_column(geo, block_ctex, 1575.0, 220.0, 74.0, 280.0, true)
	_add_block_column(geo, block_ctex, 1825.0, 246.0, 74.0, 254.0, true)
	_add_stone_slab(geo, slab_ctex, Vector2(1700.0, 485.0), Vector2(138.0, 48.0), false)
	_add_stone_slab(geo, slab_ctex, Vector2(1700.0, 358.0), Vector2(138.0, 48.0), false)
	_add_stone_slab(geo, slab_ctex, Vector2(1965.0, 246.0), Vector2(224.0, 56.0), true)
	_add_stone_slab(geo, slab_ctex, Vector2(2115.0, 356.0), Vector2(150.0, 48.0), false)


static func _add_stone_run(
	parent: Node2D,
	ctex: CanvasTexture,
	start_x: float,
	top_y: float,
	total_w: float,
	height: float,
	occlude: bool,
) -> void:
	var body := StaticBody2D.new()
	body.collision_layer = 1
	body.collision_mask = 0
	var col := CollisionShape2D.new()
	var rect := RectangleShape2D.new()
	rect.size = Vector2(total_w, height)
	col.shape = rect
	col.position = Vector2(start_x + total_w * 0.5, top_y + height * 0.5)
	body.add_child(col)

	var tile_w := 180.0
	var cursor := start_x
	while cursor < start_x + total_w:
		var seg_w := minf(tile_w, start_x + total_w - cursor)
		var spr := Sprite2D.new()
		spr.texture = ctex
		spr.centered = false
		spr.position = Vector2(cursor, top_y - 10.0)
		spr.scale = Vector2((seg_w + 4.0) / 288.0, (height + 16.0) / 128.0)
		body.add_child(spr)
		cursor += tile_w

	if occlude:
		_add_occluder(body, Rect2(start_x, top_y + 10.0, total_w, height))
	parent.add_child(body)


static func _add_stone_slab(
	parent: Node2D,
	ctex: CanvasTexture,
	center: Vector2,
	size: Vector2,
	occlude: bool,
) -> void:
	var body := StaticBody2D.new()
	body.collision_layer = 1
	body.collision_mask = 0
	body.position = center
	var col := CollisionShape2D.new()
	var rect := RectangleShape2D.new()
	rect.size = size
	col.shape = rect
	body.add_child(col)

	var spr := Sprite2D.new()
	spr.texture = ctex
	spr.scale = Vector2((size.x + 18.0) / 288.0, (size.y + 24.0) / 128.0)
	spr.position = Vector2(0.0, -3.0)
	body.add_child(spr)

	if occlude:
		_add_occluder(body, Rect2(-size.x * 0.46, -size.y * 0.35, size.x * 0.92, size.y * 0.7))
	parent.add_child(body)


static func _add_block_column(
	parent: Node2D,
	ctex: CanvasTexture,
	left_x: float,
	top_y: float,
	width: float,
	height: float,
	occlude: bool,
) -> void:
	var body := StaticBody2D.new()
	body.collision_layer = 1
	body.collision_mask = 0
	var col := CollisionShape2D.new()
	var rect := RectangleShape2D.new()
	rect.size = Vector2(width, height)
	col.shape = rect
	col.position = Vector2(left_x + width * 0.5, top_y + height * 0.5)
	body.add_child(col)

	var step_h := width
	var cy := top_y
	while cy < top_y + height:
		var seg_h := minf(step_h, top_y + height - cy)
		var spr := Sprite2D.new()
		spr.texture = ctex
		spr.centered = false
		spr.position = Vector2(left_x - 3.0, cy)
		spr.scale = Vector2((width + 6.0) / 160.0, (seg_h + 2.0) / 160.0)
		body.add_child(spr)
		cy += step_h

	if occlude:
		_add_occluder(body, Rect2(left_x + 4.0, top_y + 4.0, width - 8.0, height - 8.0))
	parent.add_child(body)


static func _add_occluder(parent: Node2D, r: Rect2) -> void:
	var occ := LightOccluder2D.new()
	var poly := OccluderPolygon2D.new()
	poly.polygon = PackedVector2Array([
		r.position,
		Vector2(r.end.x, r.position.y),
		r.end,
		Vector2(r.position.x, r.end.y),
	])
	occ.occluder = poly
	parent.add_child(occ)
