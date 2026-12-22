"""Register wear to individual formed panels and to work areas, in rest space."""
from _paint import read,finish,art
import numpy as np


def components(mesh,p):
    # Label islands on the cut mesh. A skin wraps many separate castings.
    a,b=read(mesh.edges,"vertices",2,np.int32).T
    label=np.arange(len(p),dtype=np.int32)
    while True:
        u,v=label[a],label[b]
        ix=u!=v
        if not ix.any():
            break
        np.minimum.at(label,np.maximum(u[ix],v[ix]),np.minimum(u[ix],v[ix]))
        label=label[label]
    lo=np.full_like(p,np.inf)
    hi=-lo
    np.minimum.at(lo,label,p)
    np.maximum.at(hi,label,p)
    return lo[label],hi[label]


def register(obj):
    kind=obj["skin"]
    m=obj.data
    if kind not in ("towers","frame","spine","feet","gear","counter","gate","drive",
                    "tub","boom","foil","rotor","ramp","cockpit","mount","bridge","service"):
        return
    ids=read(m.loops,"vertex_index",1,np.int32).ravel()
    p=read(m.vertices,"co",3)
    lo,hi=components(m,p)
    start=read(m.polygons,"loop_start",1,np.int32).ravel()
    count=read(m.polygons,"loop_total",1,np.int32).ravel()
    ix=ids[start]
    span=hi[ix]-lo[ix]
    center=(hi[ix]+lo[ix])*.5
    axis=np.abs(read(m.polygons,"normal",3)).argmax(1)
    face=read(m.polygons,"material_index",1,np.int32).ravel()
    names=np.array([mat.name.split(".")[0] for mat in m.materials])[face]
    uv=read(m.uv_layers.active.data,"uv",2)
    normal=read(m.polygons,"normal",3)
    loc=np.add.reduceat(p[ids],start,axis=0)/count[:,None]
    x,y,z=loc.T
    top=normal[:,1]>.57
    steel=np.isin(names,("tempered","graphite","cast","oil","rolled"))
    broad=(np.sort(span,axis=1)[:,1]>.36)
    def set_uv(mask,key,coords=None):
        if not mask.any():
            return
        loops=np.repeat(mask,count)
        verts=ids[loops]
        if coords is None:
            a=np.repeat(axis[mask],count[mask])
            q=(p[verts]-lo[verts])/np.maximum(hi[verts]-lo[verts],.00001)
            uv[loops]=np.column_stack((np.where(a==0,q[:,2],q[:,0]),
                                      np.where(a==1,q[:,2],q[:,1])))*.996+.002
        else:
            uv[loops]=coords(p[verts])
        base=m.materials[face[mask][0]]
        mat=base.copy()
        mat.name=key
        if not key.startswith("wash") and mat.get("side"):
            del mat["side"]
        if key.startswith("wash"):
            mat["side"]=True
        face[mask]=len(m.materials)
        m.materials.append(mat)

    # Upper and vertical surfaces use distinct maps. Material boundaries
    # stay separate so the engine cannot tint exposed steel on the return.
    side=(names=="livery")&broad
    white=(names=="porcelain")&broad
    left=(center[:,0]<0)^(center[:,2]>0)
    set_uv(side&top,"washroof")
    set_uv(side&~top&left,"washleft")
    set_uv(side&~top&~left,"washright")
    set_uv(white&top,"ivorytop")
    set_uv(white&~top&left,"ivoryleft")
    set_uv(white&~top&~left,"ivoryright")
    # Narrow bare return on exposed edges of the pressings. Pick only
    # outward bevel faces so the tint stops at a broken metal lip.
    angled=(np.abs(normal).max(1)<.986)&(np.abs(normal).max(1)>.728)
    worn=(np.sin(31*x+11.2*z)+np.sin(45*y+19.1*x)>1.09)
    if kind in ("foil","boom","rotor","cockpit","tub","mount","ramp"):
        # A broad, oblique turbine or wing face is not a paint chip.
        worn&=read(m.polygons,"area",1).ravel()<.00059
    set_uv(side&angled&worn,"nick")
    if kind in ("towers","gate","frame","service","spine"):
        set_uv(steel&broad&(axis!=1)&(span[:,1]>.58),"steelrain")
    if kind in ("feet","gear","frame","gate"):
        # No UV seam through the foot. A splash stops at an absolute height.
        set_uv((steel|(names=="blacked"))&(y<.78),"slurry",
               lambda p:np.column_stack((p[:,0]*.59+p[:,2]*.727,p[:,1]*.87+.019)))
    if kind=="counter":
        set_uv((names=="ochre")&(abs(y-2.194)<.11)&(z<.413)&(span[:,0]>4),"rail",
               lambda p:np.column_stack(((p[:,0]+3.8)/5.32,(p[:,1]-2.117)/.155)))
    if kind=="frame":
        for i in range(3):
            for j in range(2):
                origin=np.array([-6.66+i*4.44,-6.01+j*7.16])
                mask=(x>=origin[0])&(x<origin[0]+4.44)&(z>=origin[1])&(z<origin[1]+7.16)
                set_uv((names=="walkway")&top&mask,f"tracks{i}{j}",
                       lambda p:(p[:,(0,2)]-origin+(.01,.01))/(4.46,7.18))
    if kind=="bridge":
        set_uv((names=="walkway")&top,"apronwear",lambda p:(p[:,(0,2)]+(3.51,9.02))/(7.02,3.04))
    if kind=="drive":
        set_uv(steel&(y<2.56),"char",
               lambda p:np.column_stack((p[:,0]*.49+p[:,2]*.59,(p[:,1]-1.31)*.74)))
    if kind=="rotor":
        # Local exhaust axis points down in the stored pose. Integrate the
        # streak all the way around the spinner, leaving the journal alone.
        set_uv((y<2.32)&np.isin(names,("machined","soot","undercoat","porcelain","graphite","oil")),
               "exhaust",lambda p:np.column_stack((p[:,0]*.49+p[:,2]*.293,(p[:,1]-.931)/1.63)))
    if kind in ("foil","cockpit"):
        set_uv((names=="undercoat")&broad&~top,"strike")
    if kind=="tub":
        set_uv((names=="porcelain")&broad&(z>3.79)&(axis==2),"sill")
        set_uv((y<1.043)&(normal[:,1]<-.34)&(names=="porcelain"),"dustlight")
        set_uv((y<1.043)&(normal[:,1]<-.34)&(names=="undercoat"),"dustalloy")
    if kind=="ramp":
        set_uv((names=="walkway")&(normal[:,2]<-.4),"boarding",
               lambda p:np.column_stack(((p[:,0]+1.466)/2.932,(p[:,1]-1.191)/2.617)))
        set_uv((names=="porcelain")&(normal[:,2]>.34),"dustlight")
        set_uv((names=="ochre")&(abs(x)>1.406)&(span[:,1]>1),"guide")
    if kind=="boom":
        set_uv(white&(abs(x)>1.49)&(z>3.02)&(normal[:,1]<-.22),"tailpipe")
    m.polygons.foreach_set("material_index",face)
    m.uv_layers.active.data.foreach_set("uv",uv.ravel())
    m.update()


