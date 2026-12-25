"""Everything in his closet beyond the first few outfits. Rebuild: sh art/wardrobe.sh
Modelled straight onto his body shapes from levi.py, which this doesn't change.
ONLY=beanie,cap builds just those (for looking at; doesn't write the pack)."""
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
os.environ['LEVI_QUICK'] = '1'
from levi import *
from levi import W_
GOLD_, CREAM, INK_, WHITE_ = '#f2b632', '#fff6e6', '#22222a', '#ffffff'
FELT = (26, 15, 0, 0); FELTT = (26, 15, 0, 255); GLOSST = (0, 170, 0, 255); LEATHER = (0, 80, 0, 0)
pi, tau = math.pi, math.tau
MAKE = {}
def make(fn): MAKE[fn.__name__.rstrip('_')] = fn; return fn
def ring(R, n, y=0, a0=0): return [(R * math.cos(a0 + tau * k / n), y, R * math.sin(a0 + tau * k / n)) for k in range(n)]
def petal(l, w, t, col, mat=MATTE, seg=10): return ball(1, col, mat, seg).scale(w, l / 2, t).move(0, l / 2, 0)
def on_hat(p, x=-8, y=.952, z=.30, tip=0): return hat(p.rot(x=x, z=tip).move(0, y, z))
def lathe_(pr, col=WHITE_, mat=MATTE, seg=30): return lathe(pr, seg, col, mat)
def flower(r, col, mid='#ffd23f', n=5, mat=MATTE):
    return join(*[petal(r, r * .42, r * .16, col, mat, 8).rot(x=16).rot(z=k * 360 / n) for k in range(n)], ball(r * .34, mid, MATTE, 8).scale(1, 1, .6).move(0, 0, r * .1))
def heart(r): return [(r * .062 * 16 * math.sin(t) ** 3, r * .062 * (13 * math.cos(t) - 5 * math.cos(2 * t) - 2 * math.cos(3 * t) - math.cos(4 * t))) for t in np.linspace(tau, 0, 22, endpoint=False)]
def oval(a, b, n=20): return [(a * math.cos(t), b * math.sin(t)) for t in np.linspace(0, tau, n, endpoint=False)]

# ---- putting things on a surface ------------------------------------------------------------
def grown(prims, g):
    import copy
    out = [copy.deepcopy(q) for q in prims]
    for q in out: q.ra += g; q.rb += g
    return out
def land(p, prims, o, d, lift=0, spin=0):
    """Walk from o along d until it meets the clothes, then stand p there with its +z facing out."""
    o = np.array(o, float); d = np.array(d, float); d /= np.linalg.norm(d)
    F = lambda q: float(field(prims, q[None], .05)[0])
    for _ in range(80):
        s = F(o); o = o + d * s * .8
        if s < .0008: break
    n = np.array([F(o + np.eye(3)[i] * 1e-3) - F(o - np.eye(3)[i] * 1e-3) for i in range(3)]); n /= np.linalg.norm(n)
    up = np.array([0, 1., 0]) if abs(n[1]) < .8 else np.array([0, 0, 1.])
    x = np.cross(up, n); x /= np.linalg.norm(x); R = np.column_stack([x, np.cross(n, x), n])
    if spin: p = p.rot(z=spin)
    p.v = p.v @ R.T + o + n * lift; p.n = p.n @ R.T
    return p
def like(p, cloth):
    """Move with the nearest bit of cloth."""
    for i in range(0, len(p.v), 256):
        k = ((p.v[i:i + 256, None] - cloth.v[None]) ** 2).sum(-1).argmin(1); p.b[i:i + 256] = cloth.b[k]; p.w[i:i + 256] = cloth.w[k]
    return p
hinds = [q for q in body if q.i in (I['BL1'], I['BR1'])]
shins = [q for q in body if q.i in (I['BL2'], I['BR2'])]
fores = [q for q in body if q.i in (I['FL2'], I['FR2']) and q.a[1] > .2]
UP = torso + fronts; ALL = UP + hinds
collar_line = lambda y, z, d=0: y < .752 + d - .55 * max(0, z - .077)
def top(x, y, z, back=-.20, sleeve=.30, d=0): return back < z < .37 and collar_line(y, z, d) and y > sleeve and not (z < 0 and y < .43)
def wear(cloth, prims, g, *bits):
    """bits: (part, from, direction[, lift[, spin]])"""
    P = grown(prims, g)
    return join(cloth, *[like(land(b[0], P, *b[1:]), cloth) for b in bits])
def button(col='#ffffff', r=.011, mat=SHINY): return cyl(r, .008, col, mat, .3, 12).rot(x=90)
F_ = (0, 0, -1)   # towards his front
D_ = (0, -1, 0)
def hood(col=WHITE_, mat=TINTF): return on(blob([cap((s * .02, .738, .075), (s * .115, .715, .17), .046, .032, k=.03) for s in (1, -1)] + [cap((0, .725, .06), (0, .64, .0), .055, .03, k=.04)], .014, .03, None, col, mat), 'chest')

# ==== hats ====================================================================================
def beanie_(col, mat, cuff, cmat, pom=None):
    rb = lambda p, n: (.004 * math.cos(math.atan2(p[2], p[0]) * 26), 1 - .10 * math.cos(math.atan2(p[2], p[0]) * 26))
    q = [blob([orb((0, .005, 0), .143, sy=.80)], .0115, .02, rb, col, mat), lathe_([(.140, -.012), (.157, -.004), (.160, .022), (.153, .044), (.138, .046)], cuff, cmat)]
    if pom: q.append(ball(.036, pom, (200, 15, 0, 0), 14).move(0, .137, 0))
    return join(*q)
@make
def beanie(): return on_hat(beanie_(WHITE_, FELTT, '#dcdcdc', FELTT, CREAM).scale(1.13, 1.18, 1.13), -14, .925, .290)
@make
def cap_():
    dome = lathe_([(.145, 0), (.147, .035), (.128, .082), (.078, .114), (0, .124)], WHITE_, TINT); dome.paint(lambda p, n: '#fff8ea' if p[2] > .03 and abs(p[0]) < .075 and p[1] < .1 else None)
    for i, v in enumerate(dome.v):
        if dome.col[i, 2] < .95: dome.mat[i, 3] = 0
    n, m = 7, 17; V = [(((.135 + .115 * u) * math.sin(a)), .006 - .030 * u * u - .045 * math.sin(a) ** 2 * u, (.135 + .115 * u * math.cos(a * .9)) * math.cos(a)) for u in np.linspace(0, 1, n) for a in np.linspace(-1.05, 1.05, m)]
    f = [q for i in range(n - 1) for j in range(m - 1) for q in ([i*m+j, (i+1)*m+j, i*m+j+1], [i*m+j+1, (i+1)*m+j, (i+1)*m+j+1])]
    pk = Part(V, f, '#e6e6e6', TINT); lo = pk.copy(); lo.v[:, 1] -= .009; lo.col *= .8
    paw = [orb((0, 0, 0), .016, sy=.85)] + [orb((x, y, 0), .0072) for x, y in ((-.021, .012), (-.008, .023), (.008, .023), (.021, .012))]
    return on_hat(join(dome, pk, lo, ball(.012, WHITE_, TINT, 10).move(0, .125, 0), join(*[ball(q.ra, INK_, MATTE, 10).scale(1, 1, .5).move(*q.a) for q in paw]).scale(1.25).rot(x=-22).move(0, .042, .146)), -12)
@make
def bucket_hat(): return on_hat(join(lathe_([(.215, -.052), (.219, -.047), (.150, .006), (.138, .070), (.125, .088), (0, .092)], WHITE_, TINT), lathe_([(.213, -.056), (.148, -.004), (.140, .0)], '#cfcfcf', TINT), torus(.1515, .005, '#fff6e6', MATTE, 36, 6).move(0, .010, 0)), -9)
@make
def beret(): return on_hat(join(blob([orb((.028, .045, 0), .150, sx=1.08, sy=.42), orb((0, .012, 0), .128, sy=.35)], .012, .03, None, WHITE_, FELTT), tube([(.028, .10, 0), (.03, .122, .0), (.036, .136, .004)], .006, '#d8d8d8', TINT, 8)), -10, tip=-9)
@make
def bow():
    q = [slab([(0, -.014), (s * .085, -.058), (s * .100, 0), (s * .085, .058), (0, .014)][::s], .045, WHITE_, TINT, .4) for s in (1, -1)]
    q += [slab([(0, 0), (s * .02, -.085), (s * .048, -.066), (s * .070, -.080), (s * .03, .0)][::s], .016, '#e4e4e4', TINT, .3).move(0, 0, -.012) for s in (1, -1)]
    return hat(join(*q, ball(.024, '#e0e0e0', TINT, 12)).rot(x=-22, z=-24).move(.095, .985, .365))
@make
def flower_crown():
    R = .150; cols = ['#f48fb1', '#fff3d6', '#f7b84b', '#b79be8', '#ef6f6c', '#ffffff']; q = [torus(R, .009, '#5d8a4a', MATTE, 40, 6)]
    for k in range(13):
        a = tau * k / 13; r = .034 if k % 2 else .043
        q.append(flower(r, cols[k % 6]).rot(x=-28).rot(y=90 - math.degrees(a)).move(R * math.cos(a), .012, R * math.sin(a)))
        q.append(petal(.042, .012, .004, '#6fa35a').rot(z=70).rot(y=60 - math.degrees(a)).move(R * math.cos(a + .2), .0, R * math.sin(a + .2)))
    return on_hat(join(*q), -12, .972, .305)
