# python server/test.py : tries the server on this computer: page, downloads, publishing, and what it refuses
import subprocess,json,time,os,shutil,urllib.request as U,urllib.error,http.client,sys
D=os.path.abspath('art/out/server'); shutil.rmtree(D,ignore_errors=True)
P=3299; H=f'http://127.0.0.1:{P}'; env=dict(os.environ,PORT=str(P),DATA=D,LOCAL='1',FILES=D+'/files',TEST_KEYS=D+'/keys.json'); os.makedirs(D+'/files'); shutil.copy('dist/Levi.exe',D+'/files/')
exec(open('server/note.py').read())
bad=0
def ok(n,c,i=''):
    global bad; bad+=not c; print('ok   ' if c else 'FAIL ',n,i,flush=True)
def get(u,h={},body=None,method=None):
    c=http.client.HTTPConnection('127.0.0.1',P,timeout=10); c.request(method or ('POST' if body is not None else 'GET'),u,json.dumps(body) if body is not None else None,h); r=c.getresponse(); b=r.read(); return r.status,b,dict(r.getheaders())
s=subprocess.Popen(['node','server/server.js'],env=env); time.sleep(1.2)
try:
    c,b,h=get('/'); ok('page',c==200 and b'Levi' in b); ok('unchanged page costs nothing',get('/',{'If-None-Match':h['ETag']})[0]==304)
    ok('no wandering off',all(get(u)[0] in(400,404) for u in('/../server/server.js','/%2e%2e/server/package.json','/.git/config','/..%5cCargo.toml','/%')))
    n=os.path.getsize('dist/Levi.exe'); c,b,h=get('/Levi.exe'); ok('download',c==200 and len(b)==n and 'attachment' in h['Content-Disposition']); c,b,h=get('/Levi.exe',{'Range':'bytes=0-9'}); ok('resumes',c==206 and len(b)==10)
    ok('no control page, no line',all(get(u)[0]==404 for u in('/sam','/sam/','/sam/state','/ws','/pic/'+'0'*32)) and get('/sam/do',{},{'do':'zoom'})[0]==405 and get('/ws',{'Connection':'Upgrade','Upgrade':'websocket','Sec-WebSocket-Version':'13','Sec-WebSocket-Key':'dGhlIHNhbXBsZSBub25jZQ=='})[0]==404)
    # publishing: only a note signed by GitHub, for this repository's release branch
    F=D+'/files'; part=[b'MZ exe'*999,b'dmg'*999,b'tar'*999]; names=['Levi.exe','Levi.dmg','Levi.tar.gz']; import hashlib
    ok('no version yet',get('/update.json')[0]==404)
    def put(u,data,tok,m='PUT'):
        c=http.client.HTTPConnection('127.0.0.1',P,timeout=10); c.request(m,u,data,{'Authorization':'Bearer '+tok}); r=c.getresponse(); return r.status,r.read()
    for why,ch in [('forged',{'forge':1}),('another repository',{'repository':'x/y'}),('another branch',{'ref':'refs/heads/main'}),('another workflow',{'workflow_ref':'Beasleydog/levi/.github/workflows/mac.yml@refs/heads/release'}),('stale',{'exp':1}),('for someone else',{'aud':'https://x'})]: ok('refuses '+why,put('/release/Levi.exe',b'x',note(7,**ch))[0]==403)
    ok('refuses no note',put('/release/Levi.exe',b'x','a.b.c')[0]==403 and get('/release/go',{},{})[0]==403); t=note(7); ok('takes the parts',all(put('/release/'+n,b,t)[0]==200 for n,b in zip(names,part)))
    sums={n:hashlib.sha256(b).hexdigest() for n,b in zip(names,part)}; ok('checks them',put('/release/go',json.dumps({**sums,'Levi.exe':'0'}),t,'POST')[0]==400 and get('/update.json')[0]==404); r=put('/release/go',json.dumps(sums),t,'POST'); ok('publishes',r[0]==200,r[1])
    v=json.loads(get('/update.json')[1]); ok('says so',v['build']==7 and v['files']['Levi.exe']['sha256']==sums['Levi.exe']); ok('serves it',get('/get/7/Levi.tar.gz')[1]==part[2] and get('/Levi.exe')[1]==part[0] and get('/Levi.dmg')[1]==part[1]); ok('never goes backwards',put('/release/go',json.dumps(sums),note(6),'POST')[0]==409)
    ok('still up',get('/health')[1]==b'ok')
finally: s.terminate()
sys.exit(bad>0)
