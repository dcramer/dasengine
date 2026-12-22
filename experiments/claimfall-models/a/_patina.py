"""Metric CPU texture bake. Rasterise the das UVs, project each fitting onto its own
sculpt, sample openness, paint in world space and encode relief in tangent space."""
from collections import defaultdict
from math import tau, sin, cos, sqrt

import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree
import das_art as art


def read(items, key, width, dtype=np.float32):
    data = np.empty(len(items)*width,dtype=dtype)
    items.foreach_get(key,data)
    return data.reshape(-1,width)


def dot(a,b):
    return np.einsum("ij,ij->i",a,b)


def unit(a):
    return a / np.maximum(np.sqrt(dot(a,a))[:,None],1e-10)


def triangle_weights(vertices, points):
    a,b,c = vertices.transpose(1,0,2)
    ab,ac,ap = b-a,c-a,points-a
    d,e,f = dot(ab,ab),dot(ac,ac),dot(ab,ac)
    det = np.maximum(d*e-f*f,1.e-30)
    u = (e*dot(ab,ap)-f*dot(ac,ap))/det
    v = (d*dot(ac,ap)-f*dot(ab,ap))/det
    return np.column_stack((1-u-v,u,v)).clip(0,1)


def blend(corners,weights):
    return np.einsum("ijk,ij->ik",corners,weights)


def mesh_data(mesh):
    mesh.calc_loop_triangles()
    ids = read(mesh.loop_triangles,"vertices",3,np.int32)
    loops = read(mesh.loop_triangles,"loops",3,np.int32)
    coords = read(mesh.vertices,"co",3)
    normal = read(mesh.corner_normals,"vector",3)[loops]
    return coords,ids,loops,normal


def triangles(uv,width):
    """Scan triangle bounding rectangles in chunks. Sample texel centres."""
    first = np.maximum(np.floor(uv.min(1)).astype(int),0)
    last = np.minimum(np.ceil(uv.max(1)).astype(int),width)
    dx,dy = np.maximum(last-first,0).T
    count = dx*dy
    ends = np.cumsum(count)
    start=0
    while start<len(count):
        stop = min(len(count),np.searchsorted(ends,ends[start]+280000)+1)
        index = np.repeat(np.arange(start,stop),count[start:stop])
        off = np.arange(len(index))-(ends-count)[index]+(ends[start-1] if start else 0)
        i = first[index,0]+off%dx[index]
        j = first[index,1]+off//dx[index]
        a,b,c = uv[index].transpose(1,0,2)
        x,y = (b-a).T
        s,t = (c-a).T
        d = x*t-y*s
        h,k = i+.5-a[:,0],j+.5-a[:,1]
        u = (h*t-k*s)/np.where(d==0,1,d)
        v = (x*k-y*h)/np.where(d==0,1,d)
        keep = (d!=0)&(u>=0)&(v>=0)&(u+v<=1)
        if np.any(keep):
            yield (j*width+i)[keep],index[keep],np.column_stack((1-u-v,u,v))[keep].astype(np.float32)
        start=stop


def sky_tree(parts):
    points,faces=[],[]
    for part in parts:
        mesh=part.data
        mesh.calc_loop_triangles()
        faces.extend((read(mesh.loop_triangles,"vertices",3,np.int32)+len(points)).tolist())
        points.extend(read(mesh.vertices,"co",3).tolist())
    return BVHTree.FromPolygons(points,faces,all_triangles=True)


def openness(mesh,tree,reach):
    # Integrate a short-range hemisphere at the vertices and interpolate it
    # over the receivers. Grazing and distant occluders weigh less.
    directions=[]
    for i in range(28):
        z=1-(i+.5)/14
        r=sqrt(1-z*z)
        directions.append(Vector((r*cos(i*2.39996),r*sin(i*2.39996),z)))
    samples=[]
    for vertex in mesh.vertices:
        n=vertex.normal
        p=vertex.co+n*.0011
        closed=0.
        for direction in directions:
            w=n.dot(direction)
            if w>.05:
                dist=tree.ray_cast(p,direction,reach)[3]
                if dist is not None:
                    closed+=w*(1-dist/reach)
        samples.append(max(.12,1-closed/7))
    return np.asarray(samples,dtype=np.float32)


