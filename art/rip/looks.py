from make import *


def lens(rng, L, h, n=90, wob=.12, lean=0.):
    """a slash: pointed at both ends. -> top edge, bottom edge, left to right"""
    s = np.linspace(0, 1, n); x = (s - .5) * L; p = np.sin(np.pi * s) ** .72
    mid = .035 * np.sin(s * 5 + 1) + lean * (s - .5)
    return np.stack([x, mid + h * p * (1 + wob * noise1(rng, n, 5))], 1), np.stack([x, mid - h * p * (1 + wob * noise1(rng, n, 5))], 1)


def lips(m, rng, e, other, cuts, reach, lk, deep=.28, teeth=5, **kw):
    """cloth along one edge of a slash, in a few pieces, torn off towards the `other` edge"""
    n = len(e)
    for a, b, r in zip(cuts[:-1], cuts[1:], reach):
        i = np.linspace(a * (n - 1), b * (n - 1), 46); q = np.stack([np.interp(i, np.arange(n), e[:, j]) for j in (0, 1)], 1); s = np.linspace(0, 1, len(q))
        peak = rng.uniform(.35, .65); tri = np.where(s < peak, s / peak, (1 - s) / (1 - peak)) ** .7
        tg = np.gradient(q, axis=0); nrm = np.stack([-tg[:, 1], tg[:, 0]], 1); nrm /= np.linalg.norm(nrm, axis=1, keepdims=True) + 1e-9
        nrm *= np.sign(((other.mean(0) - q.mean(0)) * nrm.mean(0)).sum() + 1e-9); D = nrm.mean(0) * .75 + nrm * .25
        flap(m, rng, q, D, r * tri * jag(rng, len(q), teeth, deep) + .002, lk, **kw)


def fill(pic, rng, poly, n, size, dark=.46):
    """stuffing down inside, in the shade, cut off by the edge of the hole"""
    m = pic.mask(poly, 1.0); lo, hi = poly.min(0), poly.max(0); q = rng.uniform(lo, hi, (n * 8, 2)); q = q[inside(q, poly)][:n]
    for u, v in q[np.argsort(-q[:, 1])]: pic.fluff(int(rng.integers(0, 5)), (u, v, -.02), size * rng.uniform(.8, 1.2), rng.uniform(-90, 90), dark * rng.uniform(.85, 1.1), .92, .25, 1.0, m)


def heap(pic, items, shadow=.29):
    for i, q, s, r, t, c in items: pic.fluff(i, q, s, r, t, 1, shadow, c)


def strays(pic, rng, poly, n, w=.05, size=(.16, .28)):
    """thin wisps caught on the lips and hanging out"""
    c = poly.mean(0)
    for i in rng.choice(len(poly), n, replace=False):
        q = c + (poly[i] - c) * rng.uniform(.92, 1.12); pic.fluff(int(rng.integers(6, 10)), (*q, w), rng.uniform(*size), rng.uniform(-80, 80), 1.0, .95, .18)


def packed(**m): pack(os.path.join(TMP, 'rip.pack'), m); print({k: v.tris() for k, v in m.items()})


def A(bg=None, at=(735, 520)):
    """one long claw slash, slate twill"""
    rng = np.random.default_rng(5); lk = LOOKS['slate']; pic = Pic(at, bg=bg); K = lk['kind']
    top, bot = lens(rng, 1.75, .235, lean=.18); poly = np.concatenate([top, bot[::-1]]); bk, fr = Mesh(), Mesh()
    kw = dict(turn=2.7, roll=.42, soft=.055)
    lips(bk, rng, top, bot, [.02, .24, .50, .74, .98], [.24, .36, .40, .24], lk, **kw); lips(fr, rng, bot, top, [.02, .20, .46, .72, .98], [.20, .34, .40, .26], lk, **kw)
    packed(bk=bk, fr=fr); pic.pucker([poly], seed=2); f = pic.mesh('fr', K, .55, only=True); pic.mesh('bk', K, .55, only=True); pic.hole(poly); pic.mesh('bk', K, 0)
    fill(pic, rng, poly * [.93, .9], 15, .32); heap(pic, mound(rng, poly * [.88, .70] - [0, .035], 24, .19, .35, edge=.07)); pic.cast(f[..., 3], .3, .6); pic.put(f)
    heap(pic, [(1, (-.26, -.17, .10), .27, 12, .98, 0), (3, (.27, -.13, .13), .30, -20, 1, 0)]); strays(pic, rng, poly * [.9, 1], 9)
    loose(pic, rng, [(-.42, -.50), (.12, -.62), (.76, -.42), (1.04, .06)]); levi(pic, -1.06, .02, .78, .6)
    flying(pic, rng, [(-.30, .34, .34), (.12, .46, .40), (.48, .34, .46), (.86, .34, .26)]); return pic


