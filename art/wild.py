"""The wild animals that wander onto the screen. Rebuild: sh art/run.sh art/wild.py
Each one's joints go to assets/wild.txt, which src/wild.rs animates."""
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kit import *
HERE = os.path.dirname(os.path.abspath(__file__))
Q = ['hips','spine','chest','neck','head','jaw','earL','earR','tail1','tail2','tail3','FL1','FL2','FL3','FR1','FR2','FR3','BL1','BL2','BL3','BR1','BR2','BR3']
B = ['body','neck1','neck2','head','tail','wingL1','wingL2','wingR1','wingR2','L1','L2','L3','R1','R2','R3']
pack, rigs = [], []
sm = lambda a,b,x: (lambda t: t*t*(3-2*t))(min(max((x-a)/(b-a),0),1))
mix = lambda a,b,t: tuple(np.array(a)*(1-t)+np.array(b)*t)
H = lambda c: np.array(hexc(c))
def rigid(p, b): p.b[:]=0; p.b[:,0]=b; p.w[:]=0; p.w[:,0]=1; return p
def coat(p, fn, fur=None, grain=.16, size=.03):
    """colour him point by point, with a little unevenness, and say how long his fur is"""
    for i,(v,n) in enumerate(zip(p.v,p.n)):
        k = 1+grain*noise.noise(Vector(v)/size)+grain*.6*noise.noise(Vector(v)/(size*.35))
        p.col[i] = np.clip(np.array(fn(v,n))*k,0,1)
        if fur: p.mat[i,0] = fur(v) if callable(fur) else fur
    return p
def eye(c, r, b, out, white=None, iris=None):
    """a bright eye, and the crossed-out one for afterwards"""
    out = np.array(out,float); out/=np.linalg.norm(out); c=np.array(c,float); live=[]
    if white: live.append(ball(r*1.0,white,(0,150,0,0),14).move(*c)); live.append(ball(r*.62,iris or '#120e10',(0,235,0,0),12).move(*(c+out*r*.52)))
    else: live.append(ball(r,iris or '#0e0b0d',(0,235,0,0),14).move(*c))
    up=np.array([0,1.,0]); side=np.cross(up,out); side/=np.linalg.norm(side)+1e-9; up=np.cross(out,side)
    live.append(ball(r*.27,'#ffffff',(0,60,200,0),8).move(*(c+(out*.86+up*.45+side*.25)*r*.98)))
    g=c+out*r*.95; k=r*1.02
    dead=[ball(r*.98,'#f3ece4',(0,60,0,0),12).move(*c)]
    for s in (1,-1): dead.append(tube([g+(up+side*s)*k*.72,g+out*r*.12,g-(up+side*s)*k*.72],r*.20,'#171216',MATTE,6))
    return [rigid(p,b) for p in live],[rigid(p,b) for p in dead]
def save(name, kind, joints, body, eyes, extra=()):
    live=[e for a,_ in eyes for e in a]; dead=[e for _,d in eyes for e in d]
    pack.append((name,join(body,*extra)) if extra else (name,body)); pack.append((name+'_eyes',join(*live))); pack.append((name+'_dead',join(*dead)))
    rigs.append(f'{name} {kind} '+' '.join(f'{a:.4f},{b:.4f},{c:.4f}' for a,b,c in joints)); print(name,len(pack[-3][1].f),'tris')

def quad(name, hips, chest, neck, head, tail, front, back, ears, jaw=None):
    m=lambda p:(-p[0],p[1],p[2])
    sp=tuple((np.array(hips)+chest)/2); J=[hips,sp,chest,neck,head,jaw or head,ears,m(ears),*tail]
    J+=[*front[:3],*map(m,front[:3]),*back[:3],*map(m,back[:3])]
    return J
def legs(front, back, rf, rb, k=.02, paw=None):
    """tapering legs: rf, rb are radii at shoulder, elbow, wrist, toe"""
    out=[]
    for s,a,b in ((1,11,17),(-1,14,20)):
        f=[(p[0]*s,p[1],p[2]) for p in front]; h=[(p[0]*s,p[1],p[2]) for p in back]
        for q,r,o in ((f,rf,a),(h,rb,b)):
            for j in range(3): out.append(cap(q[j],q[j+1],r[j],r[j+1],o+j,k=k*(1.6 if j==0 else .7)))
    return out
def hooves(front, back, r, col):
    out=[]
    for s,a,b in ((1,13,19),(-1,16,22)):
        for p,o in ((front[3],a),(back[3],b)):
            for d in (-1,1): out.append(rigid(cyl(r*.72,r*1.5,col,(0,110,0,0),.3,10,r*.52).scale(1,1,1.35).move(p[0]*s+d*r*.40,0,p[2]+r*.25),o))
    return out
def ear(base, tip, r, r2, b, outer, inner, flat=.35, fur=60, twist=0):
    """a leaf-shaped ear, pale on the inside"""
    base,tip=np.array(base,float),np.array(tip,float); L=np.linalg.norm(tip-base); s=1 if base[0]>0 else -1
    rows=[(0,.55),(.18,.92),(.42,1.),(.68,.78),(.88,.42),(1.,.06)]; out=[]
    for k,(col,g,dz,f) in enumerate(((outer,1,0,fur),(inner,.70,r*flat*.55,18))):
        p=lathe([(r*w*g+(r2*0),t*L*(1 if k==0 else .9)+(.03*L if k else 0)) for t,w in rows],16,col,(f,24,0,0)).scale(1,1,flat).move(0,0,dz)
        d=(tip-base)/L; ax=math.degrees(math.atan2(d[2],d[1])); az=math.degrees(math.asin(np.clip(-d[0],-1,1)))
        out.append(rigid(p.rot(y=twist*s).rot(z=az).rot(x=ax).move(*base),b))
    return out