def band(col=WHITE_, mat=TINT): return tube([(.155 * math.cos(t), .155 * math.sin(t) - .125, 0) for t in np.linspace(.35, pi - .35, 14)], .010, col, mat, 8)
@make
def bunny_ears():
    q = [band('#f7f2ea', FELT)]
    for s in (1, -1):
        q.append(blob([cap((s * .055, .0, 0), (s * .078, .13, -.012), .026, .038, sx=1), cap((s * .078, .13, -.012), (s * (.105 if s > 0 else .150), .225, .012 if s > 0 else .05), .038, .016)], .011, .03, None, '#f7f2ea', (60, 15, 0, 0)))
        q.append(petal(.165, .017, .008, '#f4a3b5').rot(z=-s * 10).move(s * .058, .012, .031))
    return hat(join(*q).move(0, .985, .30))
@make
def cat_ears():
    q = [band('#2a2a30', MATTE)]
    for s in (1, -1):
        for r, h, c, z, m in ((.050, .105, '#34343c', 0, (70, 15, 0, 0)), (.030, .074, '#f4a3b5', .024, MATTE)):
            q.append(lathe([(r, 0), (r * .72, h * .45), (0, h)], 16, c, m).scale(1, 1, .5).rot(z=-s * 16).move(s * .088, -.003, z))
    return hat(join(*q).move(0, .988, .30))
@make
def bee_antennae():
    q = [band('#2b2b30', MATTE)]
    for s in (1, -1): q += [tube([(s * .05, .02, 0), (s * .06, .10, .02), (s * .10, .165, .05)], .005, '#2b2b30', MATTE, 7), ball(.023, '#ffc928', (90, 20, 0, 0), 12).move(s * .102, .175, .052)]
    return hat(join(*q).move(0, .985, .30))
def straw(p, n):
    k = .5 + .5 * math.sin(math.hypot(p[0], p[2]) * 330 + p[1] * 330); return tuple(np.array(hexc('#e9c77c')) * (.86 + .14 * k))
@make
def straw_hat(): return on_hat(join(lathe([(.262, -.030), (.264, -.024), (.150, .008), (.142, .070), (.110, .096), (0, .101)], 44, '#e9c77c', MATTE).paint(straw), lathe_([(.152, .006), (.152, .012), (.146, .038), (.142, .040)], '#d5413c'), flower(.036, '#ffffff').rot(y=38).move(.092, .026, .122)), -10)
@make
def sombrero():
    b = lathe([(.300, .042), (.318, .062), (.306, .062), (.240, .004), (.140, .0), (.122, .060), (.080, .165), (.045, .196), (0, .200)], 48, '#e3b45c', MATTE).paint(straw); q = [b]
    for R, y, c in ((.272, .034, '#d43d3a'), (.250, .017, '#23876f'), (.137, .018, '#d43d3a'), (.131, .040, '#23876f')): q.append(torus(R, .007, c, MATTE, 48, 6).move(0, y, 0))
    q += [ball(.014, ['#ffd23f', '#e8557f', '#3aa6a0'][k % 3], (120, 20, 0, 0), 8).move(*p) for k, p in enumerate(ring(.314, 18, .060))]
    return on_hat(join(*q), -9)
@make
def cowboy_hat():
    b = lathe([(.232, .0), (.238, .006), (.228, .009), (.145, .006), (.134, .085), (.116, .124), (.065, .124), (0, .108)], 44, '#9a6237', LEATHER)
    r = np.hypot(b.v[:, 0], b.v[:, 2]); s = np.clip((r - .14) / .10, 0, 1); b.v[:, 1] += s ** 1.5 * (.105 * (b.v[:, 0] / np.maximum(r, 1e-6)) ** 2 - .030 * (b.v[:, 2] / np.maximum(r, 1e-6)) ** 2)
    c = b.v[:, 1] > .09; b.v[c & (r < .13), 1] -= .030 * np.exp(-(b.v[c & (r < .13), 0] / .035) ** 2); b.n = normals(b.v, b.f)
    return on_hat(join(b, torus(.145, .009, '#4a2c1a', MATTE, 36, 6).move(0, .016, 0), slab(star(5, .024, .010, 0), .010, '#f2c14a', SHINY, .3).move(0, .034, .149)), -9)
@make
def chef_hat():
    puff = blob([orb((.075 * math.cos(a), .128, .075 * math.sin(a)), .068, sy=.9) for a in np.arange(0, tau, tau / 7)] + [orb((0, .150, 0), .085)], .012, .022, None, '#fbfaf6', (0, 15, 0, 0))
    return on_hat(join(lathe_([(.137, -.012), (.142, -.006), (.136, .078), (.118, .084)], '#f3f1ea'), puff), -10, .960)
@make
def sailor_hat(): return on_hat(join(lathe_([(.136, 0), (.152, .012), (.166, .062), (.160, .066), (.146, .044), (.122, .070), (.070, .096), (0, .102)], '#fbfaf5'), torus(.1555, .0055, '#24488f', MATTE, 40, 6).move(0, .024, 0), slab(oval(.017, .017), .008, '#24488f').rot(x=-10).move(0, .041, .164)), -14, tip=8)
@make
def hard_hat():
    d = blob([orb((0, 0, 0), .152, sy=.83)] + [cap((x, .062, -.10), (x, .062, .10), .066, .066, sx=.30) for x in (-.045, 0, .045)], .0115, .012, None, '#ffbf1f', (0, 150, 0, 0)); keep_above(d, -.004)
    return on_hat(join(d, lathe_([(.150, .002), (.176, -.008), (.180, -.003), (.152, .012)], '#ffbf1f', (0, 150, 0, 0)), slab([(-.075, 0), (.075, 0), (.055, .05), (-.055, .05)], .010, '#ffbf1f', (0, 150, 0, 0)).rot(x=94).move(0, -.004, .165)), -12)
def keep_above(p, y):
    ok = p.v[:, 1] > y; p.f = p.f[ok[p.f].all(1)]; u = np.unique(p.f); re = -np.ones(len(p.v), int); re[u] = np.arange(len(u))
    for a in ('v', 'n', 'col', 'mat', 'b', 'w'): setattr(p, a, getattr(p, a)[u])
    p.f = re[p.f]; return p
@make
def propeller_hat():
    cs = ['#e2453f', '#ffd23f', '#3a8fd8', '#4caf62']; d = lathe([(.144, 0), (.145, .03), (.128, .078), (.078, .108), (0, .117)], 48, '#ffffff', MATTE)
    d.paint(lambda p, n: cs[int((math.atan2(p[2], p[0]) + pi) / tau * 8 - 1e-6) % 4])
    return on_hat(join(d, torus(.146, .008, '#2b2b33', MATTE, 36, 6), cyl(.007, .045, '#8c929c', SHINY, .2, 10).move(0, .112, 0), *[petal(.105, .026, .006, c).rot(x=24).rot(z=-90 * s).move(0, .155, 0) for s, c in ((1, '#e2453f'), (-1, '#3a8fd8'))], ball(.013, '#ffd23f', SHINY, 10).move(0, .160, 0)), -10)
@make
def graduation_cap(): return on_hat(join(lathe_([(.139, -.004), (.143, 0), (.132, .058), (0, .062)], '#26262e'), box(.300, .012, .300, '#2c2c36', MATTE, .3).rot(y=45).move(0, .070, 0), ball(.012, GOLD_, SHINY, 10).move(0, .080, 0), tube([(0, .080, 0), (.09, .081, .07), (.128, .072, .100), (.134, .0, .108)], .0045, GOLD_, MATTE, 7), lathe([(.004, 0), (.012, -.012), (.016, -.055), (0, -.056)][::-1], 10, GOLD_, MATTE).move(.134, .004, .108)), -10)
@make
def headphones():
    q = [tube([(.196 * math.cos(t), .012 + .182 * math.sin(t), 0) for t in np.linspace(0, pi, 18)], .014, WHITE_, GLOSST, 10), tube([(.180 * math.cos(t), .005 + .166 * math.sin(t), 0) for t in np.linspace(.7, pi - .7, 14)], .014, '#2c2c34', MATTE, 8)]
    for s in (1, -1): q += [cyl(.062, .040, WHITE_, GLOSST, .3, 26).rot(z=-90 * s).move(s * .196, -.012, 0), torus(.046, .019, '#2c2c34', MATTE, 24, 8).rot(z=90).move(s * .190, -.012, 0), cyl(.034, .007, '#f3f3f3', (0, 150, 0, 255), .3, 22).rot(z=-90 * s).move(s * .235, -.012, 0)]
    return hat(join(*q).scale(1.02, .92, 1).move(0, .862, .300))
def pointy(h, bend, brim, col, mat, bandc, seg=36):
    pr = [(brim, -.022), (brim + .003, -.017), (.150, .004), (.130, .040), (.088, h * .45), (.048, h * .72), (0, h)]
    p = lathe(pr, seg, col, mat); t = np.clip(p.v[:, 1] / h, 0, 1) ** 2; p.v[:, 0] += bend * t; p.v[:, 2] -= .06 * t; return [p, lathe_([(.149, .004), (.149, .010), (.137, .038), (.130, .038)], bandc)]
@make
def witch_hat(): return on_hat(join(*pointy(.255, .075, .245, '#35283f', FELT, '#e8772e'), box(.050, .042, .012, GOLD_, SHINY, .3).rot(x=-14).move(0, .023, .146), box(.028, .021, .014, '#e8772e', MATTE, .3).rot(x=-14).move(0, .023, .147)), -10)
@make
def wizard_hat():
    p, b = pointy(.270, .05, .205, '#3450a8', FELT, '#f2c14a'); q = [p, b]
    for k, (a, y) in enumerate(((1.57, .085), (.75, .125), (2.45, .115), (1.5, .165), (.2, .075), (3.1, .08), (4.2, .10), (5.2, .13))):
        r = np.interp(y, [.04, .1215, .194, .27], [.130, .088, .048, 0]) + .004; t = (y / .27) ** 2
        q.append(slab(star(5, .017, .0075, 0), .006, '#ffd95e', SHINY, .3).rot(x=-22).rot(y=90 - math.degrees(a)).move(r * math.cos(a) + .05 * t, y, r * math.sin(a) - .06 * t))
    return on_hat(join(*q), -10)