def project(low,source,decal,tree,width,atlas,mats,reach):
    mesh=low.data
    points,ids,loops,normals=mesh_data(mesh)
    uv=read(mesh.uv_layers.active.data,"uv",2)[loops]*width
    xyz=points[ids]
    ao=openness(mesh,tree,reach)
    tangents=np.diff(xyz,axis=1)
    duv=np.diff(uv,axis=1)
    sign=np.sign(duv[:,0,0]*duv[:,1,1]-duv[:,0,1]*duv[:,1,0])[:,None]
    along=unit(sign*(tangents[:,0]*duv[:,1,1:]-tangents[:,1]*duv[:,0,1:]))
    fine=source.data
    loc,verts,_,high_n=mesh_data(fine)
    high=BVHTree.FromPolygons(loc.tolist(),verts.tolist(),all_triangles=True)
    faces=read(fine.loop_triangles,"material_index",1,np.int32).ravel()
    materials=np.array([mats[m] for m in fine.materials])[faces]
    if decal:
        relief=sky_tree([decal])
        indices=read(decal.data.loop_triangles,"material_index",1,np.int32).ravel()
        inks=np.array([mats[m] for m in decal.data.materials])[indices]
        depth=decal.get("out",.004)+.002+low.get("off",0)
    for pixel,index,weights in triangles(uv,width):
        p=blend(xyz[index],weights)
        normal=unit(blend(normals[index],weights))
        t=along[index]
        t=unit(t-normal*dot(t,normal)[:,None])
        b=np.cross(normal,t)*sign[index]
        hits=[high.find_nearest(at) for at in p.tolist()]
        surface=np.array([h[0] for h in hits],np.float32)
        face=np.array([h[2] for h in hits])
        shade=unit(blend(high_n[face],triangle_weights(loc[verts[face]],surface)))
        ink=materials[face]
        if decal:
            for i,(start,way) in enumerate(zip((p+normal*depth).tolist(),(-normal).tolist())):
                _,n,k,_=relief.ray_cast(start,way,depth*2)
                if k is not None:
                    ink[i]=inks[k]
                    shade[i]=n if n.dot(Vector(way))<0 else -n
        # Transferred tangent-space normal, with a limit on back-facing projections.
        slope=unit(np.column_stack((dot(t,shade),dot(b,shade),np.maximum(.24,dot(normal,shade)))))
        atlas[pixel,:3]=surface
        atlas[pixel,3:6]=shade
        atlas[pixel,6:9]=slope
        atlas[pixel,9]=dot(ao[ids[index]],weights)
        atlas[pixel,10]=ink+1


def noise(at,scale,seed=0):
    """Continuous trilinear value noise in metres."""
    p=at/np.asarray(scale,np.float32)
    base=np.floor(p)
    f=p-base
    f=f*f*(3-2*f)
    x,y,z=f.T
    u,v,w=base.astype(np.int32).T
    index=(u+131*v+65537*w+seed*1237)&0xfffff
    def sample(k):
        return table[(index+k)&0xfffff]
    def row(k):
        return sample(k)*(1-x)+sample(k+1)*x
    def plane(k):
        return row(k)*(1-y)+row(k+131)*y
    return plane(0)*(1-z)+plane(65537)*z


table=np.random.default_rng(391).random(1<<20,dtype=np.float32)


def mix(a,b,amount):
    factor=amount.clip(0,1)[:,None]
    return np.asarray(a)*(1-factor)+np.asarray(b)*factor


