# python art/near.py deer ... : cuts a film from art/hunt.py down to the attack, as a sheet of pictures
import subprocess,glob,os,sys
import numpy as np
from PIL import Image
os.chdir('art/out/run')
for k in sys.argv[1:]:
    os.makedirs('f_'+k,exist_ok=True)
    for x in glob.glob(f'f_{k}/*.png'): os.remove(x)
    subprocess.run(['ffmpeg','-loglevel','error','-y','-i',f'hunt_{k}.mkv','-vf','fps=5',f'f_{k}/%03d.png'])
    f=[Image.open(x).convert('RGB') for x in sorted(glob.glob(f'f_{k}/*.png'))]; W,H=f[0].size; hit=None; base=np.asarray(f[0]).astype(int)
    for i,x in enumerate(f):
        a=np.asarray(x).astype(int); m=(a[...,0]>190)&(a[...,1]<60)&(a[...,2]<70)&(np.arange(H)[:,None]<H*.93)&(abs(a-base).sum(2)>90)
        if m.sum()>250: hit=(i,np.median(np.nonzero(m)[1]),np.median(np.nonzero(m)[0])); break
    if not hit: print(k,'no bite seen'); continue
    s,cx,cy=hit; S=int(H*.32); o=Image.new('RGB',(6*330,4*330))
    for n in range(24):
        j=s-3+n
        if 0<=j<len(f): x0=int(min(max(cx-S/2,0),W-S)); y0=int(min(max(cy-S*.55,0),H-S)); o.paste(f[j].crop((x0,y0,x0+S,y0+S)).resize((328,328)),((n%6)*330,(n//6)*330))
    o.save(f'near_{k}.png'); print(k,'bite at',s/5)
