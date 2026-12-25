# python3 mac/check.py : on a Mac, runs the app for real and saves what it saw in art/out/run
import subprocess,json,time,os,math,sys
D=os.path.abspath('art/out/run'); os.makedirs(D,exist_ok=True)
L=os.path.abspath('dist/Levi.app/Contents/MacOS/Levi'); M=os.path.abspath('art/out/mouse')
env=dict(os.environ,LEVI_DATA=D)
run=lambda *a,**k:subprocess.run(a,env=env,capture_output=True,text=True,timeout=60,**k)
print(run('swiftc','-O','mac/mouse.swift','-o',M).stderr[-600:])
info=run(M,'info').stdout; print(info)
W,H,K=(int(v) for v in info.split()[:3])
ok=lambda n,c,i='':print('ok   ' if c else 'FAIL ',n,i,flush=True)
def send(c): return run(L,'--send',json.dumps(c)).returncode==0
def st():
    send({'Dev':'x'}); time.sleep(.3); return json.load(open(D+'/save.json'))
def xy(s=None):
    s=s or st(); k=s['settings']['size']; return s['pos'][0]*k, s['pos'][1]*k*math.sin(.5)
def cpu():
    t=run('ps','-o','time=','-p',str(p.pid)).stdout.strip().split(':'); return float(t[-1])+60*float(t[-2])
def mem(n):
    print('memory',n,run('ps','-o','rss=','-p',str(p.pid)).stdout.strip(),[l.strip() for l in run('footprint',str(p.pid)).stdout.splitlines() if 'Footprint' in l or 'IOSurface' in l or 'IOAccel' in l or 'MALLOC' in l][:9],flush=True)
def paw():
    # menu bar things are listed by who draws them; his is the leftmost
    b=[w.split() for w in run(M,'bar').stdout.splitlines()]; print('menu bar',b); return min(float(v[0])+float(v[1])/2 for v in b)
