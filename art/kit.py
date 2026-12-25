"""Little modelling kit, run inside Blender's Python. Everything is in game space:
x = left, y = up, z = forward, and 1.0 = Levi's standing height.

A Part is plain arrays (positions, normals, colours, material, bones, weights, tris).
Organic shapes come from blended distance fields, hard ones from lathes and boxes."""
import math, struct
import numpy as np
try:
    import pyopenvdb as vdb
except ImportError:
    import openvdb as vdb
from mathutils import noise, Vector

# material bytes: fur length, gloss, glow, wetness/unused
MATTE = (0, 30, 0, 0)
SHINY = (0, 200, 0, 0)
RUBBER = (0, 90, 0, 0)


def hexc(h):
    h = h.lstrip('#')
    return tuple(int(h[i:i + 2], 16) / 255 for i in (0, 2, 4))


class Part:
    def __init__(s, v, f, col=(1, 1, 1), mat=MATTE, n=None, bone=0):
        s.v = np.asarray(v, float).reshape(-1, 3)
        s.f = np.asarray(f, int).reshape(-1, 3)
        N = len(s.v)
        s.col = np.tile(np.array(hexc(col) if isinstance(col, str) else col, float), (N, 1))
        s.mat = np.tile(np.array(mat, float), (N, 1))
        s.b = np.zeros((N, 4), int); s.b[:, 0] = bone
        s.w = np.zeros((N, 4)); s.w[:, 0] = 1
        s.n = normals(s.v, s.f) if n is None else n
        s.h = np.zeros(N)   # how far this sticks out from his skin

    def move(s, x=0, y=0, z=0):
        s.v = s.v + np.array([x, y, z]); return s

    def scale(s, x, y=None, z=None):
        k = np.array([x, x if y is None else y, x if z is None else z], float)
        s.v = s.v * k
        s.n = s.n / k; s.n /= np.linalg.norm(s.n, axis=1, keepdims=True) + 1e-9
        return s

    def rot(s, x=0, y=0, z=0):
        for ax, a in ((0, x), (1, y), (2, z)):
            if a:
                c, q = math.cos(math.radians(a)), math.sin(math.radians(a))
                i, j = (ax + 1) % 3, (ax + 2) % 3
                R = np.eye(3); R[i, i] = c; R[i, j] = -q; R[j, i] = q; R[j, j] = c
                s.v = s.v @ R.T; s.n = s.n @ R.T
        return s

    def paint(s, fn):
        """fn(position, normal) -> colour or None to leave alone"""
        for i in range(len(s.v)):
            c = fn(s.v[i], s.n[i])
            if c is not None:
                s.col[i] = hexc(c) if isinstance(c, str) else c
        return s

    def copy(s):
        import copy
        return copy.deepcopy(s)


def join(*parts):
    flat = []
    for p in parts:
        flat.extend(p if isinstance(p, (list, tuple)) else [p])
    out = flat[0].copy(); off = len(out.v)
    for p in flat[1:]:
        for k in ('v', 'n', 'col', 'mat', 'b', 'w'):
            setattr(out, k, np.vstack([getattr(out, k), getattr(p, k)]))
        out.h = np.concatenate([out.h, p.h])
        out.f = np.vstack([out.f, p.f + off]); off += len(p.v)
    return out


def normals(v, f):
    n = np.zeros_like(v)
    fn = np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]])
    for k in range(3):
        np.add.at(n, f[:, k], fn)
    return n / (np.linalg.norm(n, axis=1, keepdims=True) + 1e-12)


# ---- hard shapes -----------------------------------------------------------------------

def lathe(profile, seg=24, col=(1, 1, 1), mat=MATTE, smooth=True):
    """Spin (radius, height) points about Y, bottom to top. Closed at zero radii."""
    if smooth:
        profile = curve(profile, 4)
    pts = np.array(profile, float); m = len(pts)
    a = np.linspace(0, 2 * math.pi, seg, endpoint=False)
    v = np.array([[r * math.cos(t), y, r * math.sin(t)] for r, y in pts for t in a])
    f = []
    for i in range(m - 1):
        for j in range(seg):
            p, q = i * seg + j, i * seg + (j + 1) % seg
            f += [[p, p + seg, q], [q, p + seg, q + seg]]
    v, f = weld(v, np.array(f))
    return Part(v, f, col, mat)


