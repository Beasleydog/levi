# python art/hidden.py dig : he tears a hole in the screen, it costs nothing once it's still, and a click mends it
import subprocess,json,time,os,psutil
D=os.path.abspath('art/out/run'); L=D+'/Levi_test.exe'; env=dict(os.environ,LEVI_DATA=D)
send=lambda c: subprocess.run([L,'--send',json.dumps(c)],env=env); dev=lambda s: send({'Dev':s})
def st(): time.sleep(.1); dev('x'); time.sleep(.12); return json.load(open(D+'/save.json'))
ok=lambda n,c,i='':print('ok   ' if c else 'FAIL ',n,i,flush=True)
def till(f,s):
    t=time.time()
    while time.time()-t<s:
        if f(st()): return True
def click(): dev('mouse rip 0 0 0'); time.sleep(.15); dev('mouse here 0 0 1'); time.sleep(.1); dev('mouse here 0 0 0'); time.sleep(.1); dev('mouse 5 5 0 0')
def cpu(s): a=sum(q.cpu_times()[:2]); t=time.perf_counter(); time.sleep(s); return (sum(q.cpu_times()[:2])-a)/(time.perf_counter()-t)/psutil.cpu_count()*100
d=json.load(open(D+'/save.json')); d.update(hints={},stats={},parked=False,out=[]); d['settings']['wild']=False; json.dump(d,open(D+'/save.json','w'))
p=subprocess.Popen([L],env=env); q=psutil.Process(p.pid); time.sleep(3)
try:
    dev('mouse 5 5 0 0'); m0=q.memory_info().private/2**20; dev('do lie'); time.sleep(3); base=cpu(3); send('Dig'); ok('starts ripping',till(lambda s:'Ripping' in s['doing'],14)); c=cpu(3); ok('smooth and cheap while tearing',c<2,f'{c:.2f}%')
    ok('finishes and is paid',till(lambda s:s['stats'].get('Dig')==1,8)); time.sleep(2); dev('do lie'); time.sleep(4); c=cpu(4); ok('costs nothing once still',c<base+.12,f'{base:.2f}% before, {c:.2f}% with it, {q.memory_info().private/2**20-m0:+.0f} MB')
    click(); ok('a click mends it',till(lambda s:'[' not in s['doing'],8)); time.sleep(2); print('     memory after',f'{q.memory_info().private/2**20-m0:+.0f} MB')
    send('Dig'); ok('digs again',till(lambda s:'Ripping' in s['doing'],14)); time.sleep(1.6); click(); ok('a click stops him half way',till(lambda s:'Ripping' not in s['doing'],3)); ok('and mends that too',till(lambda s:'[' not in s['doing'],8)); ok('still running',p.poll() is None)
finally:
    send('Quit'); ok('quits cleanly',p.wait(6)==0)
