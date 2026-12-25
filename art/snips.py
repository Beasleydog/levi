# python art/snips.py : makes the scissors and clippers sounds and puts them in the pack
import numpy as np, struct, io, wave
R=24000; rng=np.random.default_rng(5)
def save(name,x):
    b=io.BytesIO(); w=wave.open(b,'wb'); w.setnchannels(1); w.setsampwidth(2); w.setframerate(R); w.writeframes((np.clip(x/np.abs(x).max()*.8,-1,1)*32767).astype('<i2').tobytes()); w.close(); return name.encode(),b.getvalue()
def snip(gap,pitch):
    n=int(R*.17); t=np.arange(n)/R; x=np.zeros(n)
    for at,a,d in ((0,.55,60),(gap,1.,75)):          # blades slide, then meet
        u=np.clip(t-at,0,None)*(t>=at); e=(t>=at)*np.exp(-u*d)
        x+=a*e*(sum(np.sin(2*np.pi*f*pitch*u)*g for f,g in ((3150,.5),(4720,.4),(6890,.35),(8800,.2)))*.55+rng.normal(0,.5,n))
    slide=np.convolve(rng.normal(0,1,n),[1,-1],'same')*np.exp(-((t-gap*.6)/.022)**2)*.28
    return x+slide
def buzz():
    n=int(R*.30); t=np.arange(n)/R; f=118+3*np.sin(2*np.pi*7*t); ph=2*np.pi*np.cumsum(f)/R
    x=sum(np.sin(ph*k)/k**.8 for k in range(1,22))+np.convolve(rng.normal(0,.8,n),[1,-.8],'same')*(1+np.sin(ph))*.5
    return x*np.minimum(1,np.minimum(t/.03,(t[-1]-t)/.06))
b=open('assets/sounds.pack','rb').read(); k,=struct.unpack_from('<I',b); p=4; all=[]
for _ in range(k):
    l=b[p]; nm=b[p+1:p+1+l]; p+=1+l; n,=struct.unpack_from('<I',b,p); all.append((nm,b[p+4:p+4+n])); p+=4+n
all=[a for a in all if not a[0].startswith((b'snip',b'buzz'))]+[save('snip_1',snip(.055,1)),save('snip_2',snip(.048,1.07)),save('buzz',buzz())]
open('assets/sounds.pack','wb').write(struct.pack('<I',len(all))+b''.join(bytes([len(n)])+n+struct.pack('<I',len(d))+d for n,d in all)); print(len(all))
