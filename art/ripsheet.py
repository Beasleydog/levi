"""python art/ripsheet.py 1 2 3 ... [at=7.5] [ppu=170] : pictures of those holes, side by side, in art/out/rip/sheet.png (dev build)"""
import sys,subprocess,os; from PIL import Image; from concurrent.futures import ThreadPoolExecutor as P
o=dict(a.split('=') for a in sys.argv[1:] if '=' in a); s=[a for a in sys.argv[1:] if '=' not in a]; at=o.get('at','7.5').split(','); jobs=[(n,t) for n in s for t in at]
def go(j):
    d=f'art/out/rip/w{j[0]}_{j[1]}/'; subprocess.run([os.path.abspath('target/fast/Levi.exe'),'--film',d,'rip'+j[0],j[1],o.get('ppu','170')],env={**os.environ,'FRAMES':'1',**({'MEND':o['mend']} if 'mend' in o else {})},capture_output=True); return Image.open(d+'0000.png').convert('RGB')
with P(4) as p: im=list(p.map(go,jobs))
c=int(o.get('cols','3')); w,h=(960,600) if o.get('big') else (640,400); r=-(-len(im)//c); out=Image.new('RGB',(c*w,r*h))
for i,x in enumerate(im): out.paste(x.resize((w,h),1),(i%c*w,i//c*h))
out.save('art/out/rip/sheet.png')
