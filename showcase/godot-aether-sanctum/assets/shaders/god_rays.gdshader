shader_type canvas_item;
render_mode blend_add, unshaded;
// Volumetric diagonal light shafts & drifting subterranean cavern mist.

uniform vec4 shaft_color : source_color = vec4(0.28, 0.88, 0.84, 0.18);
uniform float speed : hint_range(0.0, 2.0) = 0.22;
uniform float motion_scale : hint_range(0.0, 1.0) = 1.0;

void fragment() {
	float t = TIME * speed * motion_scale;
	float slant = UV.x * 1.15 - UV.y * 0.45;
	float beam1 = pow(max(0.0, sin(slant * 11.0 + t) * 0.5 + 0.5), 4.0);
	float beam2 = pow(max(0.0, sin(slant * 19.0 - t * 0.7 + 1.8) * 0.5 + 0.5), 6.0);
	float vertical_fade = smoothstep(0.0, 0.12, UV.y) * (1.0 - smoothstep(0.45, 0.98, UV.y));
	float intensity = (beam1 * 0.65 + beam2 * 0.45) * vertical_fade;
	COLOR = vec4(shaft_color.rgb, shaft_color.a * intensity);
}
