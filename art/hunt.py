# python art/hunt.py bunny deer ... : sends animals across the desktop, films him hunting them, and checks the picture, the tidying up and the cost
import subprocess,json,time,os,sys,psutil,glob,shutil
D=os.path.abspath('art/out/run'); L=D+'/Levi_test.exe'; env=dict(os.environ,LEVI_DATA=D)
shutil.copy('target/fast/Levi.exe',L); shutil.rmtree(D+'/kills',ignore_errors=True)
def send(s): subprocess.run([L,'--send',json.dumps(s)],env=env)
def dev(s): send({'Dev':s})
def st(): dev('x'); time.sleep(.25); return json.load(open(D+'/save.json'))
ok=lambda n,c,i='':print('ok   ' if c else 'FAIL ',n,i,flush=True)
kinds=sys.argv[1:] or ['bunny','deer']
d=json.load(open(D+'/save.json')); d.update(out=[],peek=False,parked=False,kills=[],wearing={'collar':0},pos=[6.4,12.0]); d['needs'].update(energy=.9); d['settings'].update(size=150.0,quiet=False,calm=False,photos=False,presents=False,wild=True); json.dump(d,open(D+'/save.json','w'))
p=subprocess.Popen([L],env=env,stderr=open(D+'/log.txt','w')); time.sleep(2)
try:
    dev('mouse 1500 700 0 0'); send('Come'); time.sleep(1.5)
    for n,k in enumerate(kinds):
        f=f'{D}/hunt_{k}.mkv'
        cam=subprocess.Popen(['ffmpeg','-loglevel','error','-y','-f','gdigrab','-framerate','30','-t','13','-i','desktop','-c:v','libx264','-preset','ultrafast','-qp','14',f])
        time.sleep(.4); send({'Stray':k}); q=psutil.Process(p.pid); a=sum(q.cpu_times()[:2]); t=time.time(); cam.wait(); c=100*(sum(q.cpu_times()[:2])-a)/(time.time()-t)/psutil.cpu_count()
        time.sleep(1.5); s=st(); ok(f'{k} caught',len(s['kills'])==n+1 and s['kills'][-1]['id']==k,f"{s['doing']}; {c:.2f}% cpu")
        ok('picture kept',len(glob.glob(D+'/kills/*.png'))==n+1)
        if n==0:
            time.sleep(1); dev('mouse body 0 0 0'); time.sleep(.3); dev('mouse body 0 0 1'); time.sleep(.08); dev('mouse body 0 0 0'); time.sleep(.8); subprocess.run(['ffmpeg','-loglevel','error','-y','-f','gdigrab','-i','desktop','-frames:v','1',D+'/hunt_clean.png'])
            dev('mouse 1500 700 0 0')
    ok('still running',p.poll() is None)
finally:
    subprocess.run([L,'--quit'],env=env)
    try: p.wait(5)
    except Exception: p.terminate()
    print(open(D+'/log.txt').read()[-300:])
