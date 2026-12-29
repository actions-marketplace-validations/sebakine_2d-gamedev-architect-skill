extends Node2D

signal gate_opened

var has_battery: bool = false
var is_open: bool = false

func collect_battery() -> void:
	has_battery = true

func try_open() -> bool:
	if not has_battery or is_open:
		return false
	is_open = true
	gate_opened.emit()
	return true