def nose(c, r, col='#1b1618', b=4, sx=1.25): return rigid(ball(r,col,(0,190,0,0),14).scale(sx,.85,.8).move(*c),b)
def whiskers(c, L, b=4, col='#d9d2ca', n=3):
    return [rigid(tube([(c[0]*s,c[1]+k*.004,c[2]),(c[0]*s+s*L*.55,c[1]+(k-.6)*L*.10,c[2]-L*.05),(c[0]*s+s*L,c[1]+(k-1.4)*L*.17,c[2]-L*.22)],L*.010,col,MATTE,4,smooth=3),b) for s in (1,-1) for k in range(n)]

# ---- bunny
def bunny():
    f=[(.045,.135,.085),(.045,.085,.070),(.040,.042,.100),(.040,.018,.130)]; h=[(.066,.155,-.095),(.090,.090,-.020),(.082,.036,-.135),(.080,.020,-.010)]
    J=quad('bunny',(0,.175,-.10),(0,.150,.070),(0,.195,.118),(0,.265,.150),[(0,.175,-.195),(0,.19,-.22),(0,.20,-.23)],f,h,(.026,.325,.135),(0,.235,.190))
    P=[cap((0,.175,-.105),(0,.168,.0),.112,.098,0,1),cap((0,.165,.0),(0,.155,.075),.095,.080,1,2),cap((0,.17,.09),(0,.24,.140),.066,.055,3,k=.04),
       orb((0,.268,.155),.070,4,sx=.95),cap((0,.255,.175),(0,.243,.212),.050,.034,4,k=.03),orb((.026,.236,.200),.025,4,k=.02),orb((-.026,.236,.200),.025,4,k=.02),orb((0,.182,-.222),.044,8,k=.012)]
    P+=[orb((s*.066,.125,-.075),.080,b,sx=.72,k=.03) for s,b in ((1,17),(-1,20))]+legs(f,h,(.040,.027,.020,.022),(.050,.034,.024,.026))
    fur,wh=H('#a5815e'),H('#f5ede1')
    def c(v,n):
        x,y,z=v
        if z<-.185 and y>.14: return mix(fur,wh,sm(-.20,-.225,z))
        t=max(sm(.10,.06,y)*(z<.1)*.6, sm(-.2,-.75,n[1])*.9, sm(.235,.215,y)*sm(.17,.20,z), sm(.045,.028,math.hypot(abs(x)-.047,y-.285,)) *.55*(z>.14))
        return mix(fur*(1.0-.22*sm(.2,.28,y)*(z<.05)),wh,min(t,1))
    p=coat(blob(P,.0085,.03,None,'#ffffff',(110,20,0,0),soft=.02),c,lambda v:(150 if v[2]<-.19 else 105)*(1-.75*sm(.19,.215,v[2])))
    ex=[]
    for s,b in ((1,6),(-1,7)): ex+=ear((s*.026,.322,.140),(s*.052,.515,.105),.031,.0,b,'#9b7855','#eeb7a8',.34,50,18)
    ex+=[nose((0,.253,.243),.0085,'#d98a86')]+whiskers((.022,.240,.226),.075)+[rigid(box(.013,.016,.005,'#fffdf4',SHINY,.3).move(0,.222,.226),4)]
    save('bunny','quad',J,p,[eye((s*.055,.283,.180),.0165,4,(s*1,.12,.55),iris='#1c100c') for s in (1,-1)],ex)

def squirrel():
    f=[(.036,.128,.060),(.040,.085,.050),(.036,.045,.075),(.036,.014,.095)]; h=[(.050,.120,-.065),(.066,.070,-.020),(.058,.034,-.090),(.056,.014,-.030)]
    J=quad('squirrel',(0,.135,-.075),(0,.140,.050),(0,.170,.080),(0,.212,.108),[(0,.140,-.135),(0,.215,-.210),(0,.345,-.205)],f,h,(.028,.255,.095),(0,.190,.140))
    P=[cap((0,.133,-.072),(0,.138,.0),.074,.064,0,1),cap((0,.138,.0),(0,.142,.052),.062,.052,1,2),cap((0,.150,.062),(0,.200,.100),.043,.038,3),orb((0,.214,.112),.049,4),cap((0,.205,.125),(0,.192,.160),.033,.018,4,k=.022),
       orb((.020,.196,.138),.019,4,k=.015),orb((-.020,.196,.138),.019,4,k=.015),
       cap((0,.135,-.125),(0,.190,-.200),.030,.044,8,9,k=.012),cap((0,.190,-.200),(0,.320,-.205),.046,.058,9,10,k=.02),cap((0,.320,-.205),(0,.400,-.265),.056,.036,10,k=.02),orb((0,.385,-.300),.030,10,k=.02)]
    P+=[orb((s*.048,.098,-.055),.050,b,sx=.72,k=.022) for s,b in ((1,17),(-1,20))]+legs(f,h,(.026,.018,.013,.014),(.032,.022,.015,.017),.014)
    r,wh=H('#b3622c'),H('#fbeee0')
    def c(v,n):
        x,y,z=v; t=max(sm(-.25,-.8,n[1])*(z>-.12 and y<.2), sm(.12,.09,y)*sm(.02,.06,z)*.0, sm(.190,.172,y)*sm(.05,.09,z)); 
        k=1+.28*sm(.25,.40,y)*(z<-.15) if z<-.15 else 1-.15*sm(.17,.2,y)*(z<.04)
        return mix(r*k,wh,min(1,t))
    p=coat(blob(P,.0068,.022,None,'#ffffff',(90,20,0,0),soft=.016),c,lambda v:235 if v[2]<-.17 else 78*(1-.7*sm(.13,.155,v[2])))
    ex=[]
    for s,b in ((1,6),(-1,7)): ex+=ear((s*.028,.250,.100),(s*.040,.300,.088),.017,0,b,'#a45526','#e9b48f',.4,70,20)
    ex+=[nose((0,.199,.177),.0065,'#4b2a22')]+whiskers((.016,.192,.160),.055)+[rigid(box(.011,.013,.004,'#fff6df',SHINY,.3).move(0,.178,.164),4)]
    save('squirrel','quad',J,p,[eye((s*.040,.226,.130),.0125,4,(s*1,.15,.6)) for s in (1,-1)],ex)

