# python art/smoke.py exe : the finished program really starts, digs a hole, stays up and quits. A release stops here if not.
import subprocess,json,time,os,sys,tempfile
L=os.path.abspath(sys.argv[1] if len(sys.argv)>1 else os.environ['SMOKE_EXE']); D=tempfile.mkdtemp(); env=dict(os.environ,LEVI_DATA=D); bad=0
def ok(n,c,i=''):
    global bad; bad+=not c; print('ok   ' if c else 'FAIL ',n,i,flush=True)
run=lambda *a: subprocess.run([L,*a],env=env,timeout=30).returncode
def digs():
    try: return json.load(open(D+'/save.json'))['stats'].get('Dig',0)
    except (OSError,ValueError,KeyError): return 0
p=subprocess.Popen([L],env=env); time.sleep(6); ok('starts',p.poll() is None)
try:
    for n in (1,2):
        ok('told to dig',run('--send','"Dig"')==0); t=time.time()
        while time.time()-t<40 and digs()<n and p.poll() is None: time.sleep(.5)
        ok('dug a hole',digs()>=n,f'{time.time()-t:.0f} s')
    time.sleep(3); ok('still up',p.poll() is None)
    run('--quit'); ok('quits cleanly',p.wait(15)==0)
finally:
    if p.poll() is None: p.kill()
sys.exit(bad>0)
