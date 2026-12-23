"""Only 82 uses these sheets. The rest of the stock goes through the Outfit shop."""
from contextlib import contextmanager
import _buspaint as stock
import numpy as np
from _paint import finish,read,art


def porthole(face,anti_glare=False):
    w=art.SKIN
    y,x=(np.mgrid[:w,:w].astype(np.float32)/w-.5)*2
    radius=x*x+y*y
    def soft(d):
        return np.clip(.5+.5*d,0,1)
    def spot(a,b,u,v):
        return np.exp(-((x-a)/u)**2-((y-b)/v)**2)
    # Dim reflected skin, side light on a cheek and brow. Keep the eyelids low.
    col=np.ones((w,w,3),np.float32)*[.008,.011,.016]
    if face:
        u=x+.052+.053*y
        f=soft(9*(.38-u*u-(y+.04)**2*.513))
        light=.132*spot(.19,.305,.456,.452)+.035*spot(-.11,0,.661,.725)
        for s in (-1,1):
            a=.219*s-.07
            brow=.185+.052*s*(x-a)+s*.021
            light-=.109*np.exp(-((x-a)/.194)**2-((y-.104)/.104)**2)
            light+=.047*np.exp(-((x-a)/.176)**2-((y-brow-.073)/.055)**2)
            light-=.074*np.exp(-((x-a)/.168)**2-((y-brow)/.033)**2)
            light+=.064*spot(a,-.089,.143,.101)
            lid=y-.083+s*.016+1.32*(x-a)**2
            light+=.068*np.exp(-((x-a)/.113)**4-(lid/.018)**2)
            light-=.098*spot(a+.019,.076-s*.016,.044,.038)
            light+=.108*spot(a+.04,.084-s*.016,.008,.009)
            light-=.026*np.exp(-((x-a)/.131)**4-((y+.014+s*.014-1.24*(x-a)**2)/.021)**2)
            light-=.047*spot(.068*s-.034,-.16,.041,.026)
        light+=.099*spot(.003,-.084,.068,.151)
        light-=.056*spot(-.115,-.052,.064,.144)
        light+=.033*spot(-.03,-.367,.161,.039)-.057*spot(-.03,-.32,.193,.021)
        light-=.024*spot(-.02,-.454,.38,.211)
        if anti_glare:
            # Keep the folded lids visible through the shaded window.
            for s in (-1,1):
                a=.219*s-.07
                lid=y-.083+s*.016+1.32*(x-a)**2
                light+=.116*np.exp(-((x-a)/.118)**4-(lid/.024)**2)
                light-=.193*spot(a+.019,.076-s*.016,.041,.039)
                light+=.3*spot(a+.038,.083-s*.016,.009,.011)
            light*=1.53
        col+=(light*f).clip(0,1)[:,:,None]*[.669,.342,.181]
    # Windows on the opposite winding tower, reflected in convex glass.
    v=y+.169*x-.212*radius
    u=x-.35*y+.15*radius
    pane=soft((v-.317)*36)*soft((.676-v)*48)*soft((.301-u)*56)
    pane*=soft((abs((u+.15)%.366-.183)-.022)*96)
    val=.075*pane+.021*soft(v*4)+.144*spot(-.542,.312,.075,.089)
    val+=.026*np.exp(-((v+.348)/.027)**2)*soft((x-.32)*6)
    rng=np.random.default_rng(82)
    rough=.249+.011*rng.random(radius.shape)
    for _ in range(54):
        a,b=rng.uniform(-1,1,2)
        u=x-a
        l=rng.uniform(.027,.19)
        cut=soft(1-2*(u/l)**2-610*abs(y-b+u*rng.uniform(-2,2)+1.81*u*u))
        rough+=cut*.249
        val+=cut*.158
    if anti_glare:
        mask=soft((.62-radius)*5)
        rough+=.496*mask+.081
        val*=1-.91*mask
    col+=val[:,:,None]*[.51,.787,.952]
    col*=np.clip((1.093-radius)*2,.31,1)[:,:,None]
    return finish("deep-glass" if face else "bullseye",col,rough,.04 if anti_glare else .24,-8*radius)


