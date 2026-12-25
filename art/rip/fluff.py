"""Bakes the stuffing: a few small pictures of teased-out polyester, thousands of real curly fibres each.
The app would ship these few pictures and lay dozens of them over one another."""
import numpy as np
from scipy.ndimage import gaussian_filter, gaussian_filter1d
LIT, DIM = np.array([1.0, .992, .975]), np.array([.50, .545, .64])
L = np.array([-.45, -.62, .64])      # picture x, y down, towards you: the app's light


def lines(rng, start, n, step, bend, crimp, pull=None, lock=None, own=1.0):
    """n points along curling fibres; start (N,3). Those in one lock are teased out the same way."""
    N = len(start)
    d = rng.normal(size=(N, 3))
    if lock is not None: d = d * own + rng.normal(size=(lock.max() + 1, 3))[lock] * 1.2
    d /= np.linalg.norm(d, axis=1, keepdims=True)
    ax = gaussian_filter1d(rng.normal(size=(N, n, 3)), 7, axis=1, mode='wrap') * 4.5
    if lock is not None: ax = ax * own + (gaussian_filter1d(rng.normal(size=(lock.max() + 1, n, 3)), 7, axis=1, mode='wrap') * 5)[lock]
    kr = rng.normal(size=(N, 3)); ph = rng.uniform(0, 6.28, (N, 1)); fr = rng.uniform(.5, 1.1, (N, 1))
    P = np.zeros((N, n, 3)); p = start.copy()
    for i in range(n):
        P[:, i] = p
        d = d + np.cross(ax[:, i] * bend + kr * crimp * np.sin(ph + i * fr), d)
        if pull is not None: d = d - pull * p
        d /= np.linalg.norm(d, axis=1, keepdims=True); p = p + d * step
    return P


def paint(P, W, H, bright, thick, layers=22, dense=1.0, shade=.55, spread=6):
    """Draw fibres back to front with soft shadows between the layers. P in pixels, z towards you."""
    a = np.stack([P[:, :-1] * (1 - t) + P[:, 1:] * t for t in (0, .5)], 2).reshape(-1, 3)
    b = np.repeat(bright[:, None], (P.shape[1] - 1) * 2, 1).ravel()
    fade = np.sin(np.linspace(.12, np.pi - .12, P.shape[1] - 1)) ** .5
    w = np.tile(np.repeat(fade, 2), len(P)) * thick
    z = a[:, 2]; order = np.argsort(z); cuts = np.array_split(order, layers)
    col = np.zeros((H, W)); al = np.zeros((H, W)); above = np.zeros((H, W)); out = []
    for c in reversed(cuts):             # front to back, so each layer knows what shades it
        x, y = a[c, 0], a[c, 1]; ix, iy = np.floor(x).astype(int), np.floor(y).astype(int); fx, fy = x - ix, y - iy
        cov = np.zeros((H, W)); lit = np.zeros((H, W))
        for dx, dy, k in ((0, 0, (1 - fx) * (1 - fy)), (1, 0, fx * (1 - fy)), (0, 1, (1 - fx) * fy), (1, 1, fx * fy)):
            X, Y = ix + dx, iy + dy; ok = (X >= 0) & (X < W) & (Y >= 0) & (Y < H); v = (w[c] * k)[ok]
            np.add.at(cov, (Y[ok], X[ok]), v); np.add.at(lit, (Y[ok], X[ok]), v * b[c][ok])
        A = 1 - np.exp(-cov * dense); B = lit / (cov + 1e-6)
        sh = np.roll(gaussian_filter(above, spread), (int(spread * .8), int(spread * .6)), (0, 1))
        B = B * (1 - shade * (1 - np.exp(-sh * .55)))
        out.append((A, B)); above += A
    for A, B in reversed(out):
        col = col * (1 - A) + B * A; al = al * (1 - A) + A
    return col / np.maximum(al, 1e-4), al


