import os
from _works import steelcoat, weep, polish
from _paint import *


def coat(parts):
    art.SKIN=int(os.getenv("MAP_SIZE","1024"))
    cache={}
    for obj in parts:
        mesh=obj.data
        press=obj["skin"].startswith("press-")
        if not press:
            polish(obj,("tempered","graphite"))
            unwrap_stock(obj,2.56)
        else:
            mesh.uv_layers.active.name="UVMap"
        tiles=divide(obj) if press else {}
        if obj['skin']=='chuck':
            sleeve(obj)
        for i,mat in enumerate(mesh.materials):
            name=mat.name.split(".")[0]
            key=obj['skin']+str(i) if i in tiles else name
            if obj['skin']=='boots' and key in ('tempered','graphite'):
                key='boot-'+key
            bit=obj['skin']=='chuck' and key=='tempered'
            if bit:
                key='jaw-'+obj['bone'][-1]
            if key not in cache:
                if name in ("running","bulb"):
                    n=bpy.data.images.new("flat-"+key,4,4,alpha=False)
                    n.colorspace_settings.name="Non-Color"
                    n.pixels[:]=[.5,.5,1,1]*16
                    n.update()
                    n.pack()
                    tree=mat.node_tree
                    normal=tree.nodes.new("ShaderNodeNormalMap")
                    tex=tree.nodes.new("ShaderNodeTexImage")
                    tex.image=n
                    tree.links.new(tex.outputs[0],normal.inputs["Color"])
                    tree.links.new(normal.outputs[0],tree.nodes.get("Principled BSDF").inputs["Normal"])
                    out=mat
                elif bit:
                    out=chips(key)
                elif i in tiles:
                    out=weather(mat,key,*tiles[i])
                elif name in ('tempered','graphite','smoke','ochre','strap','oil'):
                    out=stockwear(mat,key)
                else:
                    out=tile(mat)
                cache[key]=out if mat.get("side") else art.keeps(out)
            mesh.materials[i]=cache[key]

def divide(obj):
    """Cut contiguous UV strips on the factory panel, giving the exposed
    face its own pixels. Map the lining and returns like other stock."""
    mesh=obj.data
    skin=obj["skin"]
    count=3 if "drum" in skin else (2 if any(s in skin for s in ("bib","cell","saddle")) else 1)
    outer=read(mesh.uv_layers.active.data,"uv",2)
    first=read(mesh.polygons,"loop_start",1,np.int32).ravel()
    n=read(mesh.polygons,"loop_total",1,np.int32).ravel()
    unwrap_stock(obj,2.56)
    uv=mesh.uv_layers.active.data
    baked=read(uv,"uv",2)
    a=outer[:,0]
    where=np.add.reduceat(a,first)/n
    idx=np.minimum((where*count).astype(np.int32),count-1)
    idx[np.maximum.reduceat(outer[:,1],first)>.819]=count
    tiles={}
    for i in range(count):
        mesh.materials.append(mesh.materials[0])
        mask=np.repeat(idx==i,n)
        lo,hi=a[mask].min()-.01,a[mask].max()+.01
        tiles[i]=(float(lo),float(hi-lo))
        baked[mask,0]=(a[mask]-lo)/(hi-lo)
        baked[mask,1]=outer[mask,1]*1.217
    uv.foreach_set("uv",baked.ravel())
    mesh.polygons.foreach_set("material_index",idx)
    mesh.update()
    return tiles