def full(n): run('screencapture','-x',f'{D}/{n}.png')
log=open(D+'/log.txt','w')
p=subprocess.Popen([L],env=env,stderr=log); time.sleep(4)
try:
    ok('starts',p.poll() is None); full('start'); mem('start')
    ok('takes commands',send('Come')); time.sleep(3); full('come')
    second=run(L); ok('a second copy steps aside',p.poll() is None,second.returncode); time.sleep(1)
    send({'TakeOut':['old_soccer_ball',False]}); time.sleep(3); full('ball')
    send('Place'); time.sleep(5); s=st(); x,y=xy(s); full('parked'); ok('parks',s['parked'],(x,y))
    y-=25
    run(M,'click',str(x),str(y)); time.sleep(1); ok('a real click gets him up',not st()['parked'])
    send('Place'); time.sleep(5); x,y=xy(); y-=25
    run(M,'drag',str(x),str(y),str(W*.6),str(H*.45)); time.sleep(.5); a=xy(); full('dragged'); ok('a real drag moves him',abs(a[0]-W*.6)<160,(x,y,a))
    send('Place'); time.sleep(5); x,y=xy(); y-=25
    q=subprocess.Popen([M,'right',str(x),str(y)]); time.sleep(2); full('menu'); t=os.times()
    run('osascript','-e','tell application "System Events" to key code 53'); time.sleep(1); ok('alive after his menu',send('Come'))
    # the paw in the menu bar, then his House by typing its name
    mem('before house')
    osa=lambda s:run('osascript','-e',s)
    q=subprocess.Popen([M,'click',str(paw()),'12']); time.sleep(2); full('paw')
    osa('tell application "System Events" to keystroke "Open L"'); osa('tell application "System Events" to key code 36'); time.sleep(6); full('house')
    ok('his House opens',subprocess.run(['pgrep','-f','Levi --house'],capture_output=True).returncode==0); subprocess.run(['pkill','-f','Levi --house'])
    for t in ['Toy box','closet','settings']:
        h=subprocess.Popen([L,'--house','--tab',t],env=env,stderr=log); time.sleep(4); full('house_'+t); h.terminate(); h.wait()
    # out of the toy box and back in, with a real mouse
    send('Come'); time.sleep(2); send({'Stray':'deer'}); time.sleep(9); full('hunt1'); time.sleep(1.5); full('hunt2'); time.sleep(9); k=st()['kills']; ok('hunts',len(k)==1,k); run('cp','-R',D+'/kills',D+'/kill_pictures')
    send('PutAllAway'); h=subprocess.Popen([L,'--house','--tab','Toy box'],env=env,stderr=log); time.sleep(5); full('box')
    w=[l.split() for l in run(M,'house').stdout.splitlines()]; print('house',w)
    if w:
        X,Y=float(w[0][0]),float(w[0][1])+28; out=lambda:[o['id'] for o in st()['out']]
        x,y=X+168+24+20+(float(w[0][2])-168-24-20-40)*.25,Y+260
        run(M,'click',str(X+80),str(Y+203)); q=subprocess.Popen([M,'drag',str(x),str(y),str(x+200),str(y+60)]); time.sleep(1.1); full('box_hand'); q.wait(); time.sleep(.8); ok('pulled and put straight back',not out(),out())
        run(M,'click',str(x),str(y)); time.sleep(1); ok('a click takes one out',len(out())==1,out()); full('box_out')
        run(M,'click',str(x),str(y)); time.sleep(1); ok('and another brings it home',not out(),out())
    h.terminate(); h.wait()
    # a window to sit on, and to hide behind
    osa('tell application "Finder" to open home'); time.sleep(1); osa('tell application "Finder" to set bounds of front window to {250, 330, 850, 620}'); time.sleep(1)
    send('Place'); time.sleep(5); x,y=xy(); run(M,'drag',str(x),str(y-25),'560','305'); time.sleep(2.5); full('perched'); a=xy()
    osa('tell application "Finder" to set bounds of front window to {350, 400, 950, 690}'); time.sleep(2); full('carried'); print('perch',a,xy(),st()['doing'])
    send({'Dev':'do hide'}); time.sleep(9); full('hiding'); print('hiding:',st()['doing'])
    osa('tell application "Finder" to activate'); time.sleep(1)
    osa('tell application "System Events" to keystroke "f" using {control down, command down}'); time.sleep(5); full('fullscreen'); print(run(M,'info').stdout.replace('\n',' ')); mem('full screen')
    a=cpu(); time.sleep(4); print('cost hidden',f'{100*(cpu()-a)/4:.1f}% of one core')
    osa('tell application "System Events" to keystroke "f" using {control down, command down}'); time.sleep(3); osa('tell application "Finder" to close every window')
    c=[float(v) for v in run('ps','-o','rss=','-p',str(p.pid)).stdout.split()]
    for what,go in [('sit',{'Dev':'do sit'}),('zoom',{'Dev':'do zoom'})]:
        send(go); time.sleep(1); a=cpu(); b=time.time(); time.sleep(8); print('cost',what,f'{100*(cpu()-a)/(time.time()-b):.1f}% of one core',f'{c[0]/1024:.0f} MB')
    for i in range(5): send({'Dev':'do zoom'}); time.sleep(6); mem(f'zooming {i}')
    open(D+'/vmmap.txt','w').write(run('vmmap','-summary',str(p.pid)).stdout); open(D+'/leaks.txt','w').write(run('leaks',str(p.pid)).stdout[:6000])
    ok('still running',p.poll() is None)
finally:
    run(L,'--quit')
    try: ok('quits cleanly',p.wait(6)==0)
    except Exception: ok('quits cleanly',False); subprocess.run(['sample',str(p.pid),'2','-file',D+'/stuck.txt'],capture_output=True); p.kill()
    print(open(D+'/log.txt').read()[-3000:])