@make
def pirate_hat():
    q = [blob([orb((0, .015, 0), .142, sy=.75)], .012, .02, None, '#25252d', FELT)]
    for s in (1, -1):
        O = [(-.235, -.012), (-.12, -.022), (0, -.026), (.12, -.022), (.235, -.012), (.175, .055), (.09, .115), (0, .142), (-.09, .115), (-.175, .055)]
        w = slab(O, .020, '#2a2a33', FELT, .12); w.v[:, 2] -= 1.5 * w.v[:, 0] ** 2; w.v[:, 2] += .146
        e = tube([(x, y, .146 - 1.5 * x * x) for x, y in [O[4], O[5], O[6], O[7], O[8], O[9], O[0]]], .0075, GOLD_, MATTE, 7)
        p = join(w, e); q.append(p if s > 0 else p.rot(y=180))
    sk = [ball(.030, CREAM, MATTE, 14).scale(1, .95, .4).move(0, .066, .158), box(.032, .022, .016, CREAM, MATTE, .3).move(0, .040, .158)] + [ball(.0085, '#25252d', MATTE, 8).scale(1, 1, .6).move(s * .012, .064, .169) for s in (1, -1)] + [tube([(-.045 * s, .012, .156), (.045 * s, .050, .150)], .006, CREAM, MATTE, 7) for s in (1, -1)]
    return on_hat(join(*q, *sk), -9)
@make
def viking_helmet():
    M = '#a9b0ba'; q = [lathe_([(.150, 0), (.152, .02), (.138, .072), (.088, .116), (0, .136)], M, SHINY), torus(.152, .012, '#b98435', (0, 130, 0, 0), 36, 8), tube([(0, .010, .160), (0, .080, .140), (0, .138, .05), (0, .144, -.02), (0, .08, -.138), (0, .01, -.158)], .010, '#b98435', (0, 130, 0, 0), 8)]
    for s in (1, -1): q += [tube([(s * .135, .040, 0), (s * .205, .055, 0), (s * .245, .115, .005), (s * .238, .185, .015)], [.034, .030, .020, .004], '#f4e6c4', (0, 100, 0, 0), 12), torus(.034, .008, '#b98435', SHINY, 16, 6).rot(z=80 * s).move(s * .146, .042, 0)]
    q += [ball(.009, '#d9dde3', SHINY, 8).move(*p) for p in ring(.158, 12, .001)]
    return on_hat(join(*q), -10)
@make
def top_hat(): return on_hat(join(lathe([(.205, .0), (.210, .006), (.202, .011), (.142, .007), (.132, .030), (.128, .100), (.139, .168), (.133, .176), (0, .176)], 40, '#26262e', (0, 90, 0, 0)), lathe_([(.139, .008), (.139, .012), (.133, .042), (.128, .044)], '#b3263a')), -8, tip=-5)
@make
def pumpkin_hat():
    p = blob([orb((.070 * math.cos(a), .055, .070 * math.sin(a)), .090, sy=.82) for a in np.arange(0, tau, tau / 9)], .0115, .010, None, '#ef7d22', (0, 60, 0, 0)); keep_above(p, -.008)
    return on_hat(join(p, tube([(0, .11, 0), (.004, .150, 0), (.026, .180, .01)], [.020, .014, .012], '#5c7a35', MATTE, 9), petal(.075, .026, .006, '#6f9a45').rot(z=-75).move(.012, .137, .02), tube([(0, .135, .01), (-.045, .152, .03), (-.066, .130, .035), (-.052, .118, .04), (-.044, .132, .045)], .004, '#6f9a45', MATTE, 6)), -10)
@make
def frog_hat():
    q = [blob([orb((0, 0, 0), .150, sy=.80)] + [orb((s * .078, .108, .062), .044) for s in (1, -1)], .0115, .020, None, '#6fb84e', FELT)]
    for s in (1, -1): q += [ball(.033, '#ffffff', (0, 160, 0, 0), 16).move(s * .080, .114, .080), ball(.019, '#1c1c22', (0, 220, 0, 0), 12).move(s * .080, .116, .098), ball(.015, '#f39bab', MATTE, 10).scale(1, .7, .4).rot(y=s * 38).move(s * .098, .030, .110)]
    q.append(tube([(-.052, .042, .134), (-.026, .030, .144), (0, .027, .147), (.026, .030, .144), (.052, .042, .134)], .0045, '#33612a', MATTE, 7))
    return on_hat(join(keep_above(q[0], -.006), *q[1:]), -10)
@make
def mushroom_hat():
    d = lathe_([(.128, -.004), (.215, -.022), (.224, -.006), (.196, .062), (.120, .116), (0, .134)], '#d93a35', (0, 110, 0, 0), 44); q = [d]
    for a, u, r in ((1.35, .10, .030), (.35, .115, .024), (2.5, .118, .026), (3.6, .09, .030), (4.7, .105, .026), (5.7, .085, .028), (0, .0, .034)):
        y = np.interp(u, [0, .120, .196], [.134, .116, .062]); q.append(ball(r, '#fff7ea', MATTE, 12).scale(1, .32, 1).rot(z=-62 * min(1, u / .12) * .75).rot(y=-math.degrees(a)).move(u * math.cos(a), y, u * math.sin(a)))
    return on_hat(join(*q), -10)
@make
def unicorn_horn():
    q = [lathe([(.026, 0), (.013, .10), (0, .195)], 14, '#fbe7b0', SHINY, False), tube([((.028 * (1 - t) + .001) * math.cos(t * 26), t * .185, (.028 * (1 - t) + .001) * math.sin(t * 26)) for t in np.linspace(0, .97, 60)], .0045, '#f0b949', SHINY, 6, smooth=0)]
    fl = [flower(.038, c).rot(x=-40).rot(z=z).move(x, .0, .035) for x, c, z in ((-.045, '#f48fb1', 20), (.045, '#b79be8', -20), (0, '#8fd0ec', 0))]
    return hat(join(*[p.rot(x=16) for p in q], *fl).move(0, .985, .375))
@make
def halo(): return hat(join(torus(.105, .013, '#ffdf6b', (0, 200, 200, 0), 40, 10).rot(x=-12).move(0, 1.115, .28), tube([(0, .98, .20), (0, 1.08, .165), (0, 1.128, .178)], .0035, '#d9d9d9', SHINY, 6)))
@make
def devil_horns(): return hat(join(band('#7c1a1f', MATTE), *[tube([(s * .070, .0, 0), (s * .098, .055, .004), (s * .092, .105, .016), (s * .066, .140, .028)], [.027, .022, .014, .003], '#d02a2f', (0, 170, 0, 0), 12) for s in (1, -1)]).move(0, .985, .30))
def crown_(R, h, n, r2=1.12):
    m = n * 8; V = []; 
    for k in range(m):
        a = tau * k / m; u = abs((k / 8) % 1 - .5) * 2; H = h * (.42 + .58 * u ** 1.3)
        for y in (0, H * .5, H): g = 1 + (r2 - 1) * y / h; V.append((R * g * math.cos(a), y, R * g * math.sin(a)))
    f = [t for k in range(m) for j in (0, 1) for t in ([k*3+j, k*3+j+1, (k+1)%m*3+j], [k*3+j+1, (k+1)%m*3+j+1, (k+1)%m*3+j])]
    a = Part(V, f, GOLD_, SHINY); b = Part(np.array(V) * [.94, 1, .94], [t[::-1] for t in f], '#d39a24', SHINY); return a, b
@make
def crown():
    q = [*crown_(.135, .115, 8), torus(.137, .012, '#ffc94a', SHINY, 40, 8).move(0, .008, 0), blob([orb((0, .035, 0), .122, sy=.62)], .013, .02, None, '#a3203a', (60, 20, 0, 0))]
    q += [ball(.014, '#ffd769', SHINY, 10).move(x, y, z) for x, y, z in ring(.151, 8, .120)]
    q += [ball(.013, ['#e23b4e', '#3b8fe2', '#38b27a'][k % 3], (0, 250, 20, 0), 10).scale(1, 1.25, 1).move(x, y, z) for k, (x, y, z) in enumerate(ring(.143, 8, .036, pi / 8))]
    return on_hat(join(*q), -9, .962)
@make
def tiara():
    q = [tube([(.150 * math.sin(t), 0, .150 * math.cos(t)) for t in np.linspace(-1.5, 1.5, 20)], .007, '#dfe5ee', SHINY, 8)]
    for k in range(-4, 5):
        t = k * .27; h = .085 * math.exp(-(k / 2.6) ** 2) + .014; c = (.150 * math.sin(t), h, .150 * math.cos(t))
        q += [tube([(.150 * math.sin(t - .12), 0, .150 * math.cos(t - .12)), c, (.150 * math.sin(t + .12), 0, .150 * math.cos(t + .12))], .0045, '#dfe5ee', SHINY, 6, smooth=3), ball(.010 + .007 * (k == 0), '#9fdcf5' if k % 2 == 0 else '#ffffff', (0, 255, 40, 0), 10).move(c[0], c[1] + .006, c[2])]
    return on_hat(join(*q), -20, .972, .312)
@make
def detective_hat():
    chk = lambda p, n: tuple(np.array(hexc('#a98660')) * (1 - .20 * (math.sin(math.atan2(p[2], p[0]) * 14) > .55) - .20 * (math.sin(p[1] * 150) > .55)))
    d = lathe([(.146, 0), (.148, .03), (.126, .084), (.074, .114), (0, .123)], 60, '#a98660', MATTE).paint(chk); q = [d]
    for s in (1, -1):
        w = slab(oval(.108, .066), .010, '#a07d58', MATTE, .2); w.v[:, 2] -= w.v[:, 0] ** 2 * 2.2; q.append(w.rot(x=108).move(0, -.004, .165) if s > 0 else w.rot(x=108).move(0, -.004, .165).rot(y=180))
        q.append(blob([cap((s * .150, .015, 0), (s * .108, .090, 0), .030, .026, sx=.5)], .011, .02, None, '#94714d', MATTE))
    q += [ball(.013, '#6b4a33', MATTE, 10).move(0, .125, 0)] + [slab([(0, -.006), (s * .034, -.018), (s * .034, .018), (0, .006)][::s], .012, '#6b4a33', MATTE).rot(x=90).move(0, .132, 0) for s in (1, -1)]
    return on_hat(join(*q), -10)

