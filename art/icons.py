# python art/icons.py : the app's icons and the page's preview picture, from art/site.py's pictures
from PIL import Image,ImageDraw,ImageFont
import io
from fontTools.ttLib import TTFont
Y=(255,201,77)
def font(n,s,w=None):
    f=TTFont(f'site/fonts/{n}.woff2'); f.flavor=None; b=io.BytesIO(); f.save(b); b.seek(0); t=ImageFont.truetype(b,s)
    if w: t.set_variation_by_axes([w])
    return t
def shape(n,r):
    m=Image.new('L',(n*4,n*4)); d=ImageDraw.Draw(m); d.ellipse((0,0,n*4-1,n*4-1),fill=255) if r is None else d.rounded_rectangle((0,0,n*4-1,n*4-1),r*4,fill=255); return m.resize((n,n),Image.LANCZOS)
def on(size,dog,w,x,y,bg,r=0,top=None):
    o=Image.new('RGBA',(size,size),bg)
    if top:
        g=Image.linear_gradient('L').resize((size,size)); o=Image.composite(Image.new('RGBA',(size,size),bg),Image.new('RGBA',(size,size),top),g)
    d=dog.resize((w,round(dog.height*w/dog.width)),Image.LANCZOS); o.alpha_composite(d,(max(0,x),max(0,y)),(max(0,-x),max(0,-y)))
    if r!=0: o.putalpha(shape(size,r))
    return o
face=Image.open('art/out/site/look-13.png').convert('RGBA'); face=face.crop(face.getchannel('A').getbbox()); tilt=face.rotate(7,Image.BICUBIC,expand=True); tilt=tilt.crop(tilt.getchannel('A').getbbox())
# the app: round, on tan. The Mac: Apple's rounded square with its margin
big=on(1024,tilt,960,32,96,(232,194,138,255),None); big.resize((256,256),Image.LANCZOS).save('assets/logo.png'); big.save('assets/logo.ico',sizes=[(n,n) for n in(16,24,32,48,64,256)])
m=Image.new('RGBA',(1024,1024)); m.alpha_composite(on(824,tilt,800,12,70,(246,173,66,255),185,(255,216,120,255)),(100,100)); m.save('mac/icon.png')
on(1024,face,1010,7,60,Y+(255,),230).resize((256,256),Image.LANCZOS).save('site/icon-256.png'); on(1024,face,1010,7,60,Y+(255,)).convert('RGB').resize((180,180),Image.LANCZOS).save('site/apple-touch-icon.png')
# the picture that shows up when somebody shares the page
o=Image.open('site/og.jpg').convert('RGB'); strap=o.crop((0,545,1200,630)); o=Image.new('RGBA',(1200,630),Y); d=ImageDraw.Draw(o); f=font('BagelFatOne',250)
d.text((28,40),'Le',font=f,fill=(255,254,251)); d.text((1172-d.textlength('vi',font=f),40),'vi',font=f,fill=(255,254,251))
w=560; k=face.resize((w,round(face.height*w/face.width)),Image.LANCZOS); o.alpha_composite(k,(320,60)); t=font('Figtree',27,600)
d.multiline_text((48,440),'A dog for\nyour desktop.',font=t,fill=(43,38,34),spacing=8); d.multiline_text((940,440),'He walks around\non your screen\nwhile you work.',font=t,fill=(43,38,34),spacing=8)
o.paste(strap,(0,545)); o.convert('RGB').save('site/og.jpg',quality=88)
