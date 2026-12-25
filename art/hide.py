# python art/hide.py : hiding and every way back, plus the photo's buttons
import subprocess,json,time,os,ctypes as C
u=C.windll.user32; D=os.path.abspath('art/out/run/card'); L=os.path.abspath('art/out/run/Levi_test.exe'); env=dict(os.environ,LEVI_DATA=D,LEVI_LINK='ws://localhost:1/ws',LEVI_PHOTOS=os.path.abspath('art/out/run/photos'))
send=lambda c: subprocess.run([L,'--send',json.dumps(c)],env=env); dev=lambda s: send({'Dev':s})
import psutil
ok=lambda n,c,i='':print('ok   ' if c else 'FAIL ',n,i,flush=True)
p=subprocess.Popen([L],env=env); q=psutil.Process(p.pid); time.sleep(3); assert p.poll() is None
def hide(b): send('Come'); time.sleep(3.5); dev('mouse levi 0 0 0'); time.sleep(.4); dev('right'); time.sleep(.7); dev('tap 304'); time.sleep(.1); dev('mouse here 0 0 0'); time.sleep(.6); dev(f'tap {b}'); time.sleep(.1); dev('mouse here 0 0 0')
def busy(z=1):   # out on the desktop he'd be tearing about. When he should be hidden he's left alone: anything you ask brings him back
    if z: dev('do zoom'); time.sleep(.3)
    a=sum(q.cpu_times()[:2]); time.sleep(1.5); return sum(q.cpu_times()[:2])-a
try:
    dev('mouse 960 500 0 0'); send('Come'); time.sleep(2); ok('he is out',busy()>.02)
    hide(7); time.sleep(4.5); a=busy(0); ok('hide for an hour',a<.02,a)
    send('Come'); time.sleep(1.5); a=busy(); ok('calling him brings him back',a>.02,a)
    hide(6); time.sleep(1); send('Come'); time.sleep(4); a=busy(); ok('called while saying goodbye: he stays',a>.02,a)
    hide(6); time.sleep(4.5); a=busy(0); ok('hide until I call',a<.02,a)
    subprocess.Popen([L],env=env); time.sleep(4); a=busy(); ok('opening him again brings him back',a>.02,a)
    h=[x for x in psutil.process_iter(['cmdline','exe']) if x.info['exe']==L and '--house' in (x.info['cmdline'] or [])]; ok('and opens his House',len(h)==1,len(h))
    for x in h: x.terminate()
finally:
    send('Quit'); ok('quits cleanly',p.wait(6)==0)
