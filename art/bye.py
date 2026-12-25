# python art/bye.py : a throwaway Levi in a folder of his own gets given away. No first, then Yes
import subprocess,os,shutil,time,json,ctypes as C,ctypes.wintypes as W
u=C.windll.user32; u.SetProcessDPIAware(); B=os.path.abspath("art/out/bye (it's & his)"); shutil.rmtree(B,ignore_errors=True); os.makedirs(B+'/data'); L=B+'\\Levi.exe'; D=B+'/data'
shutil.copy('target/fast/Levi.exe',L); shutil.copy('art/out/run/save.json',D); open(B+'/yours.txt','w').write('leave me'); open(B+'/Levi.old','w').write('x')
d=json.load(open(D+'/save.json')); d['wearing']={'collar':0}; json.dump(d,open(D+'/save.json','w'))
env=dict(os.environ,LEVI_DATA=D,LEVI_LINK='ws://localhost:1/ws'); ok=lambda n,c,i='':print('ok   ' if c else 'FAIL ',n,i,flush=True)
def window(p):
    got=[]
    @C.WINFUNCTYPE(C.c_bool,W.HWND,W.LPARAM)
    def cb(h,_):
        i=W.DWORD(); u.GetWindowThreadProcessId(h,C.byref(i))
        if i.value==p.pid and u.IsWindowVisible(W.HWND(h)) and u.GetWindowTextLengthW(W.HWND(h)): got.append(h)
        return True
    u.EnumWindows(cb,0); return W.HWND(got[0])
def ask():
    p=subprocess.Popen([L,'--uninstall'],env=env); time.sleep(3); h=window(p); u.SetWindowPos(h,W.HWND(-1),700,120,0,0,1); u.SetForegroundWindow(h); time.sleep(.4); o=W.POINT(0,0); u.ClientToScreen(h,C.byref(o)); r=W.RECT(); u.GetClientRect(h,C.byref(r)); return p,h,o,r
def shot(n,o,r): subprocess.run(['ffmpeg','-loglevel','error','-y','-f','gdigrab','-offset_x',str(o.x),'-offset_y',str(o.y),'-video_size',f'{r.right}x{r.bottom}','-i','desktop','-frames:v','1',f'art/out/bye_{n}.png'])
def click(h,o,r,x,y):
    k=r.right/440; x,y=int(x*k),int(y*k); u.SetCursorPos(o.x+x,o.y+y)
    time.sleep(.25); u.mouse_event(2,0,0,0,0); time.sleep(.09); u.mouse_event(4,0,0,0,0)  # a real click: the window's in front
levi=subprocess.Popen([L],env=env); time.sleep(2.5); subprocess.run([L,'--send','{"Dev":"menu"}'],env=env); time.sleep(.6)
t=subprocess.run(['powershell','-NoProfile','-Command',"(New-Object -ComObject WScript.Shell).CreateShortcut($env:LNK).TargetPath"],env=dict(env,LNK=D+'/Levi.lnk'),capture_output=True,text=True).stdout.strip(); ok('the Start menu entry points at him',os.path.normcase(os.path.normpath(t or 'x'))==os.path.normcase(os.path.normpath(L)),t)
p,h,o,r=ask(); print(r.right,r.bottom)
for i in range(4): shot(i,o,r); time.sleep(.25)
Y=502
click(h,o,r,326,Y); time.sleep(.6); shot('no',o,r)
try: p.wait(6)
except Exception: pass
ok('No closes it',p.poll()==0,p.poll()); ok('and nothing happened',levi.poll() is None and os.path.exists(L) and os.path.exists(D+'/save.json'))

if p.poll() is None: p.terminate(); levi.terminate(); raise SystemExit('stuck')
p,h,o,r=ask()
click(h,o,r,114,Y)
try: p.wait(12)
except Exception: shot('stuck',o,r); p.terminate(); levi.terminate()
time.sleep(3); ok('Yes: he left',levi.poll() is not None); ok('the program is gone',not os.path.exists(L)); ok('his things are gone',not os.path.exists(D)); ok('nothing else touched',os.listdir(B)==['yours.txt'],os.listdir(B))
