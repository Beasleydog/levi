"""Levi himself. Rebuild: blender -b --factory-startup -P art/levi.py"""
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kit import *
HERE = os.path.dirname(os.path.abspath(__file__))

# bone index: name, parent, rest position (kept in step with src/levi/rig.rs, which reads rig.txt)
BONES = [
    ('root', -1, (0, .50, -.25)), ('spine', 0, (0, .52, -.05)), ('chest', 1, (0, .53, .13)),
    ('neck', 2, (0, .62, .23)), ('head', 3, (0, .77, .31)), ('jaw', 4, (0, .695, .385)),
    ('earL1', 4, (.129, .865, .307)), ('earL2', 6, (.168, .755, .302)),
    ('earR1', 4, (-.129, .865, .307)), ('earR2', 8, (-.168, .755, .302)),
    ('tail1', 0, (0, .57, -.37)), ('tail2', 10, (0, .666, -.427)), ('tail3', 11, (0, .764, -.454)),
    ('FL1', 2, (.095, .44, .15)), ('FL2', 13, (.1, .265, .11)), ('FL3', 14, (.1, .075, .14)),
    ('FR1', 2, (-.095, .44, .15)), ('FR2', 16, (-.1, .265, .11)), ('FR3', 17, (-.1, .075, .14)),
    ('BL1', 0, (.095, .45, -.25)), ('BL2', 19, (.11, .285, -.17)), ('BL3', 20, (.1, .15, -.305)), ('BL4', 21, (.1, .05, -.27)),
    ('BR1', 0, (-.095, .45, -.25)), ('BR2', 23, (-.11, .285, -.17)), ('BR3', 24, (-.1, .15, -.305)), ('BR4', 25, (-.1, .05, -.27)),
    ('lidL', 4, (.079, .841, .406)), ('lidR', 4, (-.079, .841, .406)),
    ('eyeL', 4, (.079, .841, .426)), ('eyeR', 4, (-.079, .841, .426)),
    ('tongue', 5, (0, .690, .529)), ('tag', 3, (0, .586, .382)),
]
I = {b[0]: k for k, b in enumerate(BONES)}

COAT = np.array(hexc('#242426'))
SILVER = np.array(hexc('#969698'))
SIDES = [(1, 'L'), (-1, 'R')]
parts = []


def smooth(a, b, x):
    t = min(max((x - a) / (b - a), 0), 1)
    return t * t * (3 - 2 * t)


def unit(v):
    return v / np.maximum(1.e-9, np.linalg.norm(v, axis=-1, keepdims=True))


def rigid(p, bone):
    p.b[:] = 0
    p.b[:, 0] = I[bone]
    p.w[:] = 0
    p.w[:, 0] = 1
    parts.append(p)
    return p


def curl(p, size, depth):
    # A soft ridge around a curled lock, with a darker valley where locks meet.
    d, e = worley(p, size, .27)
    h = smooth(.0, .52, e - d) * .55 + smooth(.91, .24, d) * .45
    return depth * (h - .45), .65 + .59 * h


def coat(p, n):
    return curl(p, .049, .014 * smooth(.012, .15, p[1]) + .003)


def soften(p, fraction=.38):
    p.n = unit((1 - fraction) * p.n + fraction * p.rest_n)
    return p


# A narrow waist behind the deep part of the rib cage. Keep the shoulder and
# haunch in the continuous skin so the elbows and hocks can fold under him.
body = [
    cap((0, .534, -.252), (0, .557, -.068), .137, .108, I['root'], I['spine'], sx=.92),
    cap((0, .555, -.070), (0, .513, .127), .110, .163, I['spine'], I['chest'], sx=.88),
    cap((0, .548, .177), (0, .782, .289), .119, .096, I['neck'], I['neck'], sx=.94),
    orb((0, .497, .202), .127, I['chest'], sx=.91, sy=1.15),
    cap((0, .565, -.343), (0, .666, -.427), .037, .026, I['tail1'], I['tail2'], k=.031),
    cap((0, .666, -.427), (0, .764, -.454), .026, .024, I['tail2'], I['tail3'], k=.013),
    cap((0, .764, -.454), (0, .824, -.451), .024, .027, I['tail3'], k=.012),
    cap((0, .824, -.451), (0, .865, -.407), .026, .010, I['tail3'], k=.012),
]
for s, L in SIDES:
    x = .1 * s
    a, b = I['F' + L + '1'], I['B' + L + '1']
    body += [
        cap((x, .47, .15), (x, .265, .11), .066, .039, a, k=.04),
        cap((x, .265, .11), (x, .077, .14), .039, .034, a+1, k=.018),
        cap((s*.089, .479, -.25), (s*.11, .285, -.17), .086, .049, b, k=.04),
        cap((s*.11, .285, -.17), (x, .15, -.305), .049, .032, b+1, k=.018),
        cap((x, .15, -.305), (x, .055, -.27), .032, .031, b+2, k=.014),
    ]
    for z, bone in ((.14, a+2), (-.27, b+3)):
        body.append(cap((x, .056, z), (x, .038, z+.048), .039, .038, bone, sx=1.14, sy=.89, k=.016))
        for dx in (-.026, 0, .026):
            body.append(orb((x+dx, .026, z+.069-abs(dx)*.23), .023, bone, sx=.79, sy=.90, k=.009))