def weld(v, f, eps=1e-5):
    key = np.round(v / eps).astype(np.int64)
    _, idx, inv = np.unique(key, axis=0, return_index=True, return_inverse=True)
    f = inv.reshape(-1)[f]
    ok = (f[:, 0] != f[:, 1]) & (f[:, 1] != f[:, 2]) & (f[:, 0] != f[:, 2])
    return v[idx], f[ok]


def curve(pts, n=6, closed=False):
    """Catmull-Rom through the points."""
    P = np.array(pts, float); out = []
    m = len(P)
    for i in range(m if closed else m - 1):
        g = (lambda k: P[k % m]) if closed else (lambda k: P[min(max(k, 0), m - 1)])
        a, b, c, d = g(i - 1), g(i), g(i + 1), g(i + 2)
        for t in np.linspace(0, 1, n, endpoint=False):
            out.append(.5 * ((2 * b) + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3))
    if not closed:
        out.append(P[-1])
    out = np.array(out)
    if out.shape[1] == 2 and not closed:
        out[:, 0] = np.maximum(out[:, 0], 0)
    return out


def ball(r=1, col=(1, 1, 1), mat=MATTE, seg=24):
    k = seg // 2
    return lathe([(r * math.sin(math.pi * i / k), -r * math.cos(math.pi * i / k)) for i in range(k + 1)], seg, col, mat, False)


def cyl(r, h, col=(1, 1, 1), mat=MATTE, bevel=.15, seg=24, r2=None):
    """Standing on y=0."""
    r2 = r if r2 is None else r2
    b = min(r, r2, h) * bevel
    p = [(0, 0), (r - b, 0), (r - b * .3, b * .3), (r, b), (r2, h - b), (r2 - b * .3, h - b * .3), (r2 - b, h), (0, h)]
    out = lathe(p, seg, col, mat, False)
    return flatcaps(out)


def flatcaps(p):
    return p


def box(x, y, z, col=(1, 1, 1), mat=MATTE, bevel=.12, n=2):
    """Rounded box centred on the origin, full sizes."""
    b = min(x, y, z) * bevel
    half = np.array([x, y, z]) / 2
    V, F, NN = [], [], []
    ticks = [('lo', k / n) for k in range(n + 1)] + [('hi', k / n) for k in range(n + 1)]
    for ax in range(3):
        for sg in (-1, 1):
            i, j = (ax + 1) % 3, (ax + 2) % 3
            base = len(V)
            for (su, u) in ticks:
                for (sv, w) in ticks:
                    d = np.zeros(3); c = np.zeros(3)
                    au = -math.tan(math.pi / 4 * (1 - u)) if su == 'lo' else math.tan(math.pi / 4 * u)
                    av = -math.tan(math.pi / 4 * (1 - w)) if sv == 'lo' else math.tan(math.pi / 4 * w)
                    d[ax] = sg; d[i] = au; d[j] = av
                    d /= np.linalg.norm(d)
                    c[ax] = sg * (half[ax] - b)
                    c[i] = (-1 if su == 'lo' else 1) * (half[i] - b)
                    c[j] = (-1 if sv == 'lo' else 1) * (half[j] - b)
                    V.append(c + d * b); NN.append(d)
            m = len(ticks)
            for a in range(m - 1):
                for e in range(m - 1):
                    p = base + a * m + e
                    q = [[p, p + m, p + 1], [p + 1, p + m, p + m + 1]]
                    F += q if sg > 0 else [r[::-1] for r in q]
    return Part(V, F, col, mat, np.array(NN))


