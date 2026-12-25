# python art/hidden.py seek : hide and seek in the real app. Off he goes, up he pops, click him, get paid; and no hint is said twice
import subprocess,json,time,os
D=os.path.abspath('art/out/run'); L=D+'/Levi_test.exe'; env=dict(os.environ,LEVI_DATA=D)
send=lambda c: subprocess.run([L,'--send',json.dumps(c)],env=env); dev=lambda s: send({'Dev':s})
def st(): time.sleep(.12); dev('x'); time.sleep(.1); return json.load(open(D+'/save.json'))
ok=lambda n,c,i='':print('ok   ' if c else 'FAIL ',n,i,flush=True)
d=json.load(open(D+'/save.json')); d.update(hints={},stats={},parked=False,out=[]); d['settings']['wild']=False; json.dump(d,open(D+'/save.json','w'))
p=subprocess.Popen([L],env=env); time.sleep(3)
try:
    dev('mouse 960 500 0 0'); c=st()['coins']; send('Seek'); time.sleep(.3); t=time.time(); tries=0
    while time.time()-t<40 and not st()['stats'].get('Seek'):
        dev('mouse levi 0 0 0'); time.sleep(.05); dev('mouse levi 0 0 1'); time.sleep(.08); dev('mouse here 0 0 0'); tries+=1
    s=st(); ok('caught him',s['stats'].get('Seek')==1,f'{time.time()-t:.0f} s, {tries} clicks'); ok('and got paid',s['coins']>=c+4,s['coins']-c)
    time.sleep(3); s=st(); ok('back on the screen',.2<s['pos'][0] if isinstance(s['pos'],list) else True,s['pos'])
    for _ in range(4): dev('mouse levi 0 0 0'); time.sleep(.2); dev('mouse levi 0 0 1'); time.sleep(.1); dev('mouse here 0 0 0'); time.sleep(5)
    h=st()['hints']; ok('nothing said twice',max(h.values(),default=0)<=1,h); ok('still running',p.poll() is None)
finally:
    send('Quit'); ok('quits cleanly',p.wait(6)==0)
