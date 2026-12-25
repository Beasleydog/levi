"""Example looks for the rip Levi digs in the screen. python art/rip/looks.py [A B C D] [all] [life]
First: cargo build --release in tool/ with CARGO_TARGET_DIR=$RIP_TMP/t
Cloth and Levi go through the app's own renderer (tool/), stuffing is the baked pictures from fluff.py.
Tear space: u right, v up the screen, w out at you; 1 = Levi's height."""
import os, struct, subprocess, sys, tempfile
import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy.ndimage import gaussian_filter, distance_transform_edt, gaussian_filter1d, shift
from fluff import sheet
HERE = os.path.dirname(os.path.abspath(__file__)); TMP = os.environ['RIP_TMP']; EXE = os.path.join(TMP, 't/release/riplook.exe')
W, H, PPU = 1200, 800, 400
SP, CP, TILT = np.sin(.5), np.cos(.5), .52
hexc = lambda h: np.array([int(h[i:i + 2], 16) / 255 for i in (1, 3, 5)])
sm = lambda x: np.clip(x, 0, 1) ** 2 * (3 - 2 * np.clip(x, 0, 1))


# ---- cloth ------------------------------------------------------------------------------------
class Mesh:
    def __init__(s): s.p, s.n, s.c, s.g, s.uv, s.f, s.k = [], [], [], [], [], [], 0
    def add(s, p, f, c, gloss, uv=None, n=None):
        p = np.asarray(p, float); f = np.asarray(f, int)
        if n is None:
            n = np.zeros_like(p); fn = np.cross(p[f[:, 1]] - p[f[:, 0]], p[f[:, 2]] - p[f[:, 0]])
            for k in range(3): np.add.at(n, f[:, k], fn)
        n = n / (np.linalg.norm(n, axis=1, keepdims=True) + 1e-12)
        s.p.append(p); s.n.append(n); s.c.append(np.broadcast_to(c, p.shape)); s.g.append(np.broadcast_to(gloss, len(p)))
        s.uv.append(np.zeros((len(p), 2)) if uv is None else uv); s.f.append(f + s.k); s.k += len(p)
    def tris(s): return sum(map(len, s.f))


def pack(path, meshes):
    with open(path, 'wb') as o:
        o.write(b'LEVI' + struct.pack('<I', len(meshes)))
        for name, m in meshes.items():
            p, n, c, g, uv, f = (np.concatenate(x) for x in (m.p, m.n, m.c, m.g, m.uv, m.f)); N = len(p); assert N < 65536, (name, N)
            r = np.zeros(N, [('p', '<f4', 3), ('n', 'i1', 4), ('c', 'u1', 4), ('m', 'u1', 4), ('b', '<u2', 2), ('w', 'u1', 4)])
            r['p'] = np.stack([p[:, 0], p[:, 2], -p[:, 1]], 1); r['n'][:, :3] = np.round(np.stack([n[:, 0], n[:, 2], -n[:, 1]], 1) * 127)
            r['c'][:, :3] = np.clip(c * 255, 0, 255); r['c'][:, 3] = 85; r['m'][:, 1] = np.clip(g, 0, 255); r['b'] = np.clip((uv + 4) * 4096, 0, 65535); r['w'][:, 0] = 255
            nm = name.encode(); o.write(struct.pack('<H', len(nm)) + nm + struct.pack('<II', N, len(f) * 3) + r.tobytes() + f.astype('<u2').tobytes())


def noise1(rng, n, k):
    """smooth wobble, about -1..1, k bumps along it"""
    x = np.linspace(0, k, n); g = rng.normal(size=k + 3); i = x.astype(int); t = sm(x - i)
    return (g[i] * (1 - t) + g[i + 1] * t) * .8


def thread(m, rng, at, d, length, r, col, sag=0., curl=1., seg=7):
    p = at.copy(); d = d / np.linalg.norm(d); ax = rng.normal(size=3) * curl; pts = [p.copy()]
    for i in range(seg):
        d = d + np.cross(ax, d) * .38 + np.array([0, -sag, 0]) + rng.normal(size=3) * .10; d /= np.linalg.norm(d); p = p + d * length / seg; pts.append(p.copy())
    tube(m, np.array(pts), r * np.linspace(1, .45, seg + 1), col)


