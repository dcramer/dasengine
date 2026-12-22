"""Common alloys, replaceable coloured fairings, worn walkways."""
import os
from _paint import *
from _works import polish,steelcoat,weep
from _airframe import HUB
import _weather
from _breaker_paint import stockwear
from _quarry_paint import pigment


def glow(mat):
    # Normal-only material preserves the emission factors in the importer.
    n=bpy.data.images.new("flat-"+mat.name,4,4,alpha=False)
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
    return mat


def cut(obj,scale):
    """Keep the metric tiling inside the importer's four-repeat limit."""
    import bmesh
    m=obj.data
    p=read(m.vertices,"co",3)
    span=3.94/scale
    if np.ptp(p,axis=0).max()<span:
        return
    bm=bmesh.new()
    bm.from_mesh(m)
    for i,normal in enumerate(np.eye(3)):
        start,end=p[:,i].min(),p[:,i].max()
        planes=np.arange(start+span,end-.0001,span)
        if obj["skin"]=="frame":
            planes=np.union1d(planes,((-2.22,2.22),(),(1.15,))[i])
        for at in planes:
            bmesh.ops.bisect_plane(bm,geom=bm.verts[:]+bm.edges[:]+bm.faces[:],
                plane_co=normal*at,plane_no=normal,dist=.000001)
    bm.normal_update()
    bm.to_mesh(m)
    bm.free()
    m.update()


def coat(parts):
    art.SKIN=int(os.getenv("MAP_SIZE","1024"))
    cache={}
    for obj in parts:
        polish(obj,("tempered","graphite","rolled","machined","cast","porcelain","undercoat"))
        scale=1.78 if obj["skin"] in ("seats","cockpit","cabin","lens","ram","interior") else 1.09
        cut(obj,scale)
        unwrap_stock(obj,scale)
        mesh=obj.data
        if obj["skin"]=="counter":
            ids=read(mesh.loops,"vertex_index",1,np.int32).ravel()
            p=read(mesh.vertices,"co",3)[ids]
            mask=[m.name.split(".")[0]=="ledger" for m in mesh.materials]
            ix=np.asarray(mask)[read(mesh.polygons,"material_index",1,np.int32).ravel()]
            ix=np.repeat(ix,read(mesh.polygons,"loop_total",1,np.int32).ravel())
            layer=mesh.uv_layers.active.data
            uv=read(layer,"uv",2)
            a=np.deg2rad(8)
            local=(p[ix][:,(0,2)]+(.527,-.672))@np.array([[np.cos(a),np.sin(a)],[-np.sin(a),np.cos(a)]])
            uv[ix]=local/(.608,.443)+.5
            layer.foreach_set("uv",uv.ravel())
        if obj["skin"]=="windshield":
            ids=read(mesh.loops,"vertex_index",1,np.int32).ravel()
            p=read(mesh.vertices,"co",3)[ids]
            uv=np.column_stack((abs(p[:,0])*.801,(p[:,1]-2.6)*.79))
            mesh.uv_layers.active.data.foreach_set("uv",uv.astype(np.float32).ravel())
        if obj["skin"]=="rotor":
            # Register the cast bearing face to the bolt circle. A single
            # pair of UV coordinates serves both swivel pods.
            slots=[i for i,m in enumerate(mesh.materials) if m.name.split(".")[0]=="journal"]
            ids=read(mesh.polygons,"material_index",1,np.int32).ravel()
            loops=read(mesh.polygons,"loop_total",1,np.int32).ravel()
            ix=np.repeat(np.isin(ids,slots),loops)
            layer=mesh.uv_layers.active.data
            uv=read(layer,"uv",2)
            uv[ix]=(uv[ix]/scale-np.array([HUB.z,HUB.y]))*.802+.5
            layer.foreach_set("uv",uv.ravel())
        if obj["skin"]=="towers" and any(m.name.split(".")[0]=="windscreen" for m in mesh.materials):
            ids=read(mesh.loops,"vertex_index",1,np.int32).ravel()
            p=read(mesh.vertices,"co",3)[ids]
            mask=[m.name.split(".")[0]=="windscreen" for m in mesh.materials]
            ix=np.asarray(mask)[read(mesh.polygons,"material_index",1,np.int32).ravel()]
            ix=np.repeat(ix,read(mesh.polygons,"loop_total",1,np.int32).ravel())
            layer=mesh.uv_layers.active.data
            uv=read(layer,"uv",2)
            uv[ix]=(p[ix,:2]-(0,1.807))/(.441,.54)+.5
            layer.foreach_set("uv",uv.ravel())
        _weather.register(obj)
        for i,mat in enumerate(mesh.materials):
            key=mat.name.split(".")[0]
            if key not in cache:
                if key.startswith(("wash","ivory","tracks")) or key in ("nick","apronwear","slurry","rail","char","steelrain","exhaust","tailpipe","strike","sill","dustlight","dustalloy","guide","boarding"):
                    out=_weather.surface(key)
                elif key=="windscreen":
                    out=loader_glass()
                elif key=="laminate":
                    out=glazing()
                elif key in ("bulb","running","beam","vapor","flare"):
                    out=glow(mat)
                elif key in ("ochre","smoke"):
                    out=stockwear(mat,key)
                elif key in ("rolled","cast","machined","livery","walkway","harness","journal","porcelain","undercoat","soot","ledger","strap","graphite","oil","tempered"):
                    out=paint(mat,key)
                elif key=="warning":
                    out=pigment(mat,key)
                else:
                    out=tile(mat)
                if key.startswith(("wash","ivory")) or key in ("rolled","tempered","livery","graphite","cast","walkway","porcelain","undercoat"):
                    out=art.up_close(out,"brushed")
                cache[key]=out if mat.get("side") else art.keeps(out)
            mesh.materials[i]=cache[key]


