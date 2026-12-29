class_name SanctumHud
extends CanvasLayer
## Minimal dark-fantasy HUD overlay (marker family: ui ONLY).
## Shows vitality pips, crystal sockets (shape+color), dash gauge, subtle banner, and win/loss modal.

var _hp_pips: Array[ColorRect] = []
var _crystal_labels: Array[Label] = []
var _dash_fill: ColorRect
var _objective_lbl: Label
var _status_lbl: Label
var _banner_panel: PanelContainer
var _banner_lbl: Label
var _banner_timer := 0.0
var _modal_panel: PanelContainer
var _modal_title: Label
var _modal_body: Label


func _ready() -> void:
	layer = 10
	_build_hud()


func _make_panel_style(bg: Color, border: Color, radius: int = 8) -> StyleBoxFlat:
	var sb := StyleBoxFlat.new()
	sb.bg_color = bg
	sb.border_color = border
	sb.set_border_width_all(1)
	sb.set_corner_radius_all(radius)
	sb.content_margin_left = 14
	sb.content_margin_right = 14
	sb.content_margin_top = 10
	sb.content_margin_bottom = 10
	return sb


func _build_hud() -> void:
	var root := Control.new()
	root.set_anchors_preset(Control.PRESET_FULL_RECT)
	root.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(root)

	# Top-left Vitality + Dash compact crest panel
	var tl := PanelContainer.new()
	tl.position = Vector2(24.0, 20.0)
	tl.add_theme_stylebox_override("panel", _make_panel_style(Color(0.05, 0.07, 0.12, 0.78), Color(0.56, 0.45, 0.28, 0.55)))
	root.add_child(tl)

	var tl_box := VBoxContainer.new()
	tl_box.add_theme_constant_override("separation", 8)
	tl.add_child(tl_box)

	var hp_row := HBoxContainer.new()
	hp_row.add_theme_constant_override("separation", 6)
	tl_box.add_child(hp_row)

	var hp_tag := Label.new()
	hp_tag.text = "VITALITY"
	hp_tag.add_theme_font_size_override("font_size", 11)
	hp_tag.add_theme_color_override("font_color", Color(0.76, 0.78, 0.84, 0.88))
	hp_row.add_child(hp_tag)

	for _i in range(5):
		var pip := ColorRect.new()
		pip.custom_minimum_size = Vector2(18.0, 10.0)
		pip.color = Color(0.92, 0.28, 0.30, 1.0)
		hp_row.add_child(pip)
		_hp_pips.append(pip)

	var dash_row := HBoxContainer.new()
	dash_row.add_theme_constant_override("separation", 8)
	tl_box.add_child(dash_row)

	var dash_tag := Label.new()
	dash_tag.text = "AETHER  "
	dash_tag.add_theme_font_size_override("font_size", 11)
	dash_tag.add_theme_color_override("font_color", Color(0.45, 0.90, 0.92, 0.92))
	dash_row.add_child(dash_tag)

	var dash_bg := ColorRect.new()
	dash_bg.custom_minimum_size = Vector2(114.0, 6.0)
	dash_bg.color = Color(0.12, 0.16, 0.24, 0.95)
	dash_row.add_child(dash_bg)

	_dash_fill = ColorRect.new()
	_dash_fill.size = Vector2(114.0, 6.0)
	_dash_fill.color = Color(0.28, 0.96, 0.94, 1.0)
	dash_bg.add_child(_dash_fill)

	# Top-right Aether Crystal Seal Sockets
	var tr := PanelContainer.new()
	tr.anchor_left = 1.0
	tr.anchor_right = 1.0
	tr.offset_left = -286.0
	tr.offset_right = -24.0
	tr.offset_top = 20.0
	tr.add_theme_stylebox_override("panel", _make_panel_style(Color(0.05, 0.07, 0.12, 0.78), Color(0.25, 0.78, 0.78, 0.50)))
	root.add_child(tr)

	var tr_box := VBoxContainer.new()
	tr_box.add_theme_constant_override("separation", 4)
	tr.add_child(tr_box)

	var cry_row := HBoxContainer.new()
	cry_row.add_theme_constant_override("separation", 10)
	tr_box.add_child(cry_row)

	var cry_tag := Label.new()
	cry_tag.text = "SANCTUM SEAL"
	cry_tag.add_theme_font_size_override("font_size", 11)
	cry_tag.add_theme_color_override("font_color", Color(0.76, 0.80, 0.86, 0.90))
	cry_row.add_child(cry_tag)

	for _i in range(3):
		var gem := Label.new()
		gem.text = "◇"
		gem.add_theme_font_size_override("font_size", 18)
		gem.add_theme_color_override("font_color", Color(0.36, 0.46, 0.56, 0.78))
		cry_row.add_child(gem)
		_crystal_labels.append(gem)

	_objective_lbl = Label.new()
	_objective_lbl.text = "Unseal the Sanctuary Portal (0/3 Crystals)"
	_objective_lbl.add_theme_font_size_override("font_size", 12)
	_objective_lbl.add_theme_color_override("font_color", Color(0.68, 0.88, 0.90, 0.90))
	tr_box.add_child(_objective_lbl)

	# Bottom subtle control legend
	var bot := PanelContainer.new()
	bot.anchor_left = 0.5
	bot.anchor_right = 0.5
	bot.anchor_top = 1.0
	bot.anchor_bottom = 1.0
	bot.offset_left = -350.0
	bot.offset_right = 350.0
	bot.offset_top = -44.0
	bot.offset_bottom = -12.0
	bot.add_theme_stylebox_override("panel", _make_panel_style(Color(0.04, 0.06, 0.10, 0.64), Color(0.45, 0.52, 0.64, 0.28), 6))
	root.add_child(bot)

	_status_lbl = Label.new()
	_status_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_status_lbl.add_theme_font_size_override("font_size", 12)
	_status_lbl.add_theme_color_override("font_color", Color(0.78, 0.84, 0.90, 0.88))
	_status_lbl.text = "A/D Move  ·  Space Jump/Wall-Jump  ·  Shift/K Dash  ·  J/Click Slash  ·  R Reset  ·  M Audio  ·  V Motion"
	bot.add_child(_status_lbl)

	# Transient center-top toast banner
	_banner_panel = PanelContainer.new()
	_banner_panel.anchor_left = 0.5
	_banner_panel.anchor_right = 0.5
	_banner_panel.offset_left = -250.0
	_banner_panel.offset_right = 250.0
	_banner_panel.offset_top = 86.0
	_banner_panel.visible = false
	_banner_panel.add_theme_stylebox_override("panel", _make_panel_style(Color(0.06, 0.09, 0.16, 0.88), Color(0.32, 0.94, 0.92, 0.72)))
	root.add_child(_banner_panel)

	_banner_lbl = Label.new()
	_banner_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_banner_lbl.add_theme_font_size_override("font_size", 15)
	_banner_lbl.add_theme_color_override("font_color", Color(0.92, 0.98, 1.0, 1.0))
	_banner_panel.add_child(_banner_lbl)

	# Victory / Defeat modal
	_modal_panel = PanelContainer.new()
	_modal_panel.anchor_left = 0.5
	_modal_panel.anchor_right = 0.5
	_modal_panel.anchor_top = 0.5
	_modal_panel.anchor_bottom = 0.5
	_modal_panel.offset_left = -240.0
	_modal_panel.offset_right = 240.0
	_modal_panel.offset_top = -95.0
	_modal_panel.offset_bottom = 95.0
	_modal_panel.visible = false
	_modal_panel.add_theme_stylebox_override("panel", _make_panel_style(Color(0.04, 0.06, 0.11, 0.94), Color(0.76, 0.62, 0.34, 0.88), 12))
	root.add_child(_modal_panel)

	var mbox := VBoxContainer.new()
	mbox.alignment = BoxContainer.ALIGNMENT_CENTER
	mbox.add_theme_constant_override("separation", 12)
	_modal_panel.add_child(mbox)

	_modal_title = Label.new()
	_modal_title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_modal_title.add_theme_font_size_override("font_size", 28)
	_modal_title.add_theme_color_override("font_color", Color(0.96, 0.92, 0.78, 1.0))
	mbox.add_child(_modal_title)

	_modal_body = Label.new()
	_modal_body.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_modal_body.add_theme_font_size_override("font_size", 15)
	_modal_body.add_theme_color_override("font_color", Color(0.76, 0.88, 0.92, 0.95))
	mbox.add_child(_modal_body)


