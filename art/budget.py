# python art/budget.py exe : what Levi costs in each state (share of the whole computer), about a minute
import subprocess,json,time,os,sys,psutil
L=os.path.abspath(sys.argv[1]); D=os.path.abspath('art/out/run'); env=dict(os.environ,LEVI_DATA=D,LEVI_PHOTOS=D+'/photos')
send=lambda c: subprocess.run([L,'--send',json.dumps(c)],env=env)
dev=lambda s: send({'Dev':s})
def doing(): dev('x'); time.sleep(.3); return json.load(open(D+'/save.json'))['doing']
def m(n,s=7):
    a=sum(q.cpu_times()[:2]); t=time.perf_counter(); time.sleep(s); b=sum(q.cpu_times()[:2]); i=q.memory_info()
    print(f"{n:10} cpu {(b-a)/(time.perf_counter()-t)/psutil.cpu_count()*100:.2f}%  working {i.rss/2**20:.0f} MB  private {i.private/2**20:.0f} MB",end='  ',flush=True)
p=subprocess.Popen([L],env=env); q=psutil.Process(p.pid); time.sleep(4)
try:
    send('PutAllAway'); dev('mouse 900 500 0 0')
    for n,c in [('wander','do wander'),('zoom','do zoom'),('chase','do chase'),('sit','do sit'),('nap','do nap')]:
        dev(c); time.sleep(4 if n=='nap' else .7); m(n); print(doing())
    f=subprocess.Popen([sys.executable,'-c',"import tkinter as t;r=t.Tk();r.attributes('-fullscreen',1,'-topmost',1);r.configure(bg='#202020');r.after(13000,r.destroy);r.after(100,r.focus_force);r.mainloop()"])
    time.sleep(4.5); m('hidden',6); print(); f.wait(); time.sleep(2.5); m('back',4); print(doing())
finally:
    subprocess.run([L,'--quit'],env=env); print('exit',p.wait(6))
