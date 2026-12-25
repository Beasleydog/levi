# python art/face.py : the little icon, his real face from art/site.py's pictures. Black curls turn to noise at 16 pixels, so the small ones have calmer fur and his eyes, nose and tongue come forward
from PIL import Image,ImageDraw,ImageFilter
import numpy as np
from scipy.ndimage import map_coordinates,gaussian_filter
S=768
src=Image.open('art/out/site/look-03.png').convert('RGBA'); a=np.asarray(src).astype(float)/255; rgb,al=a[...,:3],a[...,3]
x0,y0,x1,y1=src.getchannel('A').getbbox(); w=x1-x0; tongue=(al>.9)&(rgb[...,0]>.7)&(rgb[...,1]<.65)&(rgb[...,2]>.3); ys,xs=np.nonzero(tongue); tx,ty=xs.mean(),ys.mean()
fx,fy=tx,ty-w*.16      # the middle of his face, about the top of his nose
def icon(n,wide,bulge,calm,light,eyes=1,shine=2.2):
    """wide: his head's width across the icon; bulge: how much his features grow; calm: blur on the curls; light: lift for the fur; eyes, shine: the same for his eyes alone"""
    side=w/wide; v,u=np.mgrid[0:S,0:S]; X=x0+w/2+(u/S-.5)*side; Y=fy-w*.03+(v/S-.5)*side
    d=np.hypot((X-fx)/(w*.36),(Y-fy)/(w*.36)); k=1-(1-1/bulge)*np.where(d<1,(1-d**2)**2,0); X=fx+(X-fx)*k; Y=fy+(Y-fy)*k
    for s in(-1,1):
        cx,cy=fx+s*w*.118,fy-w*.135; d=np.hypot(X-cx,Y-cy)/(w*.075); k=1-(1-1/eyes)*np.where(d<1,(1-d**2)**2,0); X=cx+(X-cx)*k; Y=cy+(Y-cy)*k
    get=lambda c:map_coordinates(c,[Y,X],order=1,cval=0)
    A=get(al); P=np.dstack([get(rgb[...,i]*al) for i in range(3)])
    ex,ey=np.abs((X-fx)/w),(Y-fy)/w
    # what stays crisp: eyes, nose, tongue
    eye=np.exp(-(((ex-.118)/.045)**2+((ey+.135)/.04)**2)**2); nose=np.exp(-((ex/.075)**2+((ey+.005)/.05)**2)**2); tng=np.exp(-((ex/.1)**2+((ey-.155)/.06)**2)**2)
    keep=np.clip(eye+nose+tng,0,1)[...,None]
    soft=np.dstack([gaussian_filter(P[...,i],calm) for i in range(3)]) if calm else P; sa=gaussian_filter(A,calm)[...,None] if calm else A[...,None]
    fur=soft/np.maximum(sa,.02); fur=np.clip(fur*(1+light),0,1); face=P/np.maximum(A[...,None],.02)
    lum=face.max(-1,keepdims=True); face=np.where(eye[...,None]>.2,np.clip(face*(1+light*shine*np.clip((lum-.1)/.08,0,1)),0,1),face)
    c=fur*(1-keep)+face*keep; bg=np.array([255,196,64])/255; c=c*A[...,None]+bg*(1-A[...,None])
    m=Image.new('L',(S*2,S*2)); ImageDraw.Draw(m).ellipse((4,4,S*2-5,S*2-5),fill=255)
    o=Image.fromarray((np.clip(c,0,1)*255).astype('uint8')).convert('RGBA'); o.putalpha(m.resize((S,S),Image.LANCZOS)); return o.convert('RGBa').resize((n,n),Image.LANCZOS).convert('RGBA')
look=lambda n: icon(n,*((1.0,1.8,14,.2,1.9,14) if n<=20 else (.98,1.65,10,.25,1.75,11) if n<=32 else (.96,1.45,4,.3,1.4,6) if n<=64 else (.93,1.12,0,.4)))
if __name__=='__main__':
    s=[16,20,24,32,40,48,64]; look(128).save('assets/logo.png'); look(256).save('assets/logo.ico',sizes=[(n,n) for n in s+[256]],append_images=[look(n) for n in s])
    o=Image.new('RGB',(1310,380),(32,32,32)); x=10
    for n in(16,24,32,48,256):
        i=look(n); z=256//n; o.paste(i,(x,20),i) if n<256 else 0; k=i.resize((n*z,n*z),0); o.paste(k,(x,100),k); x+=260
    o.save('art/out/run/face_sizes.png')