def mouse():
    f=[(.026,.060,.040),(.030,.038,.032),(.027,.020,.048),(.027,.008,.062)]; h=[(.034,.058,-.040),(.044,.036,-.012),(.038,.018,-.055),(.038,.008,-.018)]
    J=quad('mouse',(0,.070,-.045),(0,.064,.035),(0,.078,.060),(0,.090,.078),[(0,.055,-.100),(0,.030,-.180),(0,.040,-.265)],f,h,(.028,.120,.070),(0,.078,.105))
    P=[cap((0,.068,-.045),(0,.066,.0),.053,.047,0,1),cap((0,.066,.0),(0,.064,.040),.046,.036,1,2),cap((0,.070,.045),(0,.086,.072),.032,.030,3),orb((0,.090,.082),.034,4),cap((0,.086,.092),(0,.078,.130),.024,.009,4,k=.014)]
    P+=[orb((s*.036,.045,-.035),.032,b,sx=.7,k=.014) for s,b in ((1,17),(-1,20))]+legs(f,h,(.018,.012,.009,.009),(.022,.014,.010,.011),.01)
    g,wh=H('#8d8a92'),H('#efe6e2')
    p=coat(blob(P,.0052,.016,None,'#ffffff',(48,20,0,0),soft=.012),lambda v,n:mix(H('#e8a9a4') if v[1]<.018 else g,wh,sm(-.1,-.7,n[1])*.85*(v[1]>.018)),lambda v:0 if v[1]<.018 else 50*(1-.8*sm(.10,.125,v[2])))
    t=tube([(0,.062,-.090),(0,.045,-.125),(0,.024,-.180),(0,.030,-.235),(0,.052,-.290)],[.0085,.0075,.006,.0045,.0025],'#e0a29d',(0,40,0,0),8)
    for i,v in enumerate(t.v): k=sm(-.10,-.18,v[2]); q=sm(-.18,-.26,v[2]); t.b[i]=(8,9,10,0); t.w[i]=((1-k),k*(1-q),k*q,0)
    ex=[t]
    for s,b in ((1,6),(-1,7)): ex+=ear((s*.024,.112,.074),(s*.052,.168,.062),.031,0,b,'#85828a','#efb4ae',.22,14,24)
    ex+=[nose((0,.080,.140),.0055,'#e58e90')]+whiskers((.010,.078,.126),.052)
    save('mouse','quad',J,p,[eye((s*.0255,.099,.102),.0088,4,(s*1,.2,.75)) for s in (1,-1)],ex)

def raccoon():
    f=[(.072,.235,.110),(.076,.150,.085),(.070,.075,.115),(.070,.022,.140)]; h=[(.086,.235,-.140),(.108,.140,-.070),(.094,.070,-.175),(.092,.022,-.110)]
    J=quad('raccoon',(0,.265,-.145),(0,.245,.100),(0,.285,.165),(0,.335,.215),[(0,.250,-.265),(0,.235,-.370),(0,.260,-.480)],f,h,(.066,.405,.190),(0,.290,.275))
    P=[cap((0,.265,-.145),(0,.262,-.01),.140,.128,0,1),cap((0,.260,-.01),(0,.245,.105),.126,.108,1,2),cap((0,.262,.130),(0,.320,.200),.085,.074,3),orb((0,.335,.225),.088,4,sx=1.10,sy=.95),orb((.045,.312,.232),.052,4,k=.03),orb((-.045,.312,.232),.052,4,k=.03),cap((0,.318,.270),(0,.300,.340),.044,.022,4,k=.026),
       cap((0,.250,-.255),(0,.232,-.370),.052,.060,8,9,k=.02),cap((0,.232,-.370),(0,.265,-.505),.060,.040,9,10,k=.02)]
    P+=[orb((s*.080,.190,-.120),.090,b,sx=.72,k=.035) for s,b in ((1,17),(-1,20))]+legs(f,h,(.050,.036,.027,.028),(.060,.040,.028,.032),.022)
    g,dk,wh=H('#7f7a78'),H('#1d1a1c'),H('#eee7df')
    def c(v,n):
        x,y,z=v
        if z<-.27: return dk if math.sin((z+.27)*math.tau/.074)>.15 or z<-.49 else H('#a29a92')
        if z>.17 and y>.25:
            d=math.hypot((abs(x)-.040)/1.35,(y-.342+.22*(abs(x)-.03))/.80)
            mask=sm(.036,.027,d)*(z>.24); brow=sm(.366,.378,y)*sm(.402,.388,y)*(z>.24); muzzle=sm(.27,.30,z)*sm(.040,.028,abs(y-.305)) 
            base=mix(g,wh,max(brow,muzzle*.95*(abs(x)>.012 or y<.31))); return mix(base,dk,mask)
        return mix(g*(1-.28*sm(.30,.39,y)),dk,sm(.115,.07,y))
    p=coat(blob(P,.0115,.034,None,'#ffffff',(140,20,0,0),soft=.026),c,lambda v:(205 if v[2]<-.27 else 150*(1-.72*sm(.24,.30,v[2])*(v[1]>.25)))*(1-.7*sm(.09,.04,v[1])),.2)
    ex=[]
    for s,b in ((1,6),(-1,7)): ex+=ear((s*.062,.395,.200),(s*.082,.462,.190),.034,0,b,'#d8d0c8','#2a2527',.42,60,22)
    ex+=[nose((0,.313,.366),.0135)]+whiskers((.022,.298,.340),.075)
    save('raccoon','quad',J,p,[eye((s*.041,.345,.295),.0125,4,(s*.45,.12,1)) for s in (1,-1)],ex)

