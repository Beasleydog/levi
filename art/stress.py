# opens the House repeatedly, reports which come up blank and what the threads are doing
import subprocess,sys,time,re
import collections
tabs=sys.argv[1:]
src=open('art/tabs.py').read()
r=collections.Counter()
from PIL import Image
for n in range(3):
    subprocess.run(['python','art/tabs.py',*tabs],capture_output=True)
    for t in set(tabs):
        im=Image.open(f"art/out/run/tab_{t.replace(' ','')}.png").convert('L'); lo,hi=im.getextrema()
        r[(t,'blank' if hi-lo<8 else 'ok')]+=1
print(dict(r))