def star(rng, rx, ry, n, reach, lk, up, dn, shut=None, **kw):
    """a hole torn into points: n triangles of cloth thrown back round it"""
    k = 360; a = np.linspace(0, 2 * np.pi, k, endpoint=False); g = gaussian_filter1d(rng.normal(size=k), 14, mode='wrap'); g /= g.std(); r = 1 + .06 * g
    poly = np.stack([rx * r * np.cos(a), ry * r * np.sin(a)], 1); cut = np.sort((np.arange(n) + rng.uniform(-.34, .34, n)) / n * k + 8)
    full = poly.copy(); g = np.ones(k) if shut is None else shut(poly[:, 0]); poly[:, 1] *= g
    for j in range(n):
        i = np.linspace(cut[j] + 1, (cut[(j + 1) % n] + (k if j == n - 1 else 0)) - 1, 50); q = np.stack([np.interp(i % k, np.arange(k + 1), np.append(poly[:, c], poly[0, c])) for c in (0, 1)], 1)
        s = np.linspace(0, 1, 50); peak = rng.uniform(.4, .6); tri = np.where(s < peak, s / peak, (1 - s) / (1 - peak)) ** .85; mid = q.mean(0); gj = g[int(i.mean()) % k]; up_side = full[int(i.mean()) % k, 1] > .02; D = -mid / np.linalg.norm(mid) * np.ones((50, 1)) * .8 - q / np.linalg.norm(q, axis=1, keepdims=True) * .2
        ln = reach * rng.uniform(.80, 1.2) * gj
        if gj > .12: flap(up if up_side else dn, rng, q, D, ln * tri * jag(rng, 50, 6, .30) + .002, lk, **kw)
    return poly


def stitches(m, rng, line, col, x1, wide=.055, gap=.075):
    """one thread, over and under, pulling the edges of the seam together"""
    x = np.arange(line[0, 0] + .03, x1, gap)
    for i, a in enumerate(x):
        y = np.interp([a, a + gap * .55], line[:, 0], line[:, 1]); w = wide * rng.uniform(.85, 1.15); t = np.linspace(0, 1, 9)
        tube(m, np.stack([a + gap * .55 * t, y[0] + w - 2 * w * t, .004 + .020 * np.sin(np.pi * t)], 1), .0062, col, gloss=70)