def skunk():
    f=[(.055,.180,.085),(.058,.115,.065),(.054,.058,.090),(.054,.018,.110)]; h=[(.066,.185,-.110),(.084,.110,-.055),(.074,.054,-.135),(.072,.018,-.085)]
    J=quad('skunk',(0,.205,-.115),(0,.185,.080),(0,.215,.130),(0,.240,.170),[(0,.215,-.205),(0,.330,-.270),(0,.460,-.245)],f,h,(.046,.290,.155),(0,.210,.215))
    P=[cap((0,.205,-.115),(0,.200,-.01),.108,.098,0,1),cap((0,.200,-.01),(0,.185,.085),.096,.082,1,2),cap((0,.200,.100),(0,.235,.158),.064,.056,3),orb((0,.244,.178),.062,4),cap((0,.234,.200),(0,.218,.262),.042,.017,4,k=.03),
       cap((0,.215,-.195),(0,.330,-.275),.040,.070,8,9,k=.02),cap((0,.330,-.275),(0,.470,-.240),.074,.066,9,10,k=.02),cap((0,.470,-.240),(0,.525,-.165),.060,.030,10,k=.02)]
    P+=[orb((s*.060,.150,-.095),.070,b,sx=.72,k=.03) for s,b in ((1,17),(-1,20))]+legs(f,h,(.038,.027,.021,.022),(.046,.030,.022,.024),.018)
    dk,wh=H('#1b191d'),H('#f6f2ea')
    def c(v,n):
        x,y,z=v
        if z<-.215 and y>.24: return mix(dk,wh,max(sm(.026,.012,abs(abs(x)-.030)),sm(.44,.49,y)))
        if z>.11: return mix(dk,wh,max(sm(.013,.007,abs(x))*(z<.255)*(y>.235),sm(.040,.022,abs(x))*(z<.16)*(y>.25)))
        return mix(dk,wh,sm(.022,.011,abs(abs(x)-.040))*sm(.0,.25,n[1])*(y>.2))
    p=coat(blob(P,.0095,.03,None,'#ffffff',(140,24,0,0),soft=.022),c,lambda v:250 if v[2]<-.21 and v[1]>.22 else 150*(1-.88*sm(.17,.215,v[2]))*(1-.6*sm(.07,.03,v[1])),.12)
    ex=[]
    for s,b in ((1,6),(-1,7)): ex+=ear((s*.044,.285,.160),(s*.056,.318,.152),.021,0,b,'#1b191d','#5a4a4d',.45,40,22)
    ex+=[nose((0,.225,.281),.0105,'#3a2c30')]
    save('skunk','quad',J,p,[eye((s*.036,.258,.230),.0145,4,(s*.75,.2,.9),iris='#2a1712') for s in (1,-1)],ex)

