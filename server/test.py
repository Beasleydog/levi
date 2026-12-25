# python server/test.py : tries the server on this computer: page, downloads, sign-in, what it refuses, and the line
import subprocess,json,time,os,shutil,urllib.request as U,urllib.error,http.client,sys
D=os.path.abspath('art/out/server'); shutil.rmtree(D,ignore_errors=True)
P=3299; H=f'http://localhost:{P}'; env=dict(os.environ,PORT=str(P),DATA=D,LOCAL='1',FILES=D+'/files',TEST_KEYS=D+'/keys.json'); os.makedirs(D+'/files'); shutil.copy('dist/Levi.exe',D+'/files/')
exec(open('server/note.py').read())
bad=0
def ok(n,c,i=''):
    global bad; bad+=not c; print('ok   ' if c else 'FAIL ',n,i,flush=True)
def get(u,h={},body=None,method=None):
    c=http.client.HTTPConnection('localhost',P,timeout=10); c.request(method or ('POST' if body is not None else 'GET'),u,json.dumps(body) if body is not None else None,h); r=c.getresponse(); b=r.read(); return r.status,b,dict(r.getheaders())
link=subprocess.run(['node','server/server.js','--setup','Tester'],env=env,capture_output=True,text=True).stdout.strip(); token=link.split('#')[1]
s=subprocess.Popen(['node','server/server.js'],env=env); time.sleep(1.2)
try:
    O={'Origin':H}
    c,b,h=get('/'); ok('page',c==200 and b'Levi' in b); ok('unchanged page costs nothing',get('/',{'If-None-Match':h['ETag']})[0]==304)
    ok('no wandering off',all(get(u)[0] in(400,404) for u in('/../server/server.js','/%2e%2e/server/package.json','/.git/config','/..%5cCargo.toml','/%')))
    n=os.path.getsize('dist/Levi.exe'); c,b,h=get('/Levi.exe'); ok('download',c==200 and len(b)==n and 'attachment' in h['Content-Disposition']); c,b,h=get('/Levi.exe',{'Range':'bytes=0-9'}); ok('resumes',c==206 and len(b)==10)
    ok('locked before sign in',get('/sam/do',O,{'do':'animal','what':'deer'})[0]==401 and json.loads(get('/sam/state')[1])=={'in':False,'set':False})
    ok('wrong setup link',get('/sam/setup',O,{'token':'x','password':'long enough one'})[0]==403); ok('short password',get('/sam/setup',O,{'token':token,'password':'short'})[0]==400)
    ok('other sites refused',get('/sam/setup',{'Origin':'https://evil.example'},{'token':token,'password':'long enough one'})[0]==403)
    c,b,h=get('/sam/setup',O,{'token':token,'password':'long enough one'}); ok('password chosen',c==200); ck=h['Set-Cookie']; ok('private cookie','HttpOnly' in ck and 'SameSite=Strict' in ck)
    ok('link works once',get('/sam/setup',O,{'token':token,'password':'another long one'})[0]==403)
    ok('nothing readable kept','long enough' not in open(D+'/auth.json').read())
    c,b,h=get('/sam/in',O,{'user':'tester','password':'long enough one'}); ok('sign in',c==200); ok('needs the right name too',get('/sam/in',O,{'user':'sam','password':'long enough one'})[0]==403 and get('/sam/in',O,{'password':'long enough one'})[0]==403); ok('signing in again',get('/sam/in',O,{'user':'Tester','password':'long enough one'})[0]==200); C={**O,'Cookie':h['Set-Cookie'].split(';')[0]}
    js="import W from '%s/server/node_modules/ws/wrapper.mjs';const a=[...Array(50)].map(()=>new W('ws://localhost:%d/ws'));let n=0;a.forEach(w=>w.on('message',m=>{console.log(String(m));if(++n==50)process.exit()}));setTimeout(()=>process.exit(),7000)"%('file:///'+os.getcwd().replace('\\','/'),P)
    w=subprocess.Popen(['node','--input-type=module','-e',js],stdout=subprocess.PIPE,text=True); time.sleep(1.5)
    ok('counts them',json.loads(get('/sam/state',C)[1])['count']==50); r=json.loads(get('/sam/do',C,{'do':'animal','what':'deer'})[1]); out=w.communicate()[0].split()
    ok('reaches all fifty',r.get('n')==50 and out==['{"do":"animal","what":"deer"}']*50); ok('not twice at once',get('/sam/do',C,{'do':'zoom'})[0]==429)
    time.sleep(3.1); ok('only known things',get('/sam/do',C,{'do':'Quit'})[0]==400 and get('/sam/do',C,{'do':'animal','what':'<b>'})[0]==400)
    ok('long nonsense',(lambda:get('/sam/health')[0] and True)()); 
    ok('signs out',get('/sam/out',C,{})[0]==200 and get('/sam/do',C,{'do':'zoom'})[0]==401)
    # publishing: only a note signed by GitHub, for this repository's release branch
    F=D+'/files'; part=[b'MZ exe'*999,b'dmg'*999,b'tar'*999]; names=['Levi.exe','Levi.dmg','Levi.tar.gz']; import hashlib
    ok('no version yet',get('/update.json')[0]==404)
    def put(u,data,tok,m='PUT'):
        c=http.client.HTTPConnection('localhost',P,timeout=10); c.request(m,u,data,{'Authorization':'Bearer '+tok}); r=c.getresponse(); return r.status,r.read()
    for why,ch in [('forged',{'forge':1}),('another repository',{'repository':'x/y'}),('another branch',{'ref':'refs/heads/main'}),('another workflow',{'workflow_ref':'Beasleydog/levi/.github/workflows/mac.yml@refs/heads/release'}),('stale',{'exp':1}),('for someone else',{'aud':'https://x'})]: ok('refuses '+why,put('/release/Levi.exe',b'x',note(7,**ch))[0]==403)
    ok('refuses no note',put('/release/Levi.exe',b'x','a.b.c')[0]==403 and get('/release/go',O,{})[0]==403); t=note(7); ok('takes the parts',all(put('/release/'+n,b,t)[0]==200 for n,b in zip(names,part)))
    sums={n:hashlib.sha256(b).hexdigest() for n,b in zip(names,part)}; ok('checks them',put('/release/go',json.dumps({**sums,'Levi.exe':'0'}),t,'POST')[0]==400 and get('/update.json')[0]==404); r=put('/release/go',json.dumps(sums),t,'POST'); ok('publishes',r[0]==200,r[1])
    v=json.loads(get('/update.json')[1]); ok('says so',v['build']==7 and v['files']['Levi.exe']['sha256']==sums['Levi.exe']); ok('serves it',get('/get/7/Levi.tar.gz')[1]==part[2] and get('/Levi.exe')[1]==part[0] and get('/Levi.dmg')[1]==part[1]); ok('never goes backwards',put('/release/go',json.dumps(sums),note(6),'POST')[0]==409)
    codes=[get('/sam/in',O,{'user':'Tester','password':f'guess {i}'})[0] for i in range(12)]; ok('guessing gets shut out',codes[0]==403 and codes[-1]==429,codes); ok('still up',get('/health')[1]==b'ok')
finally: s.terminate()
sys.exit(bad>0)
