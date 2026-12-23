#version 300 es
precision mediump float;

uniform sampler2D u_atlas;

in vec2 v_uv;
in vec4 v_color;
// Flash to white, glow (adds light), solid (keeps only the outline of the sprite).
in vec4 v_fx;

out vec4 o_color;

void main() {
  vec4 texel = texture(u_atlas, v_uv);
  vec3 tinted = mix(texel.rgb, vec3(texel.a), v_fx.z) * v_color.rgb;
  tinted = mix(tinted, vec3(texel.a), v_fx.x);
  o_color = vec4(tinted, texel.a * (1.0 - v_fx.y)) * v_color.a;
}