# ==== glasses =================================================================================
def specs(outline, lens, frame, fm, lm=(0, 245, 0, 0), r=.0072, arms=True, bridge=True, lens2=None, x=.082):
    q = []
    for s in (1, -1):
        o = [(s * a, b) for a, b in outline][::s]
        if lens: q.append(slab(o, .012, lens if s > 0 or lens2 is None else lens2, lm, .2).rot(y=s * 8).move(s * x, .842, .486))
        q.append(tube([(a, b, .005) for a, b in o], r, frame, fm, 8, True, 2).rot(y=s * 8).move(s * x, .842, .486))
        if arms: q.append(tube([(s * .135, .860, .478), (s * .166, .860, .40), (s * .186, .857, .30)], .006, frame, fm, 6))
    if bridge: q.append(tube([(-.030, .855, .492), (0, .864, .497), (.030, .855, .492)], r * .85, frame, fm, 7))
    return hat(join(*q))
@make
def round_glasses(): return specs(oval(.050, .050, 24), None, '#b8862f', SHINY, r=.0055)
@make
def heart_glasses(): return specs(heart(.058), '#4a1c2c', WHITE_, GLOSST)
@make
def star_glasses(): return specs([tuple(p) for p in star(5, .070, .036, 0)], '#3a2a55', '#ffd23f', (0, 170, 0, 0), r=.0065)
@make
def aviators():
    o = [(-.052, .030), (-.050, -.008), (-.026, -.044), (.012, -.050), (.044, -.022), (.054, .026), (0, .036)]
    return join(specs(o, '#39523f', '#d9ab45', SHINY, r=.0048), hat(tube([(-.055, .874, .494), (0, .880, .500), (.055, .874, .494)], .0042, '#d9ab45', SHINY, 6)))
@make
def film_glasses(): return specs([(-.056, .034), (-.056, -.034), (.056, -.034), (.056, .034)], '#d8323a', '#f7f5ee', MATTE, r=.010, lens2='#2a86d8')
@make
def cat_eye_glasses(): return specs([(-.048, .018), (-.036, -.030), (.014, -.038), (.046, -.012), (.078, .046), (.030, .032)], '#33222c', WHITE_, GLOSST, r=.0078)
@make
def ski_goggles():
    o = [(-.135, .046), (-.145, .0), (-.115, -.046), (-.040, -.040), (0, -.020), (.040, -.040), (.115, -.046), (.145, 0), (.135, .046), (0, .054)]; bend = lambda p: (p.v.__setitem__((slice(None), 2), p.v[:, 2] - 2.6 * p.v[:, 0] ** 2), p)[1]
    ln = bend(slab([(a * .93, b * .9) for a, b in curve(o, 3, True)], .022, '#f08a2c', (0, 255, 0, 0), .25)); ln.paint(lambda p, n: tuple(np.array(hexc('#f59a2e')) * (1 - min(1, max(0, (p[1] + .03) / .08))) + np.array(hexc('#8a3bd0')) * min(1, max(0, (p[1] + .03) / .08))))
    fr = tube([(a, b, .0 - 2.6 * a * a) for a, b in o], .013, WHITE_, TINT, 9, True)
    st = [tube([(s * .142, 0, -.050), (s * .200, .004, -.13), (s * .215, .006, -.22), (s * .120, .012, -.36), (0, .014, -.40)], .015, '#2c2c36', MATTE, 8).scale(1, 1, 1) for s in (1, -1)]
    return hat(join(ln, fr, *st).move(0, .846, .505))
@make
def monocle(): return hat(join(torus(.054, .0085, '#e0ab3d', SHINY, 28, 8).rot(x=90, y=-8).move(-.082, .842, .488), tube([(-.130, .825, .478), (-.158, .74, .47), (-.150, .66, .44), (-.090, .61, .42)], .0032, '#e0ab3d', SHINY, 6)))
@make
def eye_patch(): return hat(join(slab([(-.052, .040), (-.050, -.012), (-.020, -.050), (.020, -.050), (.050, -.012), (.052, .040)], .024, '#8e2f35', LEATHER, .4).scale(1.12).rot(y=-8).move(-.082, .842, .490), tube([(-.040, .885, .485), (.04, .930, .462), (.13, .950, .37), (.150, .935, .28)], .0065, '#8e2f35', MATTE, 7), tube([(-.130, .876, .472), (-.180, .885, .38), (-.190, .89, .28)], .0065, '#8e2f35', MATTE, 7), slab(star(5, .024, .011, 0), .008, '#f0d9a8').rot(y=-8).move(-.084, .842, .505)))
@make
def disguise():
    g = specs(oval(.050, .048, 22), None, '#1f1f26', (0, 120, 0, 0), r=.009)
    n = blob([cap((0, .850, .510), (0, .790, .625), .024, .044), orb((.034, .778, .612), .024), orb((-.034, .778, .612), .024)], .009, .018, None, '#eeb08e', (0, 40, 0, 0))
    m = blob([c for s in (1, -1) for c in (cap((s * .012, .728, .640), (s * .070, .728, .612), .024, .019, sy=.8), cap((s * .070, .728, .612), (s * .118, .762, .570), .019, .006))], .009, .010, None, '#7a4a2a', (90, 20, 0, 0)); eb = [box(.066, .020, .018, '#7a4a2a', (90, 20, 0, 0), .4).rot(z=s * 8, y=s * 8).move(s * .080, .910, .478) for s in (1, -1)]
    return join(g, hat(join(n, m, *eb)))

# ==== round his neck ==========================================================================
def neck_at(t, r=0, y=0): return (.12 + r) * math.cos(t), .652 + y - .047 * math.sin(t), .239 + (.126 + r) * math.sin(t)
def loop(r, col, mat=MATTE, seg=8, out=0, y=0): return tube([neck_at(t, out, y) for t in np.linspace(0, tau, 34, endpoint=False)], r, col, mat, seg, True, 0)
def neck(*q): return on(join(*q), 'neck')
FR = (0, .604, .376)
@make
def scarf():
    st = lambda p, n: '#fff6e6' if math.sin(math.atan2(p[2] - .239, p[0]) * 11) > .72 else None
    def two(p):
        p.paint(st); w = p.col[:, 2] < .95; p.mat[w & (p.col[:, 0] > .99), 3] = 0; return p
    rib_ = lambda p, n: (.003 * math.cos(p[1] * 260), 1)
    a = blob([cap(neck_at(t, .012, .012 * math.sin(3 * t)), neck_at(t + .33, .012, .012 * math.sin(3 * t + 1)), .034, .034) for t in np.arange(0, tau, .32)], .0125, .02, None, WHITE_, FELTT)
    tl = []
    for dx, l, rz in ((.045, .190, 12), (.085, .150, 24)):
        t = box(.062, l, .020, WHITE_, FELTT, .35, 3).move(0, -l / 2, 0); t.paint(lambda p, n: '#fff6e6' if -l * .88 < p[1] < -l * .70 else None); t.mat[(t.col[:, 2] < .95), 3] = 0
        fr = [cyl(.0045, .026, '#fff6e6', MATTE, .2, 6).move(x, -l - .022, 0) for x in (-.024, -.012, 0, .012, .024)]; tl.append(join(t, *fr).rot(z=rz, x=-6).move(dx, .604, .402))
    return neck(two(a), ball(.036, WHITE_, FELTT, 12).move(.062, .606, .372), *tl)
@make
def neck_tie():
    t = slab([(-.016, .0), (-.036, -.150), (0, -.190), (.036, -.150), (.016, 0)], .020, WHITE_, TINT, .3); t.paint(lambda p, n: '#fff6e6' if abs(((p[1] + p[0] * .8) * 21) % 1 - .5) < .13 else None); t.mat[t.col[:, 2] < .95, 3] = 0
    return neck(loop(.012, '#fbfaf5', y=.004), slab([(-.026, .018), (-.016, -.022), (.016, -.022), (.026, .018)], .038, '#e6e6e6', TINT, .4).move(0, .604, .394), t.scale(1.15).rot(x=-9).move(0, .590, .404), *[slab([(0, .014), (s * .062, .022), (s * .040, -.026)][::-s], .012, '#fbfaf5').rot(y=s * 18).move(0, .622, .396) for s in (1, -1)])
@make
def pearls(): return neck(*[ball(.0155 + .004 * max(0, math.sin(t)), '#f6efe6', (0, 210, 0, 0), 12).move(*neck_at(t, .010, -.012 * max(0, math.sin(t)))) for t in np.linspace(0, tau, 27, endpoint=False)])
@make
def gold_chain():
    q = []
    for k in range(26):
        t = tau * k / 26; l = torus(.0165, .0052, GOLD_, SHINY, 12, 6).scale(1.25, 1, 1).rot(x=90 if k % 2 else 0).rot(y=90 - math.degrees(t)); q.append(l.move(*neck_at(t, .014, -.018 * max(0, math.sin(t)))))
    b = slab(star(20, .044, .041, 0), .014, GOLD_, SHINY, .15).move(0, .540, .408)
    bone = join(box(.034, .012, .010, '#a9741a', SHINY, .3), *[ball(.0085, '#a9741a', SHINY, 8).scale(1, 1, .6).move(x, y, 0) for x in (-.018, .018) for y in (-.006, .006)]).rot(z=30).move(0, .540, .416)
    return neck(*q, b, bone)