def tube(path, r, col=(1, 1, 1), mat=MATTE, seg=10, closed=False, smooth=5, cap=True):
    """Tube along a path; r is a number or one radius per path point."""
    P = np.array(path, float)
    rr = np.full(len(P), r) if np.isscalar(r) else np.array(r, float)
    if smooth:
        q = curve(np.column_stack([P, rr]), smooth, closed)
        P, rr = q[:, :3], q[:, 3]
    m = len(P)
    T = np.array([(P[(i + 1) % m] - P[i - 1]) if closed else P[min(i + 1, m - 1)] - P[max(i - 1, 0)] for i in range(m)])
    T /= np.linalg.norm(T, axis=1, keepdims=True) + 1e-12
    u = np.cross(T[0], [0, 1, 0])
    if np.linalg.norm(u) < .1:
        u = np.cross(T[0], [1, 0, 0])
    rings, frames = [], []
    for i in range(m):
        u = u - T[i] * np.dot(u, T[i]); u /= np.linalg.norm(u)
        frames.append((u, np.cross(T[i], u)))
    rows = [(P[i], rr[i], frames[i]) for i in range(m)]
    if cap and not closed:
        def dome(i, s):
            return [(P[i] + T[i] * s * rr[i] * math.sin(a), rr[i] * max(math.cos(a), 1e-4), frames[i]) for a in (math.pi / 2, 1.1, .6, .25)]
        rows = dome(0, -1) + rows + dome(m - 1, 1)[::-1]
    v = [c + rad * (math.cos(t) * a + math.sin(t) * b) for c, rad, (a, b) in rows for t in np.linspace(0, 2 * math.pi, seg, endpoint=False)]
    M = len(rows); f = []
    for i in range(M if closed else M - 1):
        for j in range(seg):
            p, q = i * seg + j, i * seg + (j + 1) % seg
            r_, s_ = ((i + 1) % M) * seg + j, ((i + 1) % M) * seg + (j + 1) % seg
            f += [[p, q, r_], [q, s_, r_]]
    return Part(v, f, col, mat)


def torus(R, r, col=(1, 1, 1), mat=MATTE, seg=28, seg2=10):
    return tube([(R * math.cos(t), 0, R * math.sin(t)) for t in np.linspace(0, 2 * math.pi, seg, endpoint=False)], r, col, mat, seg2, True, 0)


def slab(outline, depth, col=(1, 1, 1), mat=MATTE, round_=.3):
    """A flat shape (x, y outline, counter-clockwise, star-shaped about its middle) with
    soft edges, facing z."""
    O = np.array(outline, float); c = O.mean(0); m = len(O)
    d = depth / 2; rings = []
    for k, z in ((0.0, d), (1 - round_, d), (1 - round_ * .3, d * .75), (1, 0), (1 - round_ * .3, -d * .75), (1 - round_, -d), (0.0, -d)):
        rings.append(np.column_stack([c + (O - c) * k, np.full(m, z)]))
    v = np.vstack(rings); f = []
    for i in range(len(rings) - 1):
        for j in range(m):
            p, q = i * m + j, i * m + (j + 1) % m
            f += [[p, p + m, q], [q, p + m, q + m]]
    v, f = weld(v, np.array(f))
    return Part(v, f, col, mat)


def star(n, r1, r2, soft=1):
    pts = [((r1 if k % 2 == 0 else r2) * math.sin(math.pi * k / n), (r1 if k % 2 == 0 else r2) * math.cos(math.pi * k / n)) for k in range(2 * n)]
    pts = pts[::-1]
    return curve(pts, 4, True) if soft else np.array(pts)


# ---- organic shapes ----------------------------------------------------------------------

