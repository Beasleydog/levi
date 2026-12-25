# python art/squish.py : makes the bite sounds and puts them in the pack
import sys; sys.argv=['x']
import re; src=open('art/snips.py').read().split("b=open(")[0]; exec(src)
def squish(seed,f0):
    r=np.random.default_rng(seed); n=int(R*.26); t=np.arange(n)/R; x=np.zeros(n)
    x+=np.sin(2*np.pi*(f0*t-90*t*t))*np.exp(-t*26)*.9                       # the bite
    for _ in range(26):                                                      # and the wet bits: little rising bubbles
        at=abs(r.normal(.05,.05)); f=r.uniform(260,900); u=np.clip(t-at,0,None); e=(t>=at)*np.exp(-u*r.uniform(70,150)); x+=.34*e*np.sin(2*np.pi*(f*u+f*3.2*u*u))
    nz=r.normal(0,1,n); k=np.hanning(9); k/=k.sum(); nz=np.convolve(nz,k,'same'); x+=nz*np.exp(-((t-.045)/.035)**2)*.75
    return x*np.minimum(1,(t[-1]-t)/.03)
b=open('assets/sounds.pack','rb').read(); k,=struct.unpack_from('<I',b); p=4; all=[]
for _ in range(k):
    l=b[p]; nm=b[p+1:p+1+l]; p+=1+l; n,=struct.unpack_from('<I',b,p); all.append((nm,b[p+4:p+4+n])); p+=4+n
all=[a for a in all if not a[0].startswith(b'squish')]+[save(f'squish_{i+1}',squish(i+3,f)) for i,f in enumerate((150,175,132))]
open('assets/sounds.pack','wb').write(struct.pack('<I',len(all))+b''.join(bytes([len(n)])+n+struct.pack('<I',len(d))+d for n,d in all)); print(len(all))