def paint(mat,key):
    w=art.SKIN
    v,u=np.mgrid[:w,:w].astype(np.float32)/w
    rng=np.random.default_rng(sum(map(ord,key)))
    grain=rng.random((w,w),dtype=np.float32)
    def grit(m,n):
        grid=rng.random((m,n),dtype=np.float32)
        x,y=u*n,v*m
        i,j=x.astype(np.int32),y.astype(np.int32)
        t,s=x-i,y-j
        return ((grid[j,i]*(1-t)+grid[j,(i+1)%n]*t)*(1-s)+
                (grid[(j+1)%m,i]*(1-t)+grid[(j+1)%m,(i+1)%n]*t)*s).astype(np.float32)
    a,b,c=grit(5,5),grit(21,25),grit(147,136)
    value=.961+.017*a+.013*b+.029*c+.016*grain
    depth=.026*grain+.048*c+.063*b
    rough=mat["finish"]+.02*(a-.5)+.027*(b-.5)+.024*(grain-.5)
    metal=np.zeros_like(u)
    color=value[:,:,None]*np.asarray(mat["tint"],np.float32)
    if key=="walkway":
        rib=np.maximum(0,1-abs(((u+v)*18)%1-.5)*8)*np.maximum(0,1-abs(((u-v)*9)%1-.5)*3)
        rough-=rib*.159
        color+=.185*rib[:,:,None]
        depth+=rib*2.34
        for x,y,sign in ((.28,.34,-1),(.71,.88,1)):
            dx=u-x+.12*sign*(v-y)
            d=np.maximum(abs(dx)/.092,abs(v-y)/.184)
            scuff=(1.1-d+.43*(c-.5)+.22*(grain-.5)).clip(0,1)
            scuff*=.44+.45*(np.sin(82*(v-y-.38*abs(dx)))>0)
            color+=scuff[:,:,None]*[.028,.022,.014]
            rough-=.17*scuff
        metal[:]=rib>.26
    elif key=="ledger":
        # Dust at the clips, graphite smears, a partial ring left by a mug.
        radius=np.hypot((u-.803)*.608,(v-.684)*.443)
        ring=np.maximum(0,1-abs(radius-.052-.00041*b)/.0023)*(.36+c)*np.clip((u-.68)*7,0,1)
        rim=np.minimum(np.minimum(u,1-u),np.minimum(v,1-v))
        soil=np.exp(-23*rim)*(.06+.31*b)+.48*ring
        for y in (.568,.68,.783):
            soil+=.215*np.exp(-((u-.364)/.109)**2-((v-y+.02*u)/.018)**2)*c
        color*=1-soil[:,:,None]*[.58,.83,.94]
        depth+=.024*grain
    elif key=="harness":
        twill=np.sin(2*np.pi*(v*113+u*21))**4*np.sin(2*np.pi*(u*103-v*9))**4
        depth+=.65*twill
        color*=.73+1.96*twill[:,:,None]
        rough+=.016
    elif key in ("livery","porcelain","undercoat"):
        # Broken curved hairlines in the clear coat. The exposed edges
        # and fasteners are separate, non-tinting metal faces.
        for i in range(13):
            x,y=rng.uniform(.09,.91,2)
            d=rng.uniform(.017,.118)
            delta=u-x
            curl=rng.uniform(-.89,.83)
            gap=abs(v-y-delta*(.34+curl*delta)+.0021*(b-.5))
            mask=(gap<.0012*(1-(delta/d)**2))*(c>.36)
            rough[mask]=.211
            depth[mask]-=.38
            color[mask]*=1.23
        rough+=.018*a-.021*b
    elif key=="soot":
        value=.15+.74*(v+.08*c)
        color*=value[:,:,None]
    elif key!="strap":
        steelcoat(color,rough,metal,depth,"cast" if key=="journal" else key,
                  .5+.12*(a-.5),.5+.16*(b-.5),.5+.31*(c-.5),grain,u,v)
        if key=="journal":
            x,y=(u-.5)/.802,(v-.5)/.802
            for j in range(8):
                t=(j+.5)*np.pi/4
                weep(color,rough,x-.491*np.cos(t),y-.491*np.sin(t),.067,b,grain)
    return finish(key,color,rough,metal,depth)