def surface(key):
    w=art.SKIN
    rng=np.random.default_rng(sum(ord(a)*(i+3) for i,a in enumerate(key)))
    v,u=(np.mgrid[:w,:w].astype(np.float32)+.5)/w
    def field(n,k=None):
        k=k or n
        x,y=u*n,v*k
        f=rng.random((k+1,n+1),dtype=np.float32)
        i,j=x.astype(np.int32),y.astype(np.int32)
        t,s=x-i,y-j
        return ((f[j,i]*(1-t)+f[j,i+1]*t)*(1-s)+(f[j+1,i]*(1-t)+f[j+1,i+1]*t)*s).astype(np.float32)
    def sat(t):
        return np.clip(t,0,1)
    grain=rng.random(u.shape,dtype=np.float32)
    a,b,c=field(18),field(84),field(302)
    fleck=.32*a+.33*b+.21*c+.14*grain
    relief=.058*grain+.029*c
    steel=key in ("steelrain","char","slurry","nick")
    near=np.minimum(np.minimum(u,1-u),np.minimum(v,1-v))
    metal=np.full_like(u,float(steel))
    rough=.461+.045*(b-.5)+.031*(grain-.5)
    rgb=np.empty((*u.shape,3),np.float32)
    rgb[:]=[.397,.423,.451] if steel else [.624,.602,.553] if key.startswith("ivory") else [.678]*3
    def stain(mask,color):
        t=sat(mask)[...,None]
        rgb[:]=rgb*(1-t)+t*color
    def abrasion(d,extent):
        # A chipped outer coat, a hair of oxide and a polished return.
        nonlocal metal,rough,relief
        dist=d/extent+.09
        chip=sat(7*(fleck-.382-.29*dist))
        primer=sat(11*(fleck-.344-.278*dist))
        stain(primer,[.172,.071,.037] if not key.startswith("wash") else [.15]*3)
        stain(chip,[.68,.693,.675])
        rough+=.087*primer-.269*chip
        relief-=.383*primer+.209*chip
        metal=np.maximum(metal,chip)
    if key.startswith("tracks") or key in ("apronwear","boarding"):
        return traffic(key,rng,u,v,a,b,c,grain,field)
    if key=="nick":
        rgb*=1.4
        rough[:]=.316+.072*grain
    elif key=="rail":
        rgb[:]=[.59,.266,.019]
        grab=field(59,5)
        abrasion(1-v,.964*(.21+grab))
        stain(sat((.26-v)*3)*(.44+.53*c),[.169,.072,.034])
    elif key in ("exhaust","tailpipe"):
        # Carbon carried up the outside of the tailpipe, strongest aft of
        # the ring. Longer, fainter runs underneath the stabilisers.
        t=1-v if key=="exhaust" else v*.632
        streak=field(84,4)
        if key=="exhaust":
            rgb[:]=(.303,.297,.281)
        ash=sat(1.51*t-.388+.435*(streak-.5)+.29*(fleck-.5))
        stain(ash,[.019,.016,.015])
        stain(sat(t-.473)*(1-ash),[.277,.158,.075])
        rough+=.271*ash
        metal[:]=(1-ash) if key=="exhaust" else 0
        relief+=.118*ash*c
    elif key in ("dustlight","dustalloy"):
        # Dry splatter gets trapped ahead of ribs. The smooth plate is
        # streaked aft instead of having a uniform coat of grit.
        fine=field(116,9)
        wake=sat((fine*.67+fleck*.72-.58)*2)
        catch=sat(1-near*9)*(.57+.46*b)
        stain(catch*.61+wake*.29,[.236,.174,.115])
        stain(near<.006,[.145,.143,.132])
        stain(sat((c-.676)*6)*(a>.58)*wake,[.179,.113,.056])
        rough+=.237*catch+.151*wake
        relief+=.19*catch*grain
        if key=="dustalloy":
            metal[:]=.76*(1-catch)
            rgb*=.62
    elif key in ("strike","sill","guide"):
        if key=="guide":
            rgb[:]=[.624,.286,.031]
        if key=="strike":
            # Chips with a thin primer line, pulled back from the nose.
            rgb*=.79
            impact=sat((field(54,12)-.48)*3.1)
            abrasion(near,.031+.139*impact)
            pits=sat(10*(.61*c+.39*grain-.77))*impact
            stain(pits,[.063,.059,.056])
            metal[:]=np.maximum(metal,pits)
            relief-=.31*pits
        else:
            abrasion(near,.046+.119*sat(.57-v))
            heel=sat(1-v*2)*(.24+.76*field(34,9))
            stain(heel,[.113,.082,.059])
            rough+=.26*heel
        for i in range(27):
            y=rng.uniform(.041,.953) if key=="strike" else rng.uniform(.032,.432)
            dx=u-rng.uniform(.092,.913)
            d=abs(v-y+dx*rng.uniform(-.31,.41)+.307*dx*dx+.009*(c-.5))
            cut=sat(1-d/.005-(dx/rng.uniform(.049,.297))**2)*sat(1.54*grain)
            stain(cut,[.058,.052,.049])
            relief-=.42*cut
        for x0 in (.116,.829):
            drip=sat(1-abs(u-x0+.008*(b-.5))/.046)**2*sat((v-.258)*2.33)
            stain(drip*.66,[.106,.057,.027])
            rough-=.11*drip
    elif key=="slurry":
        rim=field(26,5)
        mud=sat((.48+.39*(rim-.55)+.61*(fleck-.5)-v)*5)
        mud=np.maximum(mud,(c>.725)*sat(1.4-1.64*v)*a)
        stain(mud,[.117,.075,.046])
        stain(mud*sat(1.7*b-.53)*v,[.473,.301,.167])
        relief+=.82*mud*(.31+.46*c+.24*grain)
        rough+=.34*mud
        metal*=1-mud
    elif key=="char":
        soot=sat(1.25-1.6*v+.59*(fleck-.5))
        stain(soot,[.022,.019,.016])
        rough+=.32*soot
        metal*=1-soot
    else:
        sky=key in ("washroof","ivorytop")
        drips=field(135,6)
        rain=field(328,17)
        if not steel:
            rgb*= (.628+.251*v+.072*drips+.061*c)[:,:,None]
            # Upper sheets chalk in the sun.
            stain(.09+.17*v if not sky else .29,[.88,.87,.824])
        else:
            rgb*= (.837+.152*drips+.094*c)[:,:,None]
        joint=sat(1-near*16)**2*(.58+.58*fleck)
        lower=sat(1-v*5)*(.36+drips*.64)*(1 if not sky else .33)
        run=sat((drips-.45)*1.43)*sat(1.12-v+.59*(rain-.5))
        stain(.63*joint+.46*lower+.22*run,[.046,.039,.033])
        rough+=joint*.178+lower*.135
        if not sky:
            for i,at in enumerate((.086,.917,.293,.441,.65,.704) if key.endswith("left") else (.157,.913,.381,.474,.688)):
                root=.94 if i<2 else .54
                r=.021 if i<2 else .037
                y=root-v
                x=abs(u-at+.011*(b-.5)+.004*(c-.5)+.015*y)
                mark=sat(1-x/(r*(1+.7*y)))**2*sat(1-y/(.3+.41*a))*sat(y*85)*(.18 if steel else .74)
                if key.startswith("ivory"):
                    mark*=.47 if i>1 else .93
                stain(mark*(.49+.44*rain),[.065,.028,.009])
                rough-=.157*mark
        abrasion(near,.031 if not steel else .014)
        # Scrapes from sliding covers and tools at the latch end.
        for i in range(16):
            t=rng.uniform(.024,.976)
            y=rng.choice((.08,.91))+.076*rng.uniform(-1,1)
            dx=u-t
            d=abs(v-y+dx*rng.uniform(-.64,.71)+1.42*dx*dx+.0038*(c-.5))
            mark=(d<.0021*(1-(dx/.083)**2))& (grain>.15)
            rgb[mark]=(.47,.454,.417)
            rough[mark]=.277
            relief[mark]-=.44
            metal[mark]=1
    return finish(key,rgb,rough,metal,relief)