def fox():
    f=[(.062,.385,.165),(.064,.255,.140),(.060,.125,.165),(.060,.022,.185)]; h=[(.068,.400,-.195),(.080,.260,-.125),(.070,.150,-.240),(.068,.022,-.205)]
    J=quad('fox',(0,.435,-.205),(0,.415,.150),(0,.475,.225),(0,.570,.290),[(0,.430,-.300),(0,.350,-.430),(0,.330,-.580)],f,h,(.050,.645,.265),(0,.525,.360))
    P=[cap((0,.435,-.205),(0,.440,-.03),.098,.090,0,1),cap((0,.440,-.03),(0,.415,.155),.090,.112,1,2),cap((0,.440,.185),(0,.550,.270),.088,.066,3),orb((0,.575,.300),.076,4,sx=1.06),orb((.040,.550,.310),.044,4,k=.03),orb((-.040,.550,.310),.044,4,k=.03),cap((0,.560,.345),(0,.535,.450),.040,.015,4,k=.032),
       cap((0,.430,-.290),(0,.350,-.425),.040,.066,8,9,k=.02),cap((0,.350,-.425),(0,.325,-.590),.072,.058,9,10,k=.02),cap((0,.325,-.590),(0,.345,-.690),.054,.016,10,k=.02)]
    P+=[orb((s*.064,.345,-.185),.076,b,sx=.68,k=.035) for s,b in ((1,17),(-1,20))]+legs(f,h,(.045,.029,.021,.023),(.056,.033,.021,.024),.02)
    o,wh,dk=H('#d2622a'),H('#fbf1e4'),H('#231c1d')
    def c(v,n):
        x,y,z=v
        if z<-.28 and y<.47: return mix(o*(1-.12*sm(-.4,-.55,z)),wh,sm(-.575,-.625,z))
        if z>.22 and y>.42: return mix(o,wh,max(sm(.548,.528,y)*sm(.24,.30,z),sm(.026,.05,abs(x))*sm(.575,.545,y)*(z>.29),sm(.50,.44,y)*sm(.24,.28,z)))
        t=sm(.45,.40,y)*sm(.17,.24,z); return mix(mix(o,wh,max(t,sm(-.45,-.9,n[1])*.8*(y>.3))),dk,sm(.215,.145,y))
    p=coat(blob(P,.0115,.034,None,'#ffffff',(110,20,0,0),soft=.026),c,lambda v:(225 if v[2]<-.31 and v[1]<.45 else 118+60*sm(.18,.25,v[2])*(v[1]<.5))*(1-.90*sm(.30,.35,v[2])*(v[1]>.5))*(1-.72*sm(.22,.14,v[1])))
    ex=[]
    for s,b in ((1,6),(-1,7)): ex+=ear((s*.046,.630,.275),(s*.074,.760,.255),.041,0,b,'#c65a26','#f0dccb',.36,44,20); ex.append(rigid(ball(.014,'#231c1d',(40,20,0,0),10).scale(.9,1.5,.5).move(s*.073,.750,.254),b))
    ex+=[nose((0,.542,.466),.0125)]+whiskers((.016,.530,.430),.080)
    save('fox','quad',J,p,[eye((s*.039,.590,.366),.0175,4,(s*.62,.15,1),iris='#3a1a06') for s in (1,-1)],ex)

def deer():
    f=[(.085,.735,.235),(.086,.520,.205),(.078,.300,.240),(.078,.060,.245)]; h=[(.092,.760,-.315),(.102,.540,-.225),(.088,.345,-.390),(.086,.060,-.350)]
    J=quad('deer',(0,.815,-.315),(0,.775,.215),(0,.880,.320),(0,1.165,.435),[(0,.850,-.460),(0,.815,-.510),(0,.780,-.535)],f,h,(.066,1.235,.405),(0,1.110,.515))
    P=[cap((0,.815,-.315),(0,.790,-.04),.142,.136,0,1),cap((0,.790,-.04),(0,.780,.215),.138,.150,1,2),cap((0,.810,.260),(0,1.00,.375),.112,.074,2,3,sx=.82,k=.05),cap((0,1.00,.375),(0,1.150,.430),.072,.066,3,4,sx=.86),
       orb((0,1.170,.450),.080,4,sx=.92),cap((0,1.150,.490),(0,1.085,.640),.056,.036,4,k=.035,sx=.92),orb((0,1.082,.640),.038,4,k=.02),cap((0,.848,-.450),(0,.775,-.535),.036,.018,8,9,k=.02)]
    P+=[orb((s*.085,.690,-.300),.115,b,sx=.62,k=.05) for s,b in ((1,17),(-1,20))]+legs(f,h,(.070,.040,.024,.021),(.080,.046,.026,.022),.03)
    br,wh,dk=H('#a8713f'),H('#f8eedd'),H('#4b3222')
    def c(v,n):
        x,y,z=v
        if z>.36 and y>1.02: 
            t=max(sm(1.095,1.075,y)*sm(.45,.55,z)*.9, sm(.040,.028,math.hypot(abs(x)-.060,y-1.182))*.7*(z>.43), sm(.585,.61,z)*sm(.655,.64,z)*.8); return mix(mix(br,wh,t),dk,sm(.655,.668,z))
        spot=0
        if -.42<z<.16 and y>.76 and abs(x)>.045:
            q=Vector((math.copysign(3,x),v[1]/.095,v[2]/.095)); d,_=noise.voronoi(q); spot=sm(.40,.22,d[0])*sm(.74,.80,y)*.8
        t=max(spot, sm(-.35,-.85,n[1])*(y>.55), sm(-.41,-.46,z)*(abs(x)<.085)*(y>.66), sm(1.04,.97,y)*sm(.40,.44,z)*sm(.88,.94,y))
        return mix(mix(br*(1-.18*sm(.88,.96,y)*(z<.25)),wh,min(1,t)),dk,.75*sm(.17,.09,y))
    p=coat(blob(P,.0145,.05,None,'#ffffff',(74,20,0,0),soft=.04),c,lambda v:(150 if v[2]<-.44 else 74)*(1-.7*sm(.50,.60,v[2])*(v[1]>1))*(1-.6*sm(.3,.15,v[1])),.10,.05)
    ex=[]
    for s,b in ((1,6),(-1,7)):
        ex+=ear((s*.062,1.225,.415),(s*.205,1.300,.370),.050,0,b,'#9a6638','#f2d9c6',.34,40,8)
        a=lambda pts,r: rigid(tube([(s*x,y,z) for x,y,z in pts],r,'#cdb18a',(0,70,0,0),8),4)
        ex+=[a([(.034,1.235,.430),(.070,1.330,.395),(.140,1.430,.380),(.165,1.560,.420),(.140,1.660,.480)],[.016,.0145,.013,.011,.005]),a([(.060,1.315,.400),(.062,1.375,.445),(.052,1.430,.480)],[.011,.009,.004]),a([(.145,1.440,.382),(.205,1.500,.360),(.225,1.580,.350)],[.011,.009,.004]),a([(.166,1.560,.420),(.215,1.625,.420),(.222,1.690,.430)],[.010,.008,.004])]
    ex+=[nose((0,1.092,.676),.020,'#1b1618',4,1.3)]+hooves(f,h,.024,'#2a211e')
    save('deer','quad',J,p,[eye((s*.066,1.182,.487),.0185,4,(s*1,.15,.55)) for s in (1,-1)],ex)

