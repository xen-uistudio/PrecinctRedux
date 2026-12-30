#version 400
noperspective in vec4 vColor;
noperspective in vec3 vSt;
flat in vec4 vConstant;
flat in vec4 vBox;
flat in uvec4 vMode;
uniform sampler2DArray pages;
uniform int key;
uniform int linear;
out vec4 result;

vec4 texel(ivec2 p, ivec2 lo, ivec2 hi) {
    p = clamp(p, lo, hi) & 255;
    vec4 c = texelFetch(pages, ivec3(p, int(vMode.w)), 0);
    return c;
}
float covered(vec4 c) { return key != 0 && c.rgb == vec3(0.0) ? 0.0 : 1.0; }

// Farbe mal Deckung, Deckung in cover dazugezählt
vec4 smoothed(vec2 at, ivec2 lo, ivec2 hi, inout float cover) {
    vec2 p = at - 0.5, f = fract(p);
    ivec2 i = ivec2(floor(p));
    vec4 sum = vec4(0.0);
    for (int k = 0; k < 4; k++) {
        ivec2 o = ivec2(k & 1, k >> 1);
        vec4 c = texel(i + o, lo, hi);
        float w = (o.x == 1 ? f.x : 1.0 - f.x) * (o.y == 1 ? f.y : 1.0 - f.y) * covered(c);
        sum += c * w;
        cover += w;
    }
    return sum;
}

vec4 page(out float cover) {
    ivec2 lo = ivec2(floor(vBox.xy + 0.01)), hi = max(lo, ivec2(ceil(vBox.zw - 0.01)) - 1);
    vec2 st = vSt.xy / vSt.z, dx = dFdx(st), dy = dFdy(st);
    cover = 0.0;
    if (linear == 0) {
        vec4 c = texel(ivec2(floor(st)), lo, hi);
        cover = covered(c);
        return c;
    }
    // verkleinert (Ferne, flacher Blick): über die Fläche des Bildpunkts mitteln, sonst flimmert es
    int nx = int(clamp(ceil(length(dx) - 0.1), 1.0, 4.0)), ny = int(clamp(ceil(length(dy) - 0.1), 1.0, 4.0));
    vec4 sum = vec4(0.0);
    for (int y = 0; y < ny; y++)
        for (int x = 0; x < nx; x++)
            sum += smoothed(st + dx * ((float(x) + 0.5) / float(nx) - 0.5) + dy * ((float(y) + 0.5) / float(ny) - 0.5), lo, hi, cover);
    sum = cover > 0.0 ? sum / cover : sum;
    cover /= float(nx * ny);
    return sum;
}

vec4 combine(uint m, vec4 local, vec4 other, float localA, float otherA, vec4 tex) {
    uint f = m & 255u, k = m >> 8 & 255u;
    vec4 s = vec4(0.0);
    uint b = k & 7u;
    if (b == 1u) s = local; else if (b == 2u) s = vec4(otherA); else if (b == 3u) s = vec4(localA);
    else if (b == 4u) s = vec4(tex.a); else if (b == 5u) s = tex;
    if (k >= 8u) s = 1.0 - s;
    vec4 la = vec4(localA);
    if (f == 0u) return vec4(0.0);
    if (f == 1u) return local;
    if (f == 2u) return la;
    if (f == 3u) return s * other;
    if (f == 4u) return s * other + local;
    if (f == 5u) return s * other + la;
    if (f == 6u) return s * (other - local);
    if (f == 7u) return s * (other - local) + local;
    if (f == 8u) return s * (other - local) + la;
    if (f == 9u) return s * -local + local;
    return s * -local + la;
}

void main() {
    uint cc = vMode.x, ac = vMode.y;
    float cover = 1.0;
    vec4 tex = vec4(0.0);
    bool textured = vMode.w < 255u;
    if (textured) tex = page(cover);
    uint ol = cc >> 24, al = ac >> 24;
    gl_SampleMask[0] = 15;
    if (textured && key != 0 && ol == 1u) {
        // der Rand ausgeschnittener Texturen (Gitter, Schilder), geglättet wie eine Kante
        float edge = linear == 0 ? cover : clamp((cover - 0.5) / max(fwidth(cover), 0.001) + 0.5, 0.0, 1.0);
        int n = int(edge * 4.0 + 0.5);
        if (n == 0) discard;
        gl_SampleMask[0] = n == 1 ? 2 : n == 2 ? 6 : n == 3 ? 7 : 15;
    }
    float localA = (ac >> 16 & 255u) == 1u ? vConstant.a : vColor.a;
    float otherA = al == 1u ? tex.a : al == 2u ? vConstant.a : vColor.a;
    vec4 local = (cc >> 16 & 255u) == 1u ? vConstant : vColor;
    vec4 other = ol == 1u ? tex : ol == 2u ? vConstant : vColor;
    vec4 c = clamp(combine(cc, local, other, localA, otherA, tex), 0.0, 1.0);
    float a = clamp(combine(ac, vec4(localA), vec4(otherA), localA, otherA, tex).a, 0.0, 1.0);
    if ((vMode.z & 1u) != 0u) c = 1.0 - c;
    if ((vMode.z & 2u) != 0u) a = 1.0 - a;
    result = vec4(c.rgb, a);
}
