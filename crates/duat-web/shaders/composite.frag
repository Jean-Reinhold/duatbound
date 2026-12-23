#version 300 es
// Joins the painted scene with the light, then grades the picture.
precision highp float;

uniform sampler2D u_scene;
uniform sampler2D u_light;
uniform float u_time;
// Fresh wound, how far the mummy has fallen, and the eclipse, each 0 to 1.
uniform vec3 u_state;

in vec2 v_uv;
out vec4 o_color;

float hash(vec2 p) {
  p = fract(p * vec2(123.34, 456.21));
  p += dot(p, p + 45.32);
  return fract(p.x * p.y);
}

void main() {
  vec4 scene = texture(u_scene, v_uv);
  // The light buffer holds half values, so that lamps can go above one.
  vec3 light = texture(u_light, v_uv).rgb * 2.0;
  vec3 color = scene.rgb * mix(light, max(light, vec3(1.15)), scene.a);
  // A soft shoulder keeps bright spots from turning flat.
  color = color * (1.0 + color * 0.18) / (1.0 + color * 0.32) * 1.1;

  vec2 centered = v_uv * 2.0 - 1.0;
  float edge = dot(centered, centered);
  color *= 1.0 - 0.30 * smoothstep(0.35, 1.9, edge);
  color = mix(color, vec3(0.62, 0.08, 0.05), u_state.x * smoothstep(0.35, 1.7, edge) * 0.8);
  color = mix(color, color * vec3(0.72, 0.68, 1.1), u_state.z * 0.8);
  float grey = dot(color, vec3(0.3, 0.55, 0.15));
  color = mix(color, vec3(grey) * vec3(0.85, 0.80, 0.95), u_state.y * 0.85);
  // Noise below one step of the display hides bands in dark gradients.
  color += (hash(gl_FragCoord.xy + fract(u_time) * 61.0) - 0.5) / 160.0;
  o_color = vec4(color, 1.0);
}
