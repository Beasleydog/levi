# python art/flow.py : measures how his face moves between neighbouring pictures (art/site.py's look-RC), so the page can turn his head smoothly instead of flipping. Makes site/img/look.bin
import cv2,numpy as np,sys
C,R,GW,GH,MAX=7,3,48,40,200.   # poses across and down; size of each motion map; the most anything moves, in pixels of a 960 wide picture
W,H=960,805
def pic(r,c):
    i=cv2.imread(f'site/img/look-{r}{c}.webp',cv2.IMREAD_UNCHANGED).astype(np.float32)/255; a=i[...,3:]; return np.dstack([i[...,:3]*a,a])
P={(r,c):pic(r,c) for r in range(R) for c in range(C)}
def grey(i): g=(i[...,:3].mean(-1)+(1-i[...,3])*.75); return (np.clip(g**.6,0,1)*255).astype('uint8')
G={k:grey(v) for k,v in P.items()}
yy,xx=np.mgrid[0:H,0:W].astype(np.float32)
def flow(a,b):
    d=cv2.DISOpticalFlow_create(cv2.DISOPTICAL_FLOW_PRESET_MEDIUM); d.setFinestScale(2); d.setPatchSize(12); d.setPatchStride(4); d.setVariationalRefinementAlpha(40)
    f=d.calc(G[a],G[b],None)
    w=P[a][...,3]+1e-3; s=14; f=np.dstack([cv2.GaussianBlur(f[...,i]*w,(0,0),s)/cv2.GaussianBlur(w,(0,0),s) for i in(0,1)])
    return cv2.resize(f,(GW,GH),interpolation=cv2.INTER_AREA)
D={'r':(0,1),'l':(0,-1),'d':(1,0),'u':(-1,0)}
F={}
for (r,c) in P:
    for n,(dr,dc) in D.items():
        q=(r+dr,c+dc); F[r,c,n]=flow((r,c),q) if q in P else np.zeros((GH,GW,2),np.float32)
def warp(k,ux,uy):   # picture k moved ux of the way to its left/right neighbour and uy up/down
    f=abs(ux)*F[(*k,'r' if ux>0 else 'l')]+abs(uy)*F[(*k,'d' if uy>0 else 'u')]; f=cv2.resize(f,(W,H)); x,y=xx,yy
    for _ in range(3): g=cv2.remap(f,x,y,cv2.INTER_LINEAR); x,y=xx-g[...,0],yy-g[...,1]
    return cv2.remap(P[k],x,y,cv2.INTER_LINEAR)
def pose(r,c):
    r0,c0=min(int(r),R-2),min(int(c),C-2); v,u=r-r0,c-c0; o=0
    for i,j,w in((0,0,(1-u)*(1-v)),(0,1,u*(1-v)),(1,0,(1-u)*v),(1,1,u*v)):
        if w>0: o=o+w*warp((r0+i,c0+j),u-j,v-i)
    return o
if __name__=='__main__':
    m=max(np.abs(v).max() for v in F.values()); print('most movement',m)
    b=np.zeros((2,R*GH,C*GW,4),np.uint8)
    for r in range(R):
        for c in range(C):
            for z,(p,q) in enumerate((('r','l'),('d','u'))): b[z,r*GH:(r+1)*GH,c*GW:(c+1)*GW]=np.clip(np.dstack([F[r,c,p],F[r,c,q]])/MAX*127+128,1,255).round()
    b.tofile('site/img/look.bin'); print('look.bin',b.nbytes)
    if len(sys.argv)>1:
        bg=np.array([77,201,255])/255; T=[(1,3),(1,3.25),(1,3.5),(1,3.75),(1,4),(1,.5),(.5,2.5),(1.5,4.5)]
        t=[cv2.resize(p[...,:3]+(1-p[...,3:])*bg,(480,402)) for p in(pose(*k) for k in T)]; cv2.imwrite('art/out/run/turn.png',np.vstack([np.hstack(t[:4]),np.hstack(t[4:])])*255)
