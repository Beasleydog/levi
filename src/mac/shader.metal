// Everything 3D, for Macs. The same maths as win/shader.hlsl: change both together.
#include <metal_stdlib>
using namespace metal;
struct Frame { float4x4 vp; float4 view; float4 info; };   // info.x = pixels per unit
struct Obj { float4x4 model; float4 tint; float4 opt; };   // opt: skinned (2: with a wild animal's bones, which come after his), shells, alpha, wet

struct VI { float3 p [[attribute(0)]]; float4 n [[attribute(1)]]; float4 c [[attribute(2)]]; float4 m [[attribute(3)]]; uint4 b [[attribute(4)]]; float4 w [[attribute(5)]]; };
struct VO { float4 pos [[position]]; float3 n; float4 c; float4 m; float3 rest; float h; float3 at; };

vertex VO vs(VI i [[stage_in]], uint shell [[instance_id]], constant Frame& fr [[buffer(1)]], constant Obj& ob [[buffer(2)]], constant float4* bones [[buffer(3)]]) {
    VO o; float3 n = i.n.xyz; float3 p = i.p;
    float h = ob.opt.y > 0 ? shell / ob.opt.y : 0;
    float3 rn = normalize(n);
    // how long it's grown just here: 0 shaved, 1 fresh from the groomer, 2 fluffy, 3 a proper mop. Long where it's
    // long, still short round the eyes and nose; pressed flat under clothes (ob.tint.w: 1 body, 2 paws, 4 head)
    float l = i.c.w * 3, more = max(0., l - 1), lock = step(.95, i.n.w), hairy = mix(i.m.x, .55, lock);
    float mop = smoothstep(.70, .90, i.p.y) * smoothstep(.05, .20, i.p.z);
    float3 wob = sin(i.p * 58 + 1.8 * sin(i.p.zxy * 37));
    float fur = hairy * (.030 + .044 * hairy) * min(l, 1.) + hairy * more * (.040 + .046 * mop) * (1 + .13 * (wob.x + wob.y + wob.z));
    float curls = smoothstep(.05, .75, l);
    p -= rn * i.n.w * .06 * (1 - curls) * (1 - lock);          // shave off the curls and he's a good deal thinner
    float press = ob.tint.w, coat = fmod(press, 2.), hat = step(3.5, press), shoes = step(1.5, press - 4. * hat);
    if (coat > .5 && i.p.y > .30 && i.p.y < .78 && i.p.z > -.40 && i.p.z < .40) { fur = min(fur, .010); p -= rn * .017; }
    if (shoes > .5) fur = min(fur, .008 + .30 * max(0., i.p.y - .12));
    if (hat > .5) fur = min(fur, .010 + .35 * max(0., .915 - i.p.y));
    // shorter where his tag and bandana hang, and trimmed above the eyes so he looks out from under it kindly
    float bib = length((i.p - float3(0, .565, .36)) * float3(1, .8, 1));
    fur = min(fur, .015 + .26 * max(0., bib - .10));
    float lips = length((i.p - float3(0, .735, .53)) * float3(.85, 1, 1));
    fur = min(fur, .012 + .40 * max(0., lips - .072));
    // what he's wearing presses down the hair it touches: hair.rs works out how much
    fur = min(fur, .16 * (1 - i.m.z * step(.02, i.m.x)));
    float brow = length(float3(abs(i.p.x), i.p.y, i.p.z) - float3(.072, .872, .415));
    fur = min(fur, .008 + (.26 + .16 * more) * max(0., brow - .035 - .013 * min(more, 1.)));
    if (ob.opt.x > 1.5) fur = i.m.x * (.030 + .044 * i.m.x);     // the wild ones aren't cut like him
    p += rn * (h + lock * .55 * step(.001, more)) * fur;
    if (ob.opt.x > 0) {
        float3 q = float3(0), qn = float3(0);
        for (int k = 0; k < 4; k++) {
            uint b = (i.b[k] + (ob.opt.x > 1.5 ? 33 : 0)) * 3; float w = i.w[k];
            float4 v = float4(p, 1);
            q += w * float3(dot(bones[b], v), dot(bones[b + 1], v), dot(bones[b + 2], v));
            qn += w * float3(dot(bones[b].xyz, n), dot(bones[b + 1].xyz, n), dot(bones[b + 2].xyz, n));
        }
        p = q; n = qn;
        p.y -= h * h * fur * (.32 + .12 * more);     // hair hangs a little
    }
    float4 wp = ob.model * float4(p, 1);
    o.pos = fr.vp * wp;
    o.n = float3x3(ob.model[0].xyz, ob.model[1].xyz, ob.model[2].xyz) * n;
    o.c = i.c; o.m = i.m; o.m.z *= 1 - step(.02, i.m.x); o.rest = i.p; o.h = h; o.at = i.p + rn * h * fur; o.c.w = lock > .5 ? -1 - l : l;
    return o;
}