THREAD = hexc('#c8473f')
def B(bg=None, at=(760, 500), stage=3, w=W, h=H, ppu=PPU):
    """a round hole with petals of linen thrown back, and a mound. stage: where it is in its life, 1-5"""
    rng = np.random.default_rng(11); lk = LOOKS['linen']; pic = Pic(at, w, h, ppu, bg=bg); K = lk['kind']; bk, fr = Mesh(), Mesh(); dog = lambda *a: levi(pic, *a)
    if stage == 1:
        P = []
        for off, sl, L, hh in ((-.22, -.05, .50, .020), (0, .02, .66, .034), (.21, .03, .50, .022)):
            a = np.radians(62); R = np.array([[np.cos(a), np.sin(a)], [-np.sin(a), np.cos(a)]]); t, b = lens(rng, L, hh); t, b = t @ R + [off, sl], b @ R + [off, sl]; P.append(np.concatenate([t, b[::-1]]))
            lips(bk, rng, t, b, [.10, .5, .9], [.05, .06], lk, turn=2.2, roll=.3, soft=.02); lips(fr, rng, b, t, [.12, .55, .9], [.05, .05], lk, turn=2.2, roll=.3, soft=.02)
        packed(bk=bk, fr=fr); pic.pucker(P, .8, seed=6); [pic.hole(p) for p in P]; pic.mesh('bk', K, .4); pic.mesh('fr', K, .4)
        for u, v, z in ((.02, .10, .13), (-.05, -.10, .11), (.24, .05, .09)): pic.fluff(int(rng.integers(6, 10)), (u, v, .03), z * 1.6, rng.uniform(40, 80), 1, 1, .3)
        dog(-.80, .16, .95, .6, (.62, .42, 0)); flying(pic, rng, [(.10, .34, .2)], (.12, .16)); return pic
    if stage == 5:
        x = np.linspace(-.56, .56, 80); ln = np.stack([x, .016 * np.sin(x * 7)], 1); p = np.concatenate([ln + [0, .006], ln[::-1] - [0, .006]]); a0 = pic.im.copy(); stitches(fr, rng, ln, THREAD, .52, .040); packed(fr=fr); pic.pucker([p], .8, seed=6, reach=.16); pic.over(hexc('#20242c'), pic.mask(p, .6) * .7); pic.mesh('fr', 16, .35)
        pic.im = a0 * .42 + pic.im * .58; levi(pic, -.98, .06, .62, -1); return pic
    grow, tall, reach, n = {2: (.74, .62, .36, .17), 3: (1, 1, .54, .30), 4: (1, 1, .54, .24)}[stage]; zipx = .02
    shut = (lambda x: sm((x - zipx + .03) / .46) * .92 + .010) if stage == 4 else None
    kw = dict(turn=2.6, roll=.75, soft=.07, wob=.45) if stage != 2 else dict(turn=1.9, roll=.5, soft=.06, wob=.5)
    poly = star(rng, .60 * grow, .42 * tall, 8, reach, lk, bk, fr, shut, **kw); op = poly
    if stage == 4: op = poly[poly[:, 0] > zipx + .05]
    packed(bk=bk, fr=fr); pic.pucker([poly], seed=4); f = pic.mesh('fr', K, .55, only=True); pic.mesh('bk', K, .55, only=True); pic.hole(poly); pic.mesh('bk', K, 0); c = op.mean(0) * (stage == 4)
    fill(pic, rng, op, {2: 12, 3: 18, 4: 8}[stage], .36 * (grow if stage != 4 else .7)); heap(pic, mound(rng, (op - c) * [.80, .74] + c - [0, .03], {2: 18, 3: 34, 4: 12}[stage], n, {2: .32, 3: .40, 4: .27}[stage], edge=.07)); pic.cast(f[..., 3], .3, .6); pic.put(f)
    if stage == 3:
        heap(pic, [(0, (-.20, -.34, .14), .34, 12, .99, 0), (2, (.24, -.30, .16), .30, -20, 1, 0)]); strays(pic, rng, poly, 8)
        loose(pic, rng, [(-.60, -.66), (.30, -.78), (.98, -.40)]); dog(-1.05, .10, .78, .6); flying(pic, rng, [(-.20, .55, .5), (.30, .62, .52), (.76, .40, .46)])
    if stage == 2:
        heap(pic, [(0, (-.10, -.18, .14), .28, 12, .99, 0)]); strays(pic, rng, poly, 6); dog(-.88, .12, .92, 2.2, (.62, .42, 0))
        loose(pic, rng, [(.10, -.62), (.66, -.36)]); flying(pic, rng, [(-.10, .40, .42), (.16, .54, .5), (.42, .42, .46), (.64, .26, .36), (.02, .30, .7), (.34, .30, .2)])
    if stage == 4:
        q = poly[poly[:, 0] < zipx + .04]; ln = np.stack([np.linspace(q[:, 0].min(), zipx + .10, 60), np.zeros(60)], 1); s = Mesh(); stitches(s, rng, ln, THREAD, zipx + .06)
        e = np.array([zipx + .06, -.05, .01]); t = np.linspace(0, 1, 16)[:, None]; tip = np.array([zipx - .20, -.34, .16])
        tube(s, e * (1 - t) + tip * t + np.array([.05, -.10, .08]) * np.sin(np.pi * t), .0055, THREAD, gloss=70); nd = np.array([-.20, .07, .05]); tube(s, tip + nd * np.linspace(0, 1, 6)[:, None], np.array([.011, .011, .010, .008, .005, .001]), hexc('#c3cad4'), gloss=240)
        packed(s=s); pic.mesh('s', 16, .45); strays(pic, rng, op, 3); loose(pic, rng, [(.30, -.62)]); levi(pic, -.98, .06, .62, -1)
    return pic