def frog():
    f=[(.056,.080,.055),(.086,.052,.040),(.076,.020,.072),(.080,.009,.105)]; h=[(.050,.075,-.055),(.118,.088,.010),(.104,.030,-.080),(.128,.009,-.005)]
    J=quad('frog',(0,.082,-.060),(0,.096,.035),(0,.108,.060),(0,.118,.078),[(0,.06,-.11),(0,.06,-.115),(0,.06,-.12)],f,h,(.040,.160,.080),(0,.100,.100))
    P=[cap((0,.080,-.060),(0,.092,.0),.050,.062,0,1,sx=1.15),cap((0,.092,.0),(0,.098,.040),.062,.062,1,2,sx=1.15),orb((0,.112,.085),.056,4,sx=1.34,sy=.84),orb((0,.098,.108),.046,4,sx=1.42,sy=.62)]
    P+=[orb((s*.041,.150,.086),.0235,4,k=.012) for s in (1,-1)]+legs(f,h,(.024,.016,.012,.012),(.038,.029,.016,.013),.014)
    for s,b,w in ((1,13,19),(-1,16,22)):
        for d in (-.5,0,.5):
            P.append(cap((s*.080,.009,.100),(s*(.080+.034*math.sin(d)),.006,.100+.034*math.cos(d)),.0065,.0075,b,k=.006)); P.append(cap((s*.126,.009,-.010),(s*(.132+.056*math.sin(d+.15)),.006,-.010+.056*math.cos(d+.15)),.008,.0085,w,k=.007))
    g,y_,dk=H('#5cab3b'),H('#f0eda6'),H('#2f6f2a')
    def c(v,n):
        d,_=noise.voronoi(Vector(v)/.030); t=max(sm(.0,-.5,n[1]),sm(.092,.078,v[1])*sm(.10,.13,v[2])); s=sm(.32,.22,d[0])*sm(.2,.6,n[1])*.8
        lips=sm(.0045,.0020,abs(v[1]-.096-.25*max(0,abs(v[0])-.02)))*(v[2]>.105)
        return mix(mix(mix(g,dk,s),y_,t),H('#28501f'),lips)
    p=coat(blob(P,.0052,.016,None,'#ffffff',(0,170,0,0),soft=.012),c,None,.07)
    save('frog','quad',J,p,[eye((s*.046,.155,.096),.0185,4,(s*.75,.15,.8),white='#f3c83a',iris='#151014') for s in (1,-1)])

def bird(name, body, n1, n2, head, tail, wing, wing2, leg, m=lambda p:(-p[0],p[1],p[2])):
    return [body,n1,n2,head,tail,wing,wing2,m(wing),m(wing2),*leg,*map(m,leg)]
def feather(root, tip, w, cols, b, th=.006):
    """one feather, striped along its length"""
    root,tip=np.array(root,float),np.array(tip,float); d=tip-root; L=np.linalg.norm(d); d/=L; out=[]
    side=np.cross(d,[0,0,1]); side/=np.linalg.norm(side)+1e-9; nn=np.cross(side,d); v=[];f=[];cl=[]; R=14
    for i in range(R+1):
        t=i/R; ww=w*(math.sin(math.pi*min(1,.12+t*.78))**.7)*(1 if t<.93 else .75); c=root+d*L*t
        for k,(a,h) in enumerate(((-1,0),(0,1),(1,0),(0,-1))): v.append(c+side*a*ww+nn*h*th*(1-.5*t)); cl.append(hexc(cols[min(len(cols)-1,int(t*len(cols)))]))
        if i:
            for k in range(4):
                p,q=(i-1)*4+k,(i-1)*4+(k+1)%4; f+=[[p,q,p+4],[q,q+4,p+4]]
    p=Part(v,f); p.col=np.array(cl); p.mat[:]=(0,60,0,0); return rigid(p,b)
def bird_leg(leg, s, o, col, r, web=False, toe=.05):
    pts=[(p[0]*s,p[1],p[2]) for p in leg]; out=[rigid(tube(pts[0:2],[r*1.5,r],col,MATTE,8,smooth=0),o),rigid(tube(pts[1:3],r,col,(0,60,0,0),8,smooth=0),o+1)]
    c=np.array(pts[2])
    for a in (-.5,0,.5,math.pi):
        L=toe*(.55 if a==math.pi else 1); out.append(rigid(tube([c,(c[0]+math.sin(a)*L,.006,c[2]+math.cos(a)*L)],[r*.95,r*.7],col,(0,60,0,0),6,smooth=0),o+2))
    if web: out.append(rigid(Part([c+[0,-.004,0],(c[0]+math.sin(.5)*toe,.005,c[2]+math.cos(.5)*toe),(c[0],.005,c[2]+toe*.9),(c[0]-math.sin(.5)*toe,.005,c[2]+math.cos(.5)*toe),c+[0,-.012,0]],[[0,2,1],[0,3,2],[4,1,2],[4,2,3]],col),o+2))
    return out
