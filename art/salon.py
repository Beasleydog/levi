# python art/salon.py : cuts his hair in the salon with pretend mouse messages, off screen, and takes pictures
import ctypes as C, ctypes.wintypes as W, subprocess, time, os, json
from PIL import Image
u,g=C.windll.user32,C.windll.gdi32; u.SetProcessDPIAware()
for f in (u.GetWindowDC,g.CreateCompatibleDC,g.CreateCompatibleBitmap,g.SelectObject): f.restype=C.c_void_p
D=os.path.abspath('art/out/run'); env=dict(os.environ,LEVI_DATA=D); hf=D+'/hair.dat'
if os.path.exists(hf): os.remove(hf)
d=json.load(open(D+'/save.json')); json.dump(d,open(D+'/save.json','w'))
p=subprocess.Popen([os.path.abspath('target/fast/Levi.exe'),'--house','--tab','Salon','--aside'],env=env,stderr=open(D+'/err_s.txt','w')); time.sleep(5)
H=[]
@C.WINFUNCTYPE(C.c_bool,W.HWND,W.LPARAM)
def cb(h,_):
    q=W.DWORD(); u.GetWindowThreadProcessId(h,C.byref(q)); b=C.create_unicode_buffer(40); u.GetWindowTextW(h,b,40)
    if q.value==p.pid and b.value=="Levi's House": H.append(h)
    return True
u.EnumWindows(cb,0); h=W.HWND(H[0]); shots=[];
Q=[]; DN=[0]
def play():   # hands the House a list of places to put its pretend mouse, one a frame
    open(D+'/hand.tmp','w').write('\n'.join('%g %g %d'%t for t in Q)); n=len(Q); Q.clear(); os.replace(D+'/hand.tmp',D+'/hand.txt')
    for _ in range(100):
        time.sleep(.02)
        if not os.path.exists(D+'/hand.txt'): break
    time.sleep(.1+n*.03)
def m(x,y): Q.append((x,y,DN[0]))
def down(x,y): m(x,y); m(x,y); DN[0]=1; m(x,y); m(x,y); play()
def up(x,y): m(x,y); DN[0]=0; m(x,y); m(x,y); play(); time.sleep(.15)
def drag(pts,t=.5):
    n=max(2,int(t/.02)); k=len(pts)-1
    for i in range(n+1):
        f=i/n*k; a=min(int(f),k-1); f-=a; m(pts[a][0]+(pts[a+1][0]-pts[a][0])*f,pts[a][1]+(pts[a+1][1]-pts[a][1])*f)
    play()
def shot():
    r=W.RECT(); u.GetClientRect(h,C.byref(r)); w,k=r.right,r.bottom; dc=u.GetWindowDC(h); mm=g.CreateCompatibleDC(C.c_void_p(dc)); b=g.CreateCompatibleBitmap(C.c_void_p(dc),w,k); g.SelectObject(C.c_void_p(mm),C.c_void_p(b)); u.PrintWindow(h,C.c_void_p(mm),3)
    hd=(C.c_int32*10)(40,w,-k,1|(32<<16)); buf=C.create_string_buffer(w*k*4); g.GetDIBits(C.c_void_p(mm),C.c_void_p(b),0,k,buf,hd,0); shots.append(Image.frombuffer('RGB',(w,k),buf,'raw','BGRX',0,1))
def hair():
    b=open(hf,'rb').read()[13:]; return sum(b)/len(b),min(b),sum(x<20 for x in b)
ok=lambda n,c,i='':print('ok   ' if c else 'FAIL ',n,i,flush=True)
try:
    shot()
    down(262,210); drag([(262,210),(540,380)],.3); drag([(540,380),(600,340),(560,420),(610,400)],1.4); up(610,400); a=hair(); ok('scissors straight from the rail, never to the skin',60<a[0]<169.9 and a[1]>=42,a); shot()
    down(262,400); up(262,400); down(640,300); drag([(640,300),(740,310)],.4); drag([(740,310),(600,460)],.35); shot(); up(600,460); b=hair(); ok('razor shaves',b[2]>300,b)
    m(400,200); play(); time.sleep(.6); shot()
    down(262,580); up(262,580); down(560,380); drag([(560,380),(610,370),(560,420),(600,400)],1.2); up(600,400); c=hair(); ok('comb takes nothing off',abs(c[0]-b[0])<1.5,c)
    down(262,580); up(262,580); down(420,250); drag([(420,250),(700,250)],.4); up(700,250); time.sleep(.6); shot(); ok('turning him cuts nothing',hair()==c)
    down(262,400); up(262,400); down(560,300); drag([(480+k%2*320,200+k*32) for k in range(11)],2.2); up(800,520); time.sleep(.8); shot(); ok('and the lot',hair()[2]>4500,hair())
    ok('still open',p.poll() is None)
finally:
    p.terminate(); o=Image.new('RGB',(980*3,700*2))
    for k,s in enumerate(shots[:6]): o.paste(s,(k%3*980,k//3*700))
    o.thumbnail((2000,1000)); o.save(D+'/salon.png'); print(open(D+'/err_s.txt').read()[-400:])
