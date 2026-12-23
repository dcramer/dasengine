"""Finishes confined to the replacement parts. Maps in physical shop units."""
from _shaft_finish import furnace,finish,art,stock
from _metal import enamel
from contextlib import contextmanager
import numpy as np

brush=enamel("brushcoat","dedad3",.48)
brush["side"]=True
ochresign=enamel("reflector","efad25",.427,.18)
plant=enamel("agave","78a54d",.52)
young=enamel("bud","b2cd5a",.49)
bark=enamel("hickory","a26535",.54)
hide=enamel("hideoil","763e23",.56)


def wear(mat):
    k=mat.name.split(".")[0]
    w=art.SKIN
    y,x=np.mgrid[:w,:w].astype(np.float32)/w
    rng=np.random.default_rng(sum(map(ord,k)))
    def cloud(n,m):
        a=x*n
        b=y*m
        i=a.astype(int)
        j=b.astype(int)
        u=a-i
        v=b-j
        g=rng.random((m,n),dtype=np.float32)-.5
        return ((1-v)*((1-u)*g[j,i]+u*g[j,(i+1)%n])+v*((1-u)*g[(j+1)%m,i]+u*g[(j+1)%m,(i+1)%n]))
    a=cloud(12,11)
    b=cloud(101,93)
    grain=rng.random(x.shape,dtype=np.float32)-.5
    tone=.977+.047*grain+.107*b+.05*a
    r=mat["finish"]+.017*grain+.025*b
    h=.022*grain+.036*b
    if k=="hickory":
        rings=np.cos(2*np.pi*(53*x+.34*np.sin(6.283*y)+.39*a))
        grain=cloud(242,9)
        tone+=.21*rings+.43*grain
        h+=.125*rings+.2*grain
    if k=="hideoil":
        crease=np.maximum(0,abs(cloud(80,73))-.241)
        h-=.753*crease
        tone+=.25*grain+.32*a-.92*crease
    if k=="brushcoat":
        hairs=cloud(7,711)
        tone+=.32*hairs+.14*cloud(6,58)
        h+=.331*hairs
        r+=.094*hairs
    if k=="reflector":
        grid=np.cos(2*np.pi*x*145)*np.cos(2*np.pi*y*143)
        tone+=.157*grid
        r+=.088*grid
    if k in ("agave","bud"):
        vein=np.abs(np.sin(245*x+84*y))
        tone+=.28*vein+.33*a
        h+=.106*vein
    return finish(k,tone[:,:,None]*mat["tint"],r,mat["alloy"],h)


@contextmanager
def coatings(frame):
    original=stock.tile
    def assign(mat):
        if mat.name.split(".")[0] in ("brushcoat","reflector","agave","bud","hickory","hideoil"):
            return wear(mat)
        return original(mat)
    try:
        stock.tile=assign
        with furnace(frame):
            yield
    finally:
        stock.tile=original
