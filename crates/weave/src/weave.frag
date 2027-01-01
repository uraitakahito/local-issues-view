#version 300 es
// Issue link table の色の shader（GLSL ES 3.00。WebGL2）。糸（形 0）は、太さの向き（v）の真ん中ほど明るく、縁へ淡く光が滲む。
// 結び目（形 1）は、丸い芯と、そのまわりの淡い光（とげや筋は描かない）。待ちの糸（明滅 1）は、u_time（秒）でゆっくり明滅する。
// 足し算で重ねる（blend は ONE, ONE）ので、色に濃さを掛けて出す。
precision mediump float;

in vec2 v_uv;
in vec4 v_color;
in vec2 v_shape;

uniform float u_time;

out vec4 o_color;

void main() {
  float glow;
  if (v_shape.x < 0.5) {
    float d = abs(v_uv.y);
    glow = exp(-d * d * 9.0) * 0.8 + (1.0 - d) * 0.2;
  } else {
    float d = length(v_uv);
    if (d > 1.0) {
      discard;
    }
    float core = 1.0 - smoothstep(0.30, 0.42, d);
    glow = core * 0.9 + exp(-d * d * 5.0) * 0.45 * (1.0 - d);
  }
  float pulse = v_shape.y > 0.5 ? 0.55 + 0.45 * sin(u_time * 2.2) : 1.0;
  float alpha = clamp(glow * v_color.a * pulse, 0.0, 1.0);
  o_color = vec4(v_color.rgb * alpha, alpha);
}
