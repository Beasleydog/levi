# python art/sam.py : signs in to the control page in Chrome, uploads a picture, uses a link, and a real Levi drags each one in
import subprocess,json,time,os,shutil,http.server,threading,io
from PIL import Image,ImageDraw
from playwright.sync_api import sync_playwright
R=os.path.abspath('art/out/run'); L=R+'/Levi_test.exe'; D=os.path.abspath('art/out/server_sam'); P=3297; H=f'http://localhost:{P}'
shutil.copy('target/fast/Levi.exe',L); shutil.rmtree(D,ignore_errors=True)
se=dict(os.environ,PORT=str(P),DATA=D,LOCAL='1',TEST_PICS='localhost:3296'); env=dict(os.environ,LEVI_DATA=R,LEVI_LINK=f'ws://localhost:{P}/ws',LEVI_HOME=H,LEVI_PHOTOS=R+'/none')
im=Image.new('RGBA',(700,700)); d=ImageDraw.Draw(im); d.ellipse((20,20,680,680),fill=(255,200,40,255)); d.ellipse((190,220,270,320),fill=(40,30,30,255)); d.ellipse((430,220,510,320),fill=(40,30,30,255)); d.arc((170,250,530,560),20,160,fill=(40,30,30,255),width=34); im.save(R+'/smile.png')
ph=Image.new('RGB',(3000,2000),(40,120,200)); ImageDraw.Draw(ph).rectangle((300,300,2700,1700),fill=(240,90,70)); x=ph.getexif(); x[274]=6; x[0x8825]={1:'N',2:(42.0,16.0,0.0)}; ph.save(R+'/phone.jpg',exif=x); jpg=open(R+'/phone.jpg','rb').read()
class Site(http.server.BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_GET(self): self.send_response(200); self.end_headers(); self.wfile.write(jpg)
threading.Thread(target=http.server.ThreadingHTTPServer(('localhost',3296),Site).serve_forever,daemon=True).start()
def send(s): subprocess.run([L,'--send',json.dumps(s)],env=env)
def st(): send({'Dev':'x'}); time.sleep(.3); return json.load(open(R+'/save.json'))
def till(js,t=15):
    end=time.time()+t
    while not g.evaluate(js):
        if time.time()>end: raise TimeoutError(js+' / '+g.inner_text('#picsaid'))
        time.sleep(.1)
ok=lambda n,c,i='':print('ok   ' if c else 'FAIL ',n,i,flush=True)
desk=lambda n:subprocess.run(['ffmpeg','-loglevel','error','-y','-f','gdigrab','-i','desktop','-frames:v','1',f'{R}/{n}.png'])
link=subprocess.run(['node','server/server.js','--setup','Tester'],env=se,capture_output=True,text=True).stdout.strip()
s=subprocess.Popen(['node','server/server.js'],env=se,stdout=subprocess.DEVNULL); time.sleep(1)
d=json.load(open(R+'/save.json')); d.update(parked=False,peek=False); d['settings'].update(quiet=False,calm=False,photos=True); json.dump(d,open(R+'/save.json','w'))
p=subprocess.Popen([L],env=env,stderr=open(R+'/log.txt','w'))
try:
    with sync_playwright() as w:
        b=w.chromium.launch(channel='chrome'); g=b.new_page(viewport={'width':390,'height':844}); errs=[]; g.on('pageerror',lambda e:errs.append(str(e))); g.on('console',lambda m:m.type=='error' and errs.append(m.text))
        g.goto(link); till("document.querySelector('#user').value"); g.fill('#pass','long enough one'); g.fill('#pass2','long enough one'); g.click('#go'); g.wait_for_selector('#room:not([hidden])')
        ok('nothing to send yet',g.is_disabled('#sendpic'))
        g.set_input_files('#file',R+'/smile.png'); till("document.querySelector('#sendpic').disabled===false"); u=g.input_value('#link'); ok('upload gives a link',u.startswith(H+'/pic/') and u.endswith('.png'),u)
        g.screenshot(path=R+'/sam_phone.png',full_page=True); g.click('#sendpic'); till("document.querySelector('#picsaid').textContent.includes('sent to')"); ok('sent',True,g.inner_text('#picsaid'))
        n=0
        for i in range(24):
            time.sleep(.5); x=st()['doing']; n+=x=='Fetching something to show you'
            if n==14: break
        desk('sam_pull'); time.sleep(4); desk('sam_done'); ok('he went to get it',n>2,x)
        g.fill('#link','http://localhost:3296/holiday'); till("document.querySelector('#sendpic').disabled===false"); wh=g.evaluate("[show.naturalWidth,show.naturalHeight]"); ok('a link works, the right way up',wh==[933,1400],wh)
        i=g.get_attribute('#show','src'); q=Image.open(io.BytesIO(g.request.get(H+i).body())); ok('no place or camera left in it',not dict(q.getexif()),q.format)
        g.click('#sendpic'); time.sleep(11); desk('sam_two'); 
        g.fill('#link',u); till("document.querySelector('#sendpic').disabled===false"); ok('its own link can be used again',True)
        g.fill('#link','http://127.0.0.1/x.png'); till("document.querySelector('#picsaid').textContent.includes('private')"); ok('says why not',g.is_disabled('#sendpic'))
        ok('narrow screen fits',g.evaluate('document.documentElement.scrollWidth')<=390); ok('no page errors',not [e for e in errs if '400' not in e],errs); b.close()
    ok('still running',p.poll() is None)
finally:
    subprocess.run([L,'--quit'],env=env)
    try:p.wait(5)
    except Exception:p.terminate()
    print(open(R+'/log.txt').read()[-300:]); s.terminate()