main = soften(blob(body, .0168, .046, coat, COAT, soft=.032))
for i, (x, y, z) in enumerate(main.v):
    neck = smooth(.49, .60, y) * smooth(.10, .22, z)
    tail = smooth(-.349, -.407, z)
    length = 89 + 76 * smooth(.04, .14, y) + 52 * tail - 38 * neck
    main.mat[i] = (length, 25, 0, 0)
    bib = smooth(.058, .006, abs(x)) * smooth(.248, .285, z) * smooth(.562, .420, y)
    main.col[i] *= 1 + 1.45 * bib
    if y < .07:
        main.v[i,1] = max(.007, y)
parts.append(main)

# The forehead rolls into the ear roots. The inner brows sit higher than
# the outer corners, leaving a soft arch over each orbit.
H = I['head']
skull = [
    orb((0, .822, .315), .150, H, sx=1.05, sy=.99),
    orb((0, .892, .300), .126, H, sx=1.16, sy=.82, k=.042),
    orb((0, .896, .374), .090, H, sx=1.37, sy=.82, k=.035),
    orb((0, .749, .368), .093, H, sx=1.19, sy=.83, k=.038),
    cap((0,.856,.415), (0,.793,.485), .034,.042,H,sx=1.13,k=.014),
]
for s, L in SIDES:
    skull += [
        orb((s*.081, .782, .386), .078, H, sx=1.01, sy=1.12, k=.032),
        cap((s*.043, .906, .410), (s*.079, .896, .407), .023, .029, H, k=.032),
        cap((s*.079, .896, .407), (s*.128, .862, .384), .029, .021, H, k=.029),
    ]


def mop(p, n):
    return curl(p, .054, .005 + .021 * smooth(.846, .94, p[1]))


head = soften(blob(skull, .0107, .04, mop, COAT))
for i, (x,y,z) in enumerate(head.v):
    d = math.hypot(abs(x)-.079, y-.841)
    # Hollow the sockets behind the blink shells, leaving a fur-free margin.
    if z > .395 and d < .063:
        head.v[i,2] = min(z, .417 + .055 * smooth(.025,.057,d))
    clear = smooth(.028, .053, d) if z > .389 else 1
    brow = smooth(.872,.898,y) * smooth(.951,.912,y) * smooth(.390,.442,z)
    head.mat[i] = (clear * (85 + 110*smooth(.85,.955,y)), 32, 0, 0)
    head.col[i] *= (.71 + .29*clear) * (1 + brow*.31 + .14*smooth(.90,.98,y))
parts.append(head)

ears = []
for s, L in SIDES:
    a, b = I['ear'+L+'1'], I['ear'+L+'2']
    ear = soften(blob([
        cap((s*.116,.867,.308), (s*.163,.803,.297), .057,.077,a, sx=.72, k=.028),
        cap((s*.163,.803,.297), (s*.176,.724,.305), .077,.081,a,b, sx=.60, k=.020),
        cap((s*.176,.724,.305), (s*.182,.678,.319), .077,.054,b, sx=.60, sy=.89, k=.024),
    ], .0132, .025, lambda p,n: curl(p, .046,.023), COAT*.86))
    ear.mat[:] = (192, 26, 0, 0)
    ears.append(ear)
    parts.append(ear)


# Loft transverse rings along the muzzle. Width, roof and lip line are
# separate controls, so the bridge can narrow without pinching the beard.
def loft(rows, count, power, col, mat, shape=None, steps=3):
    v, f = [], []
    for j, (z, width, bottom, top) in enumerate(curve(rows, steps)):
        for k in range(count):
            a = 2*math.pi*k/count
            co, si = math.cos(a), math.sin(a)
            x = width * math.copysign(abs(co)**power, co)
            y = (top+bottom + (top-bottom)*math.copysign(abs(si)**power, si))*.5
            v.append((x,y,z) if shape is None else shape(x,y,z,si))
            if j:
                u = (j-1)*count+k
                w = (j-1)*count+(k+1)%count
                f += [[u,w,u+count],[w,w+count,u+count]]
    return Part(*weld(np.array(v), np.array(f)), col, mat)


def whisker_pads(x,y,z,t):
    split = math.exp(-(x/.013)**2) * smooth(.55,.615,z)
    return x*(1-.47*max(t,0)**1.25), y+.002*split*max(0,-t), z-.003*split


snout = loft([
    (.337,.081,.706,.842), (.405,.119,.711,.839),
    (.461,.109,.705,.831), (.523,.096,.693,.814),
    (.576,.092,.689,.800), (.603,.079,.689,.784),
    (.618,.057,.691,.778), (.625,0,.735,.735)
], 36, .78, COAT, MATTE, whisker_pads)
for i,(x,y,z) in enumerate(snout.v):
    n = snout.n[i]
    h, sh = curl(snout.v[i],.032,.008)
    snout.v[i] += n*h; snout.h[i] = h
    beard = smooth(.79,.698,y)*smooth(.39,.56,z)
    bridge = smooth(.752,.801,y) * smooth(.42,.52,z)
    l = (88+52*beard)*smooth(.405,.50,z)
    l *= 1-.90*smooth(.565,.606,z)*smooth(.075,.039,abs(x))*smooth(.709,.747,y)
    l *= 1 - .76*smooth(.708,.686,y)*smooth(.072,.042,abs(x))
    snout.mat[i] = (l, 26, 0, 0)
    snout.col[i] *= sh * (1 + .27*beard + .24*bridge)
