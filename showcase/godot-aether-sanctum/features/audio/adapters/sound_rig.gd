class_name SoundRig
extends Node
## Layered 48 kHz AudioServer bus router (marker family: audio ONLY).
## Configures Master Compressor, cavernous SFX Reverb, looping Ambience, and debounced pitch-varied SFX.

const STREAMS := {
	"ambient": preload("res://assets/audio/ambient_cavern.wav"),
	"footstep": preload("res://assets/audio/footstep.wav"),
	"jump": preload("res://assets/audio/jump.wav"),
	"land": preload("res://assets/audio/land.wav"),
	"dash": preload("res://assets/audio/dash.wav"),
	"slash": preload("res://assets/audio/slash.wav"),
	"hit_enemy": preload("res://assets/audio/hit_enemy.wav"),
	"sentinel_charge": preload("res://assets/audio/sentinel_charge.wav"),
	"crystal_chime": preload("res://assets/audio/crystal_chime.wav"),
	"damage": preload("res://assets/audio/damage.wav"),
	"portal_open": preload("res://assets/audio/portal_open.wav"),
	"victory": preload("res://assets/audio/victory.wav"),
}

const DEBOUNCE_MS := 55

var muted := false
var _ambience: AudioStreamPlayer
var _sfx_pool: Array[AudioStreamPlayer] = []
var _pool_cursor := 0
var _last_cue_ms: Dictionary = {}
var _rng := RandomNumberGenerator.new()


func _can_output_audio() -> bool:
	return AudioServer.get_driver_name() != "Dummy"


func _ready() -> void:
	_rng.seed = 20261229
	_setup_buses()
	_setup_players()


func _exit_tree() -> void:
	stop_all()


func stop_all() -> void:
	if _ambience != null and is_instance_valid(_ambience):
		_ambience.stop()
		_ambience.stream = null
	for p in _sfx_pool:
		if p != null and is_instance_valid(p):
			p.stop()
			p.stream = null


func _setup_buses() -> void:
	var master_idx := AudioServer.get_bus_index("Master")
	if master_idx >= 0 and AudioServer.get_bus_effect_count(master_idx) == 0:
		var comp := AudioEffectCompressor.new()
		comp.threshold = -6.0
		comp.ratio = 3.5
		AudioServer.add_bus_effect(master_idx, comp)

	_ensure_bus("Ambience", -10.0, false)
	_ensure_bus("SFX", -3.0, true)
	_ensure_bus("UI", -4.0, false)


func _ensure_bus(bus_name: String, volume_db: float, add_reverb: bool) -> void:
	var idx := AudioServer.get_bus_index(bus_name)
	if idx == -1:
		idx = AudioServer.bus_count
		AudioServer.add_bus(idx)
		AudioServer.set_bus_name(idx, bus_name)
		AudioServer.set_bus_send(idx, "Master")
	AudioServer.set_bus_volume_db(idx, volume_db)
	if add_reverb and AudioServer.get_bus_effect_count(idx) == 0:
		var rev := AudioEffectReverb.new()
		rev.room_size = 0.56
		rev.damping = 0.42
		rev.wet = 0.24
		rev.dry = 0.92
		AudioServer.add_bus_effect(idx, rev)


func _setup_players() -> void:
	_ambience = AudioStreamPlayer.new()
	var amb: AudioStreamWAV = STREAMS["ambient"].duplicate()
	amb.loop_mode = AudioStreamWAV.LOOP_FORWARD
	amb.loop_begin = 0
	amb.loop_end = int(48000 * 8)
	_ambience.stream = amb
	_ambience.bus = "Ambience"
	_ambience.volume_db = -4.0
	add_child(_ambience)
	if _can_output_audio():
		_ambience.play()

	for _i in range(10):
		var p := AudioStreamPlayer.new()
		p.bus = "SFX"
		add_child(p)
		_sfx_pool.append(p)


func play_cue(cue: String, vol_db: float = 0.0, pitch_jitter: float = 0.07, bus_name: String = "SFX") -> void:
	if not STREAMS.has(cue) or _sfx_pool.is_empty():
		return
	var now := Time.get_ticks_msec()
	if _last_cue_ms.has(cue) and (now - int(_last_cue_ms[cue])) < DEBOUNCE_MS:
		return
	_last_cue_ms[cue] = now

	var p := _sfx_pool[_pool_cursor]
	_pool_cursor = (_pool_cursor + 1) % _sfx_pool.size()
	p.stream = STREAMS[cue]
	p.bus = bus_name
	p.volume_db = vol_db
	p.pitch_scale = 1.0 + _rng.randf_range(-pitch_jitter, pitch_jitter)
	if _can_output_audio():
		p.play()


func set_muted(is_muted: bool) -> void:
	muted = is_muted
	var master_idx := AudioServer.get_bus_index("Master")
	if master_idx >= 0:
		AudioServer.set_bus_mute(master_idx, muted)