func _process(delta: float) -> void:
	if _banner_timer > 0.0:
		_banner_timer -= delta
		if _banner_timer <= 0.0:
			_banner_panel.visible = false


func update_hero(hp: int, max_hp: int, dash_ratio: float) -> void:
	for i in range(_hp_pips.size()):
		var active := i < hp and i < max_hp
		_hp_pips[i].color = Color(0.94, 0.28, 0.30, 1.0) if active else Color(0.18, 0.20, 0.26, 0.78)
	_dash_fill.size.x = 114.0 * clampf(dash_ratio, 0.0, 1.0)


func update_crystals(count: int, required: int) -> void:
	for i in range(_crystal_labels.size()):
		var lit := i < count
		_crystal_labels[i].text = "◆" if lit else "◇"
		_crystal_labels[i].add_theme_color_override(
			"font_color",
			Color(0.32, 0.98, 0.96, 1.0) if lit else Color(0.36, 0.46, 0.56, 0.78)
		)
	if count >= required:
		_objective_lbl.text = "Sanctuary Portal Unsealed — Ascend!"
		_objective_lbl.add_theme_color_override("font_color", Color(0.42, 1.0, 0.94, 1.0))
	else:
		_objective_lbl.text = "Unseal the Sanctuary Portal (%d/%d Crystals)" % [count, required]
		_objective_lbl.add_theme_color_override("font_color", Color(0.68, 0.88, 0.90, 0.90))


func update_toggles(muted: bool, reduced_motion: bool) -> void:
	var a_tag := "M Audio:OFF" if muted else "M Audio:ON"
	var v_tag := "V Motion:REDUCED" if reduced_motion else "V Motion:FULL"
	_status_lbl.text = "A/D Move  ·  Space Jump/Wall-Jump  ·  Shift Dash  ·  J/Click Slash  ·  R Reset  ·  %s  ·  %s" % [a_tag, v_tag]


func show_banner(msg: String, duration: float = 2.4) -> void:
	_banner_lbl.text = msg
	_banner_panel.visible = true
	_banner_timer = duration


func show_end_screen(won: bool, elapsed: float, sentinels_defeated: int, total_sentinels: int) -> void:
	_modal_title.text = "SANCTUARY UNSEALED" if won else "FALLEN IN THE RUINS"
	_modal_title.add_theme_color_override(
		"font_color",
		Color(0.45, 0.98, 0.96, 1.0) if won else Color(0.98, 0.42, 0.34, 1.0)
	)
	_modal_body.text = "Time %.1fs  ·  Sentinels Shattered %d/%d\nPress R to Descend Again" % [elapsed, sentinels_defeated, total_sentinels]
	_modal_panel.visible = true


func hide_end_screen() -> void:
	_modal_panel.visible = false
