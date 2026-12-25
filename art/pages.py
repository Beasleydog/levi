# python art/pages.py : clicks through Levi's House in a window off the screen, never touching the real mouse
import subprocess,json,time,os,ctypes as C,ctypes.wintypes as W
u=C.windll.user32; u.SetProcessDPIAware(); D=os.path.abspath('art/out/run'); L=D+'/Levi_test.exe'; env=dict(os.environ,LEVI_DATA=D,LEVI_LINK='ws://localhost:1/ws',LEVI_PHOTOS=D+'/photos')
own={'old_soccer_ball':1,'tennis_ball':1,'collar':1,'kibble':3,'biscuit':5,'stick':1,'rope':1,'plush_duck':1,'frisbee':1,'bed':1,'bandana':1,'cheese':2,'santa_hat':1}
d=json.load(open(D+'/save.json')); d.update(owned=own,out=[],coins=140,parked=False); d['needs']['food']=.2; d['settings'].update(size=150.0,calm=False); d['wearing']={'collar':0,'santa_hat':1}; json.dump(d,open(D+'/save.json','w'))
send=lambda c: subprocess.run([L,'--send',json.dumps(c)],env=env); dev=lambda s: send({'Dev':s})
def st(): time.sleep(.3); return json.load(open(D+'/save.json'))
outs=lambda:[o['id'] for o in st()['out']]
ok=lambda n,c,i='':print('ok   ' if c else 'FAIL ',n,i,flush=True)
p=subprocess.Popen([L],env=env); time.sleep(2.5); assert p.poll() is None,'a test copy is already running'
q=subprocess.Popen([L,'--house','--tab','Toy box','--aside'],env=env); time.sleep(5); found=[]
@C.WINFUNCTYPE(C.c_bool,W.HWND,W.LPARAM)
def cb(h,_):
    i=W.DWORD(); u.GetWindowThreadProcessId(h,C.byref(i)); b=C.create_unicode_buffer(40); u.GetWindowTextW(h,b,40)
    if i.value==q.pid and b.value=="Levi's House": found.append(h)
    return True
u.EnumWindows(cb,0); h=W.HWND(found[0]); o=W.POINT(0,0); u.ClientToScreen(h,C.byref(o))
def hand(*pts):   # (x,y,down) one a frame, played by the House itself
    open(D+'/hand.tmp','w').write('\n'.join('%g %g %d'%t for t in pts)); os.replace(D+'/hand.tmp',D+'/hand.txt')
    for _ in range(40):
        time.sleep(.05)
        if not os.path.exists(D+'/hand.txt'): break
    time.sleep(.05+len(pts)*.03)
def click(x,y): hand((x,y,0),(x,y,0),(x,y,1),(x,y,1),(x,y,0),(x,y,0)); time.sleep(.5)
try:
    dev('clear'); click(849,226); ok('click a toy: out it pops',len(outs())==1,outs()); click(920,35); time.sleep(.5); ok('put all away',not outs(),outs())
    # drag a treat out onto the desktop
    n=st()['owned']['cheese']; x,y=445,622; dev(f'mouse {x+o.x} {y+o.y} 0 1'); hand((x,y,0),(x,y,0),(x,y,1),*[(x+k*4,y+k*3,1) for k in range(1,6)])
    time.sleep(.2); dev('mouse 1250 650 .4 1'); time.sleep(.8); dev('mouse 1250 650 0 0'); hand((x+20,y+15,0)); time.sleep(1); ok('a treat taken out is gone from the shelf',st()['owned'].get('cheese',0)==n-1)
    click(80,253); click(353,78); click(779,176); ok('click puts a bandana on','bandana' in st()['wearing'],list(st()['wearing'])); click(779,176); ok('click takes it off','bandana' not in st()['wearing'])
    click(807,35); w=st()['wearing']; ok('all off',list(w)==['collar'],list(w)); click(903,35); w=st()['wearing']; ok('surprise me: something, all of it his',len(w)>1 and all(k in own for k in w),list(w))
    click(80,662); was=st()['settings']['size']; z=was*.7; x=192+764*.62+z*.36; y=18+236+6-z/2-z*.44
    hand((x,y,0),(x,y,0),(x,y,1),*[(x+k*6,y-k*4,1) for k in range(1,9)],(x+48,y-32,0)); click(80,153); ok('pull him bigger, leave at once: still remembered',st()['settings']['size']>was+20,(was,st()['settings']['size']))
    n=st()['stats'].get('Trick',0)+sum(st()['tricks'].values()); click(243,436); click(243,436); time.sleep(9); s=st(); ok('click a trick: he learns from it',s['stats'].get('Trick',0)+sum(s['tricks'].values())>n)
    ok('both still running',p.poll() is None and q.poll() is None)
finally:
    q.terminate(); send('Quit'); p.wait(6)