snout.n = unit(.6*normals(snout.v,snout.f) + .4*snout.n)
rigid(snout, 'head')
jaw = loft([(.341,.044,.666,.728), (.405,.081,.657,.724), (.50,.073,.651,.704),
            (.564,.069,.651,.697), (.594,.051,.660,.695), (.612,0,.679,.679)],
           26,.82, COAT,(84,25,0,0))
for i,(x,y,z) in enumerate(jaw.v):
    h,sh = curl(jaw.v[i],.031,.006)
    jaw.v[i] += jaw.n[i]*h; jaw.h[i] = h
    # Scoop out the floor of the mouth, leaving a fur-free lip around it.
    inside = smooth(.670,.697,y)*smooth(.064,.041,abs(x))
    jaw.v[i,1] -= .024*inside
    jaw.mat[i,0] *= (1-inside) * smooth(.703,.674,y)
    salt = smooth(.424,.568,z) * smooth(.696,.669,y) * smooth(.079,.017,abs(x))
    jaw.col[i] = sh*(COAT + (SILVER-COAT)*salt*.98)*(1-inside) + inside*np.array(hexc("#171116"))
rigid(jaw,'jaw')

# Dark lip ledges and a flexible lining between the palate and jaw.
for bone,y,z,w in [('head',.700,.496,.082),('jaw',.675,.490,.067)]:
    rigid(ball(1,'#140f12',(0,22,0,0),16).scale(w,.014,.104).move(0,y,z),bone)
lining = loft([(.362,.045,.678,.720),(.433,.072,.682,.710),(.468,.061,.684,.703),
               (.492,.040,.686,.698),(.499,.012,.690,.695)], 16,.76,'#220f16',MATTE, steps=2)
for i,(x,y,z) in enumerate(lining.v):
    w = smooth(.687,.700,y)
    lining.b[i] = (H,I['jaw'],0,0)
    lining.w[i] = (w,1-w,0,0)
parts.append(lining)

tongue = loft([(.413,.024,.680,.694),(.498,.041,.681,.705),(.555,.047,.682,.706),
               (.574,.042,.681,.701),(.590,.029,.682,.698),(.596,0,.689,.689)],
              20,.76,'#be6377',(0,75,0,0))
rigid(tongue,'tongue')
for i,(x,y,z) in enumerate(tongue.v):
    w = smooth(.500,.555,z)
    tongue.b[i,:2] = (I['tongue'],I['jaw'])
    tongue.w[i,:2] = (w,1-w)
    groove = math.exp(-(x/.007)**2)*smooth(.605,.568,z)
    tongue.v[i,1] -= .002*groove
    tongue.col[i] *= (.40+.60*smooth(.495,.575,z))*(1-.10*groove)

# Rounded triangular nose with a philtrum and two recessed, swept nares.
def leather():
    v, f, shades, mats = [], [], [], []
    m = 48
    for j,(y,rx,rz,cz) in enumerate(curve([
            (.723,.000,.000,.624),(.728,.022,.015,.626),
            (.741,.043,.025,.623),(.756,.055,.030,.620),
            (.775,.053,.031,.615),(.789,.033,.025,.610),
            (.794,0,0,.605)],4)):
        for k in range(m):
            a = math.tau*k/m
            x,z = rx*math.sin(a), cz+rz*math.cos(a)
            u = (abs(x)-.028)/.014
            d = math.hypot(u, (y-.756-.004*u)/.008)
            hole = smooth(1.24,.53,d) * smooth(.619,.636,z)
            cleft = math.exp(-(x/.003)**2)*smooth(.752,.721,y)*smooth(.619,.637,z)
            z += .002*math.exp(-((d-1.25)/.38)**2)*smooth(.62,.634,z) - .014*hole - .003*cleft
            v.append((x,y,z))
            shades.append((1-.91*hole-.60*cleft)*(.72+.35*smooth(.74,.78,y)))
            mats.append((0,133*(1-hole),0,0))
            if j:
                l = (j-1)*m+k
                r = (j-1)*m+(k+1)%m
                f += [[l,r,l+m],[r,r+m,l+m]]
    p = Part(v,f,'#1a191c')
    p.col *= np.array(shades)[:,None]
    p.mat = np.array(mats)
    rng = np.random.default_rng(42)
    p.n = unit(p.n + rng.normal(0,.074,p.n.shape))
    return p


nose = rigid(leather(),'head')
# Shorten the foreface along its axis, including the mouth's inner surfaces.
for piece in parts[parts.index(snout):]:
    piece.v[:,2] -= .13*np.maximum(0,piece.v[:,2]-.4)
    piece.n = unit(piece.n*[1,1,1/.87])


