shader_type canvas_item;
// Hit-flash + subtle rim-glow shader preserving alpha and sprite normal lighting.

uniform float hit_strength : hint_range(0.0, 1.0) = 0.0;
uniform vec4 flash_color : source_color = vec4(1.0, 0.96, 0.90, 1.0);
uniform float rim_strength : hint_range(0.0, 1.5) = 0.0;
uniform vec4 rim_color : source_color = vec4(0.32, 0.92, 0.82, 1.0);

void fragment() {
	vec4 base = COLOR;
	vec2 px = TEXTURE_PIXEL_SIZE * 2.0;
	float edge = 0.0;
	if (rim_strength > 0.001 && base.a > 0.1) {
		float neighbors =
			texture(TEXTURE, UV + vec2(px.x, 0.0)).a +
			texture(TEXTURE, UV - vec2(px.x, 0.0)).a +
			texture(TEXTURE, UV + vec2(0.0, px.y)).a +
			texture(TEXTURE, UV - vec2(0.0, px.y)).a;
		edge = clamp(1.0 - neighbors * 0.25, 0.0, 1.0);
	}
	vec3 rgb = mix(base.rgb, flash_color.rgb, clamp(hit_strength, 0.0, 1.0));
	rgb += rim_color.rgb * edge * rim_strength;
	COLOR = vec4(rgb, base.a);
}