def weather(mat,key,lo,width):
    """In the die coordinates, score the edge and the outside of each
    bend. The hatch and straps shelter the finish between those zones."""
    w=art.SKIN
    v,u=(np.mgrid[:w,:w].astype(np.float32)+.5)/w
    u=lo+width*u
    rng=np.random.default_rng(sum((i+7)*ord(c) for i,c in enumerate(key[:-1])))
    sand=rng.random(u.shape,dtype=np.float32)
    def cloud(nx,ny=None):
        ny=ny or nx
        g=rng.random((ny+1,nx+1),dtype=np.float32)
        x,y=u*nx,v*ny
        i,j=x.astype(np.int32),y.astype(np.int32)
        t,s=x-i,y-j
        return ((g[j,i]*(1-t)+g[j,i+1]*t)*(1-s)+
                (g[j+1,i]*(1-t)+g[j+1,i+1]*t)*s).astype(np.float32)
    a,b,c,stain=cloud(7),cloud(38,21),cloud(163,97),cloud(178,9)
    x=(u-.011)/.978
    y=(v/1.217-.011)/.799
    drum="drum" in key
    saddle="saddle" in key
    foot="toe" in key or "shin" in key
    side=mat.get("side")
    s=-1 if key[-2] in 'lL' else 1
    d=np.minimum(np.minimum(x,1-x)*2.03,np.minimum(y,1-y))
    rim=np.exp(-abs(d)*25)
    dirt=np.exp(-abs(d-.073)*35)*(.44*a+.7*b+.38*c)
    land=np.exp(-abs(abs(x-.5)-.26)*10)
    rub=land*(.21+.7*a+.19*b)
    dents=((.18-cloud(11))*5).clip(0,1)**2
    value=.82+.198*a+.1*b+.057*c+.057*sand+.059*stain-.21*dirt-.22*dents
    color=value[:,:,None]*np.asarray(mat["tint"],np.float32)
    rough=mat["finish"]+.134*(b-.5)+.18*(a-.46)+.044*(sand-.5)-.122*rub+.167*dirt
    h=.011*sand+.014*c-.083*b-2.3*dents
    def paint(rgb,k):
        t=k.clip(0,1)[:,:,None]
        color[:]=color*(1-t)+np.asarray(rgb,dtype=np.float32)*t
    fog=((.36-.55*y)+.36*b+.32*c+.21*stain-.42).clip(0,1)
    if foot:
        fog=(fog+.32*(1-y)+.41*dirt).clip(0,1)
    base=np.ones_like(a)
    if not side:
        steelcoat(color,rough,base,h,"rolled",a,b,c,sand,u,v)
        paint([.621,.641,.657],.72*rim)
    if drum:
        front=.5+s*(x-.5)
        if s>0:
            marks=stamp(.62-(y-.49)*4.5,.5-(front-.826)*12.7,sand)
            marks*=((b+.35*c+.08*sand)*1.76-.16).clip(0,1)
            paint([.032,.035,.033],marks*.82)
        else:
            marks=stamp(.62-(.466-y)*7,.5-(front-.853)*20,sand)
            paint([.037,.039,.04],marks*.82)
        dirt+=.59*np.exp(-abs(x-.5)*68)
    if saddle:
        dirt+=np.exp(-abs(np.maximum(abs(x-.5)-.103,abs(y-.434)-.19))*46)
    if not side and ("thigh" in key or "cell" in key or foot):
        v0=.798 if not foot else .36
        stripe=(abs(y-v0)<.087)&(abs(x-.5)<(.39 if not foot else .29))
        caution=np.where(((x*9.5-y*2.7*s)%1)<.417,.123,1)
        base[stripe]=0
        paint(caution[:,:,None]*np.array([.586,.275,.013]),stripe*.95)
    if "bib" in key:
        paint([.638,.646,.609],stamp(.62-(x-.5)*15,(y-.686)*10.2,sand)*.87)
    # Tangential scuff clumps drift along the arc with changing pressure.
    cuts=np.zeros_like(u)
    fine=np.zeros_like(u)
    for j in range(9 if side else 6):
        x0=rng.uniform(.111,.89)
        y0=rng.uniform(.06,.94)
        length=rng.uniform(.029,.11)
        tilt=rng.uniform(-1.4,1.2)
        curl=rng.uniform(-2.5,2.5)
        pick=np.s_[:,max(0,int((x0-length-.022-lo)/width*w)):max(0,int((x0+length+.023-lo)/width*w))]
        dx=x[pick]-x0
        path=y0+dx*(tilt+dx*curl)+.012*(b[pick]-.5)+.004*(c[pick]-.5)+.007*np.sin(40*dx)
        for i in range(rng.integers(2,5)):
            offset=rng.uniform(-.018,.018)
            gap=abs(y[pick]-path-offset-.0018*np.sin(107*dx+i)-.003*(sand[pick]-.5))
            pressure=1.32-abs(dx)/length+.59*(c[pick]-.5)
            mark=(pressure-gap*(267 if i==0 else 590)).clip(0,1)
            dest=cuts if i==0 else fine
            dest[pick]=np.maximum(dest[pick],mark)
    contact=np.zeros_like(x)
    if drum:
        for yy in (.069,.902):
            contact+=np.exp(-((abs(x-.5)-.475)**2*1533+(y-yy)**2*129))
    if saddle:
        for yy in (.14,.833):
            contact+=np.exp(-((abs(x-.5)-.151)**2*1504+(y-yy)**2*467))
    shoulder=np.exp(-abs(d-.041)*125)
    relief=1.05*rim+.48*shoulder+.47*contact+.48*rub+.71*b+.36*c+.15*sand+.53*cuts+.27*dents
    damage=np.maximum((relief-1.48)*5,cuts*1.16)
    flake=(damage+.054*stain).clip(0,1)
    old=((a+b*.38-.515)*4).clip(0,1)
    paint([.254,.069,.032],flake)
    metal=(damage-.208-.26*c).clip(0,1)*1.82
    steel=np.array([.484,.491,.48])*(1-old[:,:,None])+np.array([.206,.127,.072])*old[:,:,None]
    paint(steel,metal)
    h+=.045*stain*dirt-.38*flake-.209*cuts-.1*fine
    rough+=.1*old*flake-.15*fine-.134*cuts
    paint([.098,.071,.051],(fog*.58+dirt*.264)*(1-.6*rim))
    rough+=fog*.17
    color*=np.where((y>1.015)[:,:,None],.67,1.)
    # The engine preserves metallic texels through side tinting. Include
    # the rusty primer in the exposed surface under the enamel.
    metal=((damage>.145) if side else ((metal>.435)|(base>.5))).astype(np.float32)
    if saddle:
        for yy in (.185,.82):
            weep(color,rough,(abs(x-.5)-.145)*.82,(y-yy)*.36,.021,b,sand)
    if "bib" in key:
        weep(color,rough,(x-.5)*.91,(y-.407)*.415,.104,b,c)
    if "cell" in key:
        weep(color,rough,(x-.5)*.733,(y-.245)*.54,.049,b,c)
    return finish(key,color,rough.clip(.285,.752),metal,h)


