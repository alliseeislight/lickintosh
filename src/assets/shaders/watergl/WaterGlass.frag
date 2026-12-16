#version 440

layout(location = 0) in vec2 v_TexCoord;
layout(location = 0) out vec4 fragColor;

layout(binding = 1) uniform sampler2D sceneTex;
layout(binding = 2) uniform sampler2D blurTex;
layout(binding = 3) uniform sampler2D heightTex;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    vec4 cornerRadius;
    vec2 blurSize;
    vec2 backgroundSize;
    vec2 screenOrigin;
    vec2 simTexel;
    float time;
    float swell;
    float causticGain;
    float tintMode;
    float streak;
    float fallSpeed;
    float vortexAmount;
    float spin;
    float waveGain;
    float sharpness;
    float materialOpacity;
    float highlightWidth;
    float highlightStrength;
    float darkThreshold;
    float darkStrength;
};

const float PI = 3.14159265;

float rrDistance(vec2 p, vec2 halfSize, vec4 cr)
{
    float r = p.x > 0.0 ? (p.y > 0.0 ? cr.y : cr.w) : (p.y > 0.0 ? cr.x : cr.z);
    vec2 q = abs(p) - halfSize + r;
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
}

float rrCoverage(float d)
{
    float w = max(fwidth(d), 1.0);
    return 1.0 - smoothstep(-0.5 * w, 0.5 * w, d);
}

vec2 rrNormal(vec2 p, vec2 halfSize, vec4 cr)
{
    float r = p.x > 0.0 ? (p.y > 0.0 ? cr.y : cr.w) : (p.y > 0.0 ? cr.x : cr.z);
    vec2 q = abs(p) - halfSize + r;
    vec2 qc = max(q, 0.0);
    float ql = length(qc);
    vec2 n = ql > 0.001 ? qc / ql : (q.x > q.y ? vec2(1.0, 0.0) : vec2(0.0, 1.0));
    return n * sign(p + 0.0001);
}

vec2 rot(vec2 d, float a)
{
    float c = cos(a);
    float s = sin(a);
    return vec2(c * d.x - s * d.y, s * d.x + c * d.y);
}

vec3 sceneAt(vec2 u)
{
    vec2 c = clamp(u, 0.0, 1.0);
    return mix(texture(blurTex, c).rgb, texture(sceneTex, c).rgb, sharpness);
}

vec3 dispersed(vec2 u, vec2 off)
{
    return vec3(sceneAt(u + off * 0.92).r, sceneAt(u + off).g, sceneAt(u + off * 1.1).b);
}

