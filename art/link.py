# python art/link.py : a real Levi on this desktop taking orders from a server on this computer. Leaves the server up with KEEP=1
import subprocess,json,time,os,shutil,http.client,sys
R=os.path.abspath('art/out/run'); L=R+'/Levi_test.exe'; D=os.path.abspath('art/out/server'); P=3299; O={'Origin':f'http://localhost:{P}'}
shutil.copy('target/fast/Levi.exe',L); shutil.rmtree(D,ignore_errors=True)
se=dict(os.environ,PORT=str(P),DATA=D,LOCAL='1'); env=dict(os.environ,LEVI_DATA=R,LEVI_LINK=f'ws://localhost:{P}/ws',LEVI_PHOTOS=R+'/photos')
def post(u,b,h=O):
    c=http.client.HTTPConnection('localhost',P,timeout=10); c.request('POST',u,json.dumps(b),h); r=c.getresponse(); return json.loads(r.read()),r.getheader('Set-Cookie')
def get(u,h):
    c=http.client.HTTPConnection('localhost',P,timeout=10); c.request('GET',u,headers=h); return json.loads(c.getresponse().read())
def send(s): subprocess.run([L,'--send',json.dumps(s)],env=env)
def st(): send({'Dev':'x'}); time.sleep(.3); return json.load(open(R+'/save.json'))
ok=lambda n,c,i='':print('ok   ' if c else 'FAIL ',n,i,flush=True)
tok=subprocess.run(['node','server/server.js','--setup','Tester'],env=se,capture_output=True,text=True).stdout.strip().split('#')[1]
s=subprocess.Popen(['node','server/server.js'],env=se,stdout=subprocess.DEVNULL); time.sleep(1)
_,ck=post('/sam/setup',{'token':tok,'password':'long enough one'}); C={**O,'Cookie':ck.split(';')[0]}; count=lambda:get('/sam/state',C)['count']
d=json.load(open(R+'/save.json')); d['kills']=[]; d.update(parked=False,peek=False); d['settings'].update(surprises=True,wild=True,quiet=False,calm=False,photos=True); json.dump(d,open(R+'/save.json','w'))
p=subprocess.Popen([L],env=env,stderr=open(R+'/log.txt','w'))
try:
    time.sleep(3); ok('he calls in',count()==1)
    r,_=post('/sam/do',{'do':'zoom'},C); time.sleep(1.8); x=st()['doing']; ok('zoomies',x=='Having the zoomies',x); time.sleep(1.5)
    post('/sam/do',{'do':'animal','what':'fox'},C); time.sleep(17); k=[z['id'] for z in st()['kills']]; ok('the fox came and went',k==['fox'],k)
    post('/sam/do',{'do':'photo'},C); time.sleep(5); subprocess.run(['ffmpeg','-loglevel','error','-y','-f','gdigrab','-i','desktop','-frames:v','1',R+'/link_photo.png'])
    s.terminate(); s.wait(); s=subprocess.Popen(['node','server/server.js'],env=se,stdout=subprocess.DEVNULL); time.sleep(12)
    _,ck=post('/sam/in',{'user':'Tester','password':'long enough one'}); C['Cookie']=ck.split(';')[0]; ok('calls back after the server restarts',count()==1,count())
    a=st()['settings']; a['surprises']=False; send({'Settings':a}); time.sleep(.5); q=st()['kills']; post('/sam/do',{'do':'animal','what':'mouse'},C); time.sleep(3); ok('switched off, nothing comes',count()==0,count())
finally:
    subprocess.run([L,'--quit'],env=env)
    try:p.wait(5)
    except Exception:p.terminate()
    print(open(R+'/log.txt').read()[-300:])
    if not os.environ.get('KEEP'): s.terminate()
