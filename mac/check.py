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
def full(n): run('screencapture','-x',f'{D}/{n}.png')
log=open(D+'/log.txt','w')
p=subprocess.Popen([L],env=env,stderr=log); time.sleep(4)
try:
    ok('starts',p.poll() is None); full('start')
    ok('takes commands',send('Come')); time.sleep(3); full('come')
    second=run(L); ok('a second copy steps aside',p.poll() is None,second.returncode); time.sleep(3); full('house')
    subprocess.run(['pkill','-f','Levi --house'])
    send({'TakeOut':['old_soccer_ball',False]}); time.sleep(3); full('ball')
    send('Place'); time.sleep(5); s=st(); x,y=xy(s); full('parked'); ok('parks',s['parked'],(x,y))
    y-=25
    run(M,'click',str(x),str(y)); time.sleep(1); ok('a real click gets him up',not st()['parked'])
    send('Place'); time.sleep(5); x,y=xy(); y-=25
    run(M,'drag',str(x),str(y),str(W*.6),str(H*.45)); time.sleep(.5); a=xy(); full('dragged'); ok('a real drag moves him',abs(a[0]-W*.6)<160,(x,y,a))
    send('Place'); time.sleep(5); x,y=xy(); y-=25
    q=subprocess.Popen([M,'right',str(x),str(y)]); time.sleep(2); full('menu'); t=os.times()
    run('osascript','-e','tell application "System Events" to key code 53'); time.sleep(1); ok('alive after his menu',send('Come'))
    c=[float(v) for v in run('ps','-o','rss=','-p',str(p.pid)).stdout.split()]
    def cpu():
        t=run('ps','-o','time=','-p',str(p.pid)).stdout.strip().split(':'); return float(t[-1])+60*float(t[-2])
    for what,go in [('sit',{'Dev':'do sit'}),('zoom',{'Dev':'do zoom'})]:
        send(go); time.sleep(1); a=cpu(); b=time.time(); time.sleep(8); print('cost',what,f'{100*(cpu()-a)/(time.time()-b):.1f}% of one core',f'{c[0]/1024:.0f} MB')
    ok('still running',p.poll() is None)
finally:
    run(L,'--quit')
    try: ok('quits cleanly',p.wait(6)==0)
    except Exception: ok('quits cleanly',False); subprocess.run(['sample',str(p.pid),'2','-file',D+'/stuck.txt'],capture_output=True); p.kill()
    print(open(D+'/log.txt').read()[-3000:])
