out vec2 v_uv;
out float v_shade;

void main() {
    vec2 size = u_window.zw;
    vec2 origin = u_window.xy;
    vec2 rest = origin + a_uv * size;

    vec4 icon = u_params[0];
    vec2 ic = (icon.xy + icon.zw * 0.5) * u_canvas.z - u_canvas.xy;
    float iw = max(icon.z * u_canvas.z, 8.0);
    float depth = 0.85;

    float t = 1.0 - pow(1.0 - u_progress, 2.2);
    float s = clamp(t * (1.0 + depth) - (1.0 - a_uv.y) * depth, 0.0, 1.0);
    float e = s * s * (3.0 - 2.0 * s);

    float y = mix(ic.y, rest.y, e);
    float widthK = mix(iw / size.x, 1.0, e * e);
    float cx = mix(ic.x, origin.x + size.x * 0.5, e * e * (3.0 - 2.0 * e));
    float x = cx + (rest.x - (origin.x + size.x * 0.5)) * widthK;

    v_uv = lk_texuv(a_uv);
    v_shade = 1.0 - 0.25 * (1.0 - e);
    gl_Position = lk_clip(vec2(x, y));
}