def C(bg=None, at=(720, 520)):
    """the screen as a shiny skin peeled back off foam"""
    rng = np.random.default_rng(8); lk = LOOKS['vinyl']; pic = Pic(at, bg=bg); K = lk['kind']; bk, fr = Mesh(), Mesh()
    x = np.array([[-.78, -.10], [-.52, .12], [-.20, .24], [.16, .36], [.50, .34], [.72, .12], [.60, -.12], [.34, -.30], [.0, -.34], [-.34, -.30], [-.60, -.24]]); q = np.concatenate([np.linspace(x[i], x[(i + 1) % len(x)], 30, endpoint=False) for i in range(len(x))])
    poly = np.stack([gaussian_filter1d(q[:, j], 5, mode='wrap') for j in (0, 1)], 1) + rng.normal(size=q.shape) * .0015
    def piece(m, a, b, D, prof, **kw):
        i = np.linspace(a, b, 60); e = np.stack([np.interp(i % len(poly), np.arange(len(poly) + 1), np.append(poly[:, c], poly[0, c])) for c in (0, 1)], 1); flap(m, rng, e, np.ones((60, 1)) * np.array(D, float), prof(np.linspace(0, 1, 60)) + .002, lk, **kw)
    ph = lambda s: .92 * np.clip(np.sin(np.pi * s), 0, 1) ** .42 * (1 + .05 * np.sin(s * 19) + .03 * np.sin(s * 43))
    piece(bk, 66, 168, (-.45, -.85), ph, turn=2.3, roll=1.75, soft=.10, wob=.12, thick=.016, nt=44)
    for a, b, D, l in ((30, 62, (.4, -.9), .17), (172, 200, (-.9, 0), .20)): piece(bk, a, b, D, lambda s: l * (1 - abs(2 * s - 1)) ** .8, turn=2.3, roll=.3, soft=.05, thick=.016)
    for a, b, D, l in ((204, 236, (-.5, .8), .26), (238, 268, (0, 1), .19), (270, 312, (.3, .9), .28)): piece(fr, a, b, D, lambda s: l * (1 - abs(2 * s - 1)) ** .8, turn=2.4, roll=.3, soft=.05, thick=.016)
    packed(bk=bk, fr=fr); pic.pucker([poly], .8, seed=4); f = pic.mesh('fr', K, .55, only=True); b = pic.mesh('bk', K, .6, only=True)
    m = pic.mask(poly); c = poly.mean(0); inn = pic.mask((poly - c) * [.86, .80] + c - [0, .035]); n = np.random.default_rng(1).normal(size=m.shape); por = gaussian_filter(n, 1.6); por /= por.std(); po2 = gaussian_filter(n[::-1], 3.2); po2 /= po2.std()
    pic.over(hexc('#e3d7b6') * (.90 + .05 * por - .16 * (po2 > 1.25))[..., None], m); pic.over(np.array([.25, .17, .06]), m * np.clip(gaussian_filter(1 - m, 7) * .9 + gaussian_filter(inn, 5) * .35, 0, .6)); pic.over(hexc('#15120f'), gaussian_filter(inn, 1.2))
    fill(pic, rng, (poly - c) * [.84, .76] + c, 14, .34); heap(pic, mound(rng, (poly - c) * [.80, .72] + c, 28, .28, .38, edge=.05)); pic.cast(b[..., 3], .3, .6); pic.put(b); pic.cast(f[..., 3], .3, .6); pic.put(f)
    heap(pic, [(0, (-.22, -.28, .10), .28, 12, .99, 0)]); strays(pic, rng, poly * [.8, .9], 5)
    loose(pic, rng, [(-.50, -.52), (.20, -.62), (.86, -.34)]); levi(pic, -1.10, .08, .78, .6)
    flying(pic, rng, [(-.36, .42, .40), (-.02, .56, .52)]); return pic


