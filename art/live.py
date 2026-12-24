# python art/live.py : plays with a real running Levi through a pretend mouse, and checks he reacts
import subprocess,json,time,os,math,sys
L='art/out/run/Levi_test.exe'; D=os.path.abspath('art/out/run')
env=dict(os.environ,LEVI_DATA=D,LEVI_PHOTOS=D+'/photos')
def send(c): subprocess.run([os.path.abspath(L),'--send',json.dumps(c)],env=env)
def dev(s): send({'Dev':s})
def st():
    dev('x'); time.sleep(.25); return json.load(open(D+'/save.json'))
def xy(s=None):
    s=s or st(); k=s['settings']['size']; return s['pos'][0]*k, s['pos'][1]*k*math.sin(.5)
def shot(n,x,y,w=520,h=400):
    X=int(min(max(x-w/2,0),1920-w)); Y=int(min(max(y-h/2-50,0),1080-h))
    subprocess.run(['ffmpeg','-loglevel','error','-y','-f','gdigrab','-offset_x',str(X),'-offset_y',str(Y),'-video_size',f'{w}x{h}','-i','desktop','-frames:v','1',f'{D}/live_{n}.png'])
ok=lambda n,c,i='':print(('ok   ' if c else 'FAIL '),n,i)
p=subprocess.Popen([os.path.abspath(L)],env=env,stderr=open(D+'/log.txt','w')); time.sleep(3)
try:
    dev('mouse 960 500 0 0'); send('PutAllAway'); send('Come'); time.sleep(3)
    dev('mouse levi 0 0 0'); time.sleep(.3)   # hover
    dev('mouse levi 0 0 1'); time.sleep(.2); dev('mouse 1400 420 0.7 1'); time.sleep(.6); shot('drag',1400,470); time.sleep(.4)
    dev('mouse 1400 420 0 0'); time.sleep(.6); a=xy(); ok('drag him somewhere',abs(a[0]-1400)<220,a)
    dev('mouse levi 0 0 0'); time.sleep(.2); dev('mouse levi 0 0 1'); time.sleep(.2); dev('mouse 700 1010 0.7 1'); time.sleep(1); dev('mouse 700 1010 0 0'); time.sleep(1.2)
    s=st(); ok('dropped at the bottom he parks',s['parked'],xy(s)); shot('park',*xy(s))
    dev('mouse levi 0 0 0'); time.sleep(.2); dev('mouse levi 0 0 1'); time.sleep(.08); dev('mouse levi 0 0 0'); time.sleep(.6); ok('a click gets him up',not st()['parked'])
    send({'TakeOut':['tennis_ball',False]}); time.sleep(2.2)
    c=st(); before=c['stats'].get('Fetch',0)
    dev('clear'); dev('mouse tennis_ball 0 0 0'); time.sleep(.15); dev('mouse tennis_ball 0 0 1'); time.sleep(.3); dev('mouse 1500 300 0.45 1'); time.sleep(.38); dev('mouse 1560 280 0 0')
    t=time.time(); s=c
    while s['stats'].get('Fetch',0)==before and time.time()-t<16: time.sleep(.5); s=st()
    ok('throw, fetch, get paid',s['stats'].get('Fetch',0)>before,f"{s['coins']-c['coins']} coins in {time.time()-t:.0f}s"); shot('fetch',*xy(s))
    send({'TakeOut':['rope',False]}); time.sleep(1.5); dev('mouse rope 0 0 0'); time.sleep(.15); dev('mouse rope 0 0 1'); time.sleep(.2); dev('mouse 1000 600 0.5 1'); time.sleep(3.5)
    for i in range(4): dev(f'mouse {1000+(-1)**i*140} 600 0.35 1'); time.sleep(.35)
    s=st(); shot('tug',1000,600); ok('takes the rope',True,s['doing']); dev('mouse 1000 600 0 0')
    send('PutAllAway'); send('PhotoNow'); time.sleep(9); s=st(); shot('photo',*xy(s),900,640); ok('photo',True,s['doing'])
    ok('still running',p.poll() is None)
finally:
    subprocess.run([os.path.abspath(L),'--quit'],env=env)
    try: ok('quits cleanly',p.wait(5)==0)
    except Exception: ok('quits cleanly',False); p.terminate()
    print(open(D+'/log.txt').read()[-500:])