def install(shader):
    def bake(name,skin,low,fine,details,margin):
        width=art.SKIN*2
        target=bpy.data.materials.new(name+" "+skin)
        target.use_nodes=True
        canvas=target.node_tree.nodes.new("ShaderNodeTexImage")
        owners={d["on"]:d for d in details}
        mats=dict.fromkeys(m for o in [*fine.values(),*details] for m in o.data.materials)
        mats={m:i for i,m in enumerate(mats)}
        own={m for part in low for m in fine[part["high"]].data.materials}
        if any(m.get("soft") for m in own):
            target["soft"]=.6
        close={m.get("close") for m in own}
        if len(close)==1 and None not in close:
            target["close"]=close.pop()
        sky=sky_tree(fine.values())
        atlas=np.zeros((width*width,11),np.float32)
        for part in low:
            key=part["high"]
            project(part,fine[key],owners.get(key),sky,width,atlas,mats,art.NOW["fine"]*.21)
        # Differences across adjoining texels locate worn bevels and carry
        # the height of the paint, casting, grain and scar tissue.
        out=np.zeros((width*width,10),np.float32)
        pixels=np.flatnonzero(atlas[:,10])
        for mat,index in mats.items():
            take=pixels[atlas[pixels,10]==index+1]
            if not len(take):
                continue
            for group in np.array_split(take,1+len(take)//240000):
                pos,n=atlas[group,:3],atlas[group,3:6]
                ao=atlas[group,9]
                edge=np.zeros(len(group),np.float32)
                for off in [-3,3,-3*width,3*width]:
                    near=atlas[(group+off)%len(atlas)]
                    delta=pos-near[:,:3]
                    ok=(near[:,10]>0)&(dot(delta,delta)<(.026*art.NOW["fine"])**2)
                    edge=np.maximum(edge,ok*(1-dot(n,near[:,3:6])))
                rgb,rough,metal,height,glow=shader(mat,pos,n,ao,(edge*3).clip(0,1))
                out[group,:3]=rgb
                out[group,3]=.24+.76*ao
                out[group,4]=rough
                out[group,5]=metal
                out[group,6]=height
                out[group,7:]=glow
        slope=atlas[pixels,6:9].copy()
        for axis,off in enumerate((1,width)):
            for d in (-off,off):
                other=(pixels+d)%len(atlas)
                delta=atlas[other,:3]-atlas[pixels,:3]
                length=np.sqrt(dot(delta,delta))
                weight=(length<.03)&(atlas[other,10]>0)
                slope[:,axis]-=weight*np.sign(d)*.5*np.clip((out[other,6]-out[pixels,6])/np.maximum(.0003,length),-.55,.55)
        atlas[pixels,6:9]=unit(slope)*.5+.5
        sources={"color":out[:,:3],"stuff":out[:,3:6],"slope":atlas[:,6:9]}
        if out[:,7:].max()>0:
            sources["glow"]=out[:,7:]
        # Pad by two samples before mip dilation so boundary texels on
        # microtriangles take the closest island colour, including normals.
        pad=np.arange(width*width).reshape(width,width)
        pad[atlas[:,10].reshape(width,width)==0]=-1
        for _ in range(2):
            before=pad.copy()
            for axis in (0,1):
                for d in (-1,1):
                    shifted=np.roll(before,d,axis)
                    shifted[(0 if d==1 else -1) if axis==0 else slice(None),
                            (0 if d==1 else -1) if axis==1 else slice(None)]=-1
                    np.copyto(pad,shifted,where=pad<0)
        pad=pad.ravel()
        images={}
        for kind,data in sources.items():
            image=bpy.data.images.new(name+"-"+skin+"-"+kind,width,width,alpha=False)
            image.colorspace_settings.name="sRGB" if kind in ("color","glow") else "Non-Color"
            rgba=np.ones((width*width,4),np.float32)
            # Byte-backed generated images store encoded values, including
            # when accessed via foreach_set. Data maps remain linear.
            values=data[pad].clip(0,1)
            if kind in ("color","glow"):
                values=np.where(values<=.0031308,12.92*values,1.055*values**(1/2.4)-.055)
            rgba[:,:3]=values
            if kind=="color":
                rgba[pad<0,:3]=(1,0,1)
            image.pixels.foreach_set(rgba.ravel())
            image.update()
            images[kind]=image
        art._missed(name,skin,low,images["color"])
        art._fill(images)
        return art._final(target,canvas,images)
    art._bake=bake


recipes={}


def capture(fn):
    import inspect
    signature=inspect.signature(fn)

    def material(*args,**kwargs):
        inputs=signature.bind(*args,**kwargs)
        inputs.apply_defaults()
        mat=fn(*args,**kwargs)
        recipes[mat]=fn.__name__,inputs.arguments
        return mat
    return material


for kind in ("paint","plastic","cloth","bare","glass","fur","flesh","tusk","hide","light","stone"):
    setattr(art,kind,capture(getattr(art,kind)))


def factory(mat,p,n,ao,edge):
    """Oxide, primer, old enamel, woven drill and skin. All distances in metres."""
    kind,props=recipes.get(mat,("bare",{"color":(.36,.35,.34)}))
    base=props.get("color",(.3,.3,.3))
    seed=props.get("seed",0)
    size=art.NOW["fine"]
    x,y,z=p.T
    deep=1-ao
    broad=noise(p,.26*size,seed)
    stain=noise(p,.071*size,seed+11)
    fine=noise(p,.007*size,seed+4)
    grain=noise(p,.0028*size,seed+7)
    value=.51+.31*broad+.23*stain+.19*fine+.16*grain
    color=value[:,None]*np.array(base)
    rough=props.get("rough",.51)+.19*(stain-.5)+.1*(fine-.5)
    gloss=np.zeros_like(x)
    glow=(0,0,0)
    height=(grain-.5)*.00025*size
    if kind in ("paint","bare"):
        lines=noise(p,np.array([.008,.11,.005])*size,seed+1)
        score=noise(p+np.column_stack((y*.36,z*.12,x*.38)),np.array([.0029,.04,.009])*size,seed+5)
        cut=((score-.77)*8).clip(0,1)*(stain>.58)
        height+=size*((fine-.5)*.00054-cut*.0009)
        if kind=="paint":
            # Progress through colour layers as the coating abrades. Upward
            # faces get foot traffic, low edges get hit by fragments.
            wear=props["wear"]
            grit=noise(p,.026*size,seed+3)
            loss=.43*grit+.21*fine+.2*stain+.16*lines+.25*edge+.19*wear+.19*cut
            loss+=.046*np.maximum(0,n[:,1])+.04*(y<.34)
            primer=((loss-.802)*45).clip(0,1)
            gloss=((loss-.858)*49).clip(0,1)
            color=mix(color,props["primer"],primer)
            color=mix(color,(lines*.48+.42)[:,None]*props["metal"],gloss)
            rough+=.18*primer-.31*gloss
            height-=.00085*size*primer
        else:
            gloss+=1
            color*=1+edge[:,None]*.31
            rough-=.14*edge
        run=noise(p,np.array([.024,.45,.019])*size,seed+9)
        dirt=props["dirt"]*(deep*.96+((run-.62)*1.4).clip(0,1)*stain)
        color=mix(color,(.061,.037,.018),dirt)
        rough+=.26*dirt
        gloss*=1-dirt
    if kind=="plastic":
        color*=1+edge[:,None]*.38
        height=(grain-.5)*props["grain"]*size
    if kind=="cloth":
        u=(x+.53*z+y*.63)*tau/.0039
        v=(y-.68*x+.7*z)*tau/.0035
        twill=.5+.24*np.sin(u+stain)+.26*np.sin(v+fine)
        color*=((.66+.47*twill)*(1-.28*deep))[:,None]
        height=.00055*twill+.00026*grain
    if kind=="flesh":
        for at,reach,tone,strength in props["marks"]:
            delta=p-at
            delta[:,0]=abs(x)-abs(at[0])
            dist=np.linalg.norm(delta/reach,axis=1)
            color=mix(color,tone,((1-dist+.14*(fine-.5))*2).clip(0,1)*strength)
        color=mix(color,(.165,.056,.029),((deep-.27)*.7).clip(0,1))
        rough=.49+.11*fine
        height=.00014*grain
    if kind=="glass":
        rough=.065+.08*stain
        gloss+=props["metal"]
        height*=0
    if kind=="light":
        glow=np.array(base)*props["strong"]
    return color,rough,gloss,height,glow