@make
def lei():
    cs = ['#ff7aa8', '#ffc531', '#ffffff', '#ff8f4a', '#c58bf0']; q = [loop(.010, '#5d8a4a', out=.012)]
    for k in range(20):
        t = tau * k / 20; q.append(flower(.043, cs[k % 5], '#ffe27a').rot(x=-20 - 10 * math.sin(t)).rot(y=90 - math.degrees(t)).move(*neck_at(t, .030, -.016 * max(0, math.sin(t)))))
    return neck(*q)
@make
def ruff():
    n, V = 144, []
    for k in range(n):
        t = tau * k / n; w = .020 * math.sin(t * 18)
        for r, h in ((.0, 0), (.070, w * .9), (.130, w * 1.4)): x, y, z = neck_at(t, r, .022); V.append((x, y + h, z))
    f = [q for k in range(n) for j in (0, 1) for q in ([k*3+j, k*3+j+1, (k+1)%n*3+j], [k*3+j+1, (k+1)%n*3+j+1, (k+1)%n*3+j])]
    return neck(Part(V, f, '#fbf8f0', MATTE), tube([V[k * 3 + 2] for k in range(n)], .0035, '#ffffff', MATTE, 5, True, 0), loop(.013, WHITE_, TINT, y=.006))
@make
def jingle_collar(): return neck(loop(.015, WHITE_, TINT, 10), *[ball(.022, '#f2b632', SHINY, 14).move(*neck_at(t, .016, -.020)) for t in np.linspace(.35, pi - .35, 5)], *[ball(.0055, '#5a3d10', MATTE, 6).move(*neck_at(t, .036, -.028)) for t in np.linspace(.35, pi - .35, 5)])
@make
def spiked_collar(): return neck(loop(.019, WHITE_, (0, 90, 0, 255), 10), *[lathe([(.014, 0), (.012, .006), (0, .060)], 12, '#d3d8e0', SHINY, False).rot(z=-90).rot(y=-math.degrees(t)).move(*neck_at(t, .014)) for t in np.linspace(-.6, pi + .6, 13)])
@make
def medal():
    rb = [slab([(s * .010, -.150), (s * .034, -.150), (s * .078, .010), (s * .050, .010)][::s], .010, c).rot(x=-8).move(0, .612, .392) for s, c in ((1, '#2f66c4'), (-1, '#d63a3a'))]
    d = join(cyl(.050, .014, GOLD_, SHINY, .3, 30).rot(x=90), slab(star(5, .030, .013, 0), .012, '#ffe08a', SHINY, .3).move(0, 0, .013)).rot(x=-8).move(0, .452, .424)
    return neck(loop(.011, '#2f66c4'), *rb, d)
@make
def rescue_barrel():
    b = lathe([(.0, -.075), (.038, -.075), (.050, -.035), (.053, 0), (.050, .035), (.038, .075), (0, .075)], 24, '#a5672f', MATTE); b.paint(lambda p, n: '#8a5224' if math.sin(math.atan2(p[2], p[0]) * 12) > .8 else None)
    return neck(loop(.016, '#7a2f22', LEATHER, 9), join(b, *[torus(r, .006, '#c8cdd6', SHINY, 24, 6).move(0, y, 0) for y, r in ((-.045, .049), (.045, .049))]).rot(z=90).move(0, .570, .412), slab(oval(.024, .024), .010, '#ffffff').move(0, .570, .465), box(.030, .010, .008, '#d8322f', MATTE, .2).move(0, .570, .471), box(.010, .030, .008, '#d8322f', MATTE, .2).move(0, .570, .471))
@make
def heart_locket(): return neck(*[ball(.0065, '#e9b9a0', SHINY, 8).move(*neck_at(t, .006, -.010 * max(0, math.sin(t)))) for t in np.linspace(0, tau, 52, endpoint=False)], slab(heart(.044), .022, WHITE_, (0, 210, 0, 255), .5).rot(x=-6).move(0, .556, .412))

# ==== clothes =================================================================================
def shirt(col, mat, trim=None, g=.026, vox=.0145, bump=None, **k): return shell(UP, g, lambda x, y, z: top(x, y, z, **k), col, mat, vox, trim, bump)
@make
def tshirt(): return wear(shirt(WHITE_, TINT, lambda x, y, z: CREAM if y < .372 or not collar_line(y, z, -.026) else None, back=-.17, sleeve=.355), UP, .026, (slab(heart(.036), .008, CREAM, MATTE), (.0, .69, -.03), (.0, 0, 1), .0)) if False else shirt(WHITE_, TINT, lambda x, y, z: CREAM if y < .374 or not collar_line(y, z, -.026) else None, back=-.17, sleeve=.355)
@make
def striped_top(): return shirt('#fbf8f1', MATTE, lambda x, y, z: '#2b4a8c' if math.sin(z * 150) > .25 and y > .40 or y < .345 else None, vox=.0125, sleeve=.32)
@make
def hoodie():
    c = shirt(WHITE_, TINTF, lambda x, y, z: None, g=.032, back=-.21)
    c.col[(c.v[:, 2] < -.185) | (c.v[:, 1] < .328)] *= .78
    return wear(join(c, hood()), UP, .032, (tube([(0, 0, 0), (.004, -.05, .004), (0, -.10, 0)], .0055, CREAM, MATTE, 7), (.034, .60, .60), F_, .006), (tube([(0, 0, 0), (-.004, -.045, .004), (0, -.09, 0)], .0055, CREAM, MATTE, 7), (-.034, .60, .60), F_, .006))
@make
def football_shirt():
    c = shirt(WHITE_, GLOSST, lambda x, y, z: CREAM if y < .345 or not collar_line(y, z, -.022) else None, g=.028)
    c.mat[:, 1] = 70
    one = lambda s: join(box(.022, .105, .010, CREAM, MATTE, .2), box(.055, .018, .010, CREAM, MATTE, .2).move(0, -.046, 0), box(.028, .018, .010, CREAM, MATTE, .2).rot(z=35).move(-.014, .040, 0))
    return wear(c, UP, .028, *[(one(s), (s * .5, .60, -.055), (-s, 0, 0), .003) for s in (1, -1)])
@make
def tuxedo():
    P = '#26262f'
    c = shirt(P, (0, 60, 0, 0), lambda x, y, z: '#fbfaf5' if z > .20 and abs(x) < .020 + .16 * max(0, y - .43) else None, g=.028, vox=.0125, back=-.23)
    q = [(button('#1c1c22'), (0, y, .6), F_) for y in (.50, .455, .41)] + [(slab([(0, 0), (.020, -.004), (.024, .030), (.0, .022), (-.022, .030), (-.018, -.004)], .008, '#c22d3d'), (.095, .56, .6), F_, .002), (flower(.022, '#e0364a', '#b3202f'), (.078, .545, .6), F_, .006)]
    b = [slab([(0, -.012), (s * .062, -.036), (s * .070, 0), (s * .062, .036), (0, .012)][::s], .030, '#c22d3d', MATTE, .35).move(0, .602, .392) for s in (1, -1)]
    tails = [(slab([(-.040, .06), (-.036, -.09), (0, -.12), (.036, -.09), (.040, .06)], .012, P, (0, 60, 0, 0), .2), (s * .05, .9, -.24), (0, -1, .12), .004) for s in (1, -1)]
    return join(wear(c, UP, .028, *q, *tails), neck(loop(.012, '#fbfaf5', y=.004), *b, ball(.017, '#9e2030', MATTE, 10).move(0, .602, .404)))
@make
def puffer_vest():
    c = shell(torso, .044, lambda x, y, z: -.21 < z < .37 and collar_line(y, z, .006) and y > .37, WHITE_, (0, 110, 0, 255), .0135, lambda x, y, z: '#2c2c36' if abs(x) < .008 and y < .47 or z < -.196 else None, lambda p, n: (.013 * abs(math.sin(p[2] * 38)) - .010, .72 + .28 * abs(math.sin(p[2] * 38)) ** .5))
    return c
@make
def life_jacket():
    c = shell(torso, .048, lambda x, y, z: -.18 < z < .36 and collar_line(y, z, -.02) and y > .39, '#f2701d', (0, 50, 0, 0), .014, lambda x, y, z: '#ffe35a' if -.150 < z < -.120 or .075 < z < .105 else None)
    h = tube([(-.045, 0, 0), (-.035, .045, 0), (.035, .045, 0), (.045, 0, 0)], .010, '#26262e', MATTE, 8)
    return wear(c, torso, .048, (h.rot(x=90).rot(z=90), (0, .95, -.02), D_, .0), *[(box(.05, .030, .016, '#26262e', RUBBER, .3), (s * .5, .56, z), (-s, 0, 0)) for s in (1, -1) for z in (-.135, .090)])
@make
def flower_shirt():
    c = shirt('#1f8f9c', MATTE, lambda x, y, z: '#fbe9c0' if abs(x) < .006 and z > .2 else None, sleeve=.345); q = []; r = np.random.default_rng(4)
    for k in range(34):
        s = 1 if k % 2 else -1; z = -.16 + .34 * ((k * .618) % 1); y = .47 + .20 * r.random(); p = (s * .5, y, z) if k % 5 else (s * .05, .95, z)
        q.append((flower(.034, ['#ff7f6e', '#ffd25a', '#ffffff', '#ff9ec4'][k % 4], '#ffe27a'), p, (-s, 0, 0) if k % 5 else D_, -.002, r.random() * 90))
    return wear(c, UP, .026, *q)
@make
def pyjamas():
    c = shell(ALL + shins, .026, lambda x, y, z: -.375 < z < .37 and collar_line(y, z) and y > .24, '#5b77c9', FELT, .0145, lambda x, y, z: '#e9eefc' if y < .272 or not collar_line(y, z, -.026) else None); q = []; r = np.random.default_rng(9)
    for k in range(38):
        s = 1 if k % 2 else -1; z = -.34 + .52 * ((k * .618) % 1); a = k % 4 == 0
        q.append((slab(star(5, .021, .0095, 0), .007, '#ffe27a', MATTE, .3) if k % 3 else ball(.007, '#ffffff', MATTE, 8).scale(1, 1, .5), (s * .05, .95, z) if a else (s * .5, .40 + .25 * r.random(), z), D_ if a else (-s, 0, 0), .0, r.random() * 70))
    return wear(c, ALL + shins, .026, *q)