def stockwear(mat,key):
    """Fine machining, rock scores and a thin oily residue in stock UVs."""
    w=art.SKIN
    v,u=(np.mgrid[:w,:w].astype(np.float32)+.5)/w
    rng=np.random.default_rng(sum(map(ord,key)))
    grain=rng.random(u.shape,dtype=np.float32)
    def grit(m,n):
        grid=rng.random((m,n),dtype=np.float32)
        x,y=u*n,v*m
        i,j=x.astype(np.int32),y.astype(np.int32)
        t,s=x-i,y-j
        return ((grid[j,i]*(1-t)+grid[j,(i+1)%n]*t)*(1-s)+
                (grid[(j+1)%m,i]*(1-t)+grid[(j+1)%m,(i+1)%n]*t)*s).astype(np.float32)
    a,b,c,g=grit(6,6),grit(36,27),grit(128,139),grit(269,20)
    wipe=np.zeros_like(a)
    for i in range(19):
        x,y=rng.uniform(.09,.91,2)
        slope=rng.uniform(-1.3,1.7)
        for j in range(rng.integers(1,4)):
            dx=u-x
            dist=abs(v-y-dx*(slope+.8*dx)-.003*grain-.003*c-.015*b-.006*j)
            mark=(1.13-abs(dx)*rng.uniform(7,29)-dist*rng.uniform(234,677)).clip(0,1)
            wipe=np.maximum(wipe,mark)
    oil=((a*.55+b*.464+c*.18+grain*.061-.712)*2.8).clip(0,1)
    scale=.652+.31*a+.22*b+.157*c+.087*grain-.47*oil
    rough=mat["finish"]+.15*(a-.45)+.12*(b-.56)+.077*(c-.5)-.095*wipe-.092*oil
    depth=.024*grain+.043*c-.229*wipe-.12*oil
    metal=np.full_like(a,mat["alloy"])
    color=scale[:,:,None]*np.asarray(mat["tint"],np.float32)
    if key in ("tempered","graphite","oil"):
        steelcoat(color,rough,metal,depth,key,a,b,c,grain,u,v)
    if key.startswith("boot-"):
        # The projected stock repeats every 39 cm. On a vertical face v
        # is height from the ground. Clay collects under the bumper.
        clay=(.75-.93*v+.51*c+.46*b+.2*grain-.48).clip(0,1)
        belt=np.exp(-abs(v-.335)*9)
        chips=(.19*a+.32*b+.31*c+.24*grain+.25*belt+.48*wipe-.94).clip(0,1)
        color*=1-.39*clay[:,:,None]
        color+=np.array([.091,.046,.019])*clay[:,:,None]
        color+=np.array([.59,.48,.37])*chips[:,:,None]
        metal[ chips>.114 ]=1
        rough+=.25*clay-.41*chips
        depth+=clay*(.13*grain+.18*c)-.67*chips
    elif key=="smoke":
        color+=(.021*wipe+.007*oil)[:,:,None]
        rough=.05+.25*oil+.15*wipe
        depth*=.18
    elif key=="strap":
        dust=(a+.72*b+.57*c+.25*grain-.656).clip(0,1)
        color+=np.array([.065,.048,.031])*dust[:,:,None]
        depth+=.18*grain+.29*c
    elif key=="oil":
        color*=((.866+.31*g+.39*wipe)[:,:,None])
        depth+=.073*g
    else:
        spot=((.52*a+.31*b+.43*c+.21*grain-1.189)*8).clip(0,1)
        fill=(spot+wipe).clip(0,1)
        old=(a*.83+b*.46).clip(0,1)
        color+=fill[:,:,None]*(np.array([.36,.365,.36])-np.array([.21,.274,.311])*old[:,:,None])
        metal[fill>.46]=1
        depth+=.019*grain-.27*spot
    return finish("stock-"+key,color,rough.clip(.05,.88),metal,depth)