class Bone_:
    """tapered capsule a->b, radii ra->rb, bound to bones (i at a, j at b), squashed sideways by k"""
    def __init__(s, a, b, ra, rb, i=0, j=None, sx=1.0, sy=1.0, k=None):
        s.a, s.b = np.array(a, float), np.array(b, float)
        s.ra, s.rb, s.i, s.j = ra, rb, i, i if j is None else j
        s.s = np.array([sx, sy, 1.0]); s.k = k

    def dist(s, P):
        a, b, p = s.a / s.s, s.b / s.s, P / s.s
        ba = b - a; L = float(ba @ ba)
        t = np.clip(((p - a) @ ba) / L, 0, 1) if L > 1e-12 else np.zeros(p.shape[:-1])
        d = np.linalg.norm(p - (a + t[..., None] * ba), axis=-1) - (s.ra + (s.rb - s.ra) * t)
        return d * min(s.s), t


def cap(*a, **k): return Bone_(*a, **k)
def orb(c, r, i=0, sx=1.0, sy=1.0, k=None): return Bone_(c, c, r, r, i, sx=sx, sy=sy, k=k)


def smin(a, b, k):
    h = np.clip(.5 + .5 * (b - a) / k, 0, 1)
    return b * (1 - h) + a * h - k * h * (1 - h)


def field(prims, P, k):
    d = None
    for q in prims:
        e, _ = q.dist(P)
        d = e if d is None else smin(d, e, q.k or k)
    return d


def blob(prims, voxel=.02, k=.03, bump=None, col=(1, 1, 1), mat=MATTE, soft=.03):
    """Blend prims into one skin. bump(p, n) -> (height, shade) displaces the surface."""
    lo = np.min([np.minimum(q.a - q.ra * q.s * 1.1, q.b - q.rb * q.s * 1.1) for q in prims], 0) - .06
    hi = np.max([np.maximum(q.a + q.ra * q.s * 1.1, q.b + q.rb * q.s * 1.1) for q in prims], 0) + .06
    n = np.ceil((hi - lo) / voxel).astype(int) + 1
    ax = [lo[i] + voxel * np.arange(n[i]) for i in range(3)]
    G = np.stack(np.meshgrid(*ax, indexing='ij'), -1)
    D = field(prims, G, k)
    g = vdb.FloatGrid(float(D.max())); g.copyFromArray(D.astype(np.float32))
    pts, quads = g.convertToQuads(isovalue=0.0)
    v = np.array(pts, float) * voxel + lo; quads = np.array(quads, int)
    f = np.vstack([quads[:, [0, 1, 2]], quads[:, [0, 2, 3]]])
    e = 1e-3
    grad = np.stack([field(prims, v + np.eye(3)[i] * e, k) - field(prims, v - np.eye(3)[i] * e, k) for i in range(3)], -1)
    nn = grad / (np.linalg.norm(grad, axis=1, keepdims=True) + 1e-12)
    v = v - nn * field(prims, v, k)[:, None]
    fn = np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]])
    if (np.einsum('ij,ij->i', fn, nn[f[:, 0]])).sum() < 0:
        f = f[:, ::-1]
    shade = np.ones(len(v)); high = np.zeros(len(v))
    if bump:
        base = v.copy(); v = v.copy()
        for i in range(len(v)):
            h, shade[i] = bump(base[i], nn[i]); v[i] = base[i] + nn[i] * h; high[i] = h
    out = Part(v, f, col, mat)
    out.rest_n = nn; out.h = high
    out.col = out.col * shade[:, None]
    # bones: nearest prims win, blending over `soft`
    ds, ts = zip(*[q.dist(out.v) for q in prims])
    ds = np.array(ds); ts = np.array(ts); m = ds.min(0)
    W = np.exp(-(ds - m) / soft * 2)
    nb = max(max(q.i, q.j) for q in prims) + 1
    acc = np.zeros((len(out.v), nb))
    for q, w, t in zip(prims, W, ts):
        acc[:, q.i] += w * (1 - t); acc[:, q.j] += w * t
    top = np.argsort(-acc, 1)[:, :4]
    if top.shape[1] < 4:
        top = np.hstack([top, np.zeros((len(top), 4 - top.shape[1]), int)])
    w = np.take_along_axis(acc, np.minimum(top, nb - 1), 1)
    w[:, min(4, nb):] = 0
    w[w < .03 * w[:, :1]] = 0
    out.b = top; out.w = w / w.sum(1, keepdims=True)
    return out


