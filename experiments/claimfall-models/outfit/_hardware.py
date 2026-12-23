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
skinmat=enamel("actor","844634",.75)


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


def spangle(x,y,rng):
    # Zinc crystals grow until their neighbours meet.
    n=79
    table=rng.random((n,n,3),dtype=np.float32)
    a=x*n
    b=y*n
    i=a.astype(int)
    j=b.astype(int)
    d=np.full_like(a,5)
    pattern=np.zeros_like(a)
    for du in (-1,0,1):
        for dv in (-1,0,1):
            cell=table[(j+dv)%n,(i+du)%n]
            dist=(a-i-du-cell[:,:,0])**2+(b-j-dv-cell[:,:,1])**2
            pattern=np.where(dist<d,cell[:,:,2]-.5,pattern)
            d=np.minimum(dist,d)
    return pattern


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
    if key=="zinc":
        flakes=spangle(x+.002*cloud(123,123),y,rng)
        value+=.127*flakes+.114*cloud(27,25)
        h+=.132*flakes
        r+=.091*flakes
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
    if key=="flannel":
        value*=.95+.079*np.cos(84*pi*x)
        for coord in (x,y):
            value*=1-.346*((coord*6)%.999<.25)-.22*((coord*12)%.999<.051)
    if key=="brocade":
        a=(x+y)*tau*5
        b=(x-y)*tau*5
        value+=.22*np.cos(a)*np.cos(b)+.25*(np.abs(np.sin(a)+np.cos(b))<.2)
    if key=="potholder":
        u=(x*32)%1-.5
        v=(y*32)%1-.5
        cream=np.clip((.044-u*u-v*v)*70,0,1)
        tint=tint+cream[:,:,None]*[.31,.485,.218]
    if key in ("clothback","repair"):
        a=np.cos(208*tau*x)*np.sin(182*tau*y)
        h+=.159*a+.25*cloud(29,123)
        value+=.099*a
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


def cardboard(w,h,colour=poster):
    """Fold starts across x at y=0. The front is negative z."""
    def stock(u,v,d):
        x=w*(u-.5)
        torn=.012*exp(-((u-.78)/.034)**2)+.005*exp(-((u-.811)/.017)**2)
        y=-v*h+v**6*(torn+.0012*sin(u*531)+.00057*cos(u*1199))
        bend=.0024*sin(u*16)*v+.027*max(0,.21-u)*v*v+.00044*sin(273*u)
        return (x,y,d+bend)
    for i in SIDES:
        grid("liner",202,9,lambda u,v:stock(u,v,i*.00346),paper,depth=.00081)
    n=round(w/.009)
    grid("fluting",n*9,4,lambda u,v:stock(u,v,.00312*sin(tau*n*u)),edge,depth=.00061)
    # The brush stopped short. Its last bristles carry a few streaks further.
    def paint(u,v):
        y=.074+.842*v
        x=.026+.942*u+.012*sin(y*16)+.008*sin(74*y)+.0033*sin(y*452)
        return stock(x,y,-.00422)
    grid("poster",155,79,paint,colour,depth=.00035)
    for i in range(12):
        a=.011+(i%6)*.0028+(.96 if i>=6 else 0)
        grid("dry stroke",2,31,lambda u,v:stock(a+.002*u+.009*sin(10*v),
             .128+.676*v+.033*sin(i),-.00435),colour,depth=.00025)


def gaffer(w,h,mat=duct):
    """Ripped strip with a thumb crease and last corner coming unstuck."""
    def p(u,v):
        ripple=.00039*sin(80*v+4*u)+.00038*sin(29*v+6*u)
        peel=.012*max(0,(u+v-1.64)/.36)**2
        pinch=.002*exp(-((v-.55+.19*u)/.039)**2)*sin(pi*u)
        return (w*(u-.5)+.0011*sin(161*v),h*(v-.5),-.00081-ripple-peel-pinch)
    grid("gaffer",22,54,p,mat,depth=.00095)
    for j in range(5):
        a=V(p(1,.94-.137*j))
        hose([a,a+V((.004,0,-.001)),a+V((.005+.003*cos(j),-.003,-.003))],
             .00034,8,stuff=edge,smooth=2)
