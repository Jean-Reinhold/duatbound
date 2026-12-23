#version 300 es
// Everything that is not a sprite: light, shadows, marks, rings, pools, rays.
precision highp float;

uniform float u_time;

in vec2 v_uv;
in vec4 v_color;
// Kind of shape in steps of 1/255, then three parameters from 0 to 1.
in vec4 v_fx;

out vec4 o_color;

const float TAU = 6.2831853;

float hash(vec2 p) {
  p = fract(p * vec2(123.34, 456.21));
  p += dot(p, p + 45.32);
  return fract(p.x * p.y);
}

float noise(vec2 p) {
  vec2 cell = floor(p), f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(cell), hash(cell + vec2(1, 0)), f.x),
             mix(hash(cell + vec2(0, 1)), hash(cell + vec2(1, 1)), f.x), f.y);
}

// A line of the given half width around `at`, with soft edges.
float line(float value, float at, float width) {
  float soft = fwidth(value) * 1.2;
  return 1.0 - smoothstep(width - soft, width + soft, abs(value - at));
}

void main() {
  int kind = int(v_fx.x * 255.0 + 0.5);
  float d = length(v_uv);
  float angle = atan(v_uv.y, v_uv.x);
  vec3 color = v_color.rgb;
  float alpha = 0.0;
  // One where the shape adds light instead of covering.
  float glow = 0.0;

  if (kind == 0) {
    // Soft disc: shadows, dust. `y` sets how hard the edge is.
    alpha = 1.0 - smoothstep(v_fx.y, 1.0, d);
  } else if (kind == 1) {
    // Light.
    float fall = max(0.0, 1.0 - d * d);
    alpha = fall * fall;
    glow = 1.0;
  } else if (kind == 2) {
    // A marked place. `y` runs from the warning to the blast.
    float rim = line(d, 0.95, 0.035);
    float dashes = step(0.35, fract((angle / TAU) * 24.0 + u_time * 0.4));
    float inner = line(d, 0.84, 0.02) * dashes;
    float fill = (1.0 - smoothstep(v_fx.y - 0.04, v_fx.y, d)) * 0.42;
    float base = (1.0 - smoothstep(0.93, 0.97, d)) * 0.16;
    alpha = max(max(rim, inner * 0.9), base + fill);
    color = mix(color, vec3(1.0, 0.92, 0.7), rim * v_fx.y * 0.7);
  } else if (kind == 3) {
    // A wave with gaps. `y` is the number of gaps, `z` half a gap in turns.
    float gaps = floor(v_fx.y * 255.0 + 0.5);
    float turn = abs(fract(angle / TAU * gaps + 0.5) - 0.5) / gaps;
    float open = smoothstep(v_fx.z, v_fx.z + 0.012, turn);
    float width = v_fx.w;
    float crest = 1.0 - smoothstep(0.0, width, abs(d - (1.0 - width)));
    float grain = 0.7 + 0.3 * noise(vec2(angle * 14.0, u_time * 6.0));
    alpha = crest * open * grain;
  } else if (kind == 4) {
    // A thin ring that opens. `y` is its age.
    float width = mix(0.16, 0.03, v_fx.y);
    float ring = 1.0 - smoothstep(0.0, width, abs(d - (1.0 - width)));
    float inside = (1.0 - smoothstep(0.0, 1.0, d)) * 0.25;
    alpha = (ring + inside * d) * (1.0 - v_fx.y);
    glow = 0.8;
  } else if (kind == 5) {
    // Trail of a sweep. The blade is at angle 0. `y` is the arc behind it in turns.
    float behind = fract(-angle / TAU + 1.0);
    float along = 1.0 - behind / max(v_fx.y, 0.001);
    float body = smoothstep(0.42, 0.9, d) * (1.0 - smoothstep(0.95, 1.0, d));
    alpha = along > 0.0 ? along * along * body : 0.0;
    alpha += alpha * line(d, 0.93, 0.02);
    glow = 0.55;
  } else if (kind == 6) {
    // A pool of beer or fire. `y` is the strength, `z` one for fire.
    float edge = 0.78 + 0.2 * noise(v_uv * 3.0 + v_color.rg * 9.0 + u_time * 0.3);
    float body = 1.0 - smoothstep(edge - 0.12, edge, d);
    float flow = noise(v_uv * 5.0 - vec2(0.0, u_time * (0.6 + 2.6 * v_fx.z)));
    vec3 hot = mix(color, vec3(1.0, 0.9, 0.5), flow * flow);
    color = mix(color * (0.75 + 0.5 * flow), hot, v_fx.z);
    alpha = body * v_fx.y * mix(0.62, 0.45 + 0.5 * flow, v_fx.z);
    glow = v_fx.z * 0.8;
  } else if (kind == 7) {
    // Sand that turns where a foe is about to rise. `y` is its age.
    float arm = fract(angle / TAU * 3.0 + d * 1.6 - u_time * 1.4);
    float whirl = smoothstep(0.35, 0.9, arm) * (1.0 - smoothstep(0.75, 1.0, d));
    float rim = line(d, mix(0.95, 0.35, v_fx.y), 0.05);
    alpha = max(whirl * 0.7, rim) * smoothstep(0.0, 0.25, v_fx.y);
  } else if (kind == 8) {
    // A ray along x. `y` is its age.
    float core = 1.0 - smoothstep(0.0, 0.32, abs(v_uv.y));
    float halo = 1.0 - smoothstep(0.0, 1.0, abs(v_uv.y));
    float ends = smoothstep(-1.0, -0.94, v_uv.x) * (1.0 - smoothstep(0.86, 1.0, v_uv.x));
    alpha = (core + halo * halo * 0.6) * ends * (1.0 - v_fx.y);
    color = mix(color, vec3(1.0), core * 0.75);
    glow = 0.9;
  } else if (kind == 9) {
    // Edge of the light of the barque.
    float rays = step(0.5, fract(angle / TAU * 36.0 + u_time * 0.12));
    float rim = line(d, 0.97, 0.008) + line(d, 0.92, 0.014) * rays;
    float inside = (1.0 - smoothstep(0.2, 1.0, d)) * 0.22;
    alpha = min(rim, 1.0) * 0.75 + inside * step(d, 0.97);
    glow = 0.7;
  } else if (kind == 10) {
    // A held breath around the mummy.
    float rim = smoothstep(0.62, 0.95, d) * (1.0 - smoothstep(0.95, 1.0, d));
    alpha = rim * (0.6 + 0.4 * sin(angle * 3.0 + u_time * 2.0));
    glow = 0.6;
  } else if (kind == 11) {
    // Line of a coming charge. `y` is how close it is.
    float across = 1.0 - smoothstep(0.82, 1.0, abs(v_uv.y));
    float chevron = step(0.5, fract(v_uv.x * 6.0 - abs(v_uv.y) * 0.5 - u_time * 2.2));
    float reach = step(v_uv.x * 0.5 + 0.5, v_fx.y);
    float fade = 1.0 - smoothstep(0.4, 1.0, v_uv.x);
    alpha = across * fade * (0.16 + 0.2 * chevron + 0.26 * reach);
  }

  alpha *= v_color.a;
  o_color = vec4(color * alpha, alpha * (1.0 - glow));
}