def worley(p, size, warp=.35):
    q = Vector(p) / size
    q = q + Vector(noise.noise_vector(q * .7)) * warp
    d, _ = noise.voronoi(q, distance_metric='DISTANCE', exponent=2.5)
    return d[0], d[1]


# ---- pack file ------------------------------------------------------------------------------

def write_pack(path, meshes):
    """meshes: list of (name, Part). See src/render/mesh.rs for the reader."""
    with open(path, 'wb') as o:
        o.write(b'LEVI' + struct.pack('<I', len(meshes)))
        for name, p in meshes:
            nm = name.encode(); N = len(p.v)
            assert N < 65536, (name, N)
            rec = np.zeros(N, dtype=[('p', '<f4', 3), ('n', 'i1', 4), ('c', 'u1', 4), ('m', 'u1', 4), ('b', 'u1', 4), ('w', 'u1', 4)])
            rec['p'] = p.v
            rec['n'][:, :3] = np.clip(np.round(p.n * 127), -127, 127)
            if len(p.h) == N: rec['n'][:, 3] = np.clip(np.round(p.h / .06 * 127), -127, 127)
            rec['c'][:, :3] = np.clip(np.round(p.col * 255), 0, 255); rec['c'][:, 3] = 85   # how long the fur is; his own is set as he grows
            rec['m'] = np.clip(p.mat, 0, 255)
            rec['b'] = p.b
            w = np.round(p.w * 255).astype(int); w[:, 0] += 255 - w.sum(1)
            rec['w'] = w
            o.write(struct.pack('<H', len(nm)) + nm + struct.pack('<II', N, len(p.f) * 3))
            o.write(rec.tobytes()); o.write(p.f.astype('<u2').tobytes())
    print('wrote', path, len(meshes), 'meshes', sum(len(p.f) for _, p in meshes), 'tris')


def to_blender(name, p):
    import bpy
    me = bpy.data.meshes.new(name)
    v = np.column_stack([p.v[:, 0], -p.v[:, 2], p.v[:, 1]])
    me.from_pydata(v.tolist(), [], p.f.tolist())
    a = me.color_attributes.new('Col', 'FLOAT_COLOR', 'POINT')
    a.data.foreach_set('color', np.column_stack([p.col ** 2.2, np.ones(len(v))]).ravel())
    for q in me.polygons: q.use_smooth = True
    ob = bpy.data.objects.new(name, me); bpy.context.collection.objects.link(ob)
    return ob


def sheet(path, meshes, views, size=(1600, 900), ortho=1.3, bg=.55, look=.5):
    """Quick look with Blender's Workbench renderer. views: list of (mesh index, yaw, x, y)."""
    import bpy
    for o in list(bpy.data.objects): bpy.data.objects.remove(o)
    for i, yaw, x, y in views:
        ob = to_blender(meshes[i][0], meshes[i][1])
        ob.rotation_euler = (0, 0, math.radians(yaw)); ob.location = (x, 0, y)
    cam = bpy.data.cameras.new('c'); cam.type = 'ORTHO'; cam.ortho_scale = ortho
    co = bpy.data.objects.new('c', cam); bpy.context.collection.objects.link(co)
    co.location = (0, -20 * math.cos(math.radians(15)), look + 20 * math.sin(math.radians(15))); co.rotation_euler = (math.radians(75), 0, 0)
    s = bpy.context.scene; s.camera = co; s.render.engine = 'BLENDER_WORKBENCH'
    s.display.shading.light = 'STUDIO'; s.display.shading.studio_light = 'Default'; s.display.shading.show_specular_highlight = False; s.display.shading.color_type = 'VERTEX'
    s.display.shading.show_cavity = True
    s.display.shading.background_type = 'VIEWPORT'; s.display.shading.background_color = (bg,) * 3
    s.view_settings.view_transform = 'Standard'
    s.render.resolution_x, s.render.resolution_y = size
    s.render.filepath = path; bpy.ops.render.render(write_still=True)