@make
def bee_suit():
    c = shell(ALL, .034, lambda x, y, z: -.40 < z < .37 and collar_line(y, z, -.02) and y > (.40 if z > .05 else .45), '#ffc52e', (70, 15, 0, 0), .0145, lambda x, y, z: '#2a2a30' if math.sin(z * 52 + .6) > .15 else None)
    return join(c, on(lathe([(.030, 0), (.020, .03), (0, .08)], 14, '#2a2a30', (0, 90, 0, 0)).rot(x=-100).move(0, .535, -.405), 'root'))
@make
def skeleton_suit():
    c = shell(ALL + shins, .024, lambda x, y, z: -.375 < z < .37 and collar_line(y, z) and y > .24, '#24242c', (0, 25, 0, 0), .0145); B = '#f6f3e8'; q = []
    for z in np.arange(-.30, .20, .052): q.append((ball(.015, B, MATTE, 10).scale(1.3, 1, .6), (0, .95, z), D_))
    for s in (1, -1):
        for z in (-.045, .010, .065, .120): 
            q += [(cyl(.0085, .040, B, MATTE, .4, 8).move(0, -.02, 0).scale(1, 1, .7), (s * .5, y, z + .02 * math.cos((y - .40) * 11)), (-s, 0, 0)) for y in np.arange(.44, .645, .034)]
        for z0, y0, z1, y1 in ((.15, .44, .115, .29), (-.25, .47, -.185, .31)):
            for t in np.linspace(0, 1, 6): q.append((ball(.014 if t in (0, 1) else .0095, B, MATTE, 8).scale(1, 1.5, .6), (s * .5, y0 + (y1 - y0) * t, z0 + (z1 - z0) * t), (-s, 0, 0)))
    return wear(c, ALL + shins, .024, *q)
@make
def christmas_jumper():
    def t(x, y, z):
        if y < .325 or z < -.182 or not collar_line(y, z, -.026): return '#fbf6ea'
        if .010 < z < .100 and y > .40: 
            a = math.atan2(x, y - .52); u, v = (a * 4.6) % 1 - .5, (z - .055) / .045; return '#fbf6ea' if abs(u) * 2 + abs(v) < .62 or abs(abs(v) - .93) < .10 else None
        if -.115 < z < -.065 and y > .43: return '#2f8a55' if math.sin(math.atan2(x, y - .52) * 22) * .5 > (z + .09) * 28 else '#fbf6ea'
    c = shirt('#c62f33', (42, 20, 0, 0), t, g=.030, vox=.0115, bump=rib); return c
@make
def tutu():
    c = shell(torso, .024, lambda x, y, z: -.10 < z < .36 and collar_line(y, z, -.02) and y > .38, WHITE_, (0, 90, 0, 255), .0145); q = [c]
    for L, (R0, R1, z0, dz) in enumerate(((.120, .275, -.085, -.055), (.120, .255, -.105, -.10), (.120, .225, -.125, -.14))):
        n = 96; V = []
        for k in range(n):
            t = tau * k / n; w = .016 * math.sin(t * 16 + L)
            for u in (0, .5, 1): r = (R0 + (R1 - R0) * u) * (1 if math.sin(t) > -.2 else 1 - .28 * u * min(1, -math.sin(t))); V.append((r * math.cos(t) * .95, .555 + r * math.sin(t), z0 + dz * u + w * u))
        f = [g for k in range(n) for j in (0, 1) for g in ([k*3+j, k*3+j+1, (k+1)%n*3+j], [k*3+j+1, (k+1)%n*3+j+1, (k+1)%n*3+j])]
        p = Part(V, f, ['#ffffff', '#f1f1f1', '#e2e2e2'][L], (0, 30, 0, 200)); p.b[:, 0] = I['spine']; q.append(p)
    return join(*q)
@make
def dungarees():
    c = shell(torso + hinds, .030, lambda x, y, z: -.375 < z < .37 and y > (.30 if z < -.10 else .36) and (z < -.13 or y < .545 - .10 * smooth(-.13, .10, z) or z > .20 and abs(x) < .088 and y < .585 or abs(abs(x) - .064) < .021 and collar_line(y, z)), '#4a72ab', (0, 25, 0, 0), .0125, lambda x, y, z: '#6f95c8' if y < .322 or -.374 < z < -.368 else None)
    st = lambda: join(box(.070, .060, .010, '#5c84bd', MATTE, .2), *[box(.062, .003, .012, '#f0c46a', MATTE, .2).move(0, y, 0) for y in (.024, -.024)])
    return wear(c, ALL, .030, *[(button('#e6b549', .014), (s * .062, .555, .6), F_) for s in (1, -1)], *[(st(), (s * .5, .53, -.27), (-s, 0, 0)) for s in (1, -1)], (st().scale(.8), (0, .485, .6), F_))
@make
def hero_suit():
    c = shell(ALL, .025, lambda x, y, z: -.375 < z < .37 and collar_line(y, z) and y > .30, WHITE_, (0, 120, 0, 255), .0135, lambda x, y, z: '#ffd23f' if -.155 < z < -.115 and y > .42 else '#2f56b8' if y < .345 or z < -.155 else None)
    bolt = [(-.010, .050), (.030, .050), (.010, .012), (.032, .012), (-.018, -.055), (-.004, -.008), (-.030, -.008)]
    em = lambda: join(slab(oval(.052, .058, 22), .008, '#ffd23f', MATTE, .2), slab(bolt[::-1], .008, '#d6322f', MATTE, .2).scale(.8).move(0, 0, .006))
    return wear(c, ALL, .025, (em(), (0, .505, .6), F_, .001), (em(), (.0, .95, .02), D_, .001))
@make
def space_suit():
    c = shell(ALL + shins + fores, .040, lambda x, y, z: -.385 < z < .375 and collar_line(y, z, .004) and y > .17, '#f2f3f6', (0, 60, 0, 0), .0145, lambda x, y, z: '#e8622c' if .335 < y < .355 or -.105 < z < -.085 and y > .4 else '#c9ced8' if y < .195 or .19 < y < .205 else None, lambda p, n: (.004 * math.sin(p[1] * 120) if p[1] < .33 else 0, 1))
    P = ALL + shins + fores
    pack_ = join(box(.150, .180, .080, '#e3e6ec', (0, 80, 0, 0), .3), *[cyl(.026, .150, '#c3c9d4', SHINY, .3, 16).move(x, -.075, .040) for x in (-.040, .040)], box(.030, .020, .030, '#e8622c', MATTE, .3).move(0, .080, .035))
    pan = join(box(.090, .060, .024, '#c9ced8', (0, 90, 0, 0), .25), *[ball(.009, k, (0, 200, 60, 0), 8).move(x, .010, .012) for x, k in ((-.026, '#e23b3b'), (0, '#ffd23f'), (.026, '#3fae62'))], box(.056, .010, .010, '#3a4150', MATTE, .2).move(0, -.015, .010))
    return join(wear(c, P, .040, (pack_, (0, .95, -.02), D_, .02), (pan, (0, .47, .6), F_, .004), (join(slab(oval(.032, .032), .008, '#2f56b8'), slab(star(5, .018, .008, 0), .008, '#ffffff').move(0, 0, .005)), (.5, .58, .09), (-1, 0, 0))), neck(loop(.026, '#c3c9d4', SHINY, 12, .016, -.006)))
@make
def knight_armour():
    S = '#aab2be'
    c = shell(UP, .034, lambda x, y, z: -.21 < z < .37 and collar_line(y, z) and y > .29 and not (z < 0 and y < .42), S, (0, 215, 0, 0), .0125, lambda x, y, z: '#d9a441' if z < -.192 or y < .308 or not collar_line(y, z, -.020) else None, lambda p, n: (.009 * (((p[2] + .3) * 14) % 1) - .004 if p[2] < .10 else 0, .80 + .22 * (((p[2] + .3) * 14) % 1) if p[2] < .10 else 1))
    sh = lambda: join(*[ball(1, S, (0, 215, 0, 0), 16).scale(.062 - .008 * k, .050 - .005 * k, .030).move(0, -.030 * k, .004 * k) for k in range(3)], ball(.012, '#d9a441', SHINY, 8).move(0, 0, .032))
    lion = join(slab([(-.040, .045), (-.040, -.010), (0, -.058), (.040, -.010), (.040, .045)], .012, '#b3263a', MATTE, .2), slab(heart(.024), .010, '#ffd769', SHINY).move(0, .004, .008))
    return wear(c, UP, .034, *[(sh(), (s * .5, .53, .150), (-s, 0, 0), .004) for s in (1, -1)], (lion, (0, .500, .6), F_, .002))
@make
def dinosaur_suit():
    c = shell(ALL, .034, lambda x, y, z: -.385 < z < .37 and collar_line(y, z, .006) and y > .33, '#5fae5a', FELT, .0145, lambda x, y, z: '#d9ecb0' if abs(x) < .055 and y < .53 and z > .16 or abs(x) < .06 and y < .47 else None); q = []
    for k, z in enumerate(np.linspace(.13, -.33, 8)):
        h = .070 - .006 * abs(k - 3); q.append((lathe([(.034, -.012), (.020, h * .5), (0, h)], 12, '#f28b3c', FELT).scale(.42, 1, 1).rot(x=90), (0, .95, z), D_))
    r = np.random.default_rng(2)
    q += [(ball(.016 + .010 * r.random(), '#478f47', FELT, 10).scale(1, 1, .25), (s * .5, .47 + .16 * r.random(), z), (-s, 0, 0)) for s in (1, -1) for z in (-.27, -.18, -.09, .0, .09)]
    return wear(c, ALL, .034, *q)
