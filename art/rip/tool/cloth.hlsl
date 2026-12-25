// cl: where on the cloth, in units (1 = his height). kind: 8 twill, 16 vinyl, 24 felt, 32 canvas. edge: how torn
void cloth(float2 cl, float3 at, float kind, float edge, inout float3 col, inout float3 n) {
    float3 sx = normalize(ddx(at) + 1e-6), sy = normalize(ddy(at) + 1e-6);
    float fade = saturate(1.6 - fwidth(cl.x) * 150 * 1.2);
    if (kind < 12) {                      // twill: slanting ribs
        float t = cl.x * 95 + cl.y * 95; float r = sin(t * 6.283) ; float w = sin((cl.x - cl.y) * 190 * 6.283);
        col *= 1 + fade * (.16 * r + .07 * w); n = normalize(n + fade * .16 * cos(t * 6.283) * sx);
    } else if (kind > 28) {               // canvas: over and under
        float a = sin(cl.x * 88 * 6.283), b = sin(cl.y * 88 * 6.283);
        col *= 1 + fade * (.13 * a * b + .07 * (hash3(floor(float3(cl * 88, 3))).x - .5) + .05 * (a + b)); n = normalize(n + fade * .10 * (a * sx + b * sy));
    } else if (kind > 20) {               // felt: matted specks
        float3 h = hash3(floor(float3(cl * 260, 1))), g = hash3(floor(float3(cl * 97 + .4 * sin(cl.yx * 71), 2)));
        col *= 1 + .16 * (h.x - .5) + .16 * (g.y - .5); n = normalize(n + .16 * (h - .5));
    }
}