def ring_faces(m, rows):
    return [[a,b,c] for j in range(rows-1) for k in range(m)
            for u,v in [(j*m+k, j*m+(k+1)%m)]
            for a,b,c in [(u,u+m,v),(v,u+m,v+m)]]


# Concentric rings about the optical axis avoid a pixelated iris boundary.
# A dark limbus, amber lower iris and broad cool sky reflection under the
# brow leave most of the eye nearly black, even in the bright key light.
R = .034
for s,L in SIDES:
    c = np.array(BONES[I['eye'+L]][2])
    v, colors = [], []
    m = 32
    for angle, base in [(0,'#0c0a0c'),(.24,'#0b090b'),(.475,'#0a090c'),
                        (.525,'#1a1212'),(.565,'#392620'),(.675,'#432f25'),
                        (.75,'#30221e'),(.81,'#221719'),(.9,'#171318'),
                        (1.24,'#231c1b'),(1.62,'#151218'),(2.25,'#151218')]:
        for k in range(m):
            a = math.tau*k/m
            x,y,z = math.cos(a)*math.sin(angle),math.sin(a)*math.sin(angle),math.cos(angle)
            sky = math.exp(-((y-.26)/.21)**2 - ((x+.16)/.53)**2)
            color = np.array(hexc(base))*(.84-.83*y+.065*math.sin(13*a))
            colors.append(color + sky*np.array([.130,.146,.177]))
            v.append([x,y,z])
    eye = Part(np.array(v)*R,ring_faces(m,12),mat=(0,70,0,0))
    eye.col = np.clip(colors,0,1)
    eye.n = unit(np.array(v)*[.75,.75,1])
    rigid(eye.rot(x=-8,y=s*3).move(*c),'eye'+L)

    # The reflection hugs the cornea, below the path of the blink shell.
    for dx,dy,r,color in [(-.205,.267,.0048,'#92a2b4'),(-.073,.123,.00165,'#8292a6')]:
        g = ball(r,color,(0,0,114,0),10).scale(1,.88,.23)
        g.rot(x=-18,y=-14).move(*(c + R*np.array([dx,dy,math.sqrt(1-dx*dx-dy*dy)])))
        rigid(g,'head')

    # A head-bound almond opening surrounds the rotating globe. Carry the
    # outer rings back into the cheek, hiding the sides of both spheres.
    v, colors, materials = [], [], []
    for grow, dz, col, fur in [(0,-.002,'#100d11',0),(.001,.002,'#17151b',0),
                               (.004,.001,'#1e1a1b',0),(.009,.001,'#19191d',43),
                               (.017,-.005,'#212025',82),(.029,-.023,'#222329',72),
                               (.034,-.044,'#1c1d21',52)]:
        for k in range(m):
            a = math.tau*k/m
            u,t = math.cos(a),math.sin(a)
            x = .029*u
            y = (.0230 if t>0 else .0205)*t*(1-.20*u*u) - s*.0025*u
            z = math.sqrt(R*R-x*x-y*y)
            v.append([x+grow*u,y+grow*t,z+dz-.005*s*u*smooth(.003,.023,grow)])
            colors.append(np.array(hexc(col))*(1+.32*max(0,-t)))
            materials.append((fur,36,0,0))
    rim = Part(v,ring_faces(m,7))
    rim.col = np.array(colors)
    rim.mat = np.array(materials)
    rim.n = unit(rim.n*.29 + [.15*s,.024,.86])
    for i, (x,y,z) in enumerate(rim.v):
        if i<2*m and y<-.010:
            rim.col[i] += smooth(-.010,-.018,y)*np.array([.17,.16,.15])
    rigid(rim.move(*c),'head')

    # Move the hinge .020 units behind the globe.
    # This gives the curved upper lash line extra travel at half blink while
    # still carrying it below the lower waterline at +.73 radians.
    v, f, colors = [], [], []
    for j,theta in enumerate([0,.03,.065,.130,.195,.233,.275,.36,.49,.68,.90,1.15,1.42,1.72,2.10]):
        for k in range(21):
            t = (k-10)*.1
            x = t*.037
            radius = .020+math.sqrt(max(0,.0375**2-x*x))
            a = theta+.277-.49*t*t*(1-smooth(.0,.28,theta))-.06*s*t
            v.append([x,radius*math.sin(a),radius*math.cos(a)])
            colors.append(COAT*(.44,.53,.78,.73,.28,.42,.89,1.02,1.04,1,.95,.9,.88,.85,.85)[j]
                          * (1+.091*math.cos(1.83*k+j)))
            if j and k:
                i=j*21+k
                f += [[i-22,i-21,i],[i-22,i,i-1]]
    lid = Part(np.array(v),f,mat=(0,15,0,0))
    lid.col = np.array(colors)
    lid.mat[:,0] = np.repeat([0,0,0,0,0,0,18,29,36,41,34,20,0,0,0],21)
    lid.n = unit(lid.n + [0,.38,.62])
    rigid(lid.move(*BONES[I['lid'+L]][2]),'lid'+L)


