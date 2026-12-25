# python art/tabs.py tab... : pictures of Levi's House tabs, taken off screen
import ctypes as C, ctypes.wintypes as W, subprocess, sys, time, os
from PIL import Image
u,g=C.windll.user32,C.windll.gdi32
u.SetProcessDPIAware()
for f in (u.GetWindowDC,g.CreateCompatibleDC,g.CreateCompatibleBitmap,g.SelectObject): f.restype=C.c_void_p
os.environ['LEVI_TRACE']='1'; os.environ['LEVI_DATA']=os.path.abspath(os.environ.get('RUN','art/out/run')); os.environ['LEVI_PHOTOS']=os.path.abspath('art/out/run/photos')
ps=[(t,subprocess.Popen([os.path.abspath('target/fast/Levi.exe'),'--house','--tab',t,'--aside'],stderr=open(f'art/out/run/err_{i}.txt','w'))) for i,t in enumerate(sys.argv[1:])]
time.sleep(float(os.environ.get('WAIT','7')))
found={}
@C.WINFUNCTYPE(C.c_bool,W.HWND,W.LPARAM)
def cb(h,_):
    p=W.DWORD(); u.GetWindowThreadProcessId(h,C.byref(p))
    b=C.create_unicode_buffer(40); u.GetWindowTextW(h,b,40)
    if b.value=="Levi's House": found.setdefault(p.value,h)
    return True
u.EnumWindows(cb,0)
if os.environ.get('SIZE'):
    for h in found.values(): u.SetWindowPos(W.HWND(h),None,0,0,*map(int,os.environ['SIZE'].split('x')),0x16)
    time.sleep(1.5)
for t,p in ps:
    h=found.get(p.pid)
    if h:
        r=W.RECT(); u.GetClientRect(h,C.byref(r)); w,k=r.right,r.bottom
        dc=u.GetWindowDC(W.HWND(h)); m=g.CreateCompatibleDC(C.c_void_p(dc)); b=g.CreateCompatibleBitmap(C.c_void_p(dc),w,k); g.SelectObject(C.c_void_p(m),C.c_void_p(b))
        print(t,w,k,u.PrintWindow(W.HWND(h),C.c_void_p(m),3))
        hd=(C.c_int32*10)(40,w,-k,1|(32<<16)); buf=C.create_string_buffer(w*k*4)
        g.GetDIBits(C.c_void_p(m),C.c_void_p(b),0,k,buf,hd,0)
        Image.frombuffer('RGB',(w,k),buf,'raw','BGRX',0,1).save(f"art/out/run/tab_{t.replace(' ','')}.png")
    else: print(t,'no window',p.poll())
    p.terminate()