def tube(m, P, r, col, sides=5, gloss=40):
    P = np.asarray(P, float); T = np.gradient(P, axis=0); T /= np.linalg.norm(T, axis=1, keepdims=True) + 1e-9
    a = np.cross(T, [.31, .22, .92]); a /= np.linalg.norm(a, axis=1, keepdims=True) + 1e-9; b = np.cross(T, a)
    q = np.linspace(0, 2 * np.pi, sides, endpoint=False); n = a[:, None] * np.cos(q)[None, :, None] + b[:, None] * np.sin(q)[None, :, None]
    r = np.broadcast_to(r, len(P)); v = (P[:, None] + n * r[:, None, None]).reshape(-1, 3); f = []
    for i in range(len(P) - 1):
        for j in range(sides):
            x, y = i * sides + j, i * sides + (j + 1) % sides; f += [[x, y, x + sides], [y, y + sides, x + sides]]
    m.add(v, f, col, gloss, n=n.reshape(-1, 3))


def flap(m, rng, base, inward, length, look, turn=2.6, roll=.8, soft=.10, wob=.25, thick=.013, nt=26, frays=1.0, open=1.0):
    """A torn piece hinged along `base` (k,2) that lifts and curls back over the edge. length: (k,) how far it reaches."""
    k = len(base); D = inward / np.linalg.norm(inward, axis=1, keepdims=True); t = np.linspace(0, 1, nt); a = length[:, None] * t; Lm = length.max()
    tw = noise1(rng, k, 3) * wob; tw2 = noise1(rng, k, 5) * wob * .6
    th = open * (turn * (1 + tw[:, None] * .5) * sm(a / (soft * 2.2)) + roll * (1 + tw2[:, None]) * np.clip(a / Lm, 0, 1) ** 1.6 * 2)
    da = np.diff(a, axis=1, prepend=0); X = np.cumsum(np.cos(th) * da, 1); Y = np.cumsum(np.sin(th) * da, 1)
    P = np.zeros((k, nt, 3)); P[..., :2] = base[:, None] + D[:, None] * X[..., None]; P[..., 2] = Y
    side = np.stack([-D[:, 1], D[:, 0]], 1); lat = noise1(rng, k, 4)[:, None] * .05 * (a / Lm) ** 1.5 * open
    P[..., :2] += side[:, None] * lat[..., None]
    P[..., 2] += (.012 * np.sin(np.linspace(0, 5 + rng.uniform(0, 4), k) + rng.uniform(0, 6))[:, None] * (a / Lm)) * open + .004
    gs, gt = np.gradient(P, axis=0), np.gradient(P, axis=1); gt[length < 1e-6] = np.append(D[0], 0)
    N = np.cross(gt, gs); N /= np.linalg.norm(N, axis=2, keepdims=True) + 1e-9
    fl = np.zeros(1)
    if np.cross(np.append(D[k // 2], 0), np.append(base[-1] - base[0], 0))[2] < 0: N = -N   # N: the side that was the screen's face
    uv = base[:, None] + D[:, None] * a[..., None]
    f = np.array([[i * nt + j, (i + 1) * nt + j, i * nt + j + 1] for i in range(k - 1) for j in range(nt - 1)] + [[(i + 1) * nt + j, (i + 1) * nt + j + 1, i * nt + j + 1] for i in range(k - 1) for j in range(nt - 1)])
    dark = .50 + .50 * sm(a / (soft * 2.6)); tip = sm((t - .80) / .2)[None] * .10
    for s, col, gl in ((1, look['face'], look['gloss_face']), (-1, look['back'], look['gloss'])):
        c = (col * (dark + tip)[..., None]); m.add((P + N * thick / 2 * s).reshape(-1, 3), f, c.reshape(-1, 3), gl, uv.reshape(-1, 2), (N * s).reshape(-1, 3))
    # the torn edge itself, with body
    E, En = P[:, -1], N[:, -1]; r = np.linspace(-.5, .5, 4); v = (E[:, None] + En[:, None] * (r * thick)[None, :, None] + (gt[:, -1] / (np.linalg.norm(gt[:, -1], axis=1, keepdims=True) + 1e-9))[:, None] * (thick * .45 * np.cos(r * np.pi))[None, :, None])
    m.add(v.reshape(-1, 3), [q for i in range(k - 1) for j in range(3) for q in ([i * 4 + j, i * 4 + j + 1, i * 4 + j + 4], [i * 4 + j + 1, i * 4 + j + 5, i * 4 + j + 4])], look['edge'], look['gloss'])
    ed = np.linalg.norm(np.diff(E, axis=0), axis=1).sum()
    for _ in range(int(ed * look['frays'] * frays)):
        i = rng.integers(1, k - 1); d = gt[i, -1] / (np.linalg.norm(gt[i, -1]) + 1e-9) + rng.normal(size=3) * .45
        thread(m, rng, E[i], d, rng.uniform(.02, .085) * (1 + 1.2 * (rng.random() < .12)), rng.uniform(.0016, .0030), look['thread'][rng.integers(len(look['thread']))] * rng.uniform(.85, 1.1), .10, .8)
    return P


def jag(rng, n, teeth, deep=.35):
    """a ripped edge: uneven saw teeth with little bites"""
    x = np.sort(rng.uniform(0, 1, teeth * 2 - 1)); x = np.concatenate([[0], x, [1]]); y = np.where(np.arange(len(x)) % 2, 1 - rng.uniform(0, .3, len(x)), 1 - deep * rng.uniform(.5, 1, len(x)))
    s = np.linspace(0, 1, n); return np.interp(s, x, y) + rng.normal(size=n) * .018


# ---- putting a picture together ------------------------------------------------------------------
class Pic:
    def __init__(s, at, w=W, h=H, ppu=PPU, bg=None):
        s.w, s.h, s.ppu, s.at = w, h, ppu, np.array(at, float); s.im = desktop(w, h) if bg is None else bg.copy()
        s.ct, s.st = np.cos(TILT), np.sin(TILT)
    def px(s, q):
        """tear space -> picture"""
        q = np.asarray(q, float); u, v, w = q[..., 0], q[..., 1], q[..., 2] if q.shape[-1] > 2 else 0 * q[..., 0]
        y, z = w * s.ct + v * s.st, -v * s.ct + w * s.st
        return np.stack([s.at[0] + u * s.ppu, s.at[1] + (z * SP - y * CP) * s.ppu], -1)
    def over(s, rgb, a): s.im = s.im * (1 - a[..., None]) + rgb * a[..., None]
    def run(s, *args, box=None):
        out = os.path.join(TMP, 'o.rgba'); k = 2; ox, oy = (0, 0)
        subprocess.run([EXE, str(int(-s.at[0] * k)), str(int(-s.at[1] * k)), str(s.w * k), str(s.h * k), str(s.ppu * k), out, *map(str, args)], check=True, env={**os.environ, 'LEVI_TOYS': os.path.join(TMP, 'rip.pack')})
        a = np.fromfile(out, 'u1').reshape(s.h * k, s.w * k, 4) / 255.; a[..., :3] *= a[..., 3:]
        return a.reshape(s.h, k, s.w, k, 4).mean((1, 3))
    def mesh(s, name, kind, shadow=.42, only=False):
        a = s.run('mesh', TILT, 0, 0, 0, f'{name}:{kind}')
        if shadow: s.cast(a[..., 3], shadow)
        if not only: s.put(a)
        return a
    def put(s, a): s.im = s.im * (1 - a[..., 3:]) + a[..., :3]
    def cast(s, a, k, far=1.):
        for dx, dy, b, q in ((.012, .020, .012, .55), (.035, .060, .035, .75)):
            sh = gaussian_filter(np.roll(a, (int(dy * s.ppu * far), int(dx * s.ppu * far)), (0, 1)), b * s.ppu * far); s.over(np.array([.02, .025, .05]), sh * k * q)
    def spot(s, c, r, k, sq=1.):
        x0, x1 = np.clip([int(c[0] - r), int(c[0] + r) + 2], 0, s.w); y0, y1 = np.clip([int(c[1] - r * sq), int(c[1] + r * sq) + 2], 0, s.h); y, x = np.mgrid[y0:y1, x0:x1]
        q = np.clip(1 - ((x - c[0]) / r) ** 2 - ((y - c[1]) / (r * sq)) ** 2, 0, 1); a = (k * q * q * (3 - 2 * q))[..., None]; b = s.im[y0:y1, x0:x1]; s.im[y0:y1, x0:x1] = b * (1 - a) + np.array([.03, .035, .07]) * a
    def fluff(s, i, q, size, rot=0, tint=1., alpha=1., shadow=.13, cool=0., clip=None):
        """one baked picture, lying at q (tear space), size in units across"""
        t = TUFTS[i % len(TUFTS)]; c = s.px(q); n = max(4, int(size * s.ppu)); im = np.stack([np.asarray(Image.fromarray(t[..., j].astype('f4')).rotate(rot, Image.BICUBIC).resize((n, n), Image.LANCZOS if n < 256 else Image.LANCZOS)) for j in range(4)], -1).clip(0, 1)
        x, y = np.round(c - n / 2).astype(int); x0, y0, x1, y1 = max(x, 0), max(y, 0), min(x + n, s.w), min(y + n, s.h)
        if x1 <= x0 or y1 <= y0: return
        a = im[y0 - y:y1 - y, x0 - x:x1 - x] * alpha
        if clip is not None: a = a * clip[y0:y1, x0:x1, None]
        if shadow:                       # its own soft shadow on what's under it (a second, dark, blurry quad)
            q = gaussian_filter(im[..., 3], n * .035, mode='constant'); e = np.clip(np.minimum(np.arange(n), n - 1 - np.arange(n)) / (n * .10), 0, 1); q = shift(q, (int(n * .075), int(n * .045)), order=0) * sm(e)[:, None] * sm(e)[None]; q = q[y0 - y:y1 - y, x0 - x:x1 - x, None] * shadow * alpha
            if clip is not None: q = q * clip[y0:y1, x0:x1, None]
            s.im[y0:y1, x0:x1] = s.im[y0:y1, x0:x1] * (1 - q) + np.array([.10, .12, .20]) * q
        col = a[..., :3] * tint * (1 - cool * np.array([.16, .10, 0])); s.im[y0:y1, x0:x1] = s.im[y0:y1, x0:x1] * (1 - a[..., 3:]) + col
    def mask(s, poly, blur=0):
        im = Image.new('L', (s.w * 3, s.h * 3)); ImageDraw.Draw(im).polygon([tuple(p) for p in s.px(poly) * 3], fill=255)
        m = np.asarray(im.resize((s.w, s.h), Image.BOX)) / 255.; return gaussian_filter(m, blur) if blur else m
    def pucker(s, polys, k=1., seed=0, reach=.30):
        """the flat screen round the tear puffs up like a cushion and creases towards the rip"""
        m = np.max([s.mask(p) for p in polys], 0); d, (iy, ix) = distance_transform_edt(m < .5, return_indices=True); d = d / s.ppu; rng = np.random.default_rng(seed)
        near = np.concatenate([s.px(p) for p in polys]); c = near.mean(0); y, x = np.mgrid[0:s.h, 0:s.w]; ang = np.arctan2((iy - c[1]) * 1.6, ix - c[0])
        g = gaussian_filter1d(rng.normal(size=720), 8, mode='wrap'); g /= g.std(); crease = g[((ang + np.pi) / 6.2832 * 719).astype(int) % 720]
        puff = -.030 * np.exp(-(d / .10) ** 1.3) + .0055 * crease * np.exp(-(d / (reach * .38)) ** 1.5) * np.clip(d / .03, 0, 1)
        puff = gaussian_filter(puff, .016 * s.ppu); gy, gx = np.gradient(puff * s.ppu); lit = -(gx * -.55 + gy * -.70); lit = lit * np.exp(-(d / reach) ** 2) * k
        s.over(np.array([.02, .03, .07]), np.clip(-lit * 1.0, 0, .42)); s.over(np.ones(3), np.clip(lit * .9, 0, .34))
    def hole(s, poly, deep=hexc('#0b0c12'), wall=hexc('#33302f')):
        """dark inside: a wall of cut stuffing just under the far edge, then depth"""
        m = s.mask(poly); y = np.roll(m, int(.045 * s.ppu), 0); inner = gaussian_filter(np.minimum(m, y), .018 * s.ppu)
        s.over(wall, m); s.over(deep, m * np.clip(inner * 1.15, 0, 1)); return m
    def save(s, name): Image.fromarray((s.im.clip(0, 1) * 255 + .5).astype('u1')).save(os.path.join(HERE, name))


FONT = lambda n, b=False: ImageFont.truetype(r'C:\Windows\Fonts\segoeui%s.ttf' % ('b' if b else ''), n)
def desktop(w, h):
    """A made-up desktop: plain wallpaper and one document"""
    y, x = np.mgrid[0:h, 0:w] / np.array([h, w])[:, None, None]
    a, b, c = hexc('#8fb3bd'), hexc('#5f8a9d'), hexc('#3f6680')
    im = a + (b - a) * np.clip(y * 1.1 + x * .15, 0, 1)[..., None]
    for k, (lv, am, fr, ph) in enumerate(((.62, .07, 5, .4), (.80, .06, 7, 2.2))):
        e = lv + am * np.sin(x * fr + ph) + am * .4 * np.sin(x * fr * 2.3 + ph * 2); q = sm((y - e) * h / 2 + .5)[..., None]; im = im * (1 - q) + q * (b * (1 - k) + c * k) * (1 - .10 * (y - e))[..., None]
    k = h / 800; P = Image.fromarray((im.clip(0, 1) * 255).astype('u1')).resize((w * 2, h * 2)); x0, y0, x1, y1 = [int(v * 2 * k) for v in (520, -30, 1150, 486)]
    sh = Image.new('L', P.size); ImageDraw.Draw(sh).rounded_rectangle((x0, y0 + 16, x1, y1 + 20), 20, fill=95); from PIL import ImageFilter
    P.paste((14, 28, 42), (0, 0), sh.filter(ImageFilter.GaussianBlur(26))); d = ImageDraw.Draw(P); d.rounded_rectangle((x0, y0, x1, y1), 16, fill='#fbfbfa'); d.rounded_rectangle((x0, y0, x1, y0 + 66 * k), 16, fill='#e9ebee'); d.rectangle((x0, y0 + 40 * k, x1, y0 + 66 * k), fill='#e9ebee')
    d.text((x0 + 28, y0 + 14 * k), 'Notes', fill='#59616b', font=FONT(int(26 * k)))
    for i in range(3): d.ellipse((x1 - (150 - i * 48) * k, y0 + 24 * k, x1 - (132 - i * 48) * k, y0 + 42 * k), fill='#b9bfc7')
    rng = np.random.default_rng(3); yy = y0 + 120 * k; d.rounded_rectangle((x0 + 70 * k, yy, x0 + 560 * k, yy + 34 * k), 8, fill='#5c6673'); yy += 80 * k
    while yy < y1 - 60 * k:
        for _ in range(int(rng.integers(3, 6))):
            if yy < y1 - 60 * k: d.rounded_rectangle((x0 + 70 * k, yy, x0 + (70 + rng.uniform(900, 1160)) * k, yy + 13 * k), 6, fill='#cfd4da'); yy += 34 * k
        yy += 28 * k
    return np.asarray(P.resize((w, h), Image.LANCZOS)) / 255.


TUFTS = sheet()
LOOKS = {
    'slate': dict(face=hexc('#59616f'), back=hexc('#6d7789'), edge=hexc('#a3abba'), thread=[hexc('#d9dce2'), hexc('#8d97a8'), hexc('#6d7789')], gloss=34, gloss_face=60, frays=34, kind=8),
    'linen': dict(face=hexc('#6b7480'), back=hexc('#b5a68b'), edge=hexc('#e2d6bf'), thread=[hexc('#f0e7d6'), hexc('#d9cab0'), hexc('#bfae92')], gloss=20, gloss_face=60, frays=40, kind=32),
    'vinyl': dict(face=hexc('#23262e'), back=hexc('#2b2f39'), edge=hexc('#7f8b9d'), thread=[hexc('#cfd6e0')], gloss=225, gloss_face=235, frays=0, kind=16),
    'felt': dict(face=hexc('#3b3f4a'), back=hexc('#957340'), edge=hexc('#dcc084'), thread=[hexc('#f0dcae'), hexc('#d3a857')], gloss=16, gloss_face=60, frays=44, kind=24),
}


def inside(p, poly):
    x, y = p[:, 0], p[:, 1]; a, b = poly, np.roll(poly, -1, 0); c = np.zeros(len(p), bool)
    for (x0, y0), (x1, y1) in zip(a, b): c ^= ((y0 > y) != (y1 > y)) & (x < (x1 - x0) * (y - y0) / (y1 - y0 + 1e-12) + x0)
    return c


def mound(rng, poly, n, high, size, spread=1.0, edge=.10):
    """where the stuffing sits: heaped up in the middle, back ones first. -> (id, pos, size, rot, tint, cool)"""
    lo, hi = poly.min(0), poly.max(0); pts = np.zeros((0, 2))
    from scipy.spatial import cKDTree
    b = np.concatenate([poly * (1 - t) + np.roll(poly, -1, 0) * t for t in (0, .33, .66)]); tr = cKDTree(b)
    gap = np.sqrt((hi - lo).prod() / n) * .62
    for q in rng.uniform(lo, hi, (n * 60, 2)):
        if len(pts) >= n: break
        if inside(q[None], poly)[0] and tr.query(q)[0] > edge * .5 and (len(pts) == 0 or np.linalg.norm(pts - q, axis=1).min() > gap): pts = np.vstack([pts, q])
    d = tr.query(pts)[0]; r = np.clip(d / d.max(), 0, 1); w = high * (1 - (1 - r) ** 2) ** .7 * rng.uniform(.82, 1.12, len(pts)) - .02; out = []
    for i in np.argsort(-pts[:, 1] + w * 1.1):
        up = np.clip((pts[i, 1] - lo[1]) / (hi[1] - lo[1]), 0, 1); out.append((int(rng.integers(0, 5)), np.array([pts[i, 0] * spread, pts[i, 1] * spread, w[i]]), size * rng.uniform(.75, 1.25) * (.72 + .38 * r[i]), rng.uniform(-45, 45), .90 + .08 * r[i] + .04 * up + rng.uniform(-.035, .025), .5 * (1 - r[i])))
    return out


def loose(pic, rng, spots, size=(.16, .44)):
    """tufts lying about: soft contact shadow, thin"""
    for u, v in spots: pic.fluff(int(rng.choice([5, 5, 6, 7, 8, 9])), (u, v, .03), rng.uniform(*size), rng.uniform(-60, 60), 1.0, .97, .34)
def flying(pic, rng, spots, size=(.20, .42)):
    for u, v, w in spots:
        n = rng.uniform(*size); pic.fluff(int(rng.integers(6, 10)), (u, v, w), n, rng.uniform(-60, 60), .97, .96, .10)
def bits(pic, rng, lk, spots, name):
    """threads and scraps lying about"""
    m = Mesh()
    for u, v in spots: thread(m, rng, np.array([u, v, .006]), np.append(rng.normal(size=2), .02), rng.uniform(.05, .12), .0028, lk['thread'][0], 0, 1.2, 9)
    return m


def levi(pic, x, z, yaw, phase, look=(.30, .12, -.5), shadow=True):
    a = pic.run('levi', x, z, yaw, phase, *look)
    if shadow:
        c = pic.at + np.array([x, z * SP]) * pic.ppu; pic.spot(c + [8, 6], .50 * pic.ppu, .42, .42); pic.spot(c + [6, 4], .30 * pic.ppu, .25, .4)
    pic.put(a)
