# python art/update.py : an old copy finds a new version on a server on this computer, swaps itself for it and carries on. Works on Windows and Mac
import subprocess,json,time,os,shutil,http.client,hashlib,sys
WIN=os.name=='nt'; R=os.path.abspath('art/out/upd'); D=R+'/server'; P=3298; shutil.rmtree(R,ignore_errors=True); os.makedirs(D+'/files'); os.makedirs(R+'/data'); os.makedirs(R+'/his place')
exec(open('server/note.py').read())
se=dict(os.environ,PORT=str(P),DATA=D,LOCAL='1',FILES=D+'/files',TEST_KEYS=D+'/keys.json')
env=dict(os.environ,LEVI_DATA=R+'/data',LEVI_HOME=f'http://127.0.0.1:{P}',LEVI_LINK=f'ws://127.0.0.1:{P}/ws',LEVI_BUILD='5')
ok=lambda n,c,i='':print('ok   ' if c else 'FAIL ',n,i,flush=True)
if WIN:
    L=R+'/his place/Levi (1).exe'; shutil.copy('target/fast/Levi.exe',L); new=open(L,'rb').read()+b'newer'; mine='Levi.exe'; at=L
else:
    subprocess.run(['cp','-R','dist/Levi.app',R+'/his place/'],check=True); at=R+'/his place/Levi.app'; L=at+'/Contents/MacOS/Levi'
    subprocess.run(['cp','-R','dist/Levi.app',R+'/'],check=True); open(R+'/Levi.app/Contents/Resources/newer','w').write('x'); subprocess.run(['codesign','--force','--sign','-',R+'/Levi.app'],check=True)
    subprocess.run(['tar','-czf',R+'/n.tgz','-C',R,'Levi.app'],check=True); new=open(R+'/n.tgz','rb').read(); mine='Levi.tar.gz'
is_new=lambda:open(L,'rb').read()==new if WIN else os.path.exists(at+'/Contents/Resources/newer')
def send(s): return subprocess.run([L,'--send',json.dumps(s)],env=env).returncode==0
def req(m,u,b,h={}):
    c=http.client.HTTPConnection('127.0.0.1',P,timeout=20); c.request(m,u,b,h); r=c.getresponse(); return r.status,r.read()
def publish(n,body):
    parts={'Levi.exe':b'MZ','Levi.dmg':b'x','Levi.tar.gz':b'x',mine:body}
    for k,b in parts.items(): assert req('PUT','/release/'+k,b,{'Authorization':'Bearer '+note(n)})[0]==200
    return json.loads(req('POST','/release/go',json.dumps({k:hashlib.sha256(b).hexdigest() for k,b in parts.items()}),{'Authorization':'Bearer '+note(n)})[1])
s=subprocess.Popen(['node','server/server.js'],env=se,stdout=subprocess.DEVNULL); time.sleep(1.2)
p=subprocess.Popen([L],env=env,stderr=open(R+'/log.txt','w')); time.sleep(5)
try:
    ok('starts',p.poll() is None); ok('nothing new, nothing done',not is_new()); send({'Buy':'x'}); send({'Dev':'coins 777'}); time.sleep(.3)
    # something broken on the way must never go in
    r=publish(6,b'rubbish'); ok('told him straight away',r.get('told')==1,r); time.sleep(6); ok('won\'t take rubbish',p.poll() is None and not is_new() and not [f for f in os.listdir(R+'/his place') if f.endswith('.new')])
    t=time.time(); publish(7,new)
    while time.time()-t<30 and p.poll() is None: time.sleep(.2)
    ok('the old one leaves',p.poll()==0,f'{time.time()-t:.1f}s'); time.sleep(4); ok('the new one is in its place',is_new()); ok('and running',send('Come'))
    send({'Dev':'x'}); time.sleep(.5); ok('remembers everything',json.load(open(R+'/data/save.json'))['coins']>=777); print('left behind:',[f for f in os.listdir(R+'/his place')])
    time.sleep(3); ok('and stays put',send('Come'))
finally:
    subprocess.run([L,'--quit'],env=env); time.sleep(1); p.poll() is None and p.terminate(); s.terminate(); print(open(R+'/log.txt').read()[-400:])
