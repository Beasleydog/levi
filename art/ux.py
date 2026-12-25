# python art/ux.py : mock-ups of simpler ways to pet him and ask him for things, with his real pictures
import glob,os
from PIL import Image
from playwright.sync_api import sync_playwright
O='art/out/ux'
for f in glob.glob(O+'/t/*.png'):
    i=Image.open(f).convert('RGBA'); i.crop(i.getbbox()).save(O+'/c_'+os.path.basename(f))
L=lambda n,h,x='':f'<img src="c_{n}.png" style="height:{h}px;{x}">'
IT=lambda n,h:f'<img src="../../../site/img/item-{n}.webp" style="height:{h}px">'
BONE='<svg width="{0}" viewBox="0 0 64 40"><path d="M14 13a8 8 0 1 0-6 7 8 8 0 1 0 6 7h36a8 8 0 1 0 6-7 8 8 0 1 0-6-7z" fill="#E3B77A" stroke="#B9854A" stroke-width="2"/></svg>'
HOUSE='<svg width="22" viewBox="0 0 24 24" fill="none" stroke="#5b5048" stroke-width="2" stroke-linejoin="round"><path d="M3 11l9-8 9 8v10h-6v-6H9v6H3z"/></svg>'
HAND='<svg width="58" viewBox="0 0 24 24" fill="#fff" stroke="#2a2522" stroke-width="1.3" stroke-linejoin="round" stroke-linecap="round"><path d="M7 13V6.2a1.4 1.4 0 0 1 2.8 0V11 4.4a1.4 1.4 0 0 1 2.8 0V11 5a1.4 1.4 0 0 1 2.8 0v6-4a1.4 1.4 0 0 1 2.8 0v7.500c0 4-2.600 6.500-6 6.500-3 0-4.400-1.200-5.800-3.600L4 13.800c-.8-1.500 1.200-2.600 2.100-1.500z"/></svg>'
H=lambda s,x,y,r=0:f'<svg class="abs" style="left:{x}px;top:{y}px;transform:rotate({r}deg)" width="{s}" viewBox="0 0 24 24"><path d="M12 21C5 15.500 2 12 2 8a5.200 5.200 0 0 1 10-2 5.200 5.200 0 0 1 10 2c0 4-3 7.500-10 13z" fill="#E8596B"/></svg>'
def at(x,y,h,c=''): return f'<div class="abs {c}" style="left:{x}px;top:{y}px">{h}</div>'
def ball(x,y,pic,name,c=''): return f'<div class="abs b {c}" style="left:{x-62}px;top:{y-62}px"><div class="r">{pic}</div><b>{name}</b></div>'
def frame(id,h,body): return f'<section id="{id}" style="height:{h}px">{body}</section>'
P=[('Rub his head','<b>Point at him</b><br>The arrow turns into a hand.',at(108,190,L('sit',300))+at(196,215,HAND)+at(74,118,'Rub my head!','say')),
   ('','<b>Rub</b><br>Hearts, and a ring that fills.',at(108,190,L('glad',300))+at(185,205,HAND)+H(34,70,170,-14)+H(24,264,150,12)+H(42,276,214,8)+'<svg class="abs" style="left:134px;top:64px" width="76" viewBox="0 0 76 76"><circle cx="38" cy="38" r="31" fill="#fffefb" stroke="#E6DDCF" stroke-width="8"/><circle cx="38" cy="38" r="31" fill="none" stroke="#E8596B" stroke-width="8" stroke-linecap="round" stroke-dasharray="130 200" transform="rotate(-90 38 38)"/><path transform="translate(24 24) scale(1.170)" d="M12 21C5 15.500 2 12 2 8a5.200 5.200 0 0 1 10-2 5.200 5.200 0 0 1 10 2c0 4-3 7.500-10 13z" fill="#E8596B"/></svg>'),
   ('','<b>Keep going</b><br>Ring full: belly rub.',at(62,262,L('belly',232))+at(170,270,HAND)+H(44,56,170,-14)+H(30,150,130,6)+H(52,214,160,12)+H(26,292,216,20))]