def D(bg=None, at=(760, 510)):
    """three claw marks run together, mustard felt, stuffing everywhere"""
    rng = np.random.default_rng(21); lk = LOOKS['felt']; pic = Pic(at, bg=bg); K = lk['kind']; a = np.radians(58); R = np.array([[np.cos(a), np.sin(a)], [-np.sin(a), np.cos(a)]]); bk, fr = Mesh(), Mesh(); P = []
    for off, sl, L, h in ((-.50, -.06, 1.08, .125), (0, 0, 1.40, .185), (.50, .04, 1.12, .13)):
        t, b = lens(rng, L, h); t, b = t @ R + [off, sl], b @ R + [off, sl]; P.append(np.concatenate([t, b[::-1]])); k = 1.45 * h
        lips(bk, rng, t, b, [.04, .36, .68, .96], [k * 1.1, k * 1.5, k], lk, turn=2.6, roll=.4, soft=.04); lips(fr, rng, b, t, [.04, .33, .64, .96], [k, k * 1.5, k * 1.1], lk, turn=2.6, roll=.4, soft=.04)
    packed(bk=bk, fr=fr); pic.pucker(P, seed=6); f = pic.mesh('fr', K, .5, only=True); pic.mesh('bk', K, .5, only=True); [pic.hole(p) for p in P]; pic.mesh('bk', K, 0)
    [(fill(pic, rng, p, n * 2 // 3, z), heap(pic, mound(rng, (p - p.mean(0)) * [.90, .84] + p.mean(0), n, .10, z, edge=.03))) for p, n, z in zip(P, (19, 30, 19), (.23, .31, .23))]; pic.cast(f[..., 3], .3, .6); pic.put(f)
    heap(pic, [(3, (-.16, -.16, .12), .30, 12, .99, 0), (2, (.22, .20, .14), .30, -20, 1, 0)]); [strays(pic, rng, p, 3) for p in P]
    loose(pic, rng, [(-.62, -.62), (-.05, -.74), (.42, -.56), (.86, -.30), (.98, .12), (.22, -.60)]); levi(pic, -1.10, .16, .78, .6)
    flying(pic, rng, [(-.2, .52, .5), (.16, .60, .56), (.60, .52, .4), (.92, .46, .36), (-.02, .4, .34)]); return pic


if __name__ == '__main__':
    if 'life' in sys.argv:
        w, h, g = 620, 640, 14; cap = ['1  first claw marks', '2  tearing, fluff popping', '3  torn wide open', '4  you click: it stitches shut', '5  healed, the seam fades']
        o = Image.new('RGB', (w * 5 + g * 6, h + 84 + g), '#f4f3ef'); d = ImageDraw.Draw(o); bg = desktop(W, H); pick = [int(c) for c in os.environ.get('STAGES', '12345')]
        for i in range(5):
            if i + 1 in pick: B(np.asarray(Image.fromarray((bg * 255).astype('u1')).crop((330, 98, 1010, 800)).resize((w, h), Image.LANCZOS)) / 255., (375, 385), i + 1, w, h, 268).save(os.path.join(TMP, f'life_{i + 1}.png'))
            o.paste(Image.open(os.path.join(TMP, f'life_{i + 1}.png')), (g + i * (w + g), g)); d.text((g + i * (w + g) + 8, h + g + 14), cap[i], fill='#22262c', font=FONT(38, True))
        o.save(os.path.join(HERE, 'life.png'))
    for n in [a for a in sys.argv[1:] if len(a) == 1]: globals()[n]().save(f'look_{n}.png')
    if 'all' in sys.argv:
        o = Image.new('RGB', (1840, 1390), '#f4f3ef'); d = ImageDraw.Draw(o)
        for i, (n, t) in enumerate((('A', 'long claw slash'), ('B', 'round hole, cloth petals'), ('C', 'shiny skin peeled off foam'), ('D', 'three claw gashes'))):
            x, y = 14 + i % 2 * 913, 14 + i // 2 * 690; o.paste(Image.open(os.path.join(HERE, f'look_{n}.png')).resize((899, 599), Image.LANCZOS), (x, y)); d.text((x + 6, y + 600), f'{n}  {t}', fill='#22262c', font=FONT(50, True))
        o.save(os.path.join(HERE, 'all.png'))
