"""python art/rip/bake.py : the tufts of stuffing as assets/fluff.bin (brightness and cover, five by two) and the tearing sounds"""
import io, struct, wave, sys, os
import numpy as np
from PIL import Image
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fluff import sheet, DIM, LIT
o = np.zeros((256, 640, 2), 'u1')
for i, t in enumerate(sheet()[:10]):
    t = np.stack([np.asarray(Image.fromarray(t[..., j].astype('f4')).resize((128, 128), Image.BOX)) for j in range(4)], -1)
    a = t[..., 3]; c = t[..., 0] / np.maximum(a, 1e-4); k = np.clip((c - DIM[0]) / (LIT[0] - DIM[0]), 0, 1)
    k = (1.25 - np.sqrt(1.5625 - k)) / .5; k = np.where(a < .01, .85, k)      # undo the curve; clear bits stay bright so edges don't go dark
    y, x = i // 5 * 128, i % 5 * 128; o[y:y + 128, x:x + 128] = (np.clip(np.stack([k, a], -1), 0, 1) * 255 + .5).astype('u1')
open('assets/fluff.bin', 'wb').write(o.tobytes())
R = 24000; rng = np.random.default_rng(9)
def save(name, x):
    b = io.BytesIO(); w = wave.open(b, 'wb'); w.setnchannels(1); w.setsampwidth(2); w.setframerate(R); w.writeframes((np.clip(x / np.abs(x).max() * .8, -1, 1) * 32767).astype('<i2').tobytes()); w.close(); return name.encode(), b.getvalue()
def band(x, lo, hi):
    f = np.fft.rfft(x); q = np.fft.rfftfreq(len(x), 1 / R); return np.fft.irfft(f * np.exp(-np.clip(lo - q, 0, None) / (lo * .3)) * np.exp(-np.clip(q - hi, 0, None) / (hi * .3)), len(x))
def tear(T, up):                                       # threads letting go one after another, faster and higher as it runs
    n = int(R * T); t = np.arange(n) / R; x = np.zeros(n); at = .004
    while at < T - .03:
        i = int(at * R); m = int(R * rng.uniform(.003, .010)); a = rng.uniform(.35, 1) * (1.4 if rng.random() < .12 else 1); x[i:i + m] += (rng.normal(size=m) * np.exp(-np.arange(m) / m * 4) * a)[:n - i]
        at += rng.exponential(.0042 / (1 + up * at / T)) + .0009
    x = band(x, 700, 5200) + band(rng.normal(size=n), 500, 2600) * .22; return x * np.minimum(1, t / .012) * np.clip((T - t) / .07, 0, 1) ** .8
def stitch():                                          # thread pulled through cloth, five quick times
    n = int(R * 1.25); x = np.zeros(n)
    for i in range(8):
        s = int(R * (.03 + i * .14)); m = int(R * .10); u = np.arange(m) / m; x[s:s + m] += (band(rng.normal(size=m), 1500 + i * 160, 4200 + i * 200) * np.sin(np.pi * u) ** 1.5 * (.6 + .4 * u))[:n - s]
    return x
b = open('assets/sounds.pack', 'rb').read(); k, = struct.unpack_from('<I', b); p = 4; all = []
for _ in range(k):
    l = b[p]; nm = b[p + 1:p + 1 + l]; p += 1 + l; n, = struct.unpack_from('<I', b, p); all.append((nm, b[p + 4:p + 4 + n])); p += 4 + n
all = [a for a in all if not a[0].startswith((b'tear', b'stitch'))] + [save('tear_1', tear(.34, 1.2)), save('tear_2', tear(.26, 2)), save('tear_3', tear(.42, .8)), save('stitch', stitch())]
open('assets/sounds.pack', 'wb').write(struct.pack('<I', len(all)) + b''.join(bytes([len(n)]) + n + struct.pack('<I', len(d)) + d for n, d in all)); print(len(o.tobytes()), len(all))