def glazing():
    # Thin cutout. Leave the wiped centre optically open, catching only
    # the edge roll, circular scratches and a pair of narrow sky streaks.
    w=art.SKIN
    v,u=np.mgrid[:w,:w].astype(np.float32)/w
    n=np.random.default_rng(79).random(u.shape)
    radius=np.hypot(u-.58,v-.12)
    mask=(v<.092)|(v>.872)|(u<.034)|(abs(u+.209*v-.704)<.0041)
    mask|=(abs(radius-.512)<.0021)&(n>.31)
    mask|=(abs(radius-.523)<.0031)&(n>.59)
    mask|=(abs(u-.71*v+.245)<.0064)|(abs(u-.71*v+.211)<.0018)
    mask|=(abs(u-.71*v+.079)<.046)&(n<.095)
    mask|=(abs(u-.71*v+.072)<.0036)
    mask|=(n<.10*np.exp(-v*8))
    rgba=np.zeros((w,w,4),np.float32)
    rgba[:,:,:3]=np.where((v>.54)[:,:,None],[.59,.685,.725],[.28,.385,.418])
    rgba[:,:,3]=mask
    img=bpy.data.images.new("laminate",w,w,alpha=True)
    img.pixels.foreach_set(rgba.ravel())
    img.update()
    img.pack()
    mat=bpy.data.materials.new("windscreen")
    mat.use_nodes=True
    tree=mat.node_tree
    tex=tree.nodes.new("ShaderNodeTexImage")
    tex.image=img
    p=tree.nodes.get("Principled BSDF")
    tree.links.new(tex.outputs["Color"],p.inputs["Base Color"])
    tree.links.new(tex.outputs["Alpha"],p.inputs["Alpha"])
    p.inputs["Roughness"].default_value=.05
    return mat

def loader_glass():
    """Solid smoked screen reflecting the sky, two overhead beams and the yard."""
    w=art.SKIN
    y,x=np.mgrid[:w,:w].astype(np.float32)/w
    d=y+.12*x-.157*x*x
    sky=1/(1+np.exp(-61*(d-.497+.031*np.sin(14*x))))
    glint=x-.63*y+.144*y*y
    light=.144*np.exp(-((glint-.14)/.068)**2)+.314*np.exp(-((glint-.036)/.009)**2)
    rim=np.minimum.reduce([x,1-x,y,1-y])
    a=(rim*9).clip(0,1)
    color=np.array([.009,.014,.019])+sky[:,:,None]*[.025,.059,.097]
    color+=light[:,:,None]*[.74,.9,.98]
    grain=np.random.default_rng(63).random(x.shape)
    dirt=np.exp(-rim*22)*grain
    wipe=np.hypot(x-.019,y-.02)
    lines=(.5+.5*np.cos(2115*wipe))**25*(.5+.5*np.sin(88*wipe))**7
    color*=a[:,:,None]
    color+=(.076*dirt+.023*lines)[:,:,None]
    return finish("cab-reflection",color,.082+.32*dirt+.058*lines,0,.009*grain)
