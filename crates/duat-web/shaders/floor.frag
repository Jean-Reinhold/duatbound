#version 300 es
// The ground of the arena. The alpha channel says how much a point shines by
// itself, so that lava and stars stay bright in the dark.
precision highp float;

// Middle of the view and half its size, in world units.
uniform vec4 u_view;
uniform vec2 u_half;
uniform float u_time;
uniform int u_realm;
// Middle line, half width, phase, one if the stream exists.
uniform vec4 u_streams[2];

in vec2 v_uv;
out vec4 o_color;

float hash(vec2 p) {
  p = fract(p * vec2(123.34, 456.21));
  p += dot(p, p + 45.32);
  return fract(p.x * p.y);
}

vec2 hash2(vec2 p) {
  return vec2(hash(p), hash(p + 17.7));
}

float noise(vec2 p) {
  vec2 cell = floor(p), f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(cell), hash(cell + vec2(1, 0)), f.x),
             mix(hash(cell + vec2(0, 1)), hash(cell + vec2(1, 1)), f.x), f.y);
}

float layers(vec2 p) {
  return noise(p) * 0.6 + noise(p * 2.7 + 9.1) * 0.28 + noise(p * 7.3 + 3.7) * 0.12;
}

vec4 desert(vec2 p) {
  float bend = layers(p * 0.006) * 14.0;
  float ripple = sin(p.y * 0.17 + p.x * 0.035 + bend);
  float crest = smoothstep(-0.5, 0.95, ripple);
  float dune = layers(p * 0.0045 + 4.0);
  vec3 color = mix(vec3(0.50, 0.33, 0.20), vec3(0.80, 0.60, 0.37), crest * 0.42 + dune * 0.5);
  color *= 0.93 + 0.12 * hash(floor(p * 0.8));
  return vec4(color, 0.0);
}

vec4 river(vec2 p) {
  float mud = layers(p * 0.008);
  vec3 color = mix(vec3(0.20, 0.25, 0.21), vec3(0.44, 0.42, 0.29), mud);
  float wet = smoothstep(0.56, 0.7, layers(p * 0.005 + 20.0));
  float shine = noise(p * 0.03 + vec2(u_time * 0.12, 0.0));
  color = mix(color, vec3(0.13, 0.27, 0.32) + 0.10 * shine, wet * 0.75);
  color *= 0.92 + 0.14 * noise(p * 0.24);
  return vec4(color, 0.0);
}

vec4 tomb(vec2 p) {
  vec2 size = vec2(118.0, 74.0);
  float row = floor(p.y / size.y);
  vec2 q = vec2(p.x + mod(row, 2.0) * size.x * 0.5 + hash(vec2(row, 3.0)) * 30.0, p.y);
  vec2 cell = floor(q / size);
  vec2 local = fract(q / size) * size;
  vec2 border = min(local, size - local);
  float seam = min(border.x, border.y) + (noise(p * 0.09) - 0.5) * 3.4;
  float tone = hash(cell);
  vec3 color = mix(vec3(0.40, 0.31, 0.23), vec3(0.60, 0.48, 0.34), tone * 0.7 + 0.3 * layers(p * 0.02));
  // Light catches the upper edge of each slab.
  color += 0.09 * (1.0 - smoothstep(2.0, 8.0, local.y)) * smoothstep(1.0, 3.0, seam);
  color *= mix(0.34, 1.0, smoothstep(0.6, 3.2, seam));
  // Some slabs are cracked.
  float crack = abs(noise(p * 0.035 + cell * 7.0) - 0.5);
  color *= tone > 0.72 ? mix(0.55, 1.0, smoothstep(0.004, 0.022, crack)) : 1.0;
  color *= 0.94 + 0.1 * hash(floor(p * 0.7));
  return vec4(color, 0.0);
}

// Distance to a star with five points, as painted on the ceilings of tombs.
float star(vec2 p, float radius) {
  float turn = 1.2566371;
  float angle = mod(atan(p.x, -p.y) + turn * 0.5, turn) - turn * 0.5;
  vec2 q = length(p) * vec2(cos(angle), abs(sin(angle)));
  return (q.x + q.y * 2.4 - radius);
}

vec4 abyss(vec2 p) {
  vec2 size = vec2(92.0, 80.0);
  float row = floor(p.y / size.y);
  vec2 q = vec2(p.x + mod(row, 2.0) * size.x * 0.5, p.y);
  vec2 cell = floor(q / size);
  vec2 local = (fract(q / size) - 0.5) * size;
  float depth = layers(p * 0.004 + vec2(u_time * 0.01, 0.0));
  vec3 color = mix(vec3(0.075, 0.105, 0.27), vec3(0.15, 0.22, 0.47), depth);
  float d = star(local, 15.0 + 4.0 * hash(cell));
  float shape = 1.0 - smoothstep(-1.0, 1.2, d);
  float twinkle = 0.55 + 0.45 * sin(u_time * (0.6 + hash(cell + 5.0)) + hash(cell) * 40.0);
  float kept = step(0.16, hash(cell + 11.0));
  vec3 gold = vec3(0.86, 0.66, 0.30);
  color = mix(color, gold, shape * kept * 0.72);
  float worn = smoothstep(0.35, 0.6, layers(p * 0.02 + 7.0));
  color = mix(color, color * 0.62, worn * 0.6);
  return vec4(color, shape * kept * 0.34 * twinkle);
}

