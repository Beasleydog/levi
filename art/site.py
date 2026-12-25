# python art/site.py : redoes the pictures of him on the download page (needs a --features dev build). Hunting and cursor stealing are surprises: they stay off the page
import subprocess,os,glob,time
from concurrent.futures import ThreadPoolExecutor as T
from PIL import Image
D='art/out/site'; os.makedirs(D,exist_ok=True)
subprocess.run([os.path.abspath('target/fast/Levi.exe'),'--shot',D,'site'],check=True)
def one(f):
    n=os.path.basename(f)[:-4]; i=Image.open(f).convert('RGBA'); i=i.convert('RGBa').resize((i.width//2,i.height//2),Image.LANCZOS).convert('RGBA')
    if n in('fetch','finds','nap','cut'): i=i.crop(i.getchannel('A').point(lambda a:255*(a>30)).getbbox())
    for k in range(8):      # something else may be looking at the old one for a moment
        try: i.save(f'site/img/{n}.webp',quality=82,method=5); break
        except OSError:
            if k==7: raise
            time.sleep(.4)
    return n,i.size
with T(6) as t: print(dict(t.map(one,sorted(f for f in glob.glob(D+'/*.png') if not f.endswith(('hunt.png','thief.png'))))))
