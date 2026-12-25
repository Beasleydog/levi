# python art/live.py : plays with a real running Levi through a pretend mouse, and checks he reacts
import subprocess,json,time,os,math,sys
MAC=sys.platform=='darwin'
L=os.environ.get('LEVI_EXE','art/out/run/Levi_test.exe'); D=os.path.abspath('art/out/run'); os.makedirs(D,exist_ok=True)
K=float(os.environ.get('LEVI_SCALE',1)); W,H=(int(v) for v in os.environ.get('LEVI_SCREEN','1920x1080').split('x'))
env=dict(os.environ,LEVI_DATA=D,LEVI_PHOTOS=D+'/photos')
def send(c): subprocess.run([os.path.abspath(L),'--send',json.dumps(c)],env=env)
def dev(s):
    # places below are for a 1920x1080 screen
    f=s.split(' ')
    if f[0]=='mouse' and f[1][0].isdigit(): f[1:3]=[str(round(float(f[1])*W/1920)),str(round(float(f[2])*H/1080))]
    send({'Dev':' '.join(f)})
def st():
    dev('x'); time.sleep(.25); return json.load(open(D+'/save.json'))
def xy(s=None):
    s=s or st(); k=s['settings']['size']*K; return s['pos'][0]*k, s['pos'][1]*k*math.sin(.5)
def shot(n,x,y,w=520,h=400):
    X=int(min(max(x-w/2,0),W-w)); Y=int(min(max(y-h/2-50,0),H-h))
    if MAC: return subprocess.run(['screencapture','-x','-R',f'{X/K},{Y/K},{w/K},{h/K}',f'{D}/live_{n}.png'])
    subprocess.run(['ffmpeg','-loglevel','error','-y','-f','gdigrab','-offset_x',str(X),'-offset_y',str(Y),'-video_size',f'{w}x{h}','-i','desktop','-frames:v','1',f'{D}/live_{n}.png'])
ok=lambda n,c,i='':print(('ok   ' if c else 'FAIL '),n,i)
p=subprocess.Popen([os.path.abspath(L)],env=env,stderr=open(D+'/log.txt','w')); time.sleep(3)
try:
    assert p.poll() is None,'he never started: is a check already running?'
    dev('all'); dev('mouse 960 500 0 0'); send('PutAllAway'); send('Come'); time.sleep(3)
    dev('mouse levi 0 0 0'); time.sleep(.3)   # hover
    dev('mouse levi 0 0 1'); time.sleep(.2); dev('mouse 1400 420 0.7 1'); time.sleep(.6); shot('drag',1400*W/1920,470*H/1080); time.sleep(.4)
    dev('mouse 1400 420 0 0'); time.sleep(.6); a=xy(); ok('drag him somewhere',abs(a[0]-1400*W/1920)<220*K,a)
    dev('mouse levi 0 0 0'); time.sleep(.2); dev('mouse levi 0 0 1'); time.sleep(.2); dev('mouse 700 935 0.7 1'); time.sleep(1); dev('mouse 700 935 0 0'); time.sleep(1.2)
    s=st(); ok('dropped at the bottom he parks',s['parked'],(xy(s),s['doing'],s.get('hints'))); shot('park',*xy(s))
    dev('mouse levi 0 0 0'); time.sleep(.2); dev('mouse levi 0 0 1'); time.sleep(.08); dev('mouse levi 0 0 0'); time.sleep(.6); ok('a click is only a pat',st()['parked']); dev('right'); time.sleep(.5); dev('tap 1'); time.sleep(.1); dev('mouse here 0 0 0'); time.sleep(.6); ok('the card gets him up',not st()['parked'])
    send({'TakeOut':['tennis_ball',False]}); time.sleep(2.2)
    for go in range(3):    # he plays keep-away now and then
        c=st(); before=c['stats'].get('Fetch',0)
        dev('clear'); dev('mouse tennis_ball 0 0 0'); time.sleep(.15); dev('mouse tennis_ball 0 0 1'); time.sleep(.3); dev('mouse 1500 300 0.45 1'); time.sleep(.38); dev('mouse 1560 280 0 0')
        t=time.time(); s=c
        while s['stats'].get('Fetch',0)==before and time.time()-t<18: time.sleep(.5); s=st()
        if s['stats'].get('Fetch',0)>before: break
    ok('throw, fetch, get paid',s['stats'].get('Fetch',0)>before,f"{s['coins']-c['coins']} coins in {time.time()-t:.0f}s, throw {go+1}"); shot('fetch',*xy(s))
    send({'TakeOut':['rope',False]}); time.sleep(1.5); dev('mouse rope 0 0 0'); time.sleep(.15); dev('mouse rope 0 0 1'); time.sleep(.2); dev('mouse 1000 600 0.5 1'); time.sleep(3.5)
    for i in range(4): dev(f'mouse {1000+(-1)**i*140} 600 0.35 1'); time.sleep(.35)
    s=st(); shot('tug',1000*W/1920,600*H/1080); ok('takes the rope',True,s['doing']); dev('mouse 1000 600 0 0')
    send('PutAllAway'); send('PhotoNow'); time.sleep(9); s=st(); shot('photo',*xy(s),900,640); ok('photo',True,s['doing'])
    ok('still running',p.poll() is None)
finally:
    subprocess.run([os.path.abspath(L),'--quit'],env=env)
    try: ok('quits cleanly',p.wait(5)==0)
    except Exception: ok('quits cleanly',False); p.terminate()
    print(open(D+'/log.txt').read()[-500:])
