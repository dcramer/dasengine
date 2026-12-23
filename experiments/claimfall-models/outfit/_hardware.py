"""Garage stock. Shared metric surfaces and sheet goods for the film crew."""
from _pit import *
from _forge import loft
from math import exp, copysign
from contextlib import contextmanager
import _buspaint as shop
import numpy as np
from _paint import finish

zinc=enamel("zinc","b2bac0",.39,.88)
paper=enamel("kraft","c58e54",.84)
edge=enamel("fibre","ebc184",.91)
poster=enamel("gouache","f8f6eb",.81)
tape=enamel("repair","494945",.39)
duct=enamel("clothback","eeeeea",.43)
lid=enamel("cooler","efefef",.37)
for m in (poster,duct,lid):
    m["side"]=True
sofa=enamel("brocade","b45e35",.85)
shirt=enamel("flannel","eac79a",.87)
pants=enamel("twill","465468",.86)
mitt=enamel("potholder","bd3922",.8)
rubber=enamel("gum","374638",.53)
gold=enamel("butter","ffc43c",.46)
shell=enamel("motor","ed531f",.34)
cream=enamel("icebox","f6ead2",.4)
pop=enamel("soda","48a988",.23,.22)
black=enamel("bakelite","242328",.42)
ink=enamel("pressink","2b2020",.76)
strap=enamel("leather","5a3727",.5)
skinmat=enamel("actor","9f5941",.75)


def grid(name,n,m,sample,mat,wrap=False,depth=0,cap=False):
    def build(bm):
        rows=[]
        for j in range(m+1):
            row=[bm.verts.new(sample(i/n,j/m)) for i in range(n+int(not wrap))]
            if rows:
                prev=rows[-1]
                for x in range(n):
                    z=(x+1)%len(row)
                    bm.faces.new([prev[x],prev[z],row[z],row[x]])
            rows.append(row)
        if cap:
            bm.faces.new(rows[0][::-1])
            bm.faces.new(rows[-1])
    obj=art._new(art._mesh(build),mat,None,name)
    if depth:
        mod=obj.modifiers.new("gauge","SOLIDIFY")
        mod.thickness=depth
        mod.offset=0
    return obj


def cushion_pad(side):
    def pillow(u,v):
        a=tau*u
        t=pi*(v-.5)*.998
        def sq(z,b=.38):
            return copysign(abs(z)**b,z)
        x=.231*sq(cos(a))*sq(cos(t))
        y=.153*sq(sin(a))*sq(cos(t))
        h=.061*sq(sin(t),.68)
        # Fallen loft toward the cord, four pulls and narrow radial folds.
        w=exp(-((abs(x)-.128)/.038)**2-((abs(y)-.076)/.042)**2)
        h*=1-.49*w-.36*exp(-((y+.012)/.031)**2)
        h+=.0027*sin(81*x+41*y)*sin(26*x-74*y)
        return (x,y+1.365+.009*sin(17*x),side*(.209+h))
    grid("squashed foam",120,60,pillow,sofa,True,cap=True)
    hose([pillow(i/64,.5) for i in range(65)],.0047,12,stuff=edge,smooth=3)
    for x in (-.128,.128):
        for y in (-.076,.076):
            ball((.024,.022,.015),(x,y+1.365+.009*sin(17*x),side*.244),sides=20,stuff=strap)


def swatch(mat):
    key=mat.name.split(".")[0]
    w=art.SKIN
    y,x=np.mgrid[:w,:w].astype(np.float32)/w
    rng=np.random.default_rng(sum(map(ord,key)))
    grain=rng.random(x.shape,dtype=np.float32)-.5
    def cloud(n,m):
        g=rng.random((m,n),dtype=np.float32)-.5
        a=x*n
        b=y*m
        i=a.astype(int)
        j=b.astype(int)
        u=a-i
        v=b-j
        return ((1-v)*((1-u)*g[j,i]+u*g[j,(i+1)%n])+v*((1-u)*g[(j+1)%m,i]+u*g[(j+1)%m,(i+1)%n]))
    tint=np.array(mat["tint"],np.float32)
    h=.051*grain
    r=mat["finish"]+.039*grain
    z=mat["alloy"]
    value=1+.076*grain+.053*cloud(31,31)
    if key in ("kraft","fibre","gouache"):
        fibre=cloud(130,850)
        value+=.206*fibre+.077*cloud(9,9)+.033*np.sin(tau*63*x)
        h+=.39*fibre+.17*np.sin(tau*63*x)
        if key=="gouache":
            brush=cloud(7,590)
            value+=.47*brush
            h+=.51*brush
    if key in ("flannel","brocade","twill","potholder"):
        h+=.21*np.sin(tau*260*x)*np.cos(tau*230*y)
        value+=h+.155*grain
    return finish("shop-"+key,np.minimum(value[:,:,None]*tint,1),r,z,h)


@contextmanager
def hardware():
    old=shop.tile
    uv=shop.unwrap_stock
    try:
        shop.tile=swatch
        shop.unwrap_stock=lambda o,s:uv(o,2.17)
        yield
    finally:
        shop.tile=old
        shop.unwrap_stock=uv