def sleeve(obj):
    """Each removable shoe has straight sides and a bevel to catch the
    edge of the bit. Project the side flats in the lathe frame. Use an
    even number of teeth per repeat and unwrap across the polar seam."""
    from _breaker_rig import REST
    m=obj.data
    idx=read(m.polygons,"material_index",1,np.int32).ravel()
    slot=next(i for i,mat in enumerate(m.materials) if mat.name.startswith("tempered"))
    n=read(m.polygons,"loop_total",1,np.int32).ravel()
    select=np.repeat(idx==slot,n)
    ids=read(m.loops,"vertex_index",1,np.int32).ravel()
    p=read(m.vertices,"co",3)[ids]
    transform=np.asarray(REST["fore."+obj["bone"][-1]][1].inverted())
    x,y,z=(p@transform[:3,:3].T+transform[:3,3]).T
    angle=np.arctan2(x,y)/tau
    first=read(m.polygons,"loop_start",1,np.int32).ravel()
    angle-=np.round(angle-angle[first].repeat(n))
    uv=m.uv_layers.active.data
    coords=read(uv,"uv",2)
    coords[select,0]=(2*angle+.125)[select]
    coords[select,1]=((-z-.767)*4.91+(x*x+y*y)**.5*.38)[select]
    uv.foreach_set("uv",coords.ravel())
    m.update()


def chips(key):
    w=art.SKIN
    v,u=(np.mgrid[:w,:w].astype(np.float32)+.5)/w
    rng=np.random.default_rng(12 if key.endswith("l") else 55)
    sand=rng.random(u.shape,dtype=np.float32)
    def cloud(nx,ny):
        g=rng.random((ny+1,nx),dtype=np.float32)
        x,y=u*nx,v*ny
        i,j=x.astype(np.int32),y.astype(np.int32)
        t,s=x-i,y-j
        return ((g[j,i]*(1-t)+g[j,(i+1)%nx]*t)*(1-s)+
                (g[j+1,i]*(1-t)+g[j+1,(i+1)%nx]*t)*s).astype(np.float32)
    a,b,c,streak=cloud(11,6),cloud(49,26),cloud(184,99),cloud(96,6)
    dist=abs(u%.25-.125)
    outer=np.exp(-abs(dist-.053)*118)
    grease=np.exp(-abs(np.hypot(dist*2.58,v-.416)-.081)*25)*(.42+b)
    hit=((v-.418)*1.08+outer*.533+.5*b+.49*c+.24*sand+.204*a-1.399).clip(0,1)
    rub=(hit*6.33).clip(0,1)
    soot=((v-.51)+.27*a+.36*streak+.27*c+.14*sand-.49).clip(0,1)
    color=(.86+.26*a+.21*c+.16*b-.53*grease-.8*soot)[:,:,None]*np.array([.153,.164,.172])
    color+=rub[:,:,None]*np.array([.39,.341,.301])
    rough=.41+.13*b-.23*grease+.24*soot-.21*rub+.056*sand
    depth=.056*sand+.12*c+.12*streak-.32*rub
    weep(color,rough,(u%.25-.125)*.57,(.416-v)*.204,.016,b,c)
    color*=1.99
    return finish(key,color,(rough-.08).clip(.24,.76),1,depth)