def wing_(s, a, b2, c1, c2, b, r=.05, L=.2, blue=None):
    sh=np.array([a[0]*s,a[1],a[2]]); P=[cap(sh,sh+[s*.010,-.02,-L*.55],r,r*.72,b,sx=.42),cap(sh+[s*.010,-.02,-L*.55],sh+[0,.0,-L],r*.72,r*.18,b,b+1,sx=.36)]
    def c(v,n):
        z=(sh[2]-v[2])/L
        if blue is not None and .52<z<.72 and v[1]<sh[1]-.012: return H(blue)
        return mix(H(c1),H(c2),sm(.5,.95,z)*.9+.1*math.sin(z*40))
    return coat(blob(P,.0085,.02,None,'#ffffff',(20,50,0,0),soft=.02),c,None,.08)
def duck():
    leg=[(.042,.105,-.010),(.046,.055,-.018),(.046,.012,-.005)]
    J=bird('duck',(0,.165,-.02),(0,.215,.085),(0,.300,.118),(0,.372,.122),(0,.195,-.155),(.088,.205,.055),(.090,.190,-.070),leg)
    P=[cap((0,.160,-.075),(0,.165,.035),.098,.100,0,sx=.98,sy=.95),orb((0,.172,.075),.080,0,k=.04),cap((0,.180,-.120),(0,.225,-.205),.058,.018,0,4,k=.04),cap((0,.205,.092),(0,.300,.118),.052,.036,1,2,k=.03),cap((0,.300,.118),(0,.365,.124),.036,.040,2,3,k=.02),orb((0,.376,.130),.049,3,k=.02)]
    gr,wh,br,gy=H('#12603f'),H('#f7f4ee'),H('#6d3f28'),H('#c4bfb8')
    def c(v,n):
        x,y,z=v
        if y>.285: return gr*(1+.35*sm(.2,.8,n[1]))
        if y>.262 and z>.05: return wh
        if z>.045 and y>.1: return mix(gy,br,sm(.045,.075,z))
        if z<-.150: return mix(H('#2a2628'),wh,sm(-.17,-.20,z))
        return mix(gy,wh,sm(-.3,-.8,n[1]))
    p=coat(blob(P,.0095,.028,None,'#ffffff',(34,60,0,0),soft=.02),c,None,.07)
    bill=blob([cap((0,.366,.165),(0,.352,.225),.021,.016,3,sx=1.35,sy=.62),orb((0,.350,.228),.019,3,sx=1.35,sy=.45)],.005,.012,None,'#eeb02d',(0,110,0,0),soft=.02)
    curl=[rigid(tube([(d,.222,-.195),(d*1.2,.262,-.212),(d*1.1,.268,-.180)],[.009,.007,.003],'#2a2628',MATTE,6),4) for d in (.007,-.007)]
    ex=[rigid(bill,3),*curl]+[w for s,o in ((1,5),(-1,7)) for w in [wing_(s,(.078,.205,.060),None,'#8d847d','#4a4243',o,.056,.215,'#2f55b8')]]+[q for s,o in ((1,9),(-1,12)) for q in bird_leg(leg,s,o,'#ee8426',.0095,True,.058)]
    save('duck','bird',J,p,[eye((s*.040,.386,.150),.0095,3,(s*1,.1,.6)) for s in (1,-1)],ex)
