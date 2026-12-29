shader_type canvas_item;
render_mode blend_add, unshaded;
// Razor-sharp radiant crescent energy slash arc with luminous turquoise trail.

uniform vec4 outer_color : source_color = vec4(0.14, 0.88, 0.94, 1.0);
uniform vec4 core_color : source_color = vec4(0.74, 0.98, 1.0, 1.0);
uniform float progress : hint_range(0.0, 1.0) = 0.35;

void fragment() {
	vec2 p = UV * 2.0 - 1.0;
	float r = length(p);
	float ang = atan(p.y, p.x);
	float arc = smoothstep(-1.35, -0.25, ang) * (1.0 - smoothstep(0.50, 1.38, ang));
	float outer_ring = smoothstep(0.52, 0.74, r) * (1.0 - smoothstep(0.79, 0.97, r));
	float inner_core = smoothstep(0.65, 0.76, r) * (1.0 - smoothstep(0.78, 0.87, r));
	float fade = sin(progress * 3.14159265);
	float alpha = clamp(outer_ring * arc * fade * 1.25, 0.0, 1.0);
	vec3 rgb = mix(outer_color.rgb * 1.15, core_color.rgb * 1.45, clamp(inner_core * 1.3, 0.0, 1.0));
	COLOR = vec4(rgb, alpha);
}