# A flat band of honey-tan webbing with rolled piping and an enamel disc.
def band_loop(y, r):
    return [((.117+r)*math.cos(t), .649+y-.048*math.sin(t), .237+(.124+r)*math.sin(t))
            for t in np.linspace(0, math.tau, 48, endpoint=False)]


collar = Part(np.vstack([band_loop(y,r) for y,r in [
    (-.017,-.006),(-.017,.004),(-.014,.007),(.014,.007),(.017,.004),(.017,-.006),(-.017,-.006)]]),
    ring_faces(48,7), '#b49060', (0,32,0,0))
collar.col[96:192] *= .93
buckle = box(.034,.032,.015,'#8b452c',RUBBER,.3).rot(y=-52).move(-.093,.617,.330)
metal = torus(.019,.0032,'#a7adb6',SHINY,20,6).rot(x=51).move(0,.570,.387)
tag = join(cyl(.026,.007,'#969faa',SHINY,.32,32).rot(x=90),
           cyl(.024,.009,'#087095',(0,100,0,0),.32,32).rot(x=90),
           torus(.005,.002,'#b9c4c7',SHINY,14,6).rot(x=90).move(0,.020,.006)).rot(x=-12).move(0,.534,.405)
keeper = tube([(0,.600,.367),(0,.591,.377),(0,.580,.380)], .005, '#806247', MATTE, 9)
collar_set = []
for p, b in ((collar, 'neck'), (buckle, 'neck'), (keeper, 'neck'), (metal, 'tag'), (tag, 'tag')):
    p.b[:, 0] = I[b]
    if b == 'tag':
        # A portion of the neck's pitch holds the pendant off his bib when
        # sitting. The tag bone supplies the remaining free swing.
        p.b[:, 1] = I['neck']
        p.w[:, :2] = (.34,.66)
    collar_set.append(p)



# Tapered locks break up the uniform shell texture. Their normals follow the
# underlying coat, so the shader's grazing light doesn't outline every strand.
rng = np.random.default_rng(83)


def comb(src, count, length, width, twist):
    v, f, ns, cols, bones, weights = [], [], [], [], [], []
    # OpenVDB can return blocks of faces in different orders across builds.
    # Sample in spatial order so rebuilds keep the same parting and flyaways.
    tris = src.f[np.lexsort(src.v[src.f].mean(axis=1).round(7).T)]
    area = np.linalg.norm(np.cross(src.v[tris[:,1]]-src.v[tris[:,0]],
                                   src.v[tris[:,2]]-src.v[tris[:,0]]),axis=1)
    for tri in tris[rng.choice(len(area),count,p=area/area.sum())]:
        w = rng.dirichlet([1,1,1])
        p, n = w@src.v[tri], unit(w@src.n[tri])
        x,y,z = p
        side = 1 if x>0 else -1
        l = length*rng.uniform(.68,1.28)
        r = width*rng.uniform(.60,1.33)
        turn = twist * rng.choice([-1,1]) * rng.uniform(.7,1.33)
        silver = 1.
        direction = np.array([0.,-.8,-.54])
        if src is head:
            if z>.381 and (math.hypot(abs(x)-.079,y-.841)<.071 or y<.918):
                continue
            direction = np.array([side*.75,-.55,.54])
            if z>.368 and y>.86:
                direction = np.array([side*.75,-.46,.48])
                silver = rng.uniform(.92,1.33)
        if src is main:
            if y<.090 or (y>.48 and z>.22 and abs(x)<.055) or (y>.55 and z>.15):
                continue
            if z<-.39:
                direction = np.array([0.,.85,-.48])
        if src in ears:
            direction = np.array([side*.08,-1.,.175])
        if src is snout:
            if z<.43 or (z>.552 and abs(x)<.060 and y>.713) or y<.692:
                continue
            if y>.79 and z<.51:
                l *= .28
                r *= .55
            direction = np.array([side*.56,-.82,-.29])
            silver = rng.uniform(.9,1.4)
        if src is jaw:
            if y>.681 or z<.443 or n[1]>.25:
                continue
            direction = np.array([side*.32,-.92,.34])
        direction += rng.normal(0,.25,3)
        tangent = unit(direction-n*(n@direction))
        cross = np.cross(n,tangent)
        start = len(v)
        c = (w@src.col[tri])*silver*rng.uniform(.70,1.42)
        idx = tri[np.argmax(w)]
        for j,t in enumerate([0,.23,.47,.73,1.]):
            a = turn*t
            center = (p + n*(l*(.39*math.sin(t*2.33)+.055*t)-.004)
                      + tangent*l*(.67*t+.115*math.sin(a))
                      + cross*l*.15*(1-math.cos(a)))
            for sign in ((-1,1) if j<4 else (0,)):
                v.append(center+sign*r*(1-t*t)*cross)
                cols.append(c*(.54+.69*t+.15*sign))
                ns.append(unit(n+.23*sign*cross+(.36*t-.19)*tangent))
                bones.append(src.b[idx])
                weights.append(src.w[idx])
            if j:
                i=start+2*j
                f.append([i-2,i-1,i])
                if j<4:
                    f.append([i,i-1,i+1])
    out = Part(v,f,n=np.array(ns),mat=(26,22,0,0))
    out.b, out.w, out.col = np.array(bones), np.array(weights), np.array(cols)
    out.h[:] = .06   # loose locks go altogether
    parts.append(out)


