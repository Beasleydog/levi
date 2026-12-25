# python art/box.py : drags things between Levi's toy box and the desktop with a pretend mouse, and checks each trip
import subprocess,json,time,os,math,ctypes as C,ctypes.wintypes as W
u=C.windll.user32; u.SetProcessDPIAware(); D=os.path.abspath('art/out/run'); L=D+'/Levi_test.exe'; env=dict(os.environ,LEVI_DATA=D,LEVI_LINK='ws://localhost:1/ws')
own={'old_soccer_ball':1,'tennis_ball':1,'collar':1,'kibble':3,'biscuit':5,'stick':1,'rope':1,'plush_duck':1,'frisbee':1,'bed':1,'bandana':1,'cheese':2,'santa_hat':1}
d=json.load(open(D+'/save.json')); d.update(owned=own,out=[],coins=140,parked=False); d['needs']['food']=.2; d['settings']['size']=150.0; d['wearing']={'collar':0,'santa_hat':1}; json.dump(d,open(D+'/save.json','w'))
def send(c): subprocess.run([L,'--send',json.dumps(c)],env=env)
def dev(s): send({'Dev':s})
def st(): time.sleep(.12); return json.load(open(D+'/save.json'))
outs=lambda:[o['id'] for o in st()['out']]
ok=lambda n,c,i='':print('ok   ' if c else 'FAIL ',n,i,flush=True)
def shot(n): subprocess.run(['ffmpeg','-loglevel','error','-y','-f','gdigrab','-video_size','1920x1080','-i','desktop','-frames:v','1',f'{D}/box_{n}.png'])
log=open(D+'/log.txt','w'); p=subprocess.Popen([L],env=env,stderr=log); time.sleep(2.5); q=subprocess.Popen([L,'--house','--tab','Toy box'],env=env,stderr=log); time.sleep(4)
found=[]
@C.WINFUNCTYPE(C.c_bool,W.HWND,W.LPARAM)
def cb(h,_):
    i=W.DWORD(); u.GetWindowThreadProcessId(h,C.byref(i)); b=C.create_unicode_buffer(40); u.GetWindowTextW(h,b,40)
    if i.value==q.pid and b.value=="Levi's House": found.append(h)
    return True
u.EnumWindows(cb,0); h=W.HWND(found[0]); u.MoveWindow(h,60,60,996,739,True); u.SetForegroundWindow(h); time.sleep(.6)
o=W.POINT(0,0); u.ClientToScreen(h,C.byref(o))
u.SetCursorPos(o.x+600,o.y+690)  # Windows drops pretend clicks on a window the real pointer isn't over
def post(m,x,y,w=0): u.PostMessageW(h,m,w,(int(y)<<16)|int(x)); time.sleep(.05)
def hand(x,y,down,secs=0): dev(f'mouse {x+o.x:.0f} {y+o.y:.0f} {secs} {int(down)}')
def pull(x,y):  # press on a picture in the House and start dragging
    hand(x,y,0); post(0x200,x,y); time.sleep(.15); hand(x,y,1); post(0x201,x,y,1)
    for k in range(1,6): post(0x200,x+k*4,y+k*3,1)
    time.sleep(.2)
def drop(x,y): hand(x,y,0); post(0x202,x,y); time.sleep(.5)
try:
    dev('clear'); send('Come'); pull(303,227); hand(330,250,1); time.sleep(.25); shot('pull'); hand(1300,500,1,.5); time.sleep(.8); shot('carry'); drop(1300,500)
    ok('pulled the ball out','old_soccer_ball' in outs(),outs()); time.sleep(1.0); shot('out')
    dev('clear'); dev('mouse old_soccer_ball 0 0 0'); time.sleep(.1); dev('mouse old_soccer_ball 0 0 1'); time.sleep(.35); hand(560,260,1,.5); time.sleep(.9); shot('over'); hand(560,260,0); time.sleep(.15); shot('in'); time.sleep(.5)
    ok('dropped it back in','old_soccer_ball' not in outs(),outs())
    pull(303,227); hand(340,260,1,.2); time.sleep(.4); drop(340,260); ok('changed my mind: straight back in',not outs(),outs())
    def click(x,y): hand(x,y,0); post(0x200,x,y); time.sleep(.12); post(0x201,x,y,1); post(0x202,x,y); time.sleep(.5)
    for k in range(4):    # flicked out fast from inside the box, then called straight home
        pull(849,226); hand(1100+k*60,300,1,.12); time.sleep(.10+k*.02); drop(1200+k*50,260); a=outs(); click(849,226); b=outs(); ok('flicked out, then called home','frisbee' in a and 'frisbee' not in b,(a,b))
    click(849,226); ok('click it: pops out','frisbee' in outs(),outs()); shot('click')
    n=st()['owned']['cheese']; pull(445,622); hand(700,630,1,.2); time.sleep(.4); drop(700,630); ok('a treat put back is still there',st()['owned']['cheese']==n,(n,st()['owned']['cheese']))
    pull(445,622); hand(1250,650,1,.4); time.sleep(.8); drop(1250,650); time.sleep(.5); ok('a treat taken out is gone from the shelf',st()['owned'].get('cheese',0)==n-1); time.sleep(6); shot('treat')
    click(920,35); time.sleep(.6); ok('tidy up',not outs(),outs())
    import psutil
    for w,x in ((p,'Levi'),(q,'his House')):
        z=psutil.Process(w.pid); a=sum(z.cpu_times()[:2]); t=time.time(); time.sleep(3); print('cost',x,f'{100*(sum(z.cpu_times()[:2])-a)/(time.time()-t)/psutil.cpu_count():.2f}% of the computer, {z.memory_info().rss>>20} MB')
    # the closet: put the bandana on with a click; settings: pull him bigger
    click(80,253); click(364,79); click(779,176); ok('click puts a bandana on','bandana' in st()['wearing'],list(st()['wearing'])); click(779,176); ok('click takes it off','bandana' not in st()['wearing'])
    click(844,35); w=st()['wearing']; ok('all off',list(w)==['collar'],list(w)); click(913,35); click(913,35); w=st()['wearing']; ok('surprise me only uses what he owns',all(k in own for k in w),list(w)); shot('closet')
    was=st()['settings']['size']; click(80,503 if st().get('kills') else 453); time.sleep(.4); z=was*.7; x=192+764*.62+z*.36; y=18+236+6-z/2-z*.44
    post(0x200,x,y); time.sleep(.2); post(0x201,x,y,1)
    for k in range(1,9): post(0x200,x+k*6,y-k*4,1)
    shot('size'); post(0x202,x+48,y-32); time.sleep(.7); ok('pull him bigger',st()['settings']['size']>was+20,(was,st()['settings']['size']))
    ok('both still running',p.poll() is None and q.poll() is None)
finally:
    q.terminate(); send('Quit'); 
    try: p.wait(5)
    except Exception: p.terminate()
    print(open(D+'/log.txt').read()[-600:])