static float3 hash3(float3 p) {
    p = fract(p * float3(.1031, .1030, .0973)); p += dot(p, p.yxz + 33.33);
    return fract((p.xxy + p.yxx) * p.zyx);
}
static float3 lin(float3 c) { return c * c; }
// ringlets: threads winding through the air where two rippling sheets cross. Nought down the middle of one
static float ringlet(float3 p) {
    float3 g = p * 104 + 1.5 * sin(p.yzx * 43 + 1.0) + .8 * sin(p.zxy * 91);
    float2 w = float2(dot(sin(g), cos(g.yzx)), dot(sin(g.zxy * .87 + 2.1), cos(g * .87 + .7)));
    return dot(w, w);
}

fragment float4 ps(VO i [[stage_in]], constant Frame& fr [[buffer(1)]], constant Obj& ob [[buffer(2)]]) {
    float3 n = normalize(i.n), v = fr.view.xyz;
    if (dot(n, v) < 0) n = -n;
    float3 col = lin(i.c.rgb);
    col *= mix(float3(1, 1, 1), lin(ob.tint.rgb), i.m.w);
    float l = i.c.w < -.5 ? -1 - i.c.w : i.c.w, furry = smoothstep(.05, .16, i.m.x);
    if (i.c.w < -.5 && l < .55) discard_fragment();      // loose locks go with the first real cut
    // clipped right down there's skin, and stubble
    float bare = furry * (1 - smoothstep(.10, .62, l));
    col = mix(col, float3(.112, .084, .088) * (.80 + .35 * hash3(floor(i.rest * 210)).x), bare * .92);
    col = mix(col, min(col, float3(.10, .10, .11)), saturate(l - 1) * furry * .7);
    float strand = 1;
    if (i.h > 0) {
        if (i.m.x < .05) discard_fragment();
        // hair by hair: a jittered dot in each little cell, winding round as it climbs.
        // Neighbours lean together into curls, and some curls stick out further than others
        float grown = saturate(l - 1);
        float3 t = floor(i.rest * 23 + .35 * sin(i.rest.yzx * 61)), k = hash3(t + 17.0);
        float3 q = i.rest * (ob.opt.x > 1.5 ? 125 : 78);
        float a = i.h * 3.6 + k.x * 6.28;
        q += float3(cos(a), sin(a), sin(a + 1.6)) * i.h * .85;
        float3 c = floor(q), f = q - c, r = hash3(c + 91.0);
        float d = length(f - (.35 + .3 * r));
        float reach = (.55 + .45 * k.y) * (.6 + .4 * r.x);
        bool gone = i.h > reach || d > .68 * (1 - pow(i.h / reach, 2.) * .6);
        strand = .55 + .75 * i.h + .35 * (r.y - .5);
        if (grown > 0) {
            float e = ringlet(i.at), room = mix(2.6, .42, pow(i.h, .8));
            gone = grown > .35 + .3 * r.z ? e > room : gone;
            float curl = 1 - saturate(e / room);
            if (!gone) {
                // each one's round, and catches the light like it
                float3 b = float3(ringlet(i.at + float3(.002, 0, 0)), ringlet(i.at + float3(0, .002, 0)), ringlet(i.at + float3(0, 0, .002))) - e;
                n = normalize(n + 1.15 * grown * b / (length(b) + .05));
            }
            strand = mix(strand, (.30 + .85 * i.h) * (.45 + .95 * curl) + .16 * (r.y - .5), grown);
        }
        if (gone) discard_fragment();
    } else if (i.m.x > .5 && ob.opt.y > 0) strand = mix(1., .55, saturate(l * 1.4));      // dark roots between the hairs
    col *= strand;
    float gloss = max(i.m.y, ob.opt.w * .75);
    float3 L = normalize(float3(-.45, .85, .55)), F = normalize(float3(.8, .25, .5));
    float nl = saturate(dot(n, L) * .6 + .4);
    float3 amb = mix(float3(.30, .29, .30), float3(.62, .66, .74), n.y * .5 + .5);
    float rim = 1 - .55 * saturate(l - 1) * furry;
    float3 lit = col * (amb * .85 + nl * nl * float3(1.30, 1.22, 1.10) + saturate(dot(n, F)) * float3(.16, .19, .26));
    float3 H = normalize(L + v); float nh = saturate(dot(n, H));
    float fres = pow(1 - saturate(dot(n, v)), 3.);
    float pw = mix(8., 160., gloss * gloss);
    lit += pow(nh, pw) * gloss * mix(.10, 1.1, gloss * gloss) * float3(1, .98, .94);
    float dark = 1 - saturate(dot(col, float3(.4, .5, .1)) * 5);
    lit += rim * fres * float3(.50, .60, .80) * (.10 + .30 * dark + .35 * gloss * gloss) * (.45 + .55 * saturate(n.y + .4)); // rim, so black fur reads on black
    lit += col * i.m.z * 1.6;
    lit = sqrt(saturate(lit));
    float al = ob.opt.z;
    return float4(lit * al, al);
}

