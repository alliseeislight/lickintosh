in vec2 v_uv;
in float v_shade;

void main() {
    vec4 c = texture(u_tex, v_uv);
    float a = smoothstep(0.0, 0.12, u_progress);
    fragColor = vec4(c.rgb * v_shade, c.a) * a;
}
