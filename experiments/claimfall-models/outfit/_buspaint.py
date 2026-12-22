"""Common alloys, replaceable coloured fairings, worn walkways."""
import os
from _paint import *
from _works import polish,steelcoat,weep
from _airframe import HUB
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
        for at in np.arange(start+span,end-.0001,span):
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
        polish(obj,("tempered","graphite","rolled","machined","cast"))
        scale=1.78 if obj["skin"] in ("seats","cockpit","cabin","lens","ram","interior") else 1.09
        cut(obj,scale)
        unwrap_stock(obj,scale)
        mesh=obj.data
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
        for i,mat in enumerate(mesh.materials):
            key=mat.name.split(".")[0]
            if key not in cache:
                if key in ("bulb","running","beam"):
                    out=glow(mat)
                elif key in ("tempered","oil","graphite","ochre","strap","smoke"):
                    out=stockwear(mat,key)
                elif key in ("rolled","cast","machined","livery","walkway","harness","journal"):
                    out=paint(mat,key)
                elif key=="warning":
                    out=pigment(mat,key)
                else:
                    out=tile(mat)
                if key in ("rolled","tempered","livery","graphite","cast","walkway"):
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
    value=.841+.177*a+.093*b+.06*c+.036*grain
    depth=.026*grain+.048*c+.063*b
    rough=.409+.105*(a-.5)+.092*(b-.5)+.027*grain
    metal=np.zeros_like(u)
    color=value[:,:,None]*np.asarray(mat["tint"],np.float32)
    if key=="walkway":
        rib=np.maximum(0,1-abs(((u+v)*18)%1-.5)*8)*np.maximum(0,1-abs(((u-v)*9)%1-.5)*3)
        rough+=.132-rib*.159
        color+=.185*rib[:,:,None]
        depth+=rib*2.34
        metal[:]=rib>.26
    elif key=="harness":
        twill=np.sin(2*np.pi*(v*113+u*21))**4*np.sin(2*np.pi*(u*103-v*9))**4
        depth+=.65*twill
        color*=.73+1.96*twill[:,:,None]
        rough+=.31
    elif key=="livery":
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
        rough+=.067*a-.062*b
    else:
        steelcoat(color,rough,metal,depth,"cast" if key=="journal" else key,a,b,c,grain,u,v)
        if key=="journal":
            x,y=(u-.5)/.802,(v-.5)/.802
            for j in range(8):
                t=(j+.5)*np.pi/4
                weep(color,rough,x-.491*np.cos(t),y-.491*np.sin(t),.067,b,grain)
    return finish(key,color,rough,metal,depth)