comb(main,535,.048,.006,6.5)
comb(head,270,.050,.006,5.)
for ear in ears:
    comb(ear,142,.052,.006,6.)
comb(snout,230,.032,.003,3.5)
comb(jaw,90,.032,.004,4.)


# Keep the highlights independent of how many body hairs pass the masks.
rng = np.random.default_rng(135)
# Flow lines follow the parting on his forehead, the sweep of his eyebrows,
# the moustache and the lighter hair just under his lip.
def feather(points, count, width, spread, tone, bone='head'):
    v, n, f, colors = [], [], [], []
    points = np.asarray(points)
    for _ in range(count):
        jitter = rng.normal(0,spread,3)
        path = points + jitter + rng.normal(0,spread*.46,points.shape)
        path[0] -= [0,.009,.013]
        if bone == 'head':
            # Keep the tips clear of the moving eye, even at the inner corner.
            for q in path:
                if .038 < abs(q[0]) < .119 and q[2] > .429:
                    q[1] = max(q[1],.871) if q[1]>.841 else min(q[1],.809)
        radius = width*rng.uniform(.53,1.4)
        shade = tone*rng.uniform(.54,1.44)
        off = len(v)
        for i,p in enumerate(path):
            t = i/(len(path)-1)
            along = path[min(len(path)-1,i+1)]-path[max(0,i-1)]
            normal = unit(np.array([p[0]*3.,.25,.90]))
            across = unit(np.cross(along,normal))
            for k in (-1,1):
                v.append(p+k*radius*(1-t**1.65)*across)
                n.append(unit(normal+k*.18*across))
                colors.append(COAT*shade*(.58+.47*math.sin(2.4*t)+.15*k))
            if i:
                a = off+i*2
                f += [[a-2,a-1,a]]
                if i<len(path)-1:
                    f.append([a,a-1,a+1])
    p = Part(v,f,n=np.array(n),mat=(18,18,0,0))
    p.col = np.array(colors)
    p.h[:] = .06
    rigid(p,bone)


for s,L in SIDES:
    def sweep(path,*args):
        feather(np.array(path)*[s,1,1],*args)
    sweep([(.020,.895,.430),(.042,.917,.446),(.073,.916,.443),(.104,.895,.430),(.128,.862,.400)],
          24,.0018,.006,1.70)
    sweep([(.029,.892,.432),(.054,.903,.453),(.083,.898,.448),(.111,.884,.429),(.136,.853,.407)],
          17,.0019,.006,1.47)
    sweep([(.054,.811,.434),(.076,.805,.455),(.100,.802,.453),(.127,.813,.424),(.147,.822,.393)],
          14,.0015,.004,1.20)
    sweep([(.004,.801,.506),(.027,.798,.523),(.050,.787,.535),(.076,.760,.533),(.091,.741,.515)],
          22,.0013,.006,1.48)
    sweep([(.041,.767,.564),(.062,.760,.579),(.081,.741,.563),(.085,.718,.552),(.067,.697,.540)],
          23,.0016,.005,1.6)
    sweep([(.015,.676,.574),(.025,.668,.583),(.028,.655,.582),(.026,.648,.571)],
          11,.002,.006,2.79,'jaw')

HEADB = {I[n] for n in ('head', 'jaw', 'earL1', 'earL2', 'earR1', 'earR2', 'lidL', 'lidR', 'eyeL', 'eyeR', 'tongue')}
PIV, K = np.array([0, .943, .27]), .895


def headfit(p):
    """The head is modelled large for detail, then brought down to his real proportions."""
    w = sum(p.w[:, k] * np.isin(p.b[:, k], list(HEADB)) for k in range(4))[:, None]
    p.v = p.v * (1 - w) + (PIV + (p.v - PIV) * K) * w
    return p


levi = headfit(join(*parts))
print('Levi:', len(levi.v), 'vertices,', len(levi.f), 'triangles')
with open(os.path.join(HERE, '..', 'assets', 'rig.txt'), 'w') as o:
    for i, (n, p, c) in enumerate(BONES):
        c = np.array(c, float)
        if i in HEADB: c = PIV + (c - PIV) * K
        o.write(f'{n} {p} {c[0]:.5f} {c[1]:.5f} {c[2]:.5f}\n')

# ---- wardrobe: tinted by the colour he's wearing (material byte 3) -----------------------------
TINT = (0, 40, 0, 255); TINTF = (42, 20, 0, 255)
def on(p, bone): p.b[:] = 0; p.b[:, 0] = I[bone]; p.w[:] = 0; p.w[:, 0] = 1; return p
def shell(prims, grow, keep, col='#ffffff', mat=TINTF, voxel=.016, trim=None, bump=None):
    import copy
    pr = [copy.deepcopy(q) for q in prims]
    for q in pr: q.ra += grow; q.rb += grow
    p = blob(pr, voxel, .05, bump, col, mat, soft=.035)
    ok = np.array([keep(*v) for v in p.v]); p.f = p.f[ok[p.f].all(1)]
    if trim is not None:
        for i, v in enumerate(p.v):
            c = trim(*v)
            if c: p.col[i] = hexc(c); p.mat[i, 3] = 0
    used = np.unique(p.f); re = -np.ones(len(p.v), int); re[used] = np.arange(len(used)); p.h = p.h[used]
    for a in ('v', 'n', 'col', 'mat', 'b', 'w'): setattr(p, a, getattr(p, a)[used])
    p.f = re[p.f]; return p