void main()
{
    vec2 halfSize = blurSize * 0.5;
    vec2 pos = (v_TexCoord - 0.5) * blurSize;
    vec2 uv = (screenOrigin + v_TexCoord * blurSize) / backgroundSize;

    float d = rrDistance(pos, halfSize, cornerRadius);
    float mask = rrCoverage(d);
    if (mask <= 0.0)
        discard;

    vec2 outN = rrNormal(pos, halfSize, cornerRadius);
    float aspect = backgroundSize.x / backgroundSize.y;
    vec2 px = 1.0 / backgroundSize;

    float h = texture(heightTex, uv).r;
    float hl = texture(heightTex, uv - vec2(simTexel.x, 0.0)).r;
    float hr = texture(heightTex, uv + vec2(simTexel.x, 0.0)).r;
    float hu = texture(heightTex, uv - vec2(0.0, simTexel.y)).r;
    float hd = texture(heightTex, uv + vec2(0.0, simTexel.y)).r;
    vec2 g = vec2(hr - hl, hd - hu) * 0.5;
    float lap = hl + hr + hu + hd - 4.0 * h;

    vec2 p = (uv - 0.5) * vec2(aspect, 1.0);
    vec2 sw = swell * vec2(
        sin(p.x * 9.0 + time * 0.9) * 0.5 + sin(p.y * 13.0 - time * 1.1 + p.x * 4.0) * 0.4 + sin((p.x + p.y) * 21.0 + time * 1.7) * 0.2,
        cos(p.y * 8.0 - time * 0.8) * 0.5 + cos(p.x * 15.0 + time * 1.2) * 0.35 + cos((p.x - p.y) * 19.0 - time * 1.5) * 0.2);
    vec2 gg = g * 4.6 * waveGain + sw * 0.034;

    float fall = time * fallSpeed;
    float strand = 0.0;
    if (streak > 0.0) {
        float lane = sin(p.x * 52.0 + sin(p.y * 5.0 - fall * 0.35) * 2.0);
        float pulse = 0.6 + 0.4 * sin(p.y * 8.0 - fall);
        gg += streak * vec2(0.05 * lane * pulse, 0.01 * sin(p.x * 37.0 - fall * 0.6));
        float fil = pow(0.5 + 0.5 * sin(p.x * 140.0 + sin(p.x * 31.0) * 3.0), 12.0);
        strand = fil * (0.5 + 0.5 * sin(p.y * 10.0 - fall * 1.2)) * streak;
    }

    float edge = smoothstep(-26.0, 0.0, d);
    vec2 bevelOff = -outN * edge * 10.0 * px;

    float funnel = 0.0;
    float arms = 0.0;
    vec2 off = -gg * 0.5 * vec2(1.0 / aspect, 1.0) + bevelOff;
    vec3 refracted;

    if (vortexAmount > 0.0) {
        float cells = clamp(floor(halfSize.x / max(halfSize.y, 1.0) / 1.2 + 0.5), 1.0, 6.0);
        float cellW = blurSize.x / cells;
        float idx = clamp(floor((pos.x + halfSize.x) / cellW), 0.0, cells - 1.0);
        vec2 cp = vec2(pos.x + halfSize.x - (idx + 0.5) * cellW, pos.y);
        float R = min(cellW * 0.5, halfSize.y) * 0.95;
        float dir = mod(idx, 2.0) < 0.5 ? 1.0 : -1.0;
        float r = length(cp);
        float rc = R * 0.3;
        float fade = smoothstep(R, R * 0.55, r);
        float rate = dir * spin * fade / (0.25 + (r * r) / (rc * rc));
        float period = 6.0;
        float ph0 = fract(time / period);
        float ph1 = fract(time / period + 0.5);
        float w0 = 1.0 - abs(2.0 * ph0 - 1.0);
        vec2 d0 = rot(cp, rate * ph0 * period) - cp;
        vec2 d1 = rot(cp, rate * ph1 * period) - cp;
        vec3 c0 = dispersed(uv + d0 * px, off);
        vec3 c1 = dispersed(uv + d1 * px, off);
        refracted = mix(c1, c0, w0);
        funnel = vortexAmount * exp(-pow(r / (R * 0.45), 2.0));
        float theta = atan(cp.y, cp.x);
        arms = vortexAmount * fade * pow(0.5 + 0.5 * sin(dir * theta * 3.0 + log(r / R + 0.05) * 6.0 - time * 1.4), 6.0);
        vec2 slope = (r > 0.5 ? cp / r : vec2(0.0)) * (r / R) * exp(-pow(r / (R * 0.55), 2.0)) * fade;
        gg += slope * 0.55 * vortexAmount;
        off = -gg * 0.5 * vec2(1.0 / aspect, 1.0) + bevelOff;
    } else {
        refracted = dispersed(uv, off);
    }

    float depth = 0.5 + 0.5 * clamp(-h * 6.0, -1.0, 1.0);
    vec3 tint = mix(vec3(0.84, 0.95, 1.02), vec3(0.58, 0.83, 0.95), depth * 0.6);
    vec3 col = refracted * tint;
    col = mix(vec3(dot(col, vec3(0.3, 0.6, 0.1))), col, 1.12);
    if (tintMode > 1.5)
        col = col * vec3(0.5, 0.95, 1.05) + vec3(0.0, 0.035, 0.05);
    col *= 1.0 - 0.38 * funnel;

    vec3 N = normalize(vec3(-gg, 1.0));
    vec3 L = normalize(vec3(0.35, -0.5, 0.8));
    vec3 Rf = reflect(vec3(0.0, 0.0, -1.0), N);
    vec3 sky = mix(vec3(0.55, 0.75, 0.95), vec3(0.95, 0.98, 1.0), 0.5 + 0.5 * Rf.y);
    float F = 0.03 + 0.97 * pow(1.0 - N.z, 3.0);
    float spec = pow(max(dot(Rf, L), 0.0), 90.0) * 1.3 + pow(max(dot(Rf, L), 0.0), 14.0) * 0.12;
    col = mix(col, sky, clamp(F * 4.0, 0.0, 0.35));
    col += vec3(1.0, 0.98, 0.92) * spec;

    float caus = pow(clamp(-lap * 45.0, 0.0, 1.0), 1.6);
    col += vec3(0.55, 0.95, 1.0) * caus * 0.4 * causticGain;
    float foam = smoothstep(0.3, 0.7, abs(h) * 3.0);
    col = mix(col, vec3(0.93, 0.98, 1.0), foam * 0.3);
    col += vec3(0.8, 0.95, 1.0) * arms * 0.28;
    col += vec3(0.8, 0.95, 1.0) * strand * 0.12;

    if (tintMode > 1.5)
        col += vec3(0.5, 0.95, 0.9) * max(0.0, sin((p.x + p.y * 0.4) * 13.0 + time * 0.6)) * 0.07 * (0.5 + 0.5 * sin(p.y * 5.0 - time * 0.4));

    float inside = max(-d, 0.0);
    if (highlightStrength > 0.0) {
        float band = max(highlightWidth, 1.0);
        float rim = 1.6 * exp(-inside * (2.0 / band));
        float weight = 0.65 + 0.55 * clamp(-outN.y * 0.5 + 0.5, 0.0, 1.0);
        col = mix(col, vec3(0.87, 0.93, 1.0), clamp(rim * highlightStrength * weight, 0.0, 0.95));
    }

    float luma = dot(col, vec3(0.2126, 0.7152, 0.0722));
    float darkK = clamp((luma - darkThreshold) / max(1.0 - darkThreshold, 0.01), 0.0, 1.0);
    col *= 1.0 - darkK * darkStrength;

    fragColor = vec4(col, 1.0) * (mask * qt_Opacity * materialOpacity);
}