vec4 fire(vec2 p) {
  vec2 q = p / 86.0;
  vec2 cell = floor(q), f = fract(q);
  float first = 8.0, second = 8.0, tone = 0.0;
  for (int y = -1; y <= 1; y++) {
    for (int x = -1; x <= 1; x++) {
      vec2 step = vec2(x, y);
      vec2 point = step + hash2(cell + step) - f;
      float d = dot(point, point);
      if (d < first) {
        second = first;
        first = d;
        tone = hash(cell + step + 3.0);
      } else if (d < second) {
        second = d;
      }
    }
  }
  float seam = sqrt(second) - sqrt(first) + (noise(p * 0.08) - 0.5) * 0.09;
  float flow = layers(p * 0.012 - vec2(0.0, u_time * 0.05));
  float hot = (1.0 - smoothstep(0.02, 0.10, seam)) * smoothstep(0.40, 0.62, flow);
  vec3 rock = mix(vec3(0.15, 0.10, 0.12), vec3(0.31, 0.21, 0.21), tone * 0.7 + 0.3 * layers(p * 0.03));
  rock *= mix(0.45, 1.0, smoothstep(0.02, 0.13, seam));
  vec3 lava = mix(vec3(0.86, 0.20, 0.06), vec3(1.0, 0.76, 0.28), flow * flow * 1.6);
  return vec4(mix(rock, lava, hot), hot);
}

vec4 spine(vec2 p) {
  vec2 size = vec2(66.0, 40.0);
  float slide = sin(u_time * 0.5 + p.x * 0.004) * 5.0;
  p.x += slide;
  vec3 color = vec3(0.10, 0.07, 0.15);
  float shine = 0.0;
  // Rows of scales. Each covers the one behind it.
  for (int step = 1; step >= -1; step--) {
    float row = floor(p.y / size.y) + float(step);
    float shift = mod(row, 2.0) * 0.5;
    float column = floor(p.x / size.x + shift);
    vec2 middle = vec2((column - shift + 0.5) * size.x, row * size.y);
    vec2 local = (p - middle) / vec2(size.x * 0.54, size.y * 1.32);
    float d = length(local);
    if (d < 1.0 && local.y > -0.35) {
      float tone = hash(vec2(column, row));
      color = mix(vec3(0.15, 0.10, 0.22), vec3(0.27, 0.19, 0.36), tone * 0.6 + 0.4 * (1.0 - d));
      color *= mix(1.0, 0.36, smoothstep(0.80, 0.98, d));
      float rim = smoothstep(0.70, 0.80, d) * (1.0 - smoothstep(0.80, 0.88, d));
      float wave = smoothstep(0.55, 1.0, sin(p.x * 0.006 + row * 0.22 - u_time * 0.9));
      color = mix(color, vec3(0.46, 0.66, 0.24), rim * (0.16 + 0.6 * wave));
      shine = rim * wave * 0.5;
    }
  }
  return vec4(color, shine);
}

void main() {
  vec2 p = u_view.xy + (v_uv * 2.0 - 1.0) * vec2(u_view.z, -u_view.w);
  vec4 ground;
  if (u_realm == 0) ground = desert(p);
  else if (u_realm == 1) ground = river(p);
  else if (u_realm == 2) ground = tomb(p);
  else if (u_realm == 3) ground = abyss(p);
  else if (u_realm == 4) ground = fire(p);
  else ground = spine(p);

  for (int index = 0; index < 2; index++) {
    vec4 stream = u_streams[index];
    if (stream.w < 0.5) continue;
    float middle = stream.x + sin(p.x * 0.006 + stream.z) * 30.0;
    float d = abs(p.y - middle) - stream.y + (noise(p * 0.05) - 0.5) * 9.0;
    float water = 1.0 - smoothstep(-2.0, 2.0, d);
    vec2 drift = vec2(p.x - u_time * 46.0, p.y * 2.6);
    float flow = layers(drift * 0.016);
    vec3 color = mix(vec3(0.06, 0.20, 0.30), vec3(0.16, 0.44, 0.50), flow);
    color += vec3(0.40, 0.55, 0.52) * smoothstep(0.62, 0.78, flow) * 0.6;
    float foam = (1.0 - smoothstep(0.0, 9.0, abs(d + 5.0))) * (0.5 + 0.5 * noise(drift * 0.06));
    color = mix(color, vec3(0.72, 0.84, 0.76), foam * 0.6);
    float bank = 1.0 - smoothstep(0.0, 26.0, d);
    ground.rgb = mix(ground.rgb * (1.0 - 0.34 * bank), color, water);
    ground.a *= 1.0 - water;
  }

  // The rim of carved stone, and the dark behind it.
  vec2 over = abs(p) - u_half;
  float outside = max(over.x, over.y);
  ground.rgb *= 1.0 - 0.45 * smoothstep(-70.0, 0.0, outside);
  if (outside > 0.0) {
    float along = over.x > over.y ? p.y : p.x;
    float block = fract(along / 46.0);
    float seam = smoothstep(0.0, 0.05, block) * (1.0 - smoothstep(0.95, 1.0, block));
    float tone = hash(vec2(floor(along / 46.0), sign(p.x) + 3.0 * sign(p.y)));
    vec3 stone = mix(vec3(0.27, 0.22, 0.24), vec3(0.42, 0.35, 0.33), tone) * mix(0.4, 1.0, seam);
    float line = step(3.0, outside) * step(outside, 7.0) + step(33.0, outside) * step(outside, 36.0);
    float teeth = step(0.5, fract(along / 15.3)) * step(12.0, outside) * step(outside, 27.0);
    stone = mix(stone, vec3(0.80, 0.58, 0.24), line * 0.85);
    stone = mix(stone, vec3(0.18, 0.36, 0.45), teeth * 0.55);
    float rim = 1.0 - smoothstep(39.0, 41.0, outside);
    float dark = 1.0 - smoothstep(40.0, 230.0, outside);
    ground = vec4(mix(ground.rgb * 0.20 * dark, stone, rim), ground.a * dark * 0.3 * (1.0 - rim));
  }
  o_color = ground;
}