torso = body[:4]
fronts = [q for q in body if q.i in (I['FL1'], I['FR1'])]
rib = lambda p, n: (.004 * math.cos(p[2] * 190), 1 - .10 * math.cos(p[2] * 190))
W_ = []
W_.append(('sweater', shell(torso + fronts, .028, lambda x, y, z: -.20 < z < .37 and y < .752 - .55*max(0,z-.077) and y > .30 and not (z < -.0 and y < .43), bump=rib,
    trim=lambda x, y, z: '#fff6e6' if (.03 < z < .065) or y < .325 or z < -.18 else None)))
W_.append(('raincoat', shell(torso + fronts, .035, lambda x, y, z: -.38 < z < .39 and y < .765 - .55*max(0,z-.074) and y > (.34 if z > .12 else .474 - .019 * math.cos(x * 9) + .054 * smooth(.075,.146,abs(x))), col='#ffffff', mat=(0, 170, 0, 255),
    trim=lambda x, y, z: '#e8eef2' if abs(x) < .012 and y > .6 else None)))
def cape():
    n, m = 13, 13; v = []; c = []
    for i in range(n):
        u = i / (n - 1); z = .16 - .52 * u
        for j in range(m):
            t = (j / (m - 1) - .5) * 2; a = t * (1.12 + .25 * u)
            R = .199 + .005 * u + .011 * math.cos(j * 2.2) * u
            drape = .020 * math.sin(math.pi * u) + .027*u**4
            v.append((R * math.sin(a), .521 + R * math.cos(a) - drape,
                      z + .042*t*t*u + .010*u*math.sin(2.2*j)))
    f = [q for i in range(n - 1) for j in range(m - 1) for q in ([i*m+j, i*m+j+1, (i+1)*m+j], [i*m+j+1, (i+1)*m+j+1, (i+1)*m+j])]
    v = np.array(v); p = Part(v, f, '#ffffff', TINT); back = Part(v - p.n * .006, [t[::-1] for t in f], '#ffd86b', (0, 40, 0, 0))
    p = join(p, back)
    for i, q in enumerate(p.v):
        k = min(max((q[2] + .25) / .40, 0), 1); p.b[i] = (I['spine'], I['chest'], 0, 0) if k > .5 else (I['spine'], I['root'], 0, 0); t = abs(k - .5) * 1.6; p.w[i] = (1 - t, t, 0, 0)
    return p
W_.append(('cape', join(cape(), on(ball(.02, '#ffd23f', SHINY, 12).move(0, .60, .372), 'neck'))))
nk = [(.12 * math.cos(t), .652 - .047 * math.sin(t), .239 + .126 * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 30, endpoint=False)]
bd = slab([(-.125, .05), (0, -.12), (.125, .05), (0, .075)], .020, '#ffffff', TINT, .2).rot(x=12).move(0, .570, .381)
bd.paint(lambda p, n: '#fffaf0' if (round(p[0] / .036) * .036 - p[0]) ** 2 + (round(p[1] / .036) * .036 - p[1]) ** 2 < .00007 else None)
W_.append(('bandana', on(join(tube(nk, .022, '#ffffff', TINT, 10, True, 0), bd, slab([(0, 0), (.06, -.05), (.075, -.02), (.02, .02)], .012, '#ffffff', TINT).rot(y=180).move(-.0, .70, .10), slab([(0, 0), (-.06, -.05), (-.075, -.02), (-.02, .02)][::-1], .012, '#ffffff', TINT).rot(y=180).move(.0, .70, .10)), 'neck')))
bow = [slab([(0, -.012), (s * .075, -.045), (s * .085, 0), (s * .075, .045), (0, .012)][::s], .034, '#ffffff', TINT, .35).move(0, .590, .392) for s in (1, -1)]
W_.append(('bow_tie', on(join(tube(nk, .012, '#ffffff', TINT, 8, True, 0), *bow, ball(.02, '#dddddd', TINT, 12).move(0, .590, .408)), 'neck')))
def hat(p): return on(p, 'head')
lens = [(-.053, .024), (-.044, -.020), (-.015, -.034), (.028, -.032), (.053, .0), (.052, .026)]
lens = [(x*1.18, y*1.3) for x, y in lens]
glasses = [slab([(s*x,y) for x,y in lens[::s]], .016, '#1c2436', (0,245,0,0), .2)
           .rot(y=s*8).move(s*.082,.842,.486) for s,L in SIDES]
glasses += [tube([(s*x,y,.006) for x,y in lens], .0075, '#ffffff', (0,160,0,255), 8, True)
            .rot(y=s*8).move(s*.082,.842,.486) for s,L in SIDES]