@make
def ladybird_suit():
    c = shell(ALL, .036, lambda x, y, z: -.40 < z < .20 and y > .50, '#d8322f', (0, 160, 0, 0), .0145, lambda x, y, z: '#24242b' if abs(x) < .009 or z > .165 else None); q = []
    for s in (1, -1):
        for z, y in ((.08, .60), (-.02, .56), (-.03, .645), (-.13, .60), (-.22, .55), (-.24, .64), (-.33, .59)): q.append((ball(.027, '#24242b', (0, 160, 0, 0), 14).scale(1, 1, .16), (s * .5, y, z), (-s, 0, 0)))
    return wear(c, ALL, .036, *q)

# ==== on his back =============================================================================
def on_back(p, bone='chest'): return on(p, bone)
def strap(col='#8a5a38'): return shell(torso, .036, lambda x, y, z: abs(z - .055) < .018, col, MATTE, .0125)
@make
def angel_wings():
    q = []
    for s in (1, -1):
        w = [blob([cap((0, 0, 0), (.10, .10, -.02), .030, .026), cap((.10, .10, -.02), (.20, .13, -.05), .026, .014)], .012, .02, None, '#fdfbf5', (70, 10, 0, 0))]
        for row, (n, l0, l1, wd, c) in enumerate(((8, .15, .235, .024, '#f2f0ea'), (7, .10, .160, .024, '#ffffff'))):
            for k in range(n):
                u = k / (n - 1); a = np.array([(0, 0, 0), (.10, .10, -.02), (.20, .13, -.05)]); b = curve(a, 8); o = b[int(u * (len(b) - 1))]
                w.append(petal(l0 + (l1 - l0) * math.sin(u * pi * .8), wd, .007, c, (0, 25, 0, 0), 9).rot(z=-(168 - 95 * u)).move(o[0], o[1], o[2] - .010 + .012 * row))
        p = join(*w)
        if s < 0: p.v[:, 0] *= -1; p.n[:, 0] *= -1; p.f = p.f[:, ::-1]
        q.append(p.scale(1.4).rot(z=s * 14).rot(y=s * 50).move(s * .050, .700, .045))
    return join(strap('#f3efe4'), on_back(join(*q)))
def flat_wing(outs, s):
    w = []
    for o, d, col, mat, z in outs: w.append(slab([(s * x, y) for x, y in o][::s], d, col, mat, .2).move(0, 0, z))
    return join(*w)
@make
def butterfly_wings():
    q = []
    U = [(.0, .0), (.075, .015), (.190, .070), (.225, .150), (.190, .205), (.110, .185), (.035, .100)]; L = [(0, 0), (.02, -.050), (.085, -.120), (.150, -.105), (.165, -.040), (.090, .012)]
    sc = lambda o, k: [tuple(np.mean(o, 0) + (np.array(p) - np.mean(o, 0)) * k) for p in curve(o, 3, True)]
    for s in (1, -1):
        p = flat_wing([(sc(U, 1), .010, '#26222c', MATTE, 0), (sc(L, 1), .010, '#26222c', MATTE, -.004), (sc(U, .80), .014, WHITE_, (0, 90, 0, 255), 0), (sc(L, .76), .014, '#d8d8d8', (0, 90, 0, 255), -.004), (sc(U, .34), .018, '#fff1c4', (0, 90, 0, 0), 0), (sc(L, .30), .018, '#fff1c4', (0, 90, 0, 0), -.004)], s)
        q.append(p.scale(1.2).rot(y=s * 50).move(s * .025, .720, .030))
    return join(strap('#26222c'), on_back(join(*q)))
@make
def bee_wings():
    q = []
    for s in (1, -1):
        for l, w, a, z in ((.230, .062, 42, .02), (.165, .046, 82, -.03)):
            p = join(petal(l, w, .006, '#dff1fa', (0, 230, 0, 0), 16), *[tube([(0, .01, .006), (x * .6, l * .5, .007), (x, l * .82, .006)], .0022, '#93b3c4', MATTE, 5) for x in (-w * .5, 0, w * .5)])
            q.append(p.scale(1.35).rot(z=-s * a).rot(y=s * 42).move(s * .025, .705, z))
    return join(strap('#2a2a30'), on_back(join(*q)))
@make
def dragon_wings():
    q = []; C, M = '#7a2f8f', '#c65fd0'
    for s in (1, -1):
        r = np.array((s * .0, 0, 0)); w = np.array((s * .13, .165, -.02)); tips = [np.array(t) for t in ((s * .335, .200, -.05), (s * .315, .060, -.07), (s * .215, -.045, -.06), (s * .085, -.080, -.03))]
        q += [tube([r, (s * .05, .10, .0), w], [.020, .017, .014], C, (0, 90, 0, 0), 9)] + [tube([w, w * .5 + t * .5 + np.array((0, .018, 0)), t], [.011, .008, .003], C, (0, 90, 0, 0), 7) for t in tips]
        V, F = [], []
        for a, b in [(tips[k], tips[k + 1]) for k in range(3)] + [(tips[3], r)]:
            n = 7
            for i in range(n + 1):
                for j in range(n + 1):
                    u, t = i / n, j / n; e = a * (1 - t) + b * t; e = e + (w - e) * .24 * math.sin(pi * t); V.append(w + (e - w) * u + np.array((0, 0, -.022 * math.sin(pi * t) * u)))
            o = len(V) - (n + 1) ** 2; F += [g for i in range(n) for j in range(n) for g in ([o+i*(n+1)+j, o+(i+1)*(n+1)+j, o+i*(n+1)+j+1], [o+i*(n+1)+j+1, o+(i+1)*(n+1)+j, o+(i+1)*(n+1)+j+1])]
        q += [Part(V, F, M, (0, 70, 0, 0)), lathe([(.010, 0), (0, .040)], 9, '#f4e6c4', SHINY, False).rot(z=-s * 20).move(*w)]
    return join(strap('#5b2470'), on_back(join(*q).scale(1.2).rot(x=-10).move(0, .705, .030)))
@make
def jetpack():
    q = [box(.050, .050, .150, '#4a5160', MATTE, .3).move(0, .715, -.02)]
    for s in (1, -1):
        q += [lathe([(0, 0), (.046, .004), (.050, .03), (.050, .150), (.034, .195), (0, .215)], 24, '#e9ecf1', (0, 180, 0, 0)).paint(lambda p, n: '#d8322f' if p[1] > .150 or .040 < p[1] < .062 else None).rot(x=78).move(s * .056, .745, -.115), lathe([(.022, 0), (.040, -.034), (.036, -.034), (.018, 0)], 18, '#59606e', SHINY, False).rot(x=78).move(s * .056, .745, -.118)]
        q += [lathe([(.0, -.105), (.018, -.055), (.030, -.012), (.0, .0)], 14, '#ff9b2f', (0, 0, 230, 0)).rot(x=78).move(s * .056, .744, -.142), lathe([(.0, -.066), (.012, -.03), (.017, -.006), (.0, .0)], 12, '#fff0a8', (0, 0, 255, 0)).rot(x=78).move(s * .056, .748, -.140)]
    return join(strap('#3a404c'), on_back(join(*q), 'spine'))
@make
def turtle_shell():
    hx = lambda p, n: (lambda d, e: (.007 * smooth(.02, .22, e - d), .55 + .5 * smooth(.02, .22, e - d)))(*worley(p, .085, .05))
    d = blob([orb((0, .640, -.085), .190, sx=.84, sy=.62)], .0125, .02, hx, '#4f9a5a', (0, 90, 0, 0)); keep_above(d, .612)
    rim = tube([(.162 * math.cos(t), .616, -.085 + .194 * math.sin(t)) for t in np.linspace(0, tau, 40, endpoint=False)], .017, '#e6cf8a', (0, 60, 0, 0), 9, True, 0)
    return join(strap('#e6cf8a'), on_back(join(d, rim), 'spine'))
@make
def balloons():
    q = []
    for x, y, z, c in ((-.075, 1.02, -.10, '#e8453f'), (.080, 1.05, -.13, '#3a8fd8'), (.0, 1.12, -.05, '#ffcf33')):
        q += [ball(.068, c, (0, 210, 0, 0), 22).scale(1, 1.14, 1).move(x, y, z), lathe([(.011, -.010), (.004, 0), (0, .004)], 8, c, (0, 150, 0, 0), False).move(x, y - .080, z), tube([(x, y - .085, z), (x * .5, .86, -.06), (0, .69, -.03)], .0026, '#f3f0e8', MATTE, 5)]
    return join(strap('#e8453f'), on_back(join(*q), 'spine'))
@make
def teddy_rider():
    B, T = '#b07a45', '#e8c79a'; o = lambda x, y, z, r, c=B, **k: orb((x, y, z), r, **k)
    t = blob([o(0, .775, -.02, .052, sy=1.1), o(0, .860, -.005, .046)] + [o(s * .034, .898, -.010, .016) for s in (1, -1)] + [cap((s * .040, .800, -.010), (s * .040, .770, .060), .017, .015) for s in (1, -1)] + [cap((s * .045, .745, -.005), (s * .100, .690, .035), .022, .020) for s in (1, -1)], .0095, .014, None, B, (80, 15, 0, 0))
    f = [ball(.020, T, MATTE, 12).scale(1, .8, .8).move(0, .848, .036), ball(.007, '#2a1d14', SHINY, 8).move(0, .855, .052)] + [ball(.0062, '#1c1c22', SHINY, 8).move(s * .017, .870, .035) for s in (1, -1)]
    sd = blob([cap((-.060, .690, -.02), (.060, .690, -.02), .040, .040, sy=.55), cap((0, .702, .050), (0, .720, .060), .026, .018), cap((-.03, .705, -.085), (.03, .705, -.085), .022, .022)], .012, .025, None, '#7a4526', LEATHER)
    hatp = join(lathe([(.056, 0), (.058, .003), (.032, .003), (.027, .030), (0, .032)], 20, '#8a5a30', LEATHER)).rot(x=-6).move(0, .896, -.005)
    rn = [tube([(s * .040, .772, .066), (s * .07, .74, .14), (s * .11, .69, .20)], .004, '#4a2c1a', MATTE, 6) for s in (1, -1)]
    return join(strap('#4a2c1a'), on_back(join(t, *f, sd, hatp, *rn).move(0, -.69, .02).scale(1.3).move(0, .69, -.02), 'spine'))
