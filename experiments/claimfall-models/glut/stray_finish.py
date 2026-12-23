"""Aged tool steel, stitched hide and regrown tissue. Tile sizes in metres."""
from pathlib import Path
import numpy as np
from PIL import Image,ImageDraw
from scipy.ndimage import gaussian_filter

stock={
 "iron":("595962",.285,.53), "edge":("c9c4b7",.174,.29),
 "ash":("94502a",.388,.54),"hide":("472723",.272,.57),
 "ochre":("cf7d26",.32,.49),"repair":("485662",.268,.49),
 "rivets":("908576",.117,.463),"brand":("d4c99c",.16,.72),
 "healed":("9b5845",.17,.57),"flesh":("702e2a",.26,.458),
 "chin":("351d20",.272,.54),"nose":("251b20",.172,.398),
 "horn":("44252a",.302,.452),"bone":("dfbd8e",.198,.46),
 "gum":("803731",.179,.346),"socket":("140c13",.15,.325),
 "amber":("eb8121",.124,.249),"side":("d2ccbc",.185,.63),
 "glint":("fff5d2",.095,.18),"black":("232027",.184,.51)
}
def generate(k):
    base,size,rough=stock[k]
    rng=np.random.default_rng(8157+list(stock).index(k))
    n=1024
    v,u=np.indices((n,n),dtype='f')/n
    T=2*np.pi
    def noise(r):
        p=rng.normal(size=(r,r)).astype('f')
        im=Image.fromarray(np.pad(p,2,mode='wrap'))
        return np.asarray(im.resize((n,n),Image.Resampling.BICUBIC,box=(2,2,r+2,r+2)))
    a,g,h,b=noise(6),noise(28),noise(138),noise(490)
    def col(s):return np.array(list(bytes.fromhex(s)),dtype='f')
    rgb=np.broadcast_to(col(base),(n,n,3)).copy()
    def tint(s,t):
        rgb[:]+=(col(s)-rgb)*np.clip(t,0.,1.)[:,:,None]
    pit=np.clip((b+.32*h-1.25)*1.26,0,1)
    level=.062*b+.091*h+.145*g
    shade=1+.08*a+.074*g+.054*h+.038*b
    film=rough+.054*g+.042*h+.029*b
    metal=np.zeros_like(b)
    if k in ('iron','edge','rivets','repair','ochre','black'):
        wire=Image.new('L',(n,n))
        draw=ImageDraw.Draw(wire)
        for _ in range(155):
            x,y=rng.integers(1024,size=2)
            length=rng.exponential(55)
            t=rng.uniform(0,T) if k!='edge' else rng.normal(.52,.114)
            draw.line((x,y,x+length*np.cos(t),y+length*np.sin(t)),int(rng.integers(60,251)),int(rng.choice([1,1,1,2,4])))
        scratch=np.asarray(wire,dtype='f')/255
        wear=np.clip((g+.63*h+.38*b+ .39*a-1.61)*2,0,1)
        paint=k in ('ochre','repair','black')
        metal[:]=1
        if paint:
            shade+=.077*a
            tint('58493f',np.clip(wear*4,0,1))
            tint('958575',wear)
            metal[:]=np.maximum(scratch,wear)
            level-=.58*wear
        if k!='edge':tint('7a4025',np.clip((-g-.44*h-1.7)*.74,0,1))
        shade+=.37*scratch-.2*pit
        film-=.16*scratch
        level-=.236*scratch+.206*pit
        if k=='edge':
            # Burnished, with fine streaks of pale silicate still in the grinding marks.
            metal[:]=np.clip(.45+.081*g+.14*h+.073*a,0,1)
            grain=gaussian_filter(b,(6,.28))
            level+=grain*.28
            shade+=.19*grain
    elif k=='ash':
        t=np.sin(T*13*u+.61*np.sin(2*T*v)+1.73*a+.26*g+.14*h)
        fibre=gaussian_filter(b,(17,.44))
        level+=.19*t+.66*fibre
        shade+=.113*t+.29*fibre
        tint('ce9160',.51*np.maximum(0,t)**8)
    elif k in ('bone','horn'):
        layer=np.cos(9*T*v+.121*h+.539*g+a*1.98)
        crack=np.exp(-np.square(13*np.sin(3*T*u+g*.16+.9*a+.05*h)))*np.clip(.41*h,0,1)
        level+=.307*layer-.24*crack
        shade+=.092*layer-.37*crack
        if k=='horn':tint('713f2d',np.clip(.4*a+.21*g,0,1))
    else:
        wrinkle=np.exp(-np.square(4*np.sin(T*7*v+.36*g+1.7*a+.11*h)))
        level+=.286*h+.148*b-.348*pit-.217*wrinkle
        shade-=.206*pit+.115*wrinkle
        if k in ('socket','glint','amber'):
            level*=.086
            shade=.8+.19*shade
        if k in ('flesh','healed','chin'):
            tint('c17a5b',.23*abs(h)+.1*g+.09*a)
        if k in ('hide','side'):
            level+=.27*(np.sin(T*84*u)*np.cos(T*91*v))
        if k=='nose':
            pits=np.clip(.8*h+.4*g-.1,0,1)
            level+=.85*pits
            shade+=.18*pits
    level=gaussian_filter(level,.68,mode='wrap')
    nrm=np.stack([np.roll(level,1,1)-np.roll(level,-1,1),np.roll(level,-1,0)-np.roll(level,1,0),np.full_like(h,1.17)],2)
    nrm/=np.linalg.norm(nrm,axis=2,keepdims=True)
    for i,arr in enumerate([rgb*shade[:,:,None],127.5+127.5*nrm,np.stack([np.ones_like(h),film,metal],2)*255]):
        Image.fromarray(np.clip(arr,0,255).astype('uint8')).save(folder/f'{k}{i}.png',compress_level=1)

if __name__=='__main__':
    folder=Path('target/glut/nipper-2/finish')
    folder.mkdir(parents=True,exist_ok=True)
    for k in stock:
        f=folder/f'{k}2.png'
        if not f.exists() or f.stat().st_mtime<Path(__file__).stat().st_mtime:generate(k)