struct QI { float2 p [[attribute(0)]]; float2 uv [[attribute(1)]]; float4 c [[attribute(2)]]; float2 k [[attribute(3)]]; };
struct QO { float4 pos [[position]]; float2 uv; float4 c; float2 k [[flat]]; };
vertex QO qvs(QI i [[stage_in]], constant Frame& fr [[buffer(1)]]) { QO o; o.pos = float4(i.p.x * fr.info.z - 1, 1 - i.p.y * fr.info.w, .5, 1); o.uv = i.uv; o.c = i.c; o.k = i.k; return o; }
static float edge(float d) { return saturate(.5 - d / max(fwidth(d), 1e-5)); }
static float seg(float2 p, float2 a, float2 b) { float2 q = p - a, e = b - a; return length(q - e * saturate(dot(q, e) / dot(e, e))); }

fragment float4 qps(QO i [[stage_in]], texture2d<float> tex [[texture(0)]], sampler smp [[sampler(0)]]) {
    float2 u = i.uv * 2 - 1; int k = int(i.k.x); float a = 0; float3 c = i.c.rgb;
    if (k == 0) { float r = saturate(1 - dot(u, u)); a = r * r * (3 - 2 * r); }                                  // soft shadow
    else if (k == 1) { float4 t = tex.sample(smp, i.uv); return float4(t.rgb * t.a, t.a) * i.c.a; }              // picture
    else if (k == 2) { float2 p = float2(abs(u.x), -u.y) * 1.15; p.y += .55;                                     // heart
        float d = (p.x + p.y > 1) ? length(p - float2(.25, .75)) - .3536 : min(length(p - float2(0, 1)), length(p - .5 * max(p.x + p.y, 0.))) * sign(p.x - p.y);
        a = edge(d); c += .25 * saturate(-u.y - u.x * .5) ; }
    else if (k == 3) { float2 p = abs(u); a = edge(pow(p.x, .55) + pow(p.y, .55) - .95); }                      // sparkle
    else if (k == 4) { float r = length(u); a = edge(r - .95) * (.12 + .65 * smoothstep(.72, .95, r)) + edge(length(u - float2(-.38, -.42)) - .15) * .8; } // bubble
    else if (k == 5) { a = edge(length(u) - .92); }                                                              // dot
    else if (k == 6) { a = edge(max(abs(u.x), abs(u.y)) - 1); }                                                  // plain box
    else if (k == 7) { float r = length(u); a = saturate(1 - r); a = a * a * (1 + 2 * a); }                      // glow, puff
    else if (k == 8) { float t = min(seg(u, float2(-.6, -.6), float2(.6, -.6)), min(seg(u, float2(.6, -.6), float2(-.6, .6)), seg(u, float2(-.6, .6), float2(.6, .6)))); a = edge(t - .2); } // z
    else if (k == 9) { float t = min(seg(u, float2(-.4, -.4), float2(.4, .4)), seg(u, float2(.4, -.4), float2(-.4, .4))); float b = edge(length(u) - .95); a = b; c = mix(c, float3(1, 1, 1), edge(t - .11)); } // close
    else if (k == 10) { float b = edge(length(u) - .95); float t = min(length(u - float2(0, -.28)) - .24, seg(u, float2(0, -.1), float2(0, .55)) - .07); a = b; c = mix(c, float3(1, 1, 1), edge(t)); } // pin
    else if (k == 11) { float r = length(u); a = edge(r - .95); c = mix(c, c * .72, edge(abs(r - .72) - .06)); c = mix(c, c * .72, edge(min(seg(u, float2(0, -.35), float2(0, .35)), 9.) - .11)); c += .25 * edge(length(u - float2(-.35, -.4)) - .16); } // coin
    else if (k == 12) { a = tex.sample(smp, i.uv).r; }                                                           // letters
    else if (k == 13) { float2 q = abs(u) * float2(i.k.y, 1) - float2(i.k.y, 1) + .16; float d = length(max(q, float2(0))) + min(max(q.x, q.y), 0.) - .16; a = edge(d); } // rounded card
    else if (k == 14) { float2 p = float2(u.x * (1.0 + .55 * u.y), u.y); a = edge(length(p) - .8); c += .3 * saturate(-u.x - .1); } // drop
    else if (k == 16) { float r = i.k.x - 16; float2 q = abs(u) * float2(i.k.y, 1) - float2(i.k.y, 1) + r; float d = length(max(q, float2(0))) + min(max(q.x, q.y), 0.) - r; a = edge(d); } // a panel
    else if (k == 15) { float t = floor(i.uv.x), g, r;                              // splat
        float2 v = float2(fract(i.uv.x) * 2 - 1, u.y); g = atan2(v.y, v.x); r = length(v);
        float d = r - (.52 + .13 * sin(g * 5 + t) + .10 * sin(g * 3 + t * 2.3) + .07 * sin(g * 9 - t * 1.7));
        for (int j = 0; j < 4; j++) { float e = t * 1.9 + j * 1.7; d = min(d, length(v - float2(cos(e), sin(e)) * (.80 + .04 * j)) - (.07 + .025 * (j % 3))); }
        a = edge(d); c += .30 * edge(length((v - float2(-.18, -.22)) * float2(1, 1.7)) - .12); }
    else if (k == 17) { float w = floor(i.k.y / 8), pr = i.k.y - w * 8; float2 q = i.uv; float fw = max(length(dfdx(q)), length(dfdy(q))), f = saturate(1.6 - fw * 130); // torn cloth
        a = 1;
        if (w < .5) c *= 1 + f * (.17 * sin((q.x + q.y) * 200) + .05 * sin((q.x - q.y) * 260));
        else if (w < 1.5) { float2 s = sin(q * 250); c *= 1 + f * (.14 * s.x * s.y + .06 * (s.x + s.y)); }
        else if (w > 2.5 && w < 3.5) { float2 g = floor(q * 150); c *= 1 + (.35 + .65 * f) * .22 * (hash3(float3(g, 1)).x - .5) + .14 * (hash3(float3(floor(q * 61 + .4 * sin(q.yx * 71)), 2)).y - .5); }
        float e = max(fw * 7, .001) * .8; float2 g = abs(fract(q * 7) * 2 - 1);
        if (pr > 2.5) c *= mix(1., .62, smoothstep(.5 - e, .5 + e, g.x));
        else if (pr > 1.5) c = mix(c, c * .35 + .62 * dot(c, float3(.4, .5, .1)) + .06, 1 - smoothstep(.42 - e, .42 + e, length(fract(q * 7 + float2(.5 * floor(fract(q.y * 3.5) * 2), 0)) * 2 - 1)));
        else if (pr > .5) c *= mix(1., .70, smoothstep(.5 - e, .5 + e, g.x)) * mix(1., .70, smoothstep(.5 - e, .5 + e, g.y)); }
    else if (k == 18) { float4 t = tex.sample(smp, i.uv); c *= t.rgb; a = t.a; }                                  // stuffing
    else if (k == 19) { a = tex.sample(smp, i.uv, level(3)).a; }                                                    // and its shadow
    else if (k == 20) { return i.c; }                                                                            // as it comes
    a *= i.c.a;
    return float4(saturate(c) * a, a);
}