@make
def guitar():
    b = blob([orb((0, 0, 0), .080, sy=1), orb((0, .105, 0), .062)], .0105, .030, None, '#d07a2c', (0, 170, 0, 0)); b.v[:, 2] = np.clip(b.v[:, 2] * .8, -.024, .024); b.n = normals(b.v, b.f)
    q = [b, slab(oval(.024, .024), .006, '#2a1a10').move(0, .055, .025), box(.024, .200, .014, '#5a3218', MATTE, .2).move(0, .235, .022), box(.040, .056, .014, '#3a2010', MATTE, .3).move(0, .355, .018), box(.056, .012, .012, '#3a2010', MATTE, .3).move(0, -.030, .027)]
    q += [tube([(x, -.030, .034), (x, .345, .032)], .0013, '#f4f0e4', SHINY, 4, smooth=0) for x in (-.008, -.003, .003, .008)] + [ball(.006, '#e6e2d8', SHINY, 8).move(s * .024, y, .018) for s in (1, -1) for y in (.340, .368)]
    return join(strap('#b3263a'), on_back(join(*q).scale(1.12).rot(x=-66).rot(y=28).move(.0, .735, .055), 'spine'))

# ==== on his paws =============================================================================
FEET = [(s * .1, z, I[f]) for s, L in SIDES for z, f in ((.14, 'F' + L + '3'), (-.27, 'B' + L + '4'))]
def four(fn):
    out = []
    for x, z, b in FEET:
        p = fn(1 if x > 0 else -1); p.b[:] = 0; p.b[:, 0] = b; p.w[:] = 0; p.w[:, 0] = 1; out.append(p.move(x, 0, z))
    return join(*out)
def boot(h, col, mat, g=.0, sole=None, toe=None, vox=.0125, bump=None, topc=None):
    """local: ankle at the origin, toes towards +z"""
    p = blob([cap((0, .052, .0), (0, .046, .050), .054 + g, .054 + g, sx=1.05, sy=.92, k=.02), orb((0, .036, .072), .045 + g, sx=1.14, sy=.9, k=.02), cap((0, .06, 0), (0, h, -.002), .050 + g, .050 + g, k=.02)], vox, .02, bump, col, mat)
    p.v[:, 1] = np.clip(p.v[:, 1], .010, h); q = [p]
    if topc: p.paint(lambda v, n: topc if v[1] > h - .020 else None); p.mat[p.v[:, 1] > h - .020, 3] = 0
    if toe: p.paint(lambda v, n: toe if v[2] > .078 else None); p.mat[p.v[:, 2] > .078, 3] = 0
    if sole: s = slab([(a * 1.0, b) for a, b in [(-.050, -.050), (.050, -.050), (.062, .02), (.058, .092), (.030, .124), (-.030, .124), (-.058, .092), (-.062, .02)][::1]], .022, sole, RUBBER, .12).rot(x=90).move(0, .011, 0); q.append(s)
    return join(*q)
@make
def socks():
    p = four(lambda s: boot(.150, WHITE_, FELTT, -.002)); y = p.v[:, 1]; w = (abs(y - .128) < .008) | (abs(y - .100) < .008) | (p.mat[:, 3] < 0); p.col[w] = hexc(CREAM); p.mat[w, 3] = 0; return p
@make
def sneakers():
    def f(s):
        q = [boot(.090, WHITE_, TINT, .002, '#fbfaf5', '#fbfaf5')] + [tube([(-.024, .092 - k * .011, .044 + k * .013), (0, .100 - k * .011, .049 + k * .013), (.024, .092 - k * .011, .044 + k * .013)], .0042, '#ffffff', MATTE, 6) for k in range(3)]
        return join(*q, slab(star(5, .017, .008, 0), .006, '#ffffff').rot(y=90 * s).move(s * .058, .056, .010))
    return four(f)
@make
def rain_boots(): return four(lambda s: join(boot(.158, WHITE_, (0, 210, 0, 255), .004, '#e9e4d6', topc='#e9e4d6')))
@make
def bunny_slippers():
    def f(s):
        q = [boot(.078, '#f6b9c8', (90, 15, 0, 0), .006, '#e59bb0')]
        for t in (1, -1): q += [petal(.080, .015, .010, '#f6b9c8', (60, 15, 0, 0)).rot(x=-38, z=-t * 16).move(t * .020, .088, .060), petal(.058, .008, .008, '#ffffff', MATTE).rot(x=-38, z=-t * 16).move(t * .021, .094, .068), ball(.0065, '#2a2026', SHINY, 8).move(t * .022, .066, .118)]
        return join(*q, ball(.008, '#d8527a', MATTE, 8).move(0, .052, .130))
    return four(f)
@make
def cowboy_boots():
    def f(s):
        b = boot(.165, '#a3592c', LEATHER, .002, '#4a2a18', '#7d3f1e', topc='#e8c07a')
        return join(b, box(.056, .024, .044, '#4a2a18', MATTE, .2).move(0, .010, -.030), slab(star(5, .020, .009, 0), .006, '#e8c07a').rot(y=90 * s).move(s * .054, .110, .0), ball(.010, '#e2c15a', SHINY, 8).move(0, .060, -.060), slab(star(6, .017, .007, 0), .004, '#e2c15a', SHINY).rot(y=90).move(0, .060, -.074))
    return four(f)
@make
def moon_boots(): return four(lambda s: join(boot(.150, '#e6e9ef', (0, 130, 0, 0), .010, '#59606e', bump=lambda p, n: (.006 * math.cos(p[1] * 150), .93 + .07 * math.cos(p[1] * 150))), box(.050, .014, .012, '#e8622c', MATTE, .3).move(0, .100, .058)))
@make
def roller_skates():
    def f(s):
        b = boot(.120, WHITE_, (0, 170, 0, 255), .0, '#fbfaf5', topc='#fbfaf5').move(0, .030, 0)
        w = [cyl(.021, .022, c, RUBBER, .25, 16).rot(z=90).move(x + .011, .021, z) for x in (-.040, .040) for z, c in ((-.022, '#ffcf33'), (.072, '#ffcf33'))]
        return join(b, *w, box(.040, .016, .120, '#8c929c', SHINY, .2).move(0, .030, .025), cyl(.016, .020, '#e8453f', RUBBER, .3, 12).rot(x=60).move(0, .032, .128))
    return four(f)

# ==== on his tail =============================================================================
T0, T1 = np.array(BONES[I['tail2']][2]), np.array(BONES[I['tail3']][2])
def tail(p, t=.75):
    d = (T1 - T0) / np.linalg.norm(T1 - T0); a = -math.degrees(math.atan2(-d[2], d[1])); return on(p.rot(x=a).move(*(T0 + (T1 - T0) * t)), 'tail2')
@make
def tail_bow():
    q = [slab([(0, -.012), (s * .070, -.045), (s * .082, 0), (s * .070, .045), (0, .012)][::s], .034, WHITE_, TINT, .4).move(0, 0, -.066) for s in (1, -1)] + [slab([(0, 0), (s * .014, -.090), (s * .036, -.074), (s * .054, -.084), (s * .022, 0)][::s], .012, '#e2e2e2', TINT).move(0, 0, -.068) for s in (1, -1)]
    return tail(join(*q, ball(.020, '#dddddd', TINT, 10).move(0, 0, -.076), torus(.054, .013, WHITE_, TINT, 20, 7)))
@make
def tail_bells(): return tail(join(torus(.056, .012, '#c62f33', MATTE, 20, 7), *[ball(.021, GOLD_, SHINY, 12).move(x, -.016, z) for x, y, z in ring(.068, 5)], *[ball(.005, '#5a3d10', MATTE, 6).move(x, -.032, z) for x, y, z in ring(.075, 5)]))
@make
def tail_lights():
    cs = ['#ff4a3d', '#ffd23f', '#4fd06b', '#4aa8ff', '#ff7ad0']; R = lambda t: .062 + .004 * math.sin(3 * t); P = lambda t: (R(t) * math.cos(t), -.050 + t * .0075, R(t) * math.sin(t))
    return tail(join(tube([P(t) for t in np.linspace(0, 14, 50)], .0045, '#2f6b41', MATTE, 6, smooth=0), *[petal(.034, .013, .013, cs[k % 5], (0, 200, 220, 0), 8).rot(z=-90).rot(y=-math.degrees(t)).move(*P(t)) for k, t in enumerate(np.linspace(.3, 13.8, 13))]), .55)

if __name__ == '__main__':
    import time
    only = [n for n in os.environ.get('ONLY', '').split(',') if n]; out = []; t0 = time.time(); part = int(os.environ.get('PART', 0))
    for k, (n, f) in enumerate(MAKE.items()):
        if part and k % 4 != part - 1: continue
        if only and n not in only: continue
        try: p = headfit(f())
        except Exception as e:
            import traceback; print('BROKEN', n, traceback.format_exc()[-300:]); continue
        p.n = np.nan_to_num(p.n); out.append((n, p))
        if len(p.v) > 9000: print('big', n, len(p.v))
    print(len(out), 'outfits,', sum(len(p.v) for _, p in out), 'vertices', round(time.time() - t0), 's')
    write_pack(os.path.join(HERE, 'out' if only or part else '../assets', f'wear{part or ""}.pack'), out)
