# python art/peek.py : puts Levi down behind the bottom edge with a pretend mouse, slides him about and pulls him out again
import subprocess,json,time,os,psutil
D=os.path.abspath('art/out/run'); L=D+'/Levi_test.exe'; env=dict(os.environ,LEVI_DATA=D)
def dev(s): subprocess.run([L,'--send',json.dumps({'Dev':s})],env=env)
def st(): dev('x'); time.sleep(.25); return json.load(open(D+'/save.json'))
ok=lambda n,c,i='':print('ok   ' if c else 'FAIL ',n,i,flush=True)
shots=[]
def shot(n,x):
    X=int(min(max(x-240,0),1440)); f=f'{D}/peek_{n}.png'; shots.append(f)
    subprocess.run(['ffmpeg','-loglevel','error','-y','-f','gdigrab','-offset_x',str(X),'-offset_y','700','-video_size','480x380','-i','desktop','-frames:v','1',f])
d=json.load(open(D+'/save.json')); d.update(out=[],peek=False,parked=False,wearing={'collar':0}); d['settings'].update(size=150.0,quiet=False); json.dump(d,open(D+'/save.json','w'))
p=subprocess.Popen([L],env=env,stderr=open(D+'/log.txt','w')); time.sleep(2.5)
def m(x,y,b,s=0): dev(f'mouse {x} {y} {s} {b}')
try:
    dev('mouse 960 500 0 0'); subprocess.run([L,'--send','"Come"'],env=env); time.sleep(2)
    dev('mouse levi 0 0 0'); time.sleep(.2); dev('mouse levi 0 0 1'); time.sleep(.2); m(900,900,1,.5); time.sleep(.7); shot('hold',900); m(900,1025,1,.3); time.sleep(.12); shot('going',900); time.sleep(.7); shot('in',900); m(900,1025,0); time.sleep(.8)
    s=st(); ok('drops behind the edge',s['peek'],s['doing']); m(960,400,0); time.sleep(.8); shot('up',900)
    q=psutil.Process(p.pid); a=sum(q.cpu_times()[:2]); t=time.time(); time.sleep(5); print(f'cost {100*(sum(q.cpu_times()[:2])-a)/(time.time()-t)/psutil.cpu_count():.2f}%')
    m(900,1000,0); time.sleep(.2); m(900,1000,1); time.sleep(.3); m(1500,1000,1,.8); time.sleep(.5); shot('slide',1300); time.sleep(.8); m(1500,1000,0); time.sleep(.4); s=st(); ok('slides along',s['peek'] and abs(s['pos'][0]*150-1500)<40,s['pos'][0]*150); shot('slid',1500)
    m(1500,1000,1); time.sleep(.08); m(1500,1000,0); time.sleep(.45); shot('duck',1500); time.sleep(1.2); s=st(); ok('a click ducks him, still there',s['peek'])
    subprocess.run([L,'--quit'],env=env); p.wait(5); p=subprocess.Popen([L],env=env,stderr=open(D+'/log.txt','w')); time.sleep(2.5); s=st(); ok('still peeking after a restart',s['peek']); 
    m(1500,1000,0); time.sleep(.2); m(1500,1000,1); time.sleep(.3); m(1300,700,1,.5); time.sleep(.35); shot('out',1380); time.sleep(.6); m(1300,700,0); time.sleep(1); s=st(); ok('pulled out to play',not s['peek'] and not s['parked'],s['doing']); shot('play',1300)
    ok('still running',p.poll() is None)
finally:
    subprocess.run([L,'--quit'],env=env)
    try: p.wait(5)
    except Exception: p.terminate()
    from PIL import Image
    o=Image.new('RGB',(480*5,760))
    for k,f in enumerate(shots): o.paste(Image.open(f),(k%5*480,k//5*380))
    o.save(D+'/peek.png'); print(open(D+'/log.txt').read()[-300:])
