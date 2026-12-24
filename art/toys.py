"""Everything Levi plays with, eats, sleeps on or finds. blender -b -P art/toys.py
Loose things are centred on the origin; furniture stands on y = 0."""
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from math import sin, cos, sqrt, atan2
from kit import *
HERE = os.path.dirname(os.path.abspath(__file__))
FUZZ = (110, 20, 0, 0); FUZZY = (60, 20, 0, 0); GLOW = (0, 60, 150, 0); WET = (0, 160, 0, 0)
pi = math.pi
M = []
def add(name, *p): M.append((name, join(*p)))
def ring(n, r, y=0): return [(r * math.cos(2 * pi * k / n), y, r * math.sin(2 * pi * k / n)) for k in range(n)]
def eyes(x, y, z, r=.012, col='#111114'): return [ball(r, col, SHINY, 10).move(s * x, y, z) for s in (1, -1)]
def lumpy(a, size):
    return lambda p, n: (a * noise.noise(Vector(p) / size), 1 + .25 * noise.noise(Vector(p) / size))
def seam(r, h=0.0):  # the tennis ball curve
    out = []
    for t in np.linspace(0, 2 * pi, 60, endpoint=False):
        A, B = .75, .25
        p = np.array([A * math.cos(t) + B * math.cos(3 * t), A * math.sin(t) - B * math.sin(3 * t), 2 * math.sqrt(A * B) * math.sin(2 * t)])
        out.append(p / np.linalg.norm(p) * (r + h))
    return out


# Small appliques and trim share a restrained palette. The game lights upward
# normals very brightly, so use midtones for cloth and reserve white for glints.
INK, CREAM, GOLD, TEAL = '#34212a', '#ecd4a6', '#dc9329', '#127e83'
FLAX = '#d6b98d'
SIDES = (-1, 1)


def oval(pos, radii, color, mat=MATTE, seg=12, tilt=0):
    return ball(1, color, mat, seg).scale(*radii).rot(x=tilt).move(*pos)


def trim(path, r, color, mat=MATTE, seg=6, closed=False):
    return tube(path, r, color, mat, seg, closed, smooth=0, cap=False)


def running_stitch(path, width, color):
    return join([trim(path[i:i+2], width, color, seg=5) for i in range(0, len(path)-1, 2)])


def paw(color):
    """Unit patch facing +Z. Toe pads sit on a shallow arc."""
    pads = [oval((0, -.29, 0), (.56, .43, .08), color, seg=10)]
    for s in SIDES:
        pads += [oval((s*.24, .49, 0), (.19, .26, .075), color, seg=8),
                 ball(1, color, MATTE, 8).scale(.17, .23, .075).rot(z=-s*32).move(s*.65, .18, 0)]
    return join(pads)


def grain(p, amount=.07, scale=80):
    p.col *= np.array([1 + amount * noise.noise(Vector(v) * scale) for v in p.v])[:, None]
    return p


# ---- fetch -------------------------------------------------------------------------------

def tennis(c='#b9ca28', s='#e9e2c2', r=.075, mat=FUZZY):
    core = grain(ball(r,c,mat,30),.095,250)
    return join(core,tube(seam(r,-.0015),.005,s,MATTE,7,True,0))
add('tennis_ball', tennis())

