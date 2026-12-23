#version 300 es
// Shared by the sprite and the shape shader.
layout(location = 0) in vec2 a_pos;
layout(location = 1) in vec2 a_uv;
layout(location = 2) in vec4 a_color;
layout(location = 3) in vec4 a_fx;

// Middle of the view, then the factors from world units to clip space.
uniform vec4 u_camera;

out vec2 v_uv;
out vec4 v_color;
out vec4 v_fx;

void main() {
  v_uv = a_uv;
  v_color = a_color;
  v_fx = a_fx;
  gl_Position = vec4((a_pos - u_camera.xy) * u_camera.zw, 0.0, 1.0);
}