def turkey():
    leg=[(.060,.235,-.01),(.066,.120,-.025),(.066,.014,.0)]
    J=bird('turkey',(0,.340,-.02),(0,.420,.135),(0,.530,.170),(0,.630,.180),(0,.385,-.180),(.140,.390,.060),(.140,.350,-.110),leg)
    P=[cap((0,.335,-.100),(0,.345,.050),.160,.165,0),orb((0,.350,.105),.125,0,k=.06),cap((0,.360,-.170),(0,.390,-.230),.095,.060,0,4,k=.05),cap((0,.400,.140),(0,.510,.168),.070,.036,1,2,k=.04)]+[cap((s*.060,.260,-.01),(s*.066,.160,-.022),.052,.026,o,k=.03) for s,o in ((1,9),(-1,12))]
    a,b_=H('#4a2f22'),H('#9a5a2c')
    def c(v,n):
        w=.5+.5*math.sin(v[2]*95+math.sin(v[0]*60)*1.2+v[1]*70); return mix(mix(a,b_,w*.6),H('#1f3a34'),.35*sm(.42,.36,v[1])*w)
    p=coat(blob(P,.0135,.045,None,'#ffffff',(46,110,0,0),soft=.03),c,None,.10)
    neck=blob([cap((0,.495,.165),(0,.610,.180),.029,.030,2,3),orb((0,.636,.190),.040,3,sx=.9)],.0065,.016,lambda p,n:(.0035*max(0,noise.noise(Vector(p)/.011)),1+.2*noise.noise(Vector(p)/.011)),'#ffffff',(0,70,0,0),soft=.02)
    coat(neck,lambda v,n:mix(H('#c93a35'),H('#7fa9cf'),sm(.575,.625,v[1])),None,.08)
    ex=[neck,rigid(cap_part((0,.632,.222),(0,.612,.262),.015,.005,'#e2b64b'),3),rigid(blob([cap((0,.606,.212),(0,.545,.222),.013,.017,0,sx=.6),orb((0,.535,.222),.017,0,sx=.6)],.005,.01,None,'#d42f2e',(0,90,0,0)),3),rigid(tube([(.0,.655,.224),(.014,.640,.246),(.018,.600,.250)],[.008,.007,.005],'#d42f2e',(0,90,0,0),7),3)]
    for row,(n,R,cols,zz) in enumerate(((15,.345,['#3b251b','#8a4e27','#3b251b','#8a4e27','#2b1b15','#f3e6cf'],-.215),(11,.250,['#3b251b','#1f4a41','#7c4524','#2b1b15','#c98a45'],-.190))):
        for k in range(n):
            t=(k/(n-1)-.5)*2.75; ex.append(feather((math.sin(t)*.05,.385+math.cos(t)*.04,zz+.012*(k%2)),(math.sin(t)*R,.385+math.cos(t)*R,zz-.055+.012*(k%2)),.046 if row==0 else .040,cols,4))
    ex+=[wing_(s,(.128,.400,.080),None,'#5a3724','#d9c4a4',o,.092,.290) for s,o in ((1,5),(-1,7))]+[q for s,o in ((1,9),(-1,12)) for q in bird_leg(leg,s,o,'#c9775c',.0125,False,.085)]
    save('turkey','bird',J,p,[eye((s*.030,.644,.208),.0085,3,(s*1,.1,.5)) for s in (1,-1)],ex)
def cap_part(a,b,ra,rb,col): return tube([a,b],[ra,rb],col,(0,110,0,0),10,smooth=0)

def snake():
    N=18; L=1.55; z=lambda k:.62-L*k/(N-1); J=[(0,.034,z(k)) for k in range(N)]   # 0 is his neck, 17 the tip of his tail
    J+=[(0,.040,.66),(0,.034,.70)]                                               # head, tongue
    R=lambda t:.036*(1-.30*math.exp(-(t/.05)**2))*(1-sm(.45,1.0,t))**.8+.004; m,seg=150,16; v=[];f=[];col=[];bb=[];ww=[]
    for i in range(m+1):
        t=i/m; r=R(t); zz=.62-L*t; k=t*(N-1); a=min(int(k),N-2); w=k-a
        for j in range(seg):
            q=math.tau*j/seg; y=math.sin(q); v.append((r*math.cos(q),max(.002,.034+r*y*.92),zz)); s=zz*math.tau/.125
            dia=abs(math.sin(s*.5))*1.35-abs(math.cos(q))*1.0; base=H('#7f9a3c') if dia<.42 else H('#5a3a1f'); base=H('#e8dfa6') if .30<dia<.42 else base
            col.append(mix(base,H('#efe7bf'),sm(-.15,-.6,y))*np.array(1+.10*math.sin(j*math.pi)*1)); bb.append((a,a+1,0,0)); ww.append((1-w,w,0,0))
        if i: f+=[x for j in range(seg) for p,q in [((i-1)*seg+j,(i-1)*seg+(j+1)%seg)] for x in ([p,q,p+seg],[q,q+seg,p+seg])]
    b=Part(v,f); b.col=np.array(col); b.mat[:]=(0,150,0,0); b.b=np.array(bb); b.w=np.array(ww)
    if (b.n*(b.v-[0,.034,0]))[:,:2].sum()<0: b.f=b.f[:,::-1]; b.n=normals(b.v,b.f)
    h=blob([cap((0,.035,.585),(0,.044,.665),.0315,.036,18,sx=1.12,sy=.80),cap((0,.043,.675),(0,.036,.735),.036,.020,18,sx=1.15,sy=.70)],.006,.018,None,'#ffffff',(0,160,0,0),soft=.02)
    coat(h,lambda v,n:mix(mix(H('#7f9a3c'),H('#5a3a1f'),sm(.016,.008,abs(abs(v[0])-.018-.12*(.70-v[2])))*(n[1]>.2)*.9),H('#efe7bf'),sm(.0,-.45,n[1])),None,.05)
    t=[tube([(0,.030,.735),(0,.030,.785)],.0032,'#c22a33',MATTE,6,smooth=0)]+[tube([(0,.030,.785),(s*.012,.034,.812)],[.0030,.0012],'#c22a33',MATTE,6,smooth=0) for s in (1,-1)]
    save('snake','snake',J,b,[eye((s*.0285,.056,.695),.0078,18,(s*1,.5,.5),white='#e8b52c') for s in (1,-1)],[rigid(h,18)]+[rigid(q,19) for q in t])

only=os.environ.get('ONLY','').split()
for fn in (bunny,squirrel,mouse,raccoon,skunk,fox,deer,frog,duck,turkey,snake):
    if not only or fn.__name__ in only: fn()
part=os.environ.get('PART',''); write_pack(os.path.join(HERE,'..','art','out' if part else '../assets',f'wild{part}.pack'),pack)
open(os.path.join(HERE,'..','art/out' if part else 'assets',f'wild{part}.txt'),'w',newline='\n').write('\n'.join(rigs)+'\n')