W_.append(('sunglasses', hat(join(*glasses,
    box(.260, .013, .018, '#ffffff', (0, 160, 0, 255), .3).move(0, .869, .487),
    *[tube([(s*.127,.869,.487), (s*.164,.864,.40), (s*.186,.859,.30)], .007,
           '#ffffff', (0,160,0,255), 6) for s,L in SIDES]))))
ph = lathe([(.082, 0), (.0, .235)], 28, '#ffffff', TINT, False); ph.paint(lambda p, n: '#ffe066' if int((p[1] * 26 + math.atan2(p[2], p[0]) * .955) % 2) else None)
W_.append(('party_hat', hat(join(ph, ball(.03, '#fff6e6', (120, 20, 0, 0), 14).move(0, .24, 0)).rot(x=-8, z=9).move(-.015, .978, .30))))
sh = blob([cap((0, 0, 0), (0, .10, -.02), .115, .080, sx=1.05), cap((0, .10, -.02), (.09, .155, -.05), .070, .038), cap((.09, .155, -.05), (.155, .09, -.05), .038, .022)], .012, .03, None, '#d32a2a', (70, 20, 0, 0))
W_.append(('santa_hat', hat(join(sh, blob([cap((.125 * math.cos(t), 0, .125 * math.sin(t)), (.125 * math.cos(t + .4), 0, .125 * math.sin(t + .4)), .032, .032) for t in np.arange(0, 6.28, .4)], .012, .02, None, '#ffffff', (200, 20, 0, 0)), ball(.036, '#ffffff', (200, 20, 0, 0), 14).move(.165, .07, -.05)).rot(x=-10).move(0, .962, .30))))
def antler_(s): return [tube([(s * .06, 0, 0), (s * .10, .10, -.01), (s * .16, .19, .0), (s * .15, .27, .02)], [.017, .015, .013, .008], '#a8794a', (0, 60, 0, 0), 8), tube([(s * .10, .10, -.01), (s * .055, .17, .02)], [.012, .007], '#a8794a', (0, 60, 0, 0), 8), tube([(s * .16, .19, 0), (s * .215, .215, .01)], [.011, .006], '#a8794a', (0, 60, 0, 0), 8)]
W_.append(('antlers', hat(join(*antler_(1), *antler_(-1), tube([(.155 * math.cos(t), .155 * math.sin(t) - .125, 0) for t in np.linspace(.35, math.pi - .35, 12)], .011, '#ffffff', TINT, 8), *[ball(.015, '#ffcf3a', SHINY, 10).move(s * .062, .022, .016) for s in (1, -1)]).move(0, .981, .30))))
bp = [box(.20, .17, .15, '#ffffff', TINT, .35).move(0, .761, .03), box(.13, .075, .05, '#e9e4d6', (0, 40, 0, 255), .35).move(0, .735, -.055), box(.06, .012, .01, '#ffd23f', SHINY, .3).move(0, .777, -.05)] + [tube([(s * .08, .695, .08), (s * .144, .62, .12), (s * .158, .50, .13), (s * .105, .365, .13), (0, .335, .13)], .014, '#6b4a33', MATTE, 8).scale(1.06, 1, 1) for s in (1, -1)]
W_.append(('backpack', on(join(*bp), 'chest')))
for n, p in W_: headfit(p)
pack = [('levi', levi), ('collar', join(*collar_set))] + W_
# the plain collar as shop collars: same shape, tintable
c2 = join(*collar_set).copy(); c2.mat[:len(collar.v), 3] = 255; c2.col[:len(collar.v)] = 1; pack.append(('collar_tint', c2))
if __name__ == '__main__':
    write_pack(os.path.join(HERE, '..', 'assets', 'levi.pack'), pack)
if __name__ == '__main__' and not os.environ.get('LEVI_QUICK'):
    os.makedirs(os.path.join(HERE, 'out'), exist_ok=True)
    base = join(levi, *collar_set)
    # Show the open position from the standing pose in the Workbench sheets.
    for L in 'LR':
        c = PIV + (np.array(BONES[I['lid'+L]][2]) - PIV) * K
        m = (base.b[:, 0] == I['lid' + L])
        q = Part(base.v[m] - c, [[0, 0, 0]])
        q.rot(x=math.degrees(-1.02 + 1.75*.08))
        base.v[m] = q.v + c
    whole = [('levi', base)] + [(n, join(base, p)) for n, p in W_]
    sheet(os.path.join(HERE, 'out', 'levi.png'), whole, [(0, 0, -1.5, 0), (0, 35, -.55, 0), (0, 90, .5, 0), (0, 180, 1.55, 0)], (1800, 720), 4.2, .75)
    sheet(os.path.join(HERE, 'out', 'face.png'), whole, [(0, 0, -.45, 0), (0, 40, .28, 0)], (1500, 800), 1.56, .75, .70)
    sheet(os.path.join(HERE, 'out', 'outfits.png'), whole, [(1 + k, 40, (k % 5) * 1.15 - 2.3, 1.3 - (k // 5) * 1.3) for k in range(len(W_))], (1800, 850), 6, .75, 1.15)
