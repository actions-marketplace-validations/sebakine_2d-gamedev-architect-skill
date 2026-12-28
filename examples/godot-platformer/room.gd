extends Node2D

signal finished(won: bool)
var position_px := Vector2(20, 260)
var speed_y := 0.0
var result := ""

func _ready() -> void:
    finished.connect(show_result)

func show_result(won: bool) -> void:
    result = "Win! Enter to retry" if won else "Miss! Enter to retry"

func _physics_process(delta: float) -> void:
    if result != "":
        if Input.is_action_just_pressed("ui_accept"):
            get_tree().reload_current_scene()
        return
    position_px.x = clampf(position_px.x + Input.get_axis("ui_left", "ui_right") * 220 * delta, 0, 620)
    var floor_here: bool = position_px.x < 240 or position_px.x >= 340
    if floor_here and position_px.y == 260 and Input.is_action_just_pressed("ui_accept"):
        speed_y = -390
    speed_y += 900 * delta
    var previous_y: float = position_px.y
    position_px.y += speed_y * delta
    if floor_here and previous_y <= 260 and position_px.y >= 260:
        speed_y = 0
        position_px.y = 260
    if position_px.y > 360:
        finished.emit(false)
    elif position_px.x >= 590 and position_px.y == 260:
        finished.emit(true)
    queue_redraw()

func _draw() -> void:
    draw_rect(Rect2(0,280,250,80), Color.SLATE_BLUE)
    draw_rect(Rect2(350,280,290,80), Color.SLATE_BLUE)
    draw_rect(Rect2(590,220,30,60), Color.GOLD)
    draw_rect(Rect2(position_px, Vector2(20,20)), Color.AQUAMARINE)
    draw_string(ThemeDB.fallback_font, Vector2(16,40), result if result else "Arrows to move. Enter to jump.")
