# python art/page.py [address] : tries the download page like a person would, with a finger and with a mouse. Is the head smooth, can the ball be thrown, does the page stay put?
import sys,time
from playwright.sync_api import sync_playwright
URL=sys.argv[1] if len(sys.argv)>1 else 'http://localhost:8123/'; bad=0
def ok(n,g,x=''):
    global bad; bad+=not g; print('ok   ' if g else 'FAIL ',n,x)
with sync_playwright() as p:
    b=p.chromium.launch(channel='chrome',args=['--enable-unsafe-swiftshader'])
    for kind in('phone','desktop'):
        print('==',kind); ph=kind=='phone'
        c=b.new_context(**(p.devices['Pixel 7'] if ph else {'viewport':{'width':1280,'height':800}})); g=c.new_page(); errs=[]; g.on('pageerror',lambda e:errs.append(str(e))); g.on('console',lambda m:errs.append(m.text) if m.type=='error' else 0)
        g.goto(URL); t=time.time()
        try: g.wait_for_function('ready',timeout=20000)
        except Exception: pass
        ok('moving face ready',g.evaluate('ready'),f'{time.time()-t:.1f}s'); cdp=c.new_cdp_session(g)
        def touch(kind_,x=0,y=0): cdp.send('Input.dispatchTouchEvent',{'type':kind_,'touchPoints':[] if kind_=='touchEnd' else [{'x':x,'y':y}]})
        def ball(): r=g.evaluate('(()=>{const r=ball.getBoundingClientRect();return [r.left+r.width/2,r.top+r.height/2]})()'); return r
        def drag(pts,gap=.016):
            x,y=pts[0]
            if ph: touch('touchStart',x,y)
            else: g.mouse.move(x,y); g.mouse.down()
            for x,y in pts[1:]:
                (touch('touchMove',x,y) if ph else g.mouse.move(x,y)); time.sleep(gap)
            touch('touchEnd') if ph else g.mouse.up()
        # turning: how far his head goes each frame
        g.evaluate('''()=>{busy=true;at.x=0;at.y=1;at.vx=at.vy=0;want.x=6;want.y=1.6;window.T=[];go();const f=()=>{T.push([performance.now(),at.x]);if(T.length<90)requestAnimationFrame(f)};requestAnimationFrame(f)}'''); time.sleep(2.5)
        T=g.evaluate('T'); d=[(b1-a1)/max(1,t1-t0)*16.7 for (t0,a1),(t1,b1) in zip(T,T[1:])]; ok('no jumps while turning',max(d)<.75 and T[-1][1]>5.9,f'largest step {max(d):.2f} of a pose, ended at {T[-1][1]:.2f}, {len(set(round(x[1],3) for x in T))} different poses')
        shots=[]
        for x,y in((3,1),(3.5,1),(4.5,.5),(1.5,1.5)): g.evaluate(f'()=>{{at.x=want.x={x};at.y=want.y={y};at.vx=at.vy=0;draw()}}'); g.locator('#face').screenshot(path=f'art/out/run/page_{kind}_{len(shots)}.png'); shots.append(1)
        g.evaluate('()=>{busy=false;ahead()}'); time.sleep(1)
        # drag it about slowly: follows the finger, page doesn't scroll, stays where it's dropped
        x,y=ball(); g.evaluate('window.S=scrollY'); pts=[(x+i*4,y-i*7) for i in range(30)]; 
        if ph: touch('touchStart',x,y)
        else: g.mouse.move(x,y); g.mouse.down()
        for q in pts: (touch('touchMove',*q) if ph else g.mouse.move(*q)); time.sleep(.016)
        time.sleep(.3); bx,by=ball(); ok('the ball stays under the finger',abs(bx-pts[-1][0])<3 and abs(by-pts[-1][1])<3,(bx-pts[-1][0],by-pts[-1][1])); ok('the page stays put',g.evaluate('scrollY')==g.evaluate('S')); ok('he watches it',g.evaluate('Math.abs(want.x-3)+Math.abs(want.y-1)')>.2)
        touch('touchEnd') if ph else g.mouse.up()
        time.sleep(1.8); ok('put down gently: it drops and waits',g.evaluate('!thrown && b.y===room().floor'),g.evaluate('[thrown,b.y,room().floor]'))
        # a flick downwards must not scroll either; then a real throw, up and to the right
        x,y=ball(); g.evaluate('window.S=scrollY'); 
        drag([(x,y),(x+2,y-8),(x+10,y-40),(x+25,y-80),(x+45,y-125),(x+70,y-170)]); time.sleep(.1); v=g.evaluate('[thrown,b.vx,b.vy,b.x,b.y]'); ok('a flick throws it that way',v[0] and v[1]>100,v); g.screenshot(path=f'art/out/run/page_{kind}_throw.png')
        try: g.wait_for_function('busy',timeout=6000); time.sleep(.55); g.screenshot(path=f'art/out/run/page_{kind}_caught.png'); g.wait_for_function('!busy && !thrown',timeout=5000); ok('he catches it and gives it back',g.evaluate('ball.style.transform')=='')
        except Exception as e: ok('he catches it',False,str(e)[:80])
        ok('page still where it was',g.evaluate('scrollY')==g.evaluate('S'))
        x,y=ball(); g.touchscreen.tap(x,y) if ph else g.mouse.click(x,y); time.sleep(.2); ok('a tap still throws it',g.evaluate('thrown')); g.wait_for_function('!busy && !thrown',timeout=8000)
        if ph:
            x,y=ball(); drag([(x,y)]+[(x,y-i*12) for i in range(1,12)]); ok('dragging up does not scroll',g.evaluate('scrollY')==g.evaluate('S')); g.wait_for_function('!busy && !thrown',timeout=8000)
            drag([(200,500)]+[(200,500-i*14) for i in range(1,20)]); time.sleep(.6); ok('the rest of the page still scrolls',g.evaluate('scrollY')>50,g.evaluate('scrollY')); g.evaluate('scrollTo(0,0)'); time.sleep(.3)
        x,y=g.evaluate('(()=>{const r=face.getBoundingClientRect();return [r.left+r.width/2,r.top+r.height*.5]})()'); g.touchscreen.tap(x,y) if ph else g.mouse.click(x,y); time.sleep(.2); ok('boop',g.evaluate("over")=='boop'); time.sleep(1)
        ok('no errors',not errs,errs[:3]); c.close()
    b.close()
sys.exit(bad>0)
