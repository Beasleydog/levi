# python art/card.py : a new player's first minutes with a pretend mouse. Petting, the card, every side of it, tricks, hiding
import subprocess,json,time,os,math,shutil,sys
D=os.path.abspath('art/out/run/card'); L=os.path.abspath(os.environ.get('LEVI_EXE','target/fast/Levi.exe'))
shutil.rmtree(D,ignore_errors=True); os.makedirs(D)
env=dict(os.environ,LEVI_DATA=D,LEVI_LINK='ws://localhost:1/ws')
bad=0
def ok(n,c,i=''):
    global bad; bad+=not c; print('ok   ' if c else 'FAIL ',n,i)
def send(c): subprocess.run([L,'--send',json.dumps(c)],env=env)
def dev(s): send({'Dev':s})
def st(): dev('x'); time.sleep(.25); return json.load(open(D+'/save.json'))
def xy(s=None):
    s=s or st(); k=s['settings']['size']; return s['pos'][0]*k, s['pos'][1]*k*math.sin(.5)
def shot(n,w=1000,h=640):
    x,y=xy(); X=int(min(max(x-w/2,0),1920-w)); Y=int(min(max(y-h/2-60,0),1080-h))
    subprocess.run(['ffmpeg','-loglevel','error','-y','-f','gdigrab','-draw_mouse','0','-offset_x',str(X),'-offset_y',str(Y),'-video_size',f'{w}x{h}','-i','desktop','-frames:v','1',f'{D}/{n}.png'])
def tap(i,n=.35):
    dev(f'tap {i}'); time.sleep(.12); dev('mouse here 0 0 0'); time.sleep(n)
def rub(s):
    t=time.time()
    x,y=xy(); y-=60
    while time.time()-t<s: dev(f'mouse {x+30:.0f} {y:.0f} 0.1 0'); time.sleep(.05); dev(f'mouse {x-30:.0f} {y:.0f} 0.1 0'); time.sleep(.05)
def card(): dev('mouse levi 0 0 0'); time.sleep(.25); dev('right'); time.sleep(.7)
p=subprocess.Popen([L],env=env,stderr=open(D+'/log.txt','w')); time.sleep(2.5)
try:
    dev('mouse 960 500 0 0'); dev('mouse 965 505 0.2 0'); time.sleep(1)
    for _ in range(14):
        s=st()
        if 'hello' in s['hints'] and s['doing']=='Pottering about': break
        time.sleep(.5)
    time.sleep(3); shot('hello'); ok('says hello',s['hints'].get('hello')==1,s['hints'])
    rub(2.4); shot('ring'); ok('rubbing is petting',st()['doing']=='Being petted',st()['doing'])
    rub(5); s=st(); ok('a full heart pays',s['stats'].get('Pet',0)>=1,s['stats']); shot('full'); dev('mouse 300 300 0 0'); time.sleep(3.5)
    dev('mouse levi 0 0 0'); time.sleep(.2); dev('mouse levi 0 0 1'); time.sleep(.08); dev('mouse levi 0 0 0'); time.sleep(.5); ok('a click is a pat, not a command',not st()['parked']); shot('pat')
    time.sleep(3); card(); shot('main')
    for n,i in (('treat',301),('play',302),('tricks',303),('hide',304)): tap(i,.7); shot(n); tap(300)
    tap(301); f=sum(st()['owned'].get(k,0) for k in('kibble','biscuit')); tap(100+int(os.environ.get('FOOD','1'))); time.sleep(6); s=st(); ok('a treat is given and eaten',sum(s['owned'].get(k,0) for k in('kibble','biscuit'))==f-1 and s['stats'].get('Eat',0)==1,s['stats'])
    card(); tap(303); tap(62,3.2); shot('asked'); time.sleep(2); tap(62,5); s=st(); ok('two goes always teach him something',s['tricks'].get('speak',0)>=.2,s['tricks'])
    dev('mouse 200 200 0 0'); time.sleep(.2); dev('mouse 200 200 0 1'); time.sleep(.1); dev('mouse 200 200 0 0'); time.sleep(.3); shot('shut')
    card(); tap(3,4.5); s=st(); ok('settles in the corner',s['parked'],xy(s)); card(); shot('corner'); tap(1,1.2); ok('and gets up',not st()['parked'])
    card(); tap(304); tap(7,1.2); shot('bye'); ok('still running',p.poll() is None)
finally:
    subprocess.run([L,'--quit'],env=env)
    try: ok('quits cleanly',p.wait(5)==0)
    except Exception: ok('quits cleanly',False); p.terminate()
    print(open(D+'/log.txt').read()[-600:]); sys.exit(bad>0)