def traffic(key,rng,u,v,a,b,c,grain,field):
    """Scuffed traffic lane in world metres. Stamp actual sole marks along it."""
    from _route import step
    if key.startswith("tracks"):
        x,z=u*4.46+int(key[-2])*4.44-6.67,v*7.18+int(key[-1])*7.16-6.02
    elif key=="apronwear":
        x,z=u*7.02-3.51,v*3.04-9.02
    else:
        x,z=u*2.932-1.466,v*2.617-8.998
    path=[(step(i/18)[0][0],step(i/18)[0][2]) for i in range(19)]
    paths=[path,[(6.45,-2.1),(3.85,-2.15),(2.61,-1.214)],
           [(-3.85,.19),(-1.01,-1.13),(.52,-1.51)],[(.34,-9.6),(.242,-5.6),(-.49,-.008)]]
    rng=np.random.default_rng(424)
    d=np.full_like(x,100.)
    tread=np.zeros_like(x)
    for walk in paths:
        for (x0,z0),(x1,z1) in zip(walk,walk[1:]):
            dx,dz=x1-x0,z1-z0
            t=np.clip(((x-x0)*dx+(z-z0)*dz)/(dx*dx+dz*dz),0,1)
            d=np.minimum(d,(x-x0-t*dx)**2+(z-z0-t*dz)**2)
            for i in range(round(np.hypot(dx,dz)*2.4)):
                t=rng.uniform()
                angle=np.arctan2(dx,dz)+rng.uniform(-.42,.42)
                midx=x0+t*dx+rng.uniform(-.56,.56)
                midz=z0+t*dz+rng.uniform(-.34,.34)
                u0,u1=x[0].searchsorted((midx-.25,midx+.25))
                v0,v1=z[:,0].searchsorted((midz-.25,midz+.25))
                ix=np.s_[v0:v1,u0:u1]
                xx=x[ix]-midx
                zz=z[ix]-midz
                col=(xx*np.cos(angle)-zz*np.sin(angle))
                row=(zz*np.cos(angle)+xx*np.sin(angle))
                foot=(((col/.088)**2)**2+((row/.189)**2)**2<1)&(abs(row+.072)>.015)
                tread[ix]+=foot*(.5+.46*(np.cos((row+.34*abs(col))*129)>0))*rng.uniform(.36,.97)
    fleck=.37*a+.28*b+.25*c+.1*grain
    lane=np.clip(1.16-np.sqrt(d)*.68+.71*(fleck-.5),0,1)
    buff=lane**2*(.45+fleck)
    if key.startswith("tracks"):
        walls=np.minimum.reduce([6.176-abs(x),z+5.55,7.81-z,
                np.maximum(x-3.743,abs(z-2.39)-.198),
                np.maximum(abs(x+1.13)-2.596,abs(z-.97)-.53),
                np.hypot(x,z-5.84)-1.65])
        dirt=np.clip(1-2.58*walls+fleck-.45,0,1)
        dirt*=1-((abs(x)<3.55)&(z<-5.0))*.99
    else:
        dirt=np.clip(1-np.minimum(u,1-u)*9,0,1)
    rib=np.maximum(0,1-abs(((x+z)*9)%1-.5)*8)*np.maximum(0,1-abs(((x-z)*5)%1-.5)*3)
    seam=np.minimum(abs((x/1.544+.5)%1-.5),abs((z/1.68+.5)%1-.5))
    value=.068+.05*fleck+.057*buff+.06*rib
    rgb=value[:,:,None]*np.array([.923,.962,1],np.float32)
    mud=np.clip((tread+.54*dirt)*(.31+.81*fleck),0,1)[:,:,None]
    rgb=rgb*(1-mud)+mud*[.274,.184,.105]
    rgb*=1-.67*dirt[:,:,None]
    rgb[seam<.004]*=.33
    rough=.652-.134*buff+.093*tread+.14*dirt-.073*rib
    return finish(key,rgb,rough,np.clip(buff*.214+.19*rib,0,1),
                  .13*grain+.84*rib-.43*(seam<.004)+.103*tread)