def sheet(mat):
    name=mat.name.split(".")[0]
    if name in ("pitglass","sideglass"):
        return porthole(name=="pitglass")
    w=art.SKIN
    v,u=np.mgrid[:w,:w].astype(np.float32)/w
    rng=np.random.default_rng(82)
    grit=rng.random((w,w),dtype=np.float32)
    def cloud(n):
        table=rng.random((n,n),dtype=np.float32)
        x,y=u*n,v*n
        i,j=x.astype(int),y.astype(int)
        f=x-i
        g=y-j
        return ((table[j,i]*(1-f)+table[j,(i+1)%n]*f)*(1-g)+
                (table[(j+1)%n,i]*(1-f)+table[(j+1)%n,(i+1)%n]*f)*g)
    a,b=cloud(13),cloud(89)
    if name=="duck":
        # Unrolled cloth. Match both bias seams to the sculpt, then pull
        # the thread taut across the troughs at about 5 mm per stitch.
        bias=v*3.94+.039*np.sin(10*np.pi*u+v*7)
        seam=np.zeros_like(grit)
        thread=np.zeros_like(grit)
        for s in (-1,1):
            x=(bias+s*7*u+.5)%1-.5
            holes=np.clip(1-abs(x)*21,0,1)
            spaced=(.5+.5*np.sin(2*np.pi*(26*bias-42*s*u)))**.4
            thread+=np.clip(1-abs(x)*89,0,1)*spaced
            seam+=holes
        weave=np.sin((u*219+v*24)*np.pi)**4*np.sin((v*117+u*31)*np.pi)**4
        wear=np.clip((v-.72)*2.2+.14*(b-.5),0,1)
        tone=.71+.136*a+.128*b+.18*grit+.391*weave-.41*seam+.79*thread-.53*wear
        h=.32*weave+.101*b+.052*grit-.41*seam+.69*thread
        return finish(name,tone.clip(.16,1.72)[:,:,None]*mat["tint"],.797+.123*grit,0,h)
    # Small overlapping hammer marks, vert-de-gris, narrow drawn scratches.
    h=.025*grit+.154*cloud(36)+.057*b
    rough=.325+.091*a+.035*grit
    oxide=np.clip(6*(a+.228*b+.125*grit-.991),0,1)
    tone=.889+.09*a+.071*b+.049*grit
    for _ in range(64):
        x,y=rng.uniform(0,1,2)
        dx=u-x
        score=np.clip(1-abs(v-y+.42*dx+dx*dx*.91+.001*b)*1200-(dx/.041)**2,0,1)
        h-=score*.284
        tone+=score*.44
        rough-=score*.139
    color=(tone*(1-oxide))[:,:,None]*mat["tint"]+oxide[:,:,None]*[.058,.144,.118]
    return finish("shaft-copper",color,rough+.27*oxide,1-.86*oxide,h)


@contextmanager
def furnace(head):
    original=stock.tile
    mapping=stock.unwrap_stock
    def assign(mat):
        if mat.name.split(".")[0]=="siskin":
            return stock.glow(mat)
        if mat.name.split(".")[0] in ("hammered","duck","pitglass","sideglass"):
            return sheet(mat)
        return original(mat)
    def unwrap(obj,scale):
        mapping(obj,scale)
        if obj["skin"]=="sleeves" and obj["bone"][:-1] in ("arm","leg"):
            from _shaft_motion import BIND
            m=obj.data
            layer=m.uv_layers.active.data
            uv=read(layer,"uv",2)
            ids=read(m.loops,"vertex_index",1,np.int32).ravel()
            p=read(m.vertices,"co",3)[ids]
            q=np.asarray(BIND[obj["bone"]].inverted())
            x,y,z=(p@q[:3,:3].T+q[:3,3]).T
            ix=np.array([mat.name.split(".")[0]=="duck" for mat in m.materials])
            count=read(m.polygons,"loop_total",1,np.int32).ravel()
            mask=np.repeat(ix[read(m.polygons,"material_index",1,np.int32).ravel()],count)
            u=np.arctan2(z,x)/(2*np.pi)
            starts=read(m.polygons,"loop_start",1,np.int32).ravel()
            across=np.repeat(np.maximum.reduceat(u,starts)-np.minimum.reduceat(u,starts)>.5,count)
            u[across&(u<0)]+=1
            length=.487 if obj["bone"].startswith("leg") else .392
            uv[mask]=np.column_stack((u[mask],(.029-y[mask])/(length+.036)))
            layer.foreach_set("uv",uv.ravel())
        if obj["skin"]=="tread":
            m=obj.data
            layer=m.uv_layers.active.data
            uv=read(layer,"uv",2)
            ids=read(m.loops,"vertex_index",1,np.int32).ravel()
            p=read(m.vertices,"co",3)[ids]
            ix=np.array([mat.name.split(".")[0]=="slurry" for mat in m.materials])
            mask=np.repeat(ix[read(m.polygons,"material_index",1,np.int32).ravel()],
                           read(m.polygons,"loop_total",1,np.int32).ravel())
            uv[mask]=np.column_stack((p[mask,2]*1.62+p[mask,0]*.967,.133+9*p[mask,1]))
            layer.foreach_set("uv",uv.ravel())
        if obj["skin"]!="helmet":
            return
        m=obj.data
        ids=read(m.loops,"vertex_index",1,np.int32).ravel()
        p=read(m.vertices,"co",3)[ids]
        q=np.asarray(head.inverted())
        p=p@q[:3,:3].T+q[:3,3]
        layer=m.uv_layers.active.data
        uv=read(layer,"uv",2)
        mats=np.array([mat.name.split(".")[0] for mat in m.materials])
        key=np.repeat(mats[read(m.polygons,"material_index",1,np.int32).ravel()],
                      read(m.polygons,"loop_total",1,np.int32).ravel())
        for name,diam in (("pitglass",.32),("sideglass",.207)):
            mask=key==name
            x,y,z=p[mask].T
            if name=="sideglass":
                a=-np.sign(x)*np.deg2rad(73)
                x=x*np.cos(a)-z*np.sin(a)
            uv[mask]=np.column_stack((x,y-.022))/diam+.5
        layer.foreach_set("uv",uv.ravel())
    try:
        stock.tile=assign
        stock.unwrap_stock=unwrap
        yield
    finally:
        stock.tile=original
        stock.unwrap_stock=mapping