pet=''.join(f'<div class="p" style="left:{36+i*342}px"><div class="scene">{p[2]}</div><p>{p[1]}</p></div>' for i,p in enumerate(P))
OLD=['Sit and stay','Come here','Peek over the bottom edge','Go to your spot   Ctrl+Alt+L','-','Give him a treat  ▸','Toys  ▸','Play  ▸','Tricks  ▸','Take his picture','-','Open Levi\'s House','Hide him for an hour','Quit']
old='<div class="menu">'+''.join('<hr>' if o=='-' else f'<i>{o}</i>' for o in OLD)+'</div>'
ring=lambda x:at(x+118,232,L('sit',290))+ball(x+190,130,BONE.format(66),'Treat')+ball(x+42,300,IT('tennis_ball',62),'Play')+ball(x+346,300,L('bow',76),'Tricks')+ball(x+190,610,L('lie',56),'Stay')+at(x+304,560,HOUSE,'mini')
two=lambda x:at(x+118,232,L('sit',290))+ball(x+190,130,IT('tennis_ball',62),'Ball')+ball(x+42,300,IT('plush_goose',70),'Goose')+ball(x+346,300,IT('crate_den',64),'Hide &amp; seek','w')+ball(x+190,610,'<span class="dots">•••</span>','All toys')
T=[('paw','Give paw',5),('spin','Spin',5),('speak','Speak',3),('beg','Beg',2),('roll','Roll over',1),('bow','Take a bow',0),('dead','Play dead',0)]
def card(n,name,k,c=''):
    h=128 if n in('roll','dead','bow') else 168
    return f'<div class="t {c}"><div class="pic">{L(n,h,"max-width:200px;object-fit:contain")}</div><b>{name}</b><div class="d">'+''.join(f'<u class="{"on" if i<k else ""}"></u>' for i in range(5))+f'</div><small>{"Knows it" if k==5 else "Learning" if k else "New"}</small></div>'