def tuft(seed, S=256, lumps=9, fibres=9000, wisps=26, squash=.78):
    rng = np.random.default_rng(seed); K = 1; T = S * K; R = T * .33
    c = rng.normal(size=(lumps, 3)); c /= np.linalg.norm(c, axis=1, keepdims=True); c *= rng.uniform(.3, .74, (lumps, 1)) * [1, squash, .8]
    locks = lumps * 16; own = rng.integers(0, lumps, locks); lc = c[own] + rng.normal(size=(locks, 3)) * .21
    k = rng.integers(0, locks, fibres); q = lc[k] + rng.normal(size=(fibres, 3)) * .085
    P = lines(rng, q, 40, .020, .115, .06, .03, k, .60)
    wl = rng.integers(0, wisps, wisps * 11); wd = rng.normal(size=(wisps, 3)); wd /= np.linalg.norm(wd, axis=1, keepdims=True)
    w = lines(rng, wd[wl] * .62 * [1, squash, 1] + rng.normal(size=(len(wl), 3)) * .05, 40, .024, .08, .04, None, wl, .40)
    m = P.mean(1); nn = m / (np.linalg.norm(m, axis=1, keepdims=True) + .25); g = c[own[k]]; ln = m - g; ln /= np.linalg.norm(ln, axis=1, keepdims=True) + .10
    lt = .84 + .20 * (nn @ L) + .17 * (ln @ L) + rng.normal(size=locks)[k] * .07 + rng.normal(size=fibres) * .10
    P = P * R + [T / 2, T / 2, 0]
    col, al = paint(P, T, T, lt, .46, layers=26, dense=.92, shade=.40, spread=3.5)
    wc, wa = paint(w * R + [T / 2, T / 2, 0], T, T, rng.normal(1.0, .04, len(wl)), .62, layers=3, dense=.9, shade=.1)
    wa = wa * .8; A = wa + al * (1 - wa); C = (wc * wa + col * al * (1 - wa)) / np.maximum(A, 1e-4)
    return pack(C, A, K)


def pack(C, A, K):
    """brightness + cover -> premultiplied RGBA float at 1/K size"""
    t = np.clip((C - .12) / .86, 0, 1)[..., None]; t = t * (1.25 - .25 * t)
    rgb = DIM * (1 - t) + LIT * t; o = np.concatenate([rgb * A[..., None], A[..., None]], -1)
    h, w = o.shape[:2]; e = np.clip(np.minimum.reduce(np.meshgrid(np.minimum(np.arange(w), w - 1 - np.arange(w)), np.minimum(np.arange(h), h - 1 - np.arange(h)))) / 14, 0, 1)
    o *= e[..., None]
    return o.reshape(h // K, K, w // K, K, 4).mean((1, 3))


def wisp(seed, S=192):
    """a teased-off scrap: thin, stringy, see-through at the ends"""
    rng = np.random.default_rng(seed); K = 1; T = S * K; R = T * .37; n = 5
    s = np.linspace(-1, 1, n); c = np.stack([s * .75, .22 * np.sin(s * 2 + rng.uniform(0, 6)) + rng.normal(size=n) * .10, rng.normal(size=n) * .1], 1)
    locks = 46; o = rng.integers(0, n, locks); lc = c[o] + rng.normal(size=(locks, 3)) * .15; k = rng.integers(0, locks, 760)
    P = lines(rng, lc[k] + rng.normal(size=(len(k), 3)) * .09, 44, .026, .12, .06, .03, k, .6); m = P.mean(1)
    col, al = paint(P * R + [T / 2, T / 2, 0], T, T, .96 + .22 * (m @ L) + rng.normal(size=len(k)) * .09, .42, layers=12, dense=.9, shade=.30, spread=3)
    o = np.zeros((256, 256, 4)); q = (256 - S) // 2; o[q:q + S, q:q + S] = pack(col, al, K); return o


def sheet(n=6):
    import os
    p = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'fluff.npz')
    if os.path.exists(p): return list(np.load(p)['t'])
    t = [tuft(10 + i, lumps=[9, 12, 7, 10, 5, 4][i], squash=[.8, .62, .95, .7, .85, .55][i], fibres=[6000, 6000, 5600, 6000, 2900, 1500][i], wisps=[26, 30, 26, 28, 30, 26][i]) for i in range(n)]
    t += [wisp(40 + i) for i in range(4)]
    np.savez_compressed(p, t=np.array(t, 'f2')); return t


if __name__ == '__main__':
    import sys
    from PIL import Image
    t = sheet(); bg = np.array([.25, .33, .42])
    im = np.concatenate([np.concatenate([x[..., :3] + bg * (1 - x[..., 3:]) for x in t[i:i + 3]], 1) for i in (0, 3, 6)])
    Image.fromarray((im.clip(0, 1) * 255).astype('u1')).resize((1152, 1152)).save(sys.argv[1])