def old_ball():
    # Truncate an icosahedron. Keep the faces separate for crisp leather edges
    # even on a small mesh. One hexagon is missing above the collapsed bladder.
    g = (1+sqrt(5))/2
    ico = np.array([v for a in SIDES for b in (-g,g)
                    for v in ((0,a,b),(a,b,0),(b,0,a))])/sqrt(1+g*g)
    adjacent = (ico @ ico.T > .4) & ~np.eye(12,dtype=bool)
    polygons = [[2*p+q for q in ico[adjacent[i]]] for i,p in enumerate(ico)]
    for i,j,k in zip(*np.where(adjacent[:,:,None] & adjacent[:,None,:] & adjacent[None,:,:])):
        if i<j<k:
            polygons.append([2*ico[a]+ico[b] for a in (i,j,k) for b in (i,j,k) if a!=b])

    def unit(v):
        return v/np.linalg.norm(v)

    def bend(d, relief=0):
        x,y,z = d
        radius = .113 + relief + .005*sin(6*x+2*y)*cos(5*z)
        crease = max(0,y)**3 * (.047+.009*sin(10*x+3*z))
        return np.array([x*radius, y*.74*radius - crease - .005, z*radius])

    parts = []
    for i,poly in enumerate(polygons):
        center = unit(np.mean(poly,axis=0))
        u = unit(np.cross(center,[0,0,1] if abs(center[2])<.9 else [1,0,0]))
        v = np.cross(center,u)
        poly = sorted(map(unit,poly),key=lambda p: atan2(p@v,p@u))
        edge = [unit(a*(1-t)+b*t) for a,b in zip(poly,poly[1:]+poly[:1]) for t in (0,.5)]
        m = len(edge)
        torn = center[1]>.9 and center[2]>0
        if torn:
            lip = [bend(d,.002*(-1)**j) for j,d in enumerate(edge)]
            lower = [p*[.84,1,.84] - [0,.04,0] for p in lip]
            parts.append(trim(lip,.003,'#ac8459',closed=True))
            for j,p in enumerate(lip):
                q = lip[j-1]
                parts.append(Part([p,q,lower[j-1],lower[j]],[[0,1,2],[2,3,0]],'#432b21'))
                if j%3==1:
                    parts.append(tube([p,p+[.004,.013,.004],q+[0,.012,.003],q],
                                      .00175,'#cbac7b',seg=5,smooth=2))
            # One split panel curls up on its hinge, exposing its raw backing.

            h = min(range(m),key=lambda j: lip[j][2])
            p,q = lip[h-2],lip[(h+2)%m]
            # Bend the loose skin back in two stages. The exposed cloth is
            # lighter at the crease, with several broken stitches at the edge.
            flap, f = [],[]
            for k,(dx,dy,dz,width) in enumerate(((0,0,0,1),(.008,.035,-.008,1.04),
                                                 (.025,.064,-.019,.91),(.047,.069,-.041,.73),
                                                 (.061,.048,-.058,.63))):
                for j,t in enumerate(np.linspace(-.5,.5,9)):
                    v = (p+q)*.5 + (p-q)*t*width + [dx,dy,dz]
                    v[1] += .008*cos(5*t) + (.009*sin(j*4) if k==4 else 0)
                    v[2] += .008*sin(5*t+k)
                    flap.append(v if k else (lip[(h+2-j//2)%m]+lip[(h+2-(j+1)//2)%m])*.5)
                    a = len(flap)-1
                    if j and k:
                        f.extend([(a-10,a-9,a),(a-10,a,a-1)])
            raw = Part(flap,f,'#986039')
            raw.col *= np.linspace(.7,1.25,len(flap))[:,None]
            parts += [raw,trim(flap[-9:],.002,'#c59a63'),
                      running_stitch([v+[0,.001,.001] for v in flap[18:27]],.0015,CREAM)]
            for j in (-2,-5,-6):
                v = flap[j]
                parts.append(trim([v,v+[.004,.009,.003],v+[.01,.008,.009]],.0015,CREAM))
            continue
        color = ('#365438' if i%3 else '#613c28') if i<12 else ('#88613e' if i%4==0 else '#cabd98')
        points = [bend(center,.001)]
        colors = [hexc(color)]
        faces = []
        for k,(t,raise_,shade) in enumerate(((.56,.001,1),(.89,0,.96),(.957,-.001,.78),(1,-.004,.33))):
            for j,d in enumerate(edge):
                points.append(bend(unit((1-t)*center+t*d),raise_))
                colors.append(np.array(hexc(color))*shade if k<3 else hexc('#463025'))
                a,b = 1+k*m+j,1+k*m+(j+1)%m
                faces.extend([(a,b,0)] if not k else [(a,b,a-m),(a-m,b,b-m)])
        panel = Part(points,faces)
        panel.col = np.array(colors)
        parts.append(grain(panel,.32,130))
        if i<12:
            stitches = [bend(unit(center*.17+.83*(a*(1-t)+b*t)),.0006)
                        for a,b in zip(poly,poly[1:]+poly[:1]) for t in (.06,.34,.55,.83)]
            parts.append(running_stitch(stitches,.0011,'#ad9369'))
    parts.append(oval((0,-.017,0),(.087,.045,.086),'#21191a',seg=18))
    return join(parts)


add('old_soccer_ball', old_ball())
sq = ball(.079,'#cd3231',RUBBER,24)
add('squeaky_ball',sq,torus(.077,.005,'#ffb225',RUBBER,32,6),
    [oval((x,y,z),(.012,.012,.012),'#ffd068',RUBBER,8) for y in (-.036,.036) for x,_,z in ring(8,.068)],
    cyl(.021,.007,'#efa43a',RUBBER,seg=14).move(0,.075,0),
    cyl(.009,.004,INK,seg=12).move(0,.079,0))


def marble():
    # Adjacent ribbons meet with the same analytic sphere normals.
    out = []
    palette = ['#2a3f98','#1ab2b3','#f6c149','#e64246','#92275d','#50349c']
    for i,c in enumerate(palette):
        v,f = [],[]
        for j,theta in enumerate(np.linspace(.001,pi-.001,23)):
            for k in range(6):
                a = (i+k/5)*pi/3 + 2.45*cos(theta)
                v.append((sin(theta)*cos(a),cos(theta),sin(theta)*sin(a)))
                p = j*6+k
                if j and k: f += [(p-7,p-6,p),(p-7,p,p-1)]
        out.append(Part(np.array(v)*.055,f,c,SHINY,np.array(v)))
    return join(out).rot(x=18,z=28)


add('super_ball',marble())
gb = ball(.069,'#17ac96',(0,105,100,0),24)
gb.col *= np.clip(.95-gb.v[:,1:2]*4,.55,1)
add('glow_ball',gb,[torus(.069,.0035,'#78ffbf',GLOW,32,6).rot(x=x,z=z)
                    for x,z in ((0,0),(90,0),(0,90))],
    [ball(.008,'#c0ffab',GLOW,8).move(*p) for p in ring(4,.067)])
fb = lathe([(0,-.135),(.022,-.118),(.055,-.07),(.074,0),(.055,.07),(.022,.118),(0,.135)],
           24,'#884124',(0,60,0,0)).rot(z=90)
fb.paint(lambda p,n: '#c2ab8c' if .078<abs(p[0])<.092 else None)
add('football',grain(fb,.19,165),
    [trim([(x,.073-3.6*x*x,z) for x in np.linspace(-.048,.048,9)],.003,'#482216')
     for z in (-.01,.01)],
    [trim([(x,.073-4*x*x,-.016),(x,.078-4*x*x,0),(x,.073-4*x*x,.016)],.0038,CREAM)
     for x in np.linspace(-.039,.039,7)])
def bark(p, n): return (.006 * noise.noise(Vector(p) * 60) + .004 * noise.noise(Vector(p) * 20), .85 + .5 * noise.noise(Vector((p[0] * 15, p[1] * 90, p[2] * 90))))
def stick(L, r, twigs):
    pr = [cap((-L / 2, 0, 0), (-L * .1, .02 * L, .02 * L), r * .85, r), cap((-L * .1, .02 * L, .02 * L), (L / 2, -.01, 0), r, r * .75)]
    for x, dx, dy, dz in twigs: pr.append(cap((x * L, .01, 0), (x * L + dx, dy, dz), r * .6, r * .4))
    s = blob(pr, r * .42, r * .5, bark, '#8a623c'); 
    s.paint(lambda p, n: '#d9b584' if abs(p[0]) > L / 2 + r * .15 and abs(n[0]) > .7 else None); return s
add('stick', stick(.38, .021, [(.18, .06, .055, .02)]))
add('giant_stick', stick(1.35, .036, [(.2, .16, .15, .04), (-.25, -.12, .10, -.09), (.34, .12, -.02, .12)]), slab([(.05 * math.sin(t) * (1 if t < pi else .9), .08 * -math.cos(t)) for t in np.linspace(0, 2 * pi, 14, endpoint=False)], .006, '#6da544').rot(z=-40).move(.47, .19, .05))

fr = lathe([(0,.003),(.085,.002),(.106,-.005),(.109,-.016),(.114,-.018),(.12,-.014),
            (.121,-.005),(.115,.005),(.101,.012),(.087,.013),(.08,.009),(0,.009)],
           44,'#e04b22',RUBBER,False)
add('frisbee',fr,torus(.095,.0025,'#ffad2d',RUBBER,44,6).move(0,.012,0),
    torus(.077,.002,CREAM,seg=44,seg2=5).move(0,.009,0),
    cyl(.065,.003,'#136d7b',RUBBER,seg=40).move(0,.008,0),
    paw('#ffe8af').scale(.056,.056,.032).rot(x=-90).move(0,.011,0))
bm = tube([(-.17, 0, .07), (-.10, .004, -.02), (0, .006, -.075), (.10, .004, -.02), (.17, 0, .07)], [.024, .03, .034, .03, .024], '#d98b3a', (0, 120, 0, 0), 12).scale(1, .38, 1)

bm.move(0,0,.02)
decals = []
for s in SIDES:
    for j,c in enumerate(('#1a5663',CREAM,'#bc3729')):
        x = .091+.019*j
        z = -.009+.019*j
        decals.append(trim([(s*(x-.017),.012,z+.017),(s*x,.015,z+.003),
                            (s*(x+.017),.012,z-.017)],.005,c).scale(1,.86,1))
add('boomerang',bm,decals)
snow = blob([orb((0,0,0),.075)],.010,.01,lumpy(.009,.025),'#bdcddb',(30,58,0,0))
snow.col *= np.clip(.93+snow.v[:,1:2]*1.3,.78,1.05)
add('snowball',snow)
def launcher():
    shell, boot = '#197999','#19334a'
    hopper = lathe([(.057,.122),(.08,.162),(.12,.237),(.124,.25),(.117,.259),
                    (.104,.252),(.098,.234),(.062,.17),(.045,.138),(0,.13)],32,GOLD,RUBBER,False)
    hopper.col *= np.where((hopper.n[:,1]>.18) & (hopper.v[:,1]<.24),
                          np.clip((hopper.v[:,1]-.125)*7,.19,1),1)[:,None]
    muzzle = lathe([(.06,-.12),(.072,-.067),(.077,-.015),(.071,.002),(.055,.002),
                    (.052,-.009),(.05,-.085),(0,-.085)],28,boot,RUBBER,False)
    muzzle.paint(lambda p,n: '#101521' if p[1]<-.007 and np.hypot(p[0],p[2])<.054 else None)
    return join(box(.34,.11,.293,shell,RUBBER,.38).move(0,.092,0),
                box(.32,.045,.272,boot,RUBBER,.39).move(0,.04,0),
                box(.321,.014,.271,'#70cfbf',RUBBER,.38).move(0,.064,0),
                hopper.move(0,0,-.06),torus(.117,.008,'#ffbd48',RUBBER).move(0,.251,-.06),
                join(muzzle,torus(.065,.011,'#ef7521',RUBBER),
                     torus(.053,.003,CREAM,seg2=5).move(0,.001,0)).rot(x=52).move(0,.211,.207),
                oval((.116,.148,.074),(.024,.012,.024),'#ed4934',SHINY),
                [box(.009,.006,.043,boot,n=1).move(x,.148,.043) for x in (-.128,-.106,-.084)],
                [cyl(.022,.024,boot,seg=10).move(x,0,z) for x in (-.12,.12) for z in (-.1,.1)],
                [oval((x,.101,.146),(.011,.011,.004),'#5df994',GLOW,8) for x in (-.106,.106)])
add('ball_launcher', launcher())

# ---- chew & tug ---------------------------------------------------------------------------
def strand(L, r, cols, turns):
    out = []
    for k, c in enumerate(cols):
        a = 2 * pi * k / len(cols)
        out.append(tube([(x, r * .62 * math.cos(a + turns * 2 * pi * (x / L + .5)), r * .62 * math.sin(a + turns * 2 * pi * (x / L + .5))) for x in np.linspace(-L / 2, L / 2, 14)], r * .62, c, FUZZY, 7, smooth=2, cap=True))
    return out
add('rope_seg', *strand(.085, .024, ['#e9e4d6', '#d8443c', '#3b7fc4'], .55))
tassel = [tube([(0, 0, 0), (.03 + .01 * (k % 2), .02 * math.cos(k), .02 * math.sin(k)), (.075, .042 * math.cos(k), .042 * math.sin(k))], .006, ['#e9e4d6', '#d8443c', '#3b7fc4'][k % 3], MATTE, 5) for k in range(10)]
knot = blob([orb((0, 0, 0), .036), cap((-.012, .02, .0), (.012, -.014, .018), .021, .021), cap((.012, .016, -.012), (-.01, -.02, -.012), .021, .021)], .007, .006, None, '#e4ddca', FUZZY)
knot.paint(lambda p, n: '#d8443c' if (p[0] * 40 + p[1] * 45) % 3 < 1 else ('#3b7fc4' if (p[0] * 40 + p[1] * 45) % 3 < 2 else None))
add('rope_knot', knot, tassel)
def bone(c, L=.20, r=.03, mat=RUBBER, bump=None):
    return blob([cap((-L / 2, 0, 0), (L / 2, 0, 0), r * .72, r * .72)] + [orb((s * L / 2 + s * .008, q * r * .8, 0), r) for s in (1, -1) for q in (1, -1)], .0085, .014, bump, c, mat)
add('rubber_bone', bone('#e85480'),
    [ball(.004,'#fbb085',RUBBER,8).move(x,y,z) for x in (-.061,-.021,.021,.061)
     for y,_,z in ring(7,.021)], [torus(.0225, .004, '#fda581', RUBBER, 16, 6).rot(z=90).move(x, 0, 0) for x in (-.04, 0, .04)])
antler = blob([cap((-.13, -.03, 0), (0, .02, .01), .024, .021), cap((0, .02, .01), (.13, .0, 0), .021, .010), cap((-.02, .015, .01), (.01, .11, .03), .017, .008), cap((.06, .015, .0), (.10, .085, -.02), .013, .006)], .007, .012, lumpy(.004, .02), '#c9ab83', (0, 70, 0, 0))
antler.col *= np.clip(.76+antler.v[:,1:2]*3+antler.v[:,0:1]*.57,.54,1.08)
add('antler',antler,oval((-.147,-.029,0),(.006,.017,.017),FLAX,seg=10))

def tyre():
    tread = '#32343b'
    side = [(.054,0),(.055,.031),(.062,.041),(.078,.045),(.106,.042),
            (.119,.035),(.126,.024),(.126,0)]
    parts = [lathe([(r,-y) for r,y in side[::-1]]+side[1:],40,'#212127',RUBBER,False)]
    for s in SIDES:
        parts += [torus(.07,.003,'#55545a',RUBBER,36,5).move(0,.043*s,0),
                  torus(.101,.002,'#545259',RUBBER,36,5).move(0,.043*s,0)]
        for i in range(24):
            # Each diagonal shoulder lug follows the sidewall around its bend.
            v,f = [],[]
            for j,(y,r,offset) in enumerate(((.001,.135,0),(.025,.135,.014),(.037,.125,.019),(.042,.112,.021))):
                for x,z in ((-.011,-.011),(-.009,0),(.009,0),(.011,-.011)):
                    v.append((offset+x,s*y,r+z))
                if j:
                    for k in range(3):
                        p = j*4+k
                        f += [(p-4,p,p+1),(p-4,p+1,p-3)]
            parts.append(Part(v,f,tread,RUBBER).rot(y=i*15+s*1.5))
    return join(parts)


add('tyre',tyre())
kong = lathe([(0,-.095),(.052,-.095),(.065,-.075),(.065,-.054),(.048,-.033),
              (.06,-.014),(.057,.004),(.041,.017),(.049,.036),(.042,.054),
              (.03,.072),(.019,.073),(.017,.053),(0,.044)],24,'#c52a24',RUBBER)
kong.paint(lambda p,n: '#581821' if p[1]>.04 and math.hypot(p[0],p[2])<.018 else None)
add('treat_toy',kong,[torus(r,.003,'#f47632',RUBBER,24,6).move(0,y,0)
                      for r,y in ((.051,-.033),(.044,.017),(.027,.073))],
    [ball(.0045,'#e84429',RUBBER,8).move(*p) for p in ring(13,.065,-.063)],
    box(.022,.029,.014,'#b56e32',bevel=.32,n=1).rot(z=28).move(.002,.076,0),
    oval((-.008,.073,.009),(.009,.012,.008),'#d99551',seg=8))


def slipper():
    sole = lathe([(0,-.05),(.84,-.05),(.98,-.042),(1,-.028),(.92,-.019),(0,-.018)],
                 32,'#874e32',MATTE,False).scale(.055,1,.136)
    cuff = [(x*.05,-.014+.01*z*z,z*.129) for x,_,z in ring(36,1)]
    fleece = trim(cuff,.009,'#d2b389',FUZZ,8,True)
    hood = oval((0,.003,.06),(.055,.047,.08),'#285580',FUZZ,20)
    hood.v[:,1] = np.maximum(hood.v[:,1],-.028)
    hood.n = normals(hood.v,hood.f)
    arch = [(.052*cos(a),.007+.039*sin(a),.018-.012*sin(a)) for a in np.linspace(0,pi,19)]
    return join(sole,oval((0,-.019,0),(.051,.009,.13),'#b89774',FUZZ,20),grain(fleece,.18),
                grain(hood,.18,180),trim(arch,.012,'#ddbf91',FUZZ,9),
                running_stitch([(x,y+.006,z+.021) for x,y,z in arch],.0021,'#94b8c6'),
                trim([(x*.025,-.009,-.078+z*.027) for x,_,z in ring(16,1)],.0018,'#916a51',closed=True),
                oval((0,.056,.072),(.022,.02,.022),'#ebcda1',FUZZ),
                [oval((x,.052,z),(.009,.011,.009),'#e3c798',FUZZ,8) for x,_,z in
                 [(x,0,z+.072) for x,_,z in ring(8,.017)]])


add('slipper',slipper().scale(.89,1,1))

# ---- plush ---------------------------------------------------------------------------------
PL = (86,12,0,0)


def plush(pos,axes,c,n=14,tilt=0):
    p = oval(pos,axes,c,PL,n,tilt)
    p.col *= (.81+.19*np.clip(p.n[:,1]+.72,0,1))[:,None]
    return grain(p,.145,210)


def buttons(x,y,z,r):
    parts = []
    for s in SIDES:
        parts += [oval((s*x,y,z),(r,r*1.12,r*.84),'#241720',RUBBER,10),
                  ball(.25*r,'#fff3cf',MATTE,6).move(s*x-r*.26,y+.4*r,z+.77*r)]
    return join(parts)


def cheek(x,y,z):
    return [oval((s*x,y,z),(.010,.005,.004),'#dc705a',PL,8) for s in SIDES]


def wing(s,c,w,stitch):
    pad = plush((0,0,0),(.017,.033,.060),c,14,14)
    seam = running_stitch([(s*.011,.023*cos(t),.042*sin(t)) for t in np.linspace(0,2*pi,25)],
                          .0018,stitch).rot(x=14)
    return join(pad,seam).move(s*w,-.018,-.024)


def bird(goose=False):
    c = '#cbc1ae' if goose else '#efac26'
    r = .034 if goose else .055
    w = .052 if goose else .067
    orange = '#d45c21'
    body = [plush((0,-.032,-.017),(w,.062 if goose else .068,.101),c,18),
            plush((0,-.006,-.100),(.03,.025,.05),c,12,29),
            plush((0,-.04,.042),(.042,.046,.037), '#e8ca9a' if goose else '#f3c657')]
    for s in SIDES:
        body += [wing(s,'#b29f88' if goose else '#cf7621',w-(.009 if goose else .004),CREAM),
                 plush((s*.027,-.088,.018),(.019,.011,.03),orange,10)]
    face = [plush((0,0,0),(r*1.04,r,r),c,18),buttons(.51*r,.10*r,.84*r,r*.184),
            plush((0,-.19*r,1.13*r),(.56*r,.204*r,.57*r),orange,12),
            plush((0,-.066*r,1.17*r),(.58*r,.18*r,.58*r),'#ef7a21',12),
            running_stitch([(0,r*1.01*sin(a),r*1.01*cos(a)) for a in np.linspace(.42,2.81,19)],
                           r*.033,'#93795f' if goose else '#b16b1d')]
    for s in SIDES:
        face.append(oval((s*.65*r,-.18*r,.73*r),(.185*r,.09*r,.073*r),'#e77449',seg=8))
    if goose:
        body += [plush((0,.045,.046),(.027,.077,.026),c,14,8),
                 torus(.026,.007,'#a3332b',PL,18,7).move(0,.05,.05),
                 plush((-.027,.039,.065),(.014,.028,.009),'#b5382e',10,18),
                 plush((-.037,.042,.05),(.015,.023,.009),'#95282a',10,-16)]
    else:
        face += [plush((s*.009,.05,-.009),(.009,.016,.009),'#dc9121',10,32) for s in SIDES]
    body.append(join(face).rot(x=-24).move(0,.109 if goose else .056,.073 if goose else .043))
    return join(body)


add('plush_duck',bird())


def squirrel():
    rust = '#af5027'
    parts = [plush((0,-.027,-.019),(.058,.069,.085),rust,18),
             plush((0,-.036,.047),(.043,.05,.026),FLAX),
             plush((0,.014,-.129),(.046,.077,.048),'#9b4323',16,3),
             plush((0,.075,-.106),(.051,.056,.067),'#bd632d',16,28),
             plush((0,.09,-.068),(.039,.033,.039),'#e0984d')]
    head = [plush((0,0,0),(.061,.054,.053),'#c06933',18),
            buttons(.028,.008,.047,.0095)]
    for s in SIDES:
        parts += [plush((s*.039,-.079,-.035),(.023,.023,.036),rust,12),
                  plush((s*.044,-.031,.039),(.017,.032,.019),rust,12,-20),
                  plush((s*.032,-.088,.038),(.018,.015,.028),'#d88244',10)]
        head += [plush((s*.038,.046,-.011),(.018,.029,.013),rust,12),
                 plush((s*.038,.047,.001),(.011,.019,.006),'#ee9c79',10),
                 plush((s*.014,-.013,.048),(.022,.019,.014),'#ebc898',12)]
    head += [oval((0,-.004,.062),(.011,.008,.006),INK,RUBBER,10),
             trim([(0,-.01,.062),(0,-.019,.062)],.0018,INK),
             running_stitch([(0,.054*sin(a),.053*cos(a)) for a in np.linspace(.27,2.6,17)],.0018,'#824124')]
    parts += [join(head).rot(x=-23).move(0,.04,.053),
              running_stitch([(-.041,.075+.031*sin(a),-.106+.032*cos(a)) for a in np.linspace(0,4,19)],
                             .0022,FLAX)]
    return join(parts)


add('plush_squirrel',squirrel())


def hedgehog():
    parts = [plush((0,-.011,-.021),(.073,.071,.097),'#60352b',18),
             plush((0,-.048,.008),(.056,.041,.073),FLAX)]
    # Layered folded felt quills with alternating chestnut tips.
    for j,a in enumerate(np.linspace(-1.15,1.12,7)):
        for i,t in enumerate(np.linspace(-1.62,1.62,9)):
            t += (j%2)*.14
            x,y,z = sin(t)*cos(a),cos(t)*cos(a),sin(a)
            if z>.48 and y<.54: continue
            q = oval((0,0,0),(.015,.014,.03),('#75432c','#935735','#7c4934')[(i+j*2)%3],PL,8,25)
            q.col *= np.clip(.94-8*q.v[:,2:3],.64,1.2)
            parts.append(q.rot(z=-math.degrees(t)).move(x*.068,y*.068-.009,z*.09-.021))
    face = [plush((0,0,0),(.052,.044,.045),'#dbac73',16),
            plush((0,-.014,.032),(.031,.022,.039),'#eac99a'),
            oval((0,-.008,.069),(.013,.011,.009),INK,RUBBER),
            buttons(.026,.008,.038,.0085),*cheek(.031,-.005,.032),
            running_stitch([(0,.006+.005*cos(a),a) for a in np.linspace(.04,.063,7)],.0015,'#a06a47')]
    for s in SIDES:
        face += [plush((s*.042,.025,.003),(.014,.017,.012),'#a9623d',10),
                 plush((s*.042,.025,.012),(.009,.011,.005),'#dc8b69',8)]
        parts += [plush((s*.04,-.069,z),(.016,.015,.022),'#be7c48',10) for z in (-.043,.048)]
    return join(*parts,join(face).rot(x=-24).move(0,-.018,.065))


add('plush_hedgehog',hedgehog())


def dinosaur():
    jade = '#35996d'
    parts = [plush((0,-.021,-.012),(.057,.059,.083),jade,18),
             plush((0,.026,.039),(.043,.071,.039),jade,16,18),
             plush((0,-.008,.061),(.034,.062,.022),'#bfd47f',14,10),
             tube([(0,-.02,-.052),(0,-.041,-.105),(0,-.031,-.149)],
                  [.042,.024,.01],jade,PL,10,smooth=3)]
    for s in SIDES:
        for z in (-.044,.031):
            parts += [plush((s*.037,-.066,z),(.023,.039,.025),jade,12),
                      plush((s*.038,-.09,z+.008),(.017,.012,.021),'#93c568',10)]
        for y,z,r in ((-.001,-.035,.011),(-.02,-.013,.007),(-.015,-.063,.008)):
            parts.append(plush((s*(.054-.013*(z<-.05)),y,z),(.006,r,r),'#a2cb58',8))
    for i,(y,z) in enumerate(((.134,.059),(.114,.026),(.077,.004),(.044,-.014),
                              (.035,-.051),(.012,-.081),(-.009,-.112))):
        parts.append(plush((0,y,z),(.009,.022,.016),'#ef9928' if i%2==0 else '#d45627',10, -27))
    head = [plush((0,0,0),(.051,.046,.046),jade,16),
            plush((0,-.014,.032),(.044,.027,.036),'#67b86e',16),
            buttons(.029,.013,.037,.0095),
            trim([(.026*sin(a),-.020-.005*cos(a),.053+.015*cos(a))
                  for a in np.linspace(-1.4,1.4,12)],.0018,'#28503b'),
            *[oval((s*.014,-.002,.062),(.003,.004,.003),'#265842',seg=8) for s in SIDES]]
    parts += [join(head).rot(x=-23).move(0,.086,.063),
              running_stitch([(0,.040-.017*(i/12)**2,-.015-.005*i) for i in range(13)],.002,FLAX)]
    return join(parts)


add('plush_dino',dinosaur(),
    running_stitch([(-.033,.086+.035*sin(t),.063+.035*cos(t)) for t in np.linspace(.35,2.85,17)],
                   .0017,'#16654e'))
add('plush_goose',bird(True))


def mailman():
    blue, navy, skin = '#396ba2','#1d304c','#dba074'
    parts = [plush((0,-.004,0),(.046,.062,.037),blue,16),
             trim([(-.04,.033,.014),(-.02,.014,.036),(.012,-.014,.037),(.05,-.041,.035)],.006,'#703b27'),
             box(.053,.044,.03,'#874324',PL,.22).move(.053,-.038,.047),
             box(.049,.031,.005,CREAM,n=1).rot(z=-9).move(.053,-.014,.05),
             box(.054,.02,.006,'#b3642f',PL,.2,1).move(.053,-.029,.062),
             oval((.053,-.032,.066),(.005,.005,.003),GOLD,seg=8),
             running_stitch([(x,-.052,.063) for x in np.linspace(.03,.076,12)],.0013,FLAX)]
    for s in SIDES:
        parts += [plush((s*.023,-.081,0),(.021,.048,.021),navy,12),
                  plush((s*.024,-.119,.01),(.023,.016,.03),'#462d29',12),
                  ball(1,blue,PL,12).scale(.018,.046,.019).rot(z=s*46).move(s*.059,.004,0),
                  plush((s*.082,-.019,.008),(.017,.019,.018),skin,10),
                  box(.02,.015,.008,'#7faacb',PL,.25,1).rot(z=s*29).move(s*.012,.03,.033)]
    head = [plush((0,0,0),(.044,.043,.041),skin,16),buttons(.017,0,.039,.006),
            *cheek(.023,-.009,.031),plush((0,-.007,.041),(.006,.005,.005),'#c27650',10),
            trim([(-.009,-.013,.037),(0,-.017,.038),(.009,-.013,.037)],.0018,INK),
            oval((0,.024,.032),(.046,.005,.027),navy,PL,16),
            cyl(.046,.016,navy,PL,seg=18).move(0,.017,0),
            plush((0,.034,0),(.051,.019,.047),blue,16),
            box(.028,.017,.004,CREAM,n=1).move(0,.032,.047),
            trim([(-.013,.04,.05),(0,.031,.05),(.013,.04,.05)],.0018,'#874324')]
    for s in SIDES:
        head.append(plush((s*.041,-.004,0),(.008,.012,.009),skin,8))
    parts.append(join(head).rot(x=-34).move(0,.075,.012))
    return join(parts)


add('plush_mailman',mailman())
add('stuffing', blob([orb((0, 0, 0), .024), orb((.02, .008, .004), .018), orb((-.016, .006, -.008), .018)], .007, .01, lumpy(.006, .015), '#fbfaf6', FUZZ))

# ---- chase --------------------------------------------------------------------------------

add('laser_pointer',cyl(.016,.15,'#8593a4',SHINY).rot(z=90).move(.075,0,0),
    cyl(.017,.02,'#242833').rot(z=90).move(-.07,0,0),
    box(.022,.01,.012,'#e03a34',RUBBER,.3).move(-.015,.016,0),
    [torus(.016,.0016,'#364258',RUBBER,16,5).rot(z=90).move(x,0,0)
     for x in (-.062,-.054,.034,.043,.052,.061)],
    cyl(.011,.004,'#aa2033',GLOW,seg=14).rot(z=90).move(-.09,0,0))
feather = [slab([(.0, -.09), (.022, -.04), (.026, .02), (.012, .075), (0, .09), (-.012, .075), (-.026, .02), (-.022, -.04)], .004, c).rot(z=a).move(.05 * math.sin(math.radians(-a)), -.08 * math.cos(math.radians(a)), dz) for c, a, dz in (('#ff5f8f', -24, 0), ('#38c4d9', 0, .008), ('#ffd23f', 24, -.004))]
add('feather', *feather, [trim([(0,0,0),(-.041*sin(math.radians(-a)),-.15,0)],.0017,CREAM).move(0,0,z)
                            for a,z in ((24,.002),(-24,-.002),(0,.01))], ball(.013, '#d9b44a', SHINY, 10))
add('wand_handle',[torus(.015,.002,GOLD,SHINY,14,5).rot(z=90).move(x,0,0)
                   for x in (.012,.026,.04,.054,.068,.082,.096)], tube([(0, 0, 0), (.42, .0, 0)], [.011, .006], '#a9764a', (0, 80, 0, 0), 10, smooth=0), cyl(.016, .1, '#d8443c', FUZZY).rot(z=-90))

add('bubble_bottle',cyl(.04,.12,'#219db3',SHINY).move(0,-.065,0),
    cyl(.025,.025,'#d14270',RUBBER).move(0,.055,0),
    torus(.026,.005,'#e45b86',RUBBER,20,6).rot(x=90).move(0,.13,0),
    trim([(0,.075,0),(0,.104,0)],.005,'#dd4575',RUBBER),
    slab(star(5,.021,.011),.004,'#ffd668').move(0,-.01,.04),
    [torus(.039,.0025,'#5ad1bc',seg=26,seg2=5).move(0,y,0) for y in (-.047,.036)],
    [torus(r,.0014,'#ade3db',seg=14,seg2=5).rot(x=90,y=a).move(.04*sin(a),y,.04*cos(a))
     for r,a,y in ((.011,-.8,.007),(.006,-.48,.02),(.007,.6,.011),(.005,-1.14,-.021))])
mouse = blob([cap((0, .0, -.03), (0, -.004, .045), .038, .016)], .008, .01, None, '#9aa0ab', (0, 110, 0, 0))
add('windup_mouse', mouse, [cyl(.004,.065,'#444653',seg=8).rot(z=90).move(.0325,-.03,z) for z in (-.03,.02)],
    box(.044,.015,.071,'#454553',bevel=.35,n=1).move(0,-.024,-.01),
    [oval((s*.024,.034,.016),(.012,.012,.003),'#ce6272',seg=10) for s in SIDES], [cyl(.017, .006, '#f2a7b5').rot(x=90).move(s * .024, .034, .012) for s in (1, -1)], tube([(0, 0, -.06), (0, .012, -.10), (.02, .005, -.14)], .004, '#f2a7b5', RUBBER, 6), eyes(.014, .012, .04, .005), ball(.006, '#f2a7b5', RUBBER, 8).move(0, -.003, .062), tube([(0, .036, -.02), (0, .066, -.02)], .004, '#d9b44a', SHINY, 6, smooth=0), [torus(.013, .004, '#d9b44a', SHINY, 14, 5).rot(x=90).move(s * .013, .07, -.02) for s in (1, -1)], [cyl(.013, .008, '#33363d').rot(z=90).move(s * .032, -.03, z) for s in (1, -1) for z in (-.03, .02)])
car = [box(.15, .042, .27, '#e23b3b', SHINY, .4).move(0, .0, 0), box(.115, .045, .12, '#285172', SHINY, .4).move(0, .036, -.015), box(.118, .012, .10, '#e23b3b', SHINY, .4).move(0, .061, -.015), box(.032,.008,.272,CREAM,SHINY,.3).move(0,.019,0)] + \
      [join(cyl(.036, .03, '#1d1e22', RUBBER), cyl(.017, .033, '#d5d9e0', SHINY)).rot(z=-90).move(s * .073 - .015, -.018, z) for s in (1, -1) for z in (-.085, .085)] + [ball(.013, '#fff4c2', (0, 200, 150, 0), 10).move(s * .05, .003, .135) for s in (1, -1)] + [tube([(-.05, .02, -.1), (-.055, .16, -.115)], .0025, '#22242a', MATTE, 5, smooth=0), ball(.008, '#ffd23f', RUBBER, 8).move(-.055, .165, -.115)]
add('rc_car',*car,box(.032,.004,.095,CREAM,n=1).move(0,.068,-.015),
    box(.07,.018,.006,'#21202a',n=1).move(0,-.006,.135),
    box(.13,.008,.022,'#b52b24',n=1).move(0,.039,-.115),
    [box(.012,.023,.01,'#342c33',n=1).move(s*.046,.029,-.115) for s in SIDES],
    [box(.009,.031,.01,'#b12423',n=1).move(s*.056,.038,-.026) for s in SIDES])
def bw(s):
    w = join(slab([(0, 0), (.02, .055), (.06, .075), (.082, .05), (.06, .008)][::-1], .003, '#ff9a2e'), slab([(0, 0), (.05, -.008), (.06, -.04), (.035, -.055), (.008, -.03)][::-1], .003, '#ffb84d'))
    w.paint(lambda p,n: '#301e2a' if p[0]>.055 or p[1]>.054 or p[1]<-.034 else None)
    w = join(w,[oval((x,y,0),(.006,.006,.0019),CREAM,seg=8) for x,y in
                ((.061,.057),(.069,.043),(.048,-.034))],
             [trim([(0,0,0),(x,y,0)],.0019,INK,seg=5) for x,y in ((.061,.062),(.059,-.032),(.078,.032))])
    if s < 0: w.v[:, 0] *= -1; w.n[:, 0] *= -1; w.f = w.f[:, ::-1]
    return w.scale(1,1,.79).rot(x=-90)
add('butterfly_l', bw(1)); add('butterfly_r', bw(-1))
add('butterfly_body', tube([(0, 0, -.035), (0, .002, 0), (0, .004, .03)], [.004, .0075, .006], '#2a1b14', MATTE, 8), [tube([(0, .006, .03), (s * .012, .02, .05), (s * .02, .026, .062)], .0015, '#2a1b14', MATTE, 4) for s in (1, -1)])
def leaf(c, k=1): return slab([(.0, -.05), (.012, -.03), (.034, -.026), (.022, -.004), (.036, .02), (.014, .022), (0, .05), (-.014, .022), (-.036, .02), (-.022, -.004), (-.034, -.026), (-.012, -.03)], .004, c).scale(k)
LEAF = ['#d9532c', '#e98a2b', '#f0b93a', '#b5432a', '#c77a2f', '#8a5a2c']
add('leaf', leaf('#e07a2b'))

rng = np.random.default_rng(4)


def leaf_pile():
    # Radial fans need only one triangle per edge in the two-sided game
    # renderer. Curl each leaf down its midrib and nest them over the mound.
    pile = [lathe([(0,0),(.28,0),(.31,.043),(.215,.109),(0,.153)],26,'#80381c',smooth=False)]
    template = leaf('#ffffff')
    outline = template.v[np.abs(template.v[:,2])<1.e-6]
    outline = outline[np.argsort(np.arctan2(outline[:,1],outline[:,0]))]
    faces = [(0,i+1,(i+1)%len(outline)+1) for i in range(len(outline))]
    for k in range(480):
        r = .327*sqrt(rng.random())
        a = rng.uniform(0,2*pi)
        y = .17*(1-(r/.36)**2)
        pts = np.vstack(([0,0,-.005],outline))
        pts[:,2] += np.abs(pts[:,0])*rng.uniform(.14,.48)
        piece = Part(pts,faces,LEAF[k%6])
        piece.col[0] *= .67
        piece.scale(rng.uniform(.86,1.28)).rot(x=-90+rng.normal()*21,y=rng.uniform(0,360),z=rng.normal()*20)
        piece.move(r*cos(a),y+rng.uniform(-.014,.012),r*sin(a))
        piece.v[:,1] = np.maximum(piece.v[:,1],.001)
        pile.append(piece)
    return join(pile)


add('leaf_pile',leaf_pile())

# ---- big things ------------------------------------------------------------------------------

def bed(royal=False):
    velvet, pad, welt = ('#762144', '#ad4163', GOLD) if royal else ('#747482', '#a69b92', '#c0ac98')
    # Broad roll with little gathered pleats across the top, and a low front lip.
    rim = torus(.394, .111, velvet, FUZZ, 96, 16)
    x, y, z = rim.v.T
    a = np.arctan2(z, x)
    fold = (.5 + .5*np.cos(16*a + .6*np.sin(5*a) + y*4))**4
    k = 1 - .09*fold + .022*np.sin(7*a)
    h = (.82 - .095*np.sin(a))
    radius = .394 + (np.hypot(x,z)-.394)*k
    x[:], z[:] = radius*np.cos(a), radius*np.sin(a)
    y[:] = np.maximum(0, (.108 + y*k)*h)
    rim.col *= ((.94-.15*fold)*np.clip(.64+y*3.6, .6, 1) *
                np.clip(.48+(np.hypot(x,z)-.28)*5, .48, 1))[:, None]
    rim.n = normals(rim.v, rim.f)
    # A closed, densely sampled cushion with four pinched button tufts.
    profile = [(0, 0), (.32, 0), (.37, .045)] + [(r, .115-.023*(r/.32)**3) for r in np.linspace(.34, 0, 19)]
    padmesh = lathe(profile, 64, pad, FUZZ, False)
    x, y, z = padmesh.v.T
    r = np.hypot(x,z)
    d = np.hypot(abs(x)-.123, abs(z)-.112)
    tuck = np.exp(-(d/.044)**2)
    edge = np.clip((r-.21)*9, 0, 1)
    y[:] -= (y>.06)*(.032*tuck+.028*edge+.007*edge*np.cos(16*np.arctan2(x,z)))
    padmesh.col *= (1-.40*tuck-.5*edge)[:,None]
    padmesh.n = normals(padmesh.v, padmesh.f)
    parts = [grain(rim, .13), grain(padmesh, .11),
             *[oval((s*.123,.087,t*.112),(.021,.009,.021),welt if royal else '#706560',seg=8)
               for s in SIDES for t in SIDES]]
    for radius, height, thickness in ((.502,.109,.008),(.325,.192,.007)):
        parts.append(trim([(x,height*(.82-.095*z/radius),z) for x,_,z in ring(72,radius)],
                          thickness,welt,SHINY if royal else FUZZY,closed=True))
    if not royal:
        parts += [box(.106,.084,.018,'#98542d',bevel=.35).rot(x=-11).move(.141,.084,.484),
                  paw(CREAM).scale(.039).rot(x=-11).move(.141,.085,.494)]
    return join(parts).scale(1.12,1,.95)


add('bed', bed().scale(1,.86,1))
crown = [(-.22, .12), (.22, .12), (.25,.307), (.118,.237), (0,.367), (-.118,.237), (-.25,.307)]
add('fancy_bed', bed(True), slab(crown,.065,'#812246',FUZZ,.18).move(0,0,-.383),
    trim([(x,y,-.349) for x,y in crown[2:]],.012,GOLD,SHINY),
    [ball(.022,GOLD,SHINY,10).move(x,y,-.369) for x,y in crown[2::2]],
    oval((0,.269,-.346),(.049,.059,.014),GOLD,SHINY),
    oval((0,.269,-.333),(.032,.042,.015),'#128881',SHINY),
    [oval((x,.203,-.346),(.012,.014,.008),CREAM,seg=8) for x in (-.17,-.105,.105,.17)],
    [cyl(.031,.052,GOLD,SHINY,seg=12).move(.34*a,0,.27*b) for a in SIDES for b in SIDES],
    paw(GOLD).scale(.059).move(0,.081,.481))


def plank(w,h,d,c):
    return box(w,h,d,c,MATTE,.115,1)


def den():
    oak = ['#a65c32','#bb7240','#b26b38','#a96136','#c27a43']
    trimwood, ivory = '#663424', '#dfb87e'
    house = [plank(.92,.052,.8,trimwood).move(0,.026,0),
             plank(.81,.64,.04,'#25151a').move(0,.377,-.364)]
    # Shade the actual floor and inner walls with distance from the entrance.
    floor = plank(.814,.018,.712,'#664032').move(0,.058,0)
    floor.col *= np.clip(.29+floor.v[:,2]*.93,.15,.68)[:,None]
    house += [floor, oval((0,.076,.06),(.37,.029,.265),'#381e21',FUZZ,24).paint(
        lambda p,n: np.array(hexc('#592a26'))*np.clip(.49+1.9*p[2],.25,1)), plank(.82,.045,.08,'#9e5530').move(0,.052,.36)]
    arch = [(.266*cos(t),.435+.255*sin(t)) for t in np.linspace(0,pi,21)]
    for s in SIDES:
        wall = plank(.055,.72,.76,oak[2]).move(s*.414,.41,0)
        wall.paint(lambda p,n: '#321e20' if s*n[0]<-.4 else None)
        house += [wall,plank(.055,.70,.05,trimwood).move(s*.41,.404,.38)]
        for i,c in enumerate(oak):
            house += [plank(.149,.137,.055,c).move(s*.34,.124+i*.14,.36),
                      plank(.018,.137,.747,c).move(s*.446,.124+i*.14,0)]
        # Roof boards overlap at their lower edges. Ridge runs along Z.
        for i in range(5):
            house.append(plank(.14,.052,.914,('#9e2c29','#b1372c')[i%2]).rot(z=-s*34)
                         .move(s*(.054+i*.097),1.061-i*.0655,0))
        house += [plank(.605,.051,.046,'#732629').rot(z=-s*34).move(s*.234,.93,.445)]
    # Bridge the curved opening to the gable with a solid arched lintel.
    vertices = [(x,v,z) for x,y in arch for v,z in ((y,.332),(y,.388),(.766,.388),(.766,.332))]
    faces = []
    for i in range(len(arch)-1):
        for j in range(4):
            p,q = 4*i+j,4*i+(j+1)%4
            faces += [(p,q,p+4),(q,q+4,p+4)]
    house.append(Part(vertices,faces,oak[3]))
    frame = [(.266,.062,.392)]+[(x,y,.392) for x,y in arch]+[(-.266,.062,.392)]
    house += [trim(frame,.031,ivory,seg=10),
              trim([(x*1.14,y+.036*max(0,y-.435)/.255,z-.003) for x,y,z in frame],.01,trimwood)]
    for s in SIDES:
        house.append(slab([(-.446,0),(.446,0),(0,.301)],.058,oak[1],MATTE,.04).move(0,.75,s*.356))
    # Bone-shaped enamel nameplate mounted just below the eaves.
    house.append(plank(.329,.096,.03,CREAM).move(0,.828,.408))
    for s in SIDES:
        for t in SIDES:
            house.append(oval((s*.162,.828+t*.033,.408),(.05,.048,.016),CREAM,seg=10))
    letters = [[[(0,1),(0,0),(.7,0)]], [[(.7,1),(0,1),(0,0),(.7,0)],[(0,.5),(.58,.5)]],
               [[(0,1),(.38,0),(.76,1)]], [[(.22,1),(.22,0)]]]
    for i,glyph in enumerate(letters):
        for path in glyph:
            house.append(trim([(-.115+i*.066+x*.052,.798+y*.062,.427) for x,y in path],.009,INK))
    return join(house)


add('crate_den', den())

pool = lathe([(0,0),(.47,0),(.51,.018),(.516,.105),(.51,.166),(.489,.17),(.478,.04),(0,.032)],
             44,'#2792ba',RUBBER,False)
add('kiddie_pool',pool,
    [torus(.49,.04,c,RUBBER,48,10).scale(1,.9,1).move(0,y,0) for c,y in
     (('#216ea8',.039),('#36b3b5',.102),('#f5ac2e',.165))])
water = lathe([(.485,.13),(.441,.13),(.36,.13),(.21,.13),(0,.13)],48,'#36b7ce',WET,False)
water.col *= np.clip(1.18-.51*np.linalg.norm(water.v[:,::2],axis=1),.63,1)[:,None]
add('pool_water',water,oval((.2,.155,.1),(.045,.036,.052),'#ffc020',RUBBER),
    ball(.03,'#ffb623',RUBBER,12).move(.2,.205,.125),
    oval((.2,.2,.156),(.018,.007,.015),'#db5224',RUBBER,8),
    [ball(.005,INK,seg=8).move(.2+s*.017,.215,.146) for s in SIDES],
    [trim([(.2+r*cos(a),.132,.1+r*.74*sin(a)) for a in np.linspace(t,t+2,15)],
          .004,'#93e9db',seg=5) for r,t in ((.1,0),(.14,2.5),(.19,.48),(.22,3.5))])
tun = []
for k in range(9):
    c = ('#147287', '#e39329', '#be3e30')[k % 3]; x = -.60 + k * .15
    arc = [(x, .035 + .585 * math.sin(t) ** .8, .37 * math.cos(t)) for t in np.linspace(0, pi, 14)]
    tun.append(tube(arc, .035, c, RUBBER, 8, smooth=2))
    if k < 8:

        # Scalloped nylon between rigid hoops. Keep the panel edges inside
        # the hoops and use a slight alternating bias to break up the pleats.
        v,f = [],[]
        m = len(arc)
        for j in range(7):
            t = j/6
            for i,(_,y,z) in enumerate(arc):
                dip = sin(pi*t)
                radius = .982 - dip*(.058+.023*sin(i+j*.52+k))
                v.append((x+.15*t,y*radius,z*radius))
                a = len(v)-1
                if i and j:
                    f += [(a-m-1,a-1,a),(a-m-1,a,a-m)]
        fabric = Part(v,f,'#d89237' if k%2 else '#28878c',MATTE)
        fabric.col *= np.clip(.57+fabric.v[:,1:2]*.71,0,1)
        tun.append(fabric)
add('tunnel', *tun)

post = [box(.052,.60,.052,'#287493',RUBBER,.22).move(0,.30,0),
        box(.09,.05,.40,'#c5352a',RUBBER,.3).move(0,.025,0),
        cyl(.043,.085,'#1b4258',RUBBER,seg=12).move(0,.04,0),
        ball(.036,'#de3d2b',RUBBER,14).move(0,.62,0)]
post += [box(.057,.025,.057,CREAM,n=1).move(0,y,0) for y in (.17,.23,.29,.49,.55)]
post += [box(.078,.069,.074,'#e2852a',RUBBER,.24).move(0,.388,0)]
add('agility_jump',[join(post).move(.5*s,0,0) for s in SIDES])
add('jump_bar',cyl(.022,.98,'#e6d9bd',RUBBER,seg=14).rot(z=90).move(.49,0,0),
    [cyl(.023,.086,'#d83828',RUBBER,seg=12).rot(z=90).move(x+.043,0,0)
     for x in (-.38,-.19,0,.19,.38)])
hy = lathe([(0, 0), (.15, 0), (.15, .045), (.105, .05), (.105, .36), (.13, .365), (.13, .41), (.11, .42), (.085, .50), (.045, .545), (0, .55)], 28, '#d8342c', (0, 110, 0, 0), False)
add('fire_hydrant', hy,
    [torus(r,.008,'#8b2020',RUBBER,28,6).move(0,y,0) for r,y in ((.109,.062),(.111,.354),(.115,.418))],
    [cyl(.012,.015,'#523937',SHINY,seg=6).move(x,.042,z) for x,_,z in ring(8,.129)],
    [torus(.016,.004,'#704c39',SHINY,12,5).rot(x=90,y=55*(k%2)).move(
        .039+.087*k/10,.237-.116*sin(pi*k/10),.139-.112*k/10) for k in range(11)], cyl(.028, .05, '#e9c04a', SHINY, seg=6).move(0, .54, 0), [join(cyl(.055, .06, '#d8342c'), cyl(.042, .085, '#e9c04a', SHINY, seg=6)).rot(z=-s * 90).move(s * .09, .27, 0) for s in (1, -1)], join(cyl(.065, .05, '#d8342c'), cyl(.05, .08, '#e9c04a', SHINY, seg=6)).rot(x=90).move(0, .25, .09))

def sprinkler():
    navy = '#194059'
    hose = tube([(-.09,.013,0),(-.18,.013,.018),(-.28,.013,.05),(-.4,.013,0)],
                .013,'#228258',RUBBER,9,smooth=4)
    parts = [hose,cyl(.1,.024,navy,RUBBER,.35),cyl(.087,.018,TEAL,RUBBER,.35).move(0,.019,0),
             torus(.083,.006,'#47ae8b',RUBBER,28,6).move(0,.032,0),
             cyl(.045,.033,navy,RUBBER,seg=18,r2=.03).move(0,.032,0),
             cyl(.02,.05,'#8babb9',SHINY,seg=18).move(0,.061,0),
             cyl(.03,.033,'#e59a24',RUBBER,seg=18).move(0,.093,0),
             cyl(.018,.01,navy,SHINY,seg=8).move(0,.126,0)]
    for i in range(4):
        parts.append(cyl(.019,.009,navy if i%2 else GOLD,seg=12).rot(z=90).move(-.087-i*.01,.019,0))
    for s in SIDES:
        parts += [tube([(s*.015,.109,0),(s*.07,.11,0),(s*.088,.115,s*.022)],
                       .011,GOLD,SHINY,8,smooth=3),
                  cyl(.016,.021,TEAL,RUBBER,seg=12).rot(x=s*58).move(s*.088,.11,s*.015),
                  cyl(.01,.004,navy,seg=10).rot(x=s*58).move(s*.088,.121,s*.032)]
    for x,_,z in ring(6,.065):
        parts.append(cyl(.005,.004,CREAM,seg=6).move(x,.037,z))
    return join(parts)


add('sprinkler',sprinkler())


def carton():
    kraft, tape, cut, ink = '#ae7242','#c49455','#e1ab68','#4e3027'
    parts = [plank(.6,.022,.46,'#805036').move(0,.011,0)]
    for s in SIDES:
        for side in (False,True):
            length = .46 if side else .6
            depth = .295 if side else .225
            wall = plank(length,.3,.015,kraft)
            wall.paint(lambda p,n: '#513021' if n[2]<-.5 and p[1]<0 else
                       ('#81512e' if n[2]<-.5 else None))
            # Keep the back flap visible. Fold the front flap low, leaving a
            # strip of carton visible beneath the hinged edge.
            angle = (35 if s>0 else 48) if side else (57 if s>0 else 18)
            flap = [plank(length-.009,.012,.20,'#c08751').move(0,0,.1),
                    plank(length-.009,.012,.006,cut).move(0,0,.2)]
            if not side:
                flap += [plank(.095,.002,.198,tape).move(.035,.006,.10),
                         plank(.108,.003,.038,'#c7a879').move(.035,.007,.163)]
                for j in range(6):
                    flap.append(plank(.006,.002,.026,ink).move(.001+.012*j,.009,.165))
            group = join(wall.move(0,.15,depth),
                         plank(length,.01,.016,'#835331').move(0,.298,depth),
                         join(flap).rot(x=angle).move(0,.302,depth+.006))
            parts.append(group.rot(y=s*90 if side else (0 if s>0 else 180)))

    parts.append(plank(.096,.135,.003,tape).move(.035,.068,.234))
    label = [plank(.154,.003,.095,'#e1d2ad'),paw(ink).scale(.038).rot(x=-90).move(-.036,.002,0)]
    for i in range(3):
        label.append(plank(.056-i*.009,.002,.006,ink).move(.031-i*.004,.003,i*.015-.017))
    parts.append(join(label).rot(y=-9).move(-.15,.008,.1).rot(x=57).move(0,.302,.231))
    for x in (.155,.206):
        mark = join(plank(.013,.054,.004,ink).move(0,-.009,0),
                    slab([(-.022,0),(.022,0),(0,.028)],.004,ink).move(0,.016,0))
        parts.append(mark.rot(x=-33).move(x,.224,.293))
    parts.append(plank(.102,.009,.004,ink).rot(x=-33).move(.18,.187,.317))
    return join(parts)


add('cardboard_box',carton())
bowl = lathe([(0, 0), (.15, 0), (.165, .01), (.135, .085), (.125, .09), (.115, .08), (.105, .03), (0, .025)], 36, '#d8443c', SHINY, False)
add('bowl', bowl, torus(.124,.006,'#c0aca1',SHINY,36,6).move(0,.088,0), torus(.157,.007,'#4b3030',RUBBER,36,6).move(0,.008,0), bone('#ffffff', .05, .011, RUBBER).move(0, .045, .152))
kib = [ball(.017, ('#a86a35', '#8f5528', '#bd7d43')[k % 3], MATTE, 8).scale(1, .7, 1).move(.085 * math.sqrt(rng.random()) * math.cos(k * 2.4), .045 + .035 * rng.random(), .085 * math.sqrt(rng.random()) * math.sin(k * 2.4)) for k in range(60)]
add('bowl_kibble', *kib)

# ---- food ----------------------------------------------------------------------------------------

add('biscuit',bone('#b67638',.10,.022,MATTE,lumpy(.002,.012)).scale(1,1,.7),
    [oval((x,.015,0),(.003,.002,.004),'#703817',seg=8) for x in (-.03,-.015,0,.015,.03)])

# Bacon ribbons have undulating edges, with narrower streaks of rendered fat.
bac = []
for z0,z1,c in ((-.031,-.022,'#d99666'),(-.022,-.005,'#922c20'),(-.005,.002,'#efb585'),
                (.002,.025,'#b03d24'),(.025,.032,'#d8865a')):
    v,f = [],[]
    for i,x in enumerate(np.linspace(-.097,.097,27)):
        for z,dy in ((z0,-.003),(z0,.003),(z1,.003),(z1,-.003)):
            y = .009*sin(68*x+z*9)+.002*cos(117*x-z*38)
            v.append((x,y+dy,z+.003*sin(106*x+z*120)))
        if i:
            for j in range(4):
                p,q = i*4+j,i*4+(j+1)%4
                f.extend([(p-4,p,q),(q,q-4,p-4)])
    f.extend([(0,1,2),(2,3,0),(104,106,105),(106,104,107)])
    bac.append(grain(Part(v,f,c,RUBBER),.16))
add('bacon',*bac)
ch = slab([(-.07,-.035),(.07,-.035),(.07,0),(-.07,.045)],.07,'#e6a42b',RUBBER,.06)
add('cheese',ch,[oval((a,b,.034),(.009,.008,.002),'#b97517',seg=10)
                 for a,b in ((-.035,.002),(.015,-.014),(.045,-.02),(-.055,-.02))],
    [ball(1,'#c47b16',MATTE,10).scale(r,.002,r).rot(z=-18).move(x,.0225-.321*x,z)
     for x,z,r in ((-.042,.009,.013),(.009,-.009,.009),(.048,.017,.006),(-.019,-.018,.005))])
add('chicken', blob([orb((-.02, 0, 0), .048, sy=.9), cap((-.02, 0, 0), (.05, 0, 0), .04, .018)], .009, .02, lumpy(.004, .02), '#b8682c', WET), bone('#f4eee0', .03, .011).move(.075, 0, 0))
add('carrot', lathe([(0, -.095), (.008, -.085), (.022, -.01), (.029, .045), (.024, .06), (0, .062)], 20, '#ff8a2b', (0, 60, 0, 0)).rot(z=-90), [tube([(.055, 0, 0), (.085, .012 * math.cos(k * 1.3), .012 * math.sin(k * 1.3)), (.115, .03 * math.cos(k * 1.3), .03 * math.sin(k * 1.3))], .005, '#4fa648', MATTE, 6) for k in range(5)])
ap = slab([(.075 * math.cos(t), .062 * math.sin(t) - .02) for t in np.linspace(0, pi, 14)], .035, '#fbf3cf', WET, .25)

add('apple_slice',ap,trim([(.073*cos(a),.06*sin(a)-.02,0) for a in np.linspace(.04,pi-.04,26)],
                           .017,'#b32e24',WET,10).scale(.854,.789,.978).paint(lambda p,n: '#e8c38f' if n[1]<-.36 else None),
    oval((-.008,-.008,.017),(.007,.003,.002),'#64361e',seg=8))


def label_patch(p,r):
    # Wrap flat artwork around a cylindrical label (and face the quarter view).
    a = p.v[:,0]/r-.44
    p.v[:,0],p.v[:,2] = (r+p.v[:,2])*np.sin(a),(r+p.v[:,2])*np.cos(a)
    p.n = normals(p.v,p.f)
    return p


jar = cyl(.052,.11,'#a56434',SHINY).move(0,-.06,0)
peanut = join([oval((0,y,0),(.012,.013,.002),'#c48a41',seg=10) for y in (-.008,.008)],
              [oval((x,y,.002),(.002,.003,.0006),'#95562b',seg=6) for x in (-.004,.004) for y in (-.009,0,.009)])
add('peanut_butter',jar,cyl(.054,.03,'#b83128',RUBBER).move(0,.048,0),
    cyl(.0535,.056,'#e2c090',MATTE,.05).move(0,-.032,0),
    [trim([(x,.054,z),(x,.073,z)],.0018,'#db5037',seg=5) for x,_,z in ring(24,.054)],
    [torus(.053,.0025,'#1e7777',seg=28,seg2=5).move(0,y,0) for y in (-.031,.023)],
    label_patch(join(oval((0,0,0),(.03,.023,.002),'#975128',seg=16),
                     peanut.rot(z=-37).move(0,0,.002)).move(0,-.005,.0006),.0535),
    torus(.041,.0015,'#da4932',seg2=5).move(0,.078,0))

ice = box(.085,.08,.085,'#83bad7',(0,185,0,0),.28,4)
ice.col *= np.clip(.92+ice.v[:,1:2]*4,.78,1.08)
ice.paint(lambda p,n: '#acd5df' if max(abs(n))<.89 else None)
add('ice_cube',ice,[oval((x,.04,z),(r,.001,r),'#c8ecf2',seg=10) for x,z,r in
                    ((-.012,.009,.006),(.002,.014,.003),(.01,-.008,.004))])
cup = lathe([(0,-.06),(.036,-.06),(.05,.03),(.046,.03),(0,.02)],32,'#b43558',MATTE,False)
swirl = [(t,(1-t)*.036) for t in np.linspace(0,1,58)]
cream = tube([(r*cos(16*t),.034+.063*t,r*sin(16*t)) for t,r in swirl],
             [.017*(1-.33*t**2-.56*t**12) for t,r in swirl],'#e5cfaf',MATTE,10,smooth=0)
badge = label_patch(paw(CREAM).scale(.029),.044)
badge.v[:,::2] *= 1+.155*badge.v[:,1:2]/.044
add('pup_cup',cup,badge.move(0,-.012,0),torus(.048,.004,CREAM,seg2=6).move(0,.029,0),
    torus(.036,.002,CREAM,seg2=6).move(0,-.057,0),cream,
    oval((0,.049,0),(.038,.035,.038),'#d8bfa0',seg=16),
    bone('#b36b32',.042,.010).rot(z=45,y=-20).move(.011,.073,.018))
sk = blob([orb((-.03, 0, 0), .062, sy=.32), orb((.045, 0, .012), .045, sy=.40)], .0085, .02, lumpy(.004, .02), '#8e3b2a', WET)
sk.paint(lambda p, n: '#5a2418' if abs(n[1]) > .8 and int((p[0] + p[2] + 1) * 45) % 3 == 0 else ('#f0d9bd' if abs(n[1]) < .25 else None))
add('steak', sk, torus(.013, .006, '#f4eee0', MATTE, 14, 6).scale(1, 1.6, 1).move(-.04, .008, 0))
add('birthday_cake', torus(.117,.004,'#ce5373',RUBBER,32,6).move(0,-.057,0),
    torus(.084,.004,'#d89351',RUBBER,32,6).move(0,.018,0),
    [oval((x,-.008,z),(.009,.016,.009),'#f8debb',seg=8) for x,_,z in ring(22,.115)],
    cyl(.12, .075, '#f7c6d5', MATTE, .1).move(0, -.075, 0), cyl(.085, .06, '#fff6e8', MATTE, .1), [ball(.013, '#e2446c', SHINY, 10).move(*p) for p in ring(10, .105, .004)], bone('#c98d4b', .05, .012).rot(x=70).move(0, .075, 0), [join(cyl(.006, .055, c), ball(.009, '#ffcf4a', (0, 0, 255, 0), 8).scale(1, 1.6, 1).move(0, .068, 0)).move(x, .06, z) for c, x, z in (('#3f9be0', .055, .02), ('#e23b3b', -.055, .02), ('#3aa05a', 0, -.055))])
add('broccoli', blob([cap((0, -.07, 0), (0, 0, 0), .022, .026)], .008, .01, None, '#a9cf7a'), blob([orb((0, .035, 0), .042), orb((.042, .02, 0), .032), orb((-.042, .02, .0), .032), orb((0, .02, .042), .032), orb((0, .02, -.042), .032)], .0085, .01, lambda p, n: (.010 * (1 - worley(p, .02, .2)[0]), .75 + .5 * (1 - worley(p, .02, .2)[0])), '#3f8f3c'))
add('crumb', ball(.012, '#c98d4b', MATTE, 8))

# ---- odd things he finds ------------------------------------------------------------------------
sock = blob([cap((0, .08, -.03), (0, -.02, -.03), .031, .031, sx=.7), cap((0, -.035, -.025), (0, -.05, .06), .034, .028, sx=.75)], .0085, .014, None, '#e8e4dc', FUZZY)

sock.paint(lambda p,n: '#ac2927' if p[2]>.056 or (p[2]<-.049 and p[1]<-.018) else '#cdbfa8')
sock.v[:,1] = np.minimum(sock.v[:,1],.09)
add('find_sock',sock,[torus(.029,.003,c,FUZZY,22,6).scale(.71,1,1).move(0,y,-.03)
                      for y,c in ((.076,'#b33031'),(.063,TEAL),(.05,'#b33031'))],
    torus(.026,.007,'#b32f2f',FUZZY,20,8).scale(.7,1,1).move(0,.102,-.03),
    oval((0,.098,-.03),(.017,.004,.025),'#55232b',seg=12))
remote = [box(.05,.02,.19,'#25262b',RUBBER,.3),
          torus(.014,.004,'#71818a',RUBBER,18,6).move(0,.011,-.025),
          cyl(.007,.005,'#b8b9a7',seg=12).move(0,.01,-.025),
          oval((.012,.011,.075),(.008,.004,.008),'#de3628',RUBBER,10)]
for i,z in enumerate((-.076,-.06,.008,.025,.042)):
    remote += [box(.01,.006,.011,('#b1312b','#389972',GOLD)[j] if i==1 else '#8592a3',RUBBER,.25,1)
               .move(x,.011,z) for j,x in enumerate((-.013,0,.013))]
add('find_remote',*remote)


def pinecone():
    scales = [oval((0,-.006,0),(.03,.063,.03),'#45231b')]
    for k,r in enumerate((.02,.033,.039,.037,.032,.023,.012)):
        m = 6 if r<.03 else 9
        for j in range(m):
            scale = oval((0,0,0),(.017,.022,.008),'#94603b',MATTE,8,29)
            scale.col *= (.76+scale.v[:,1:2]*20)
            scales.append(scale.move(0,-.055+.017*k,r).rot(y=360*j/m+23*k))
    return join(scales)


add('find_pinecone',pinecone())
key = [torus(.024, .006, '#d9b44a', SHINY, 18, 6).rot(x=90).move(-.045, 0, 0), box(.085, .010, .006, '#d9b44a', SHINY, .3).move(.02, 0, 0), box(.008, .018, .006, '#d9b44a', SHINY, .3).move(.045, -.012, 0), box(.008, .014, .006, '#d9b44a', SHINY, .3).move(.058, -.010, 0)]
add('find_key', *key)
add('find_glasses', [torus(.026, .004, '#5a3a28', SHINY, 22, 6).rot(x=90).move(s * .034, 0, 0) for s in (1, -1)], tube([(-.009, .004, 0), (0, .009, 0), (.009, .004, 0)], .0035, '#5a3a28', SHINY, 6), [tube([(s * .06, .004, 0), (s * .063, .004, -.05), (s * .062, -.012, -.09)], .003, '#5a3a28', SHINY, 6) for s in (1, -1)])
add('find_acorn', [oval((x,y,z),(.0045,.005,.0045),'#693920',MATTE,6)
                   for y,r in ((.015,.03),(.023,.028),(.031,.022)) for x,_,z in ring(16,r)], lathe([(0, -.045), (.012, -.035), (.026, 0), (.024, .015), (0, .018)], 18, '#c08a4a', (0, 120, 0, 0)), lathe([(0, .012), (.032, .010), (.028, .028), (0, .04)], 18, '#7a5230'), tube([(0, .035, 0), (.004, .055, 0)], .004, '#6a4628', MATTE, 6, smooth=0))

spoon = lathe([(0,-.009),(.014,-.008),(.024,-.001),(.026,.007),(.024,.009),
               (.021,.007),(.015,.002),(0,-.002)],20,'#b17a44',smooth=False)
spoon.paint(lambda p,n: '#84542f' if n[1]>.2 and p[1]<.007 else None)
add('find_spoon',spoon.scale(1.22,1,.94).move(-.059,0,0),
    tube([(-.035,.001,0),(-.01,.002,0),(.077,.004,0)],[.007,.006,.01],'#ae7343',seg=10).scale(1,.64,1))
hat = lathe([(0,-.03),(.128,-.034),(.132,-.03),(.128,-.026),(.071,-.019),(.07,.013),
             (.057,.045),(.043,.056),(.018,.06),(0,.06)],36,'#c49556',MATTE,False)
add('find_hat',grain(hat,.15),cyl(.071,.024,'#90302c',MATTE,.04,32).move(0,-.015,0),
    [torus(r,.0018,'#a57741',seg=36,seg2=5).move(0,-.018-(r-.07)*.13,0) for r in (.088,.105,.122)],
    [oval((-.044+x,.006+y,.054),(.011,.01,.007),'#f0d69f',seg=8) for x,_,y in ring(6,.014)],
    ball(.01,GOLD,seg=8).move(-.044,.006,.062))
add('find_coin', [torus(.04,.0016,'#ffe078',SHINY,28,5).rot(x=90).move(0,0,s*.004) for s in SIDES], cyl(.045, .010, '#f0c040', SHINY, .3, 28).rot(x=90).move(0, 0, -.005), slab(star(5, .026, .012), .004, '#c9962a', SHINY).move(0, 0, .006))

barbs = []
for s in SIDES:
    for j in range(14):
        y = -.064+j*.01
        w = .022*(1-((j-6)/9)**2)
        shade = '#233660' if j in (2,6,9,12) else ('#3463ab' if s<0 else '#4688be')
        barbs.append(slab([(0,y),(w,y+.021),(w*.98,y+.032),(0,y+.012)],.004,shade,MATTE,.1)
                     .rot(y=180 if s<0 else 0))
add('find_feather',*barbs,trim([(0,-.1,0),(0,.055,0),(0,.097,0)],[.002,.0018,.0006],CREAM))
add('find_shell', blob([cap((0, -.02, 0), (0, .02, 0), .02, .045, sx=1.1)], .007, .01, lambda p, n: (.006 * math.cos(math.atan2(p[0], p[1] + .06) * 26), .9 + .12 * math.cos(math.atan2(p[0], p[1] + .06) * 26)), '#f2c4ae', (0, 90, 0, 0)).scale(1, 1, .55))

mug = lathe([(0,-.05),(.041,-.05),(.045,-.043),(.045,.048),(.043,.05),(.04,.048),(.037,-.04),(0,-.042)],
            28,'#217e81',SHINY,False)
add('find_mug',mug,torus(.042,.003,CREAM,seg2=6).move(0,.048,0),
    tube([(.043,.028,0),(.075,.025,0),(.075,-.022,0),(.043,-.026,0)],.008,'#217e81',SHINY,8),
    label_patch(paw(CREAM).scale(.028),.045),cyl(.04,.005,'#573125',RUBBER,seg=28).move(0,.03,0),
    [oval((x,.035,z),(r,.0015,r),'#bb804b',seg=8) for x,z,r in ((.027,.004,.005),(.021,.014,.003),(.018,-.005,.002))])
add('find_rubber_duck', join(oval((0,-.017,-.009),(.043,.041,.066),'#ffbf20',RUBBER,16), oval((0,.036,.028),(.033,.033,.033),'#ffbf20',RUBBER,16),oval((0,.001,-.065),(.017,.016,.024),'#ffbf20',RUBBER,10,28)), blob([cap((0, .036, .056), (0, .032, .075), .014, .012, sx=1.3, sy=.5)], .005, .006, None, '#ff8b2c'), eyes(.019, .048, .054, .007))
for p in (M[-1][1],): p.mat[:, 0] = 0; p.mat[:, 1] = 120
add('find_letter', box(.15, .10, .008, '#f7f1e2', MATTE, .3), tube([(-.07, .045, .005), (0, -.005, .006), (.07, .045, .005)], .002, '#c9bfa6', MATTE, 5, smooth=0), ball(.012, '#c23a3a', SHINY, 12).scale(1, 1, .4).move(0, -.003, .006))
add('find_mitten', [trim([(-.024*cos(t),.012-.024*sin(t),.014),
                          (0,.012,.019),(.024*cos(t),.012+.024*sin(t),.014)],.0025,CREAM)
                    for t in (0,pi/3,2*pi/3)],
    [torus(.034,.004,'#d7b88f',FUZZ,22,5).scale(1,1,.61).move(0,y,0) for y in (-.073,-.062)], blob([cap((0, -.03, 0), (0, .03, 0), .038, .035, sx=1), cap((.03, -.02, 0), (.055, .02, 0), .015, .015)], .0085, .012, None, '#c23a5a', FUZZ).scale(1, 1, .5), cyl(.036, .025, '#f4efe4', FUZZ).scale(1, 1, .6).move(0, -.08, 0))
add('find_chess_knight', torus(.027,.003,'#98662c',SHINY,20,6).move(0,-.04,0), eyes(.019,.031,.012,.003,GOLD), cyl(.034, .018, '#2b2622', SHINY).move(0, -.06, 0), blob([cap((0, -.04, 0), (0, .012, .0), .024, .018), cap((0, .03, 0), (0, .018, .036), .021, .012), orb((0, .032, -.004), .022), cap((0, .05, -.006), (0, .062, -.008), .007, .003)], .006, .01, None, '#2b2622', SHINY))
bulb = lathe([(0, -.045), (.02, -.035), (.027, -.005), (.016, .03), (.013, .035), (0, .035)], 20, '#d63530', (0, 210, 113, 0))
add('find_christmas_light', bulb, torus(.014,.002,GOLD,SHINY,18,5).move(0,.039,0), cyl(.014, .025, '#2f6b3f', RUBBER).move(0, .032, 0))
add('find_cone', torus(.072,.003,'#327a9b',seg2=6).move(0,.06,0), torus(.022,.004,'#327a9b',seg2=6).move(0,-.05,0), lathe([(0, -.055), (.02, -.055), (.03, .06)], 24, '#ffffff', RUBBER, False), lathe([(.018, -.055), (.075, .06), (.071, .06), (.014, -.055)], 28, '#f2f6fb', (0, 160, 0, 0), False))
vinyl = cyl(.05, .012, '#26262b', SHINY, .3, 30).rot(x=90).move(0, 0, -.006)
add('find_record', vinyl, cyl(.004,.014,INK,seg=10).rot(x=90).move(0,0,-.006), cyl(.019, .013, '#e2708f', MATTE, .1).rot(x=90).move(0, 0, -.006), torus(.036, .0012, '#4a4a52', SHINY, 24, 4).rot(x=90).move(0, 0, .0065))

boot = blob([cap((0,.058,-.03),(0,-.03,-.03),.037,.036),
             cap((0,-.045,-.025),(0,-.052,.06),.036,.030)],.009,.014,None,'#db9121',SHINY)
boot.v[:,1] = np.clip(boot.v[:,1],-.074,.075)
add('find_boot',boot,torus(.035,.005,'#1a4a58',RUBBER,24,8).move(0,.098,-.03),
    lathe([(.037,.067),(.038,.098),(.032,.098),(.031,.081),(0,.078)],24,'#224956',RUBBER,False)
    .paint(lambda p,n: '#182023' if p[1]>.075 and np.hypot(p[0],p[2])<.032 else None).move(0,0,-.03),
    torus(.037,.003,'#e9c077',seg2=5).move(0,.076,-.03),
    box(.074,.016,.145,'#183844',RUBBER,.44).move(0,-.074,.009),
    [box(.071,.005,.012,'#213138',n=1).move(0,-.082,z) for z in np.linspace(-.052,.069,6)])
add('find_trophy', slab(star(5,.018,.009,0),.004,'#ab5a1a',SHINY).rot(y=-25).move(-.016,.033,.037),
    box(.039,.015,.003,GOLD,n=1).rot(y=-25).move(-.014,-.06,.032), cyl(.034, .03, '#4a3526', SHINY).move(0, -.075, 0), lathe([(0, -.045), (.02, -.043), (.009, -.03), (.010, -.015), (.034, .01), (.043, .06), (.039, .06), (0, .02)], 26, '#f0c040', SHINY), [tube([(s * .04, .048, 0), (s * .068, .04, 0), (s * .058, .008, 0), (s * .028, .0, 0)], .005, '#f0c040', SHINY, 6) for s in (1, -1)])
add('find_yarn', ball(.05, '#a86ad0', FUZZ, 20), [tube([(.051 * math.cos(t), .051 * math.sin(t) * math.cos(a), .051 * math.sin(t) * math.sin(a)) for t in np.linspace(0, 2 * pi, 26, endpoint=False)], .005, '#c08ae4', MATTE, 5, True, 0).rot(y=a * 60) for a in np.linspace(0, 3, 7)])

def moon_craters(p,n):
    d = worley(p,.042,.17)[0]
    return (.004*cos(9*d)+.003*noise.noise(Vector(p)*80), .76+.38*d)


rock = blob([orb((0,0,0),.05),orb((.025,.01,.01),.035)],.0068,.02,moon_craters,'#645481')
for i,p in enumerate(rock.v):
    gap = worley(p,.042,.17)[0]
    if gap<.30:
        rock.col[i] = hexc('#48cbb0' if gap<.21 else '#29698a')
        rock.mat[i] = GLOW
add('find_moon_rock',rock)

roll = lathe([(.022,-.121),(.033,-.121),(.033,.121),(.022,.121),(.022,-.121)],
             28,'#c9bda9',MATTE,False).rot(z=90)
roll.paint(lambda p,n: '#655650' if np.hypot(p[1],p[2])<.023 else None)
printwork = []
for s in SIDES:
    for j in range(8):
        a = j*.27-.48
        x = .105-.009*(j%3) if j>0 else .109
        printwork.append(trim([(s*t,.033*cos(a),.033*sin(a)) for t in (.017,x)],
                              .00135 if j else .0027,'#595354'))
    printwork.append(torus(.028,.0013,'#887463',seg=24,seg2=5).rot(z=90).move(s*.121,0,0))
add('find_newspaper',roll,*printwork,torus(.034,.004,'#b42626',RUBBER,22,6).rot(z=90))

cat = [oval((0,.009,.005),(.034,.028,.0017),'#bf6226',seg=16),
       oval((0,-.001,.006),(.018,.012,.001),CREAM),
       buttons(.014,.014,.007,.0035).scale(1,1,.88),
       oval((0,.004,.007),(.004,.003,.001),INK,seg=8)]
for s in SIDES:
    cat += [slab([(-.013,0),(.013,0),(s*.008,.025)],.002,'#ba5724').move(s*.018,.024,.005),
            slab([(-.006,0),(.006,0),(s*.004,.014)],.001,'#ed997e').move(s*.02,.028,.0065)]
    for y in (0,.006):
        cat.append(trim([(s*.011,.002,.007),(s*.039,y*2-.005,.007)],.0009,INK,seg=4))
add('find_photo_cat',box(.11,.13,.005,'#e7d9b9',MATTE,.3),
    box(.09,.085,.002,'#558d98',MATTE,.2).move(0,.012,.003),*cat)
def export_toys(meshes):
    large = {'leaf_pile','bed','fancy_bed','crate_den','kiddie_pool','tunnel','agility_jump',
             'fire_hydrant','sprinkler','cardboard_box','ball_launcher','bowl'}
    assert len(meshes) == len({name for name,_ in meshes}) == 88
    # LEVI header, length-prefixed names, vertex/index counts, 32-byte
    # vertices and three unsigned shorts per triangle (see kit.write_pack).
    size = 8
    for name,p in meshes:
        assert len(p.f) < (15000 if name in large else 6000), (name,len(p.f))
        assert np.isfinite(p.v).all() and np.isfinite(p.n).all(), name
        assert p.f.min() >= 0 and p.f.max() < len(p.v) < 65536, name
        if name in large:
            assert abs(p.v[:,1].min()) < .001, name
        size += 10 + len(name.encode()) + 32*len(p.v) + 6*len(p.f)
    assert size < 6_000_000, size
    write_pack(os.path.join(HERE, '..', 'assets', 'toys.pack'), meshes)


export_toys(M)
os.makedirs(os.path.join(HERE, 'out'), exist_ok=True)
small = [i for i, (n, p) in enumerate(M) if np.abs(p.v).max() < .3]; big = [i for i in range(len(M)) if i not in small]
sheet(os.path.join(HERE, 'out', 'toys.png'), M, [(i, 25, (k % 14) * .3 - 1.95, 1.9 - (k // 14) * .32) for k, i in enumerate(small)], (1800, 1000), 4.4, .75, 1.05)
sheet(os.path.join(HERE, 'out', 'big.png'), M, [(i, 25, (k % 5) * 1.5 - 3, 2.2 - (k // 5) * 1.3) for k, i in enumerate(big)], (1500, 900), 7.6, .75, 1.6)