tr='<div class="tray"><h2>Teach Levi a trick</h2><div class="g">'+''.join(card(*t,c='hot' if t[0]=='speak' else '') for t in T)+'<div class="t tip"><b>Point at one</b><small>and the picture acts it out, so you know before you pick.</small></div></div></div>'
tr+=at(70,740,L('speak',250))+at(330,770,'<b>Got it! 2 more and he knows Speak.</b><br><span>+1 coin</span>','say big')+at(330,900,'<b>That was a bow. Not quite!</b><br><span>He gets it more often as he learns.</span><em>Ask again</em>','say big')
alt=at(120,250,L('sit',330))+'<div class="cardx"><div class="top">'+L('glad',96,'object-fit:cover;object-position:top;width:96px;border-radius:50%;background:#ECE0C7')+'<div><h2>Levi</h2><small>Wants to play</small></div></div><div class="big">'+IT('tennis_ball',64)+'<div><b>Throw his ball</b><small>It\'s what he wants right now</small></div></div><div class="row">'+''.join(f'<div><div class="q">{p}</div><b>{n}</b></div>' for p,n in[(BONE.format(56),'Treat'),(IT('plush_goose',54),'Toys'),(L('bow',58),'Tricks'),(L('lie',44),'Stay')])+f'</div><div class="foot">{HOUSE} Levi\'s House</div></div>'
CSS='''@font-face{font-family:S;src:local("Segoe UI")}*{box-sizing:border-box;margin:0}body{font:22px/1.350 "Segoe UI",sans-serif;color:#2a2522;width:1080px}section{position:relative;width:1080px;background:#F7F2EA;overflow:hidden}
.abs{position:absolute}.p{position:absolute;top:36px;width:324px}.scene{position:relative;height:510px;border-radius:26px;background:#CBDDE3;overflow:hidden}.p p{padding:18px 8px;color:#75695f}.p p b{color:#2a2522;font-size:26px}
.say{background:#fffefb;border-radius:20px;padding:12px 20px;font-weight:600;font-size:24px;box-shadow:0 3px 12px #0002;white-space:nowrap}.big{font-weight:400}.say span{color:#75695f;font-size:21px}.say em{position:absolute;right:-150px;top:22px;font-style:normal;font-weight:600;background:#0E7AA6;color:#fff;border-radius:14px;padding:9px 18px}
.sc{position:absolute;top:80px;height:700px;border-radius:26px;background:#CBDDE3}h3{position:absolute;top:28px;font-size:26px}
.menu{position:absolute;left:36px;top:110px;width:270px;background:#f9f9f9;border:1px solid #ccc;border-radius:10px;padding:8px;font-size:17px}.menu i{display:block;font-style:normal;padding:6px 12px}.menu hr{border:0;border-top:1px solid #ddd;margin:5px 0}
.b{width:124px;text-align:center;font-size:21px}.r{width:108px;height:108px;margin:0 auto 5px;border-radius:50%;background:#fffefb;box-shadow:0 4px 14px #0003;display:grid;place-items:center;overflow:hidden}.b b{background:#fffefb;border-radius:12px;padding:2px 11px;white-space:nowrap}.b.w b{margin-left:-12px}.dots{font-size:26px;color:#5b5048}.mini{width:52px;height:52px;border-radius:50%;background:#fffefb;display:grid;place-items:center;box-shadow:0 3px 10px #0002}
.tray{position:absolute;left:36px;right:36px;top:36px;background:#fffefb;border-radius:28px;padding:24px;box-shadow:0 6px 24px #0002}.tray h2{font-size:30px;margin:0 0 16px 6px}.g{display:grid;grid-template-columns:repeat(4,1fr);gap:14px}.t{background:#F3ECDF;border-radius:20px;padding:12px;text-align:center;border:3px solid transparent}.t.hot{border-color:#0E7AA6;background:#E3F0F5}.t.tip{background:none;border:3px dashed #D9CDB9;display:flex;flex-direction:column;justify-content:center;gap:8px;padding:18px}.pic{height:176px;display:grid;place-items:center}.t b{display:block;font-size:23px}.t small,.cardx small{color:#75695f;font-size:19px;display:block}.d{display:flex;gap:6px;justify-content:center;margin:7px 0 3px}.d u{width:15px;height:15px;border-radius:50%;background:#DDD2BF}.d u.on{background:#0E7AA6}
.cardx{position:absolute;left:440px;top:60px;width:570px;background:#fffefb;border-radius:30px;padding:28px;box-shadow:0 8px 30px #0003}.top{display:flex;gap:18px;align-items:center}.cardx h2{font-size:32px}.cardx .big{display:flex;gap:18px;align-items:center;background:#E3F0F5;border:3px solid #0E7AA6;border-radius:22px;padding:18px 22px;margin:22px 0}.big b{font-size:27px}.row{display:grid;grid-template-columns:repeat(4,1fr);gap:12px;text-align:center}.q{height:96px;background:#F3ECDF;border-radius:20px;display:grid;place-items:center;margin-bottom:6px}.foot{margin-top:22px;padding-top:18px;border-top:2px solid #EFE7DA;display:flex;gap:10px;align-items:center;font-weight:600;color:#5b5048}'''
html=f'<meta charset=utf8><style>{CSS}</style>'+frame('pet',690,pet)+frame('ring',820,'<h3 style="left:40px">Today</h3><h3 style="left:350px">Right-click him</h3><h3 style="left:716px">Then: Play</h3>'+old+''.join(f'<div class="sc" style="left:{x}px;width:344px;overflow:hidden"></div>' for x in(336,700))+f'<div class="abs" style="left:336px;top:70px;transform:scale(.88);transform-origin:0 0">{ring(6)}</div><div class="abs" style="left:700px;top:70px;transform:scale(.88);transform-origin:0 0">{two(6)}</div>')+frame('tricks',1050,tr)+frame('card',700,'<div class="sc" style="left:0;top:0;width:1080px;height:700px;border-radius:0"></div>'+alt)
open(O+'/ux.html','w',encoding='utf8').write(html)
with sync_playwright() as p:
    b=p.chromium.launch(channel="chrome"); g=b.new_page(viewport={'width':1080,'height':900}); g.goto('file:///'+os.path.abspath(O+'/ux.html').replace('\\','/'))
    for n,i in enumerate(['pet','ring','tricks','card']): g.locator('#'+i).screenshot(path=f'{O}/{n+1}_{i}.png')
    b.close()
a=[Image.open(f'{O}/{n+1}_{i}.png') for n,i in enumerate(['pet','ring','tricks','card'])]
s=Image.new('RGB',(2160,max(a[0].height+a[2].height,a[1].height+a[3].height)),'white')
for i,(x,y) in zip(a,[(0,0),(1080,0),(0,a[0].height),(1080,a[1].height)]): s.paste(i,(x,y))
s.save(O+'/all.png')
