"""Repeatable costume finishes. Four swatches can cover a seam without changing scale."""
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy.ndimage import gaussian_filter

# sRGB, tile width in metres on the blown-up puppet, roughness.
stock = {
    "side": ("eeeadf",1.1,.87), "wool":("efece2",.74,.91),
    "brocade": ("874232",1.78,.78), "mat":("dc9c55",1.16,.9),
    "denim":("343d52",.96,.77), "trouser":("65504b",1.22,.8),
    "sock":("ecdebc",.72,.87), "red":("b93829",.81,.63),
    "thread":("f5c675",.75,.73), "mop":("eee0bc",.92,.86),
    "sponge":("f3b248",.94,.86), "paint":("d6532b",1.61,.52),
    "cream":("fee8bd",1.12,.54), "black":("271c25",1.12,.48),
    "shade":("e9ba6a",1.84,.8), "stripe":("6e996f",1.52,.76),
    "ink":("33232a",.9,.32), "bottle":("c1e3d1",.84,.29),
    "wood":("ba7240",1.58,.53), "brush":("663631",.68,.74),
    "zip":("b9a285",.73,.33), "gum":("dbba87",.84,.66),
    "ribbon":("337673",.84,.6), "label":("fff5d9",1.1,.72),
    "paper":("e6d5b8",1.38,.81), "glove":("de9755",.88,.67),
}
tint={"side","wool"}
def make(k,folder):
    col,scale,rough=stock[k]
    rng=np.random.default_rng(474+list(stock).index(k))
    n=1024
    v,u=np.indices((n,n),dtype='f')/n
    def noise(m):
        a=rng.normal(size=(m,m)).astype('f')
        z=np.array(Image.fromarray(np.tile(a,(3,3))).resize((n*3,n*3),Image.Resampling.BICUBIC))[n:2*n,n:2*n]
        return z
    a,g,d,b=noise(8),noise(47),noise(228),rng.normal(size=(n,n)).astype('f')
    def rgb(c):return np.array(list(bytes.fromhex(c)),dtype='f')
    color=np.broadcast_to(rgb(col),(n,n,3)).copy()
    def dye(c,amount):
        m=np.clip(amount,0,1)[:,:,None]
        color[:]+=m*(rgb(c)-color)
    T=np.float32(np.pi*2)
    x,y=u+.0018*a+.00042*d, v+.0017*g+.00045*b
    h=.08*b+.115*d+.1*g
    shade=1+.044*a+.048*g+.043*d+.035*b
    metal=0
    if k in ('side','mat','mop','wool'):
        q=np.sin(T*(35*x+.14*g))*.5+np.cos(T*(27*y+.22*g+.05*d))*.5
        r=np.cos(T*73*x+3*a+1.4*d)*np.sin(T*52*y+2.4*g)
        h+=.86*q+.36*r+.35*d+.26*b
        shade+=.19*q+.11*r+.1*d+.042*b
        if k=='mat':
            dye('ad5431',np.sin(T*x*7)>.77)
        if k=='side':
            dye('aca494',(np.cos(T*x*4)>.85)&(np.cos(T*y*4)>.85))
    elif k in ('brocade','sock','thread','denim','trouser','red','shade','stripe','ribbon','glove','label','paper'):
        p=np.sin(T*(68*x+1.1*y))*.54*np.cos(T*69*y)+.35*np.cos(T*124*y)+.25*np.cos(T*134*x)
        h+=.65*p
        shade+=.12*p
        if k=='brocade':
            # Two offset repeats of a thistle and leaves from a sofa cover.
            for i in [0,.5]:
                X=(x+i)%1-.5
                Y=(v+i+.001*g)%1-.5
                for j in [-1,1]:
                    leaf=((X*j-.12+.06*np.cos(14*Y))/.07)**2+((Y-.09)/.185)**2
                    dye('414f44',leaf<1)
                    dye('ceb36b',(leaf<1)&(np.sin(T*(X*6+j*Y*10))>.8))
                r=np.hypot(X,Y+.056)
                angle=np.arctan2(Y+.056,X)
                edge=r-.038*np.sin(7*angle)
                dye('54272e',edge<.193)
                dye('e6aa61',edge<.176)
                dye('a94624',edge<.131)
                dye('f1cf89',r<.062)
                dye('54382d',r<.028)
                h+=.38*(edge<.176)+.36*(r<.06)
        if k=='shade':
            dye('a04529',np.cos(T*7*x)>.75)
            dye('622e2a',np.cos(T*7*x)>.95)
        if k in ('stripe','trouser'):
            dye('fddea3',np.sin(T*7*x)>.94)
            dye('412635',np.cos(T*4*x)>.97)
        if k=='glove':
            q=np.minimum(abs(np.sin(T*(x+y)*2)),abs(np.sin(T*(x-y)*2)))
            h+=1.25*q
            shade-=.26*np.exp(-q*9)
        if k=='denim':
            q=np.sin(T*(u+v)*90+.46*g)
            h+=.16*q
            shade+=.081*q
        if k in ('label','paper'):
            canvas=Image.new('L',(n,n))
            draw=ImageDraw.Draw(canvas)
            if k=='label':
                def write(row,size,line):
                    font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf',size)
                    draw.text((512,row),line,255,font=font,anchor='ma')
                draw.rounded_rectangle((45,42,979,981),35,outline=255,width=9)
                write(110,84,'COSTUME  07')
                write(250,125,'100%')
                write(405,79,'NOT A DRAGON')
                draw.line((122,556,902,556),fill=255,width=7)
                write(606,58,'REMOVE BOTH')
                write(697,58,'PEOPLE BEFORE')
                write(789,68,'WASHING')
            else:
                for i in range(3):
                    for j in range(30):
                        for t in range(21):
                            xx=i*340+t*14+24
                            yy=j*34+8
                            if rng.random()<.22:continue
                            draw.rectangle((xx,yy,xx+int(rng.integers(3,12)),yy+int(rng.integers(7,25))),fill=193)
                            draw.line((xx,yy+14,xx+8,yy+5),fill=60,width=3)
            dye('2c2831',np.asarray(canvas)/255)
    elif k=='sponge':
        q=gaussian_filter(b,1.6)*5.7
        pit=np.clip((q-.85)*.98,0,1)
        h-=1.7*pit
        shade-=.34*pit
    elif k=='wood':
        vein=np.sin(T*(x*16+.34*a+.14*g)+.66*np.sin(15*v))
        h+=.18*vein
        shade+=.099*vein
    elif k=='brush':
        q=np.cos(T*(37*x+.07*g))
        h+=.51*q
        shade+=.21*q
    else:
        sweep=gaussian_filter(d,(.6,12),mode='wrap')
        if k in ('paint','cream','black'):
            shade+=.18*sweep+.06*a
            h+=.53*sweep+.31*g
            for _ in range(13):
                t,s=rng.random(2)
                q=np.clip((.004-abs((v-s+.04*(u-t)+.0009*g+.5)%1-.5))*600,0,1)*np.clip((.16-abs(u-t))*10,0,1)
                h+=.64*q
                shade-=.09*q
        else:
            h*=.38
            shade=1+.34*(shade-1)
            if k=='zip':metal=.74
            if k=='gum':
                cut=(np.cos(T*42*x)>.73)*1.
                shade-=.12*cut
                h-=.51*cut
    height=gaussian_filter(h,.82,mode='wrap')
    normal=np.stack([np.roll(height,1,1)-np.roll(height,-1,1),np.roll(height,-1,0)-np.roll(height,1,0),np.full_like(h,1.06)],2)
    normal/=np.linalg.norm(normal,axis=2,keepdims=True)
    maps=[color*shade[:,:,None],127.5+127.5*normal,np.stack([np.ones_like(h),rough+.056*g+.035*d,metal+0*h],2)*255]
    for i,arr in enumerate(maps):
        Image.fromarray(np.clip(arr,0,255).astype('uint8')).save(folder/f'{k}{i}.png',compress_level=1)

if __name__=='__main__':
    folder=Path('target/glut/pantomime/cloth')
    folder.mkdir(parents=True,exist_ok=True)
    for k in stock:
        if not (folder/f'{k}2.png').exists() or (folder/f'{k}2.png').stat().st_mtime<Path(__file__).stat().st_mtime:make(k,folder)
