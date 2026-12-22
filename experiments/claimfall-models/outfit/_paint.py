"""Metric CPU texture bake. Rasterise the das UVs, project each fitting onto its own
sculpt, sample openness, paint in world space and encode relief in tangent space."""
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


def project(low,source,tree,width,atlas,mats,reach):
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



def image_maps(key,sources,pad=None):
    width=art.SKIN
    target=bpy.data.materials.new(key)
    target.use_nodes=True
    canvas=target.node_tree.nodes.new("ShaderNodeTexImage")
    images={}
    for kind,data in sources.items():
        image=bpy.data.images.new(key+"-"+kind,width,width,alpha=False)
        image.colorspace_settings.name="sRGB" if kind in ("color","glow") else "Non-Color"
        rgba=np.ones((width*width,4),np.float32)
        # Byte-backed generated images store encoded values, including
        # when accessed via foreach_set. Data maps remain linear.
        values=(data[pad] if pad is not None else data).clip(0,1)
        if kind in ("color","glow"):
            values=np.where(values<=.0031308,12.92*values,1.055*values**(1/2.4)-.055)
        rgba[:,:3]=values
        if kind=="color" and pad is not None:
            rgba[pad<0,:3]=(1,0,1)
        image.pixels.foreach_set(rgba.ravel())
        image.update()
        images[kind]=image
    if pad is not None:
        art._fill(images)
    return art._final(target,canvas,images)


def bake(key,part,fine,tree):
    width=art.SKIN
    mats={m:i for i,m in enumerate(fine.data.materials)}
    atlas=np.zeros((width*width,11),np.float32)
    project(part,fine,tree,width,atlas,mats,.072)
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
            rgb,rough,metal,height,glow=shader(key,mat,pos,n,ao,(edge*3).clip(0,1))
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
    return image_maps(key,sources,pad)

def stamp(x,y,grain):
    """A custom two-cut '47' sprayed through a worn brass shift stencil."""
    def line(x0,y0,x1,y1):
        a,b = x1-x0,y1-y0
        t = np.clip(((x-x0)*a+(y-y0)*b)/(a*a+b*b),0,1)
        return np.hypot(x-x0-a*t,y-y0-b*t)
    d = np.minimum.reduce([line(.37,.96,.05,.39),line(.05,.35,.51,.35),line(.394,.02,.394,.57),
                           line(.7,.96,1.18,.96),line(1.16,.91,.84,.02)])
    return ((.081-d+.035*(grain-.55))*80).clip(0,1)*(abs(y-.69)>.021)


def shader(key,mat,p,n,ao,edge):
    """Use mechanical contact, not random coverage, to place damage.

    The livery is dielectric. At an exposed chip the material switches to
    metal, which the engine automatically exempts from the side colour.
    """
    x,y,z=p.T
    name=mat.name.split(".")[0]
    seed=sum(map(ord,key))
    broad=noise(p,.086,seed)
    streak=noise(p,[.007,.19,.012],seed+13)
    sand=noise(p,.0014,seed+22)
    speck=noise(p,.003,seed+2)
    patches=noise(p,.018,seed+14)
    color=np.asarray(mat["tint"])*(.804+.21*broad+.097*streak+.051*patches+.025*sand)[:,None]
    rough=mat["finish"]+.037*(speck-.45)+.112*(broad-.5)
    alloy=np.full_like(x,mat["alloy"])
    zero=np.zeros_like(x)
    hit=zero.copy()
    band=zero.copy()
    ink=zero.copy()
    chalk=zero.copy()
    # Narrow intersecting tracks where abrasive sand gets wiped off a visor.
    if name=="visor":
        t=np.hypot(x+.077,y-1.655)
        wipe=((np.sin(t*1506+speck*.49)+1)*.5)**30
        scratch=wipe*((streak-.55)*4).clip(0,1)*(y>1.80)
        grime=(.3*patches+.7*speck)*(1-ao)
        color=mix(color,(.43,.38,.28),grime+.38*scratch)
        return color,.054+.28*grime+.45*scratch,zero,-.000104*scratch,(0,0,0)
    if "toe" in key:
        hit=.41*(y<.152)+.41*(z<-.039)+.11*(n[:,1]>.33)
    if "tow" in key:
        # Polish from a cable bearing on the inside of the bow.
        seat=((.044-abs(x+.005))*51).clip(0,1)*(y<.898)
        hit=seat
    if "shin" in key:
        hit=np.exp(-((y-.519)/.078)**2)*.9+.15
        ink=stamp((.29-x)/.04,(y-.31)/.04,sand)*(x>0)*(z<-.082)
    if "thigh" in key:
        hit=.62*(abs(x)>.252)
        # The machined facing catches light under the shadow of the hands.
        color*=1.64
        rough+=.071
        chalk=stamp((-.141-x)/.054,(y-.761)/.054,sand)*(z<-.053)
    if "shoulder" in key:
        hit=.59*(abs(x)>.571)+.47*(y>1.742)+.12*(x>0)
        if not key.endswith("-1"):
            ink=stamp((.545-x)/.102,(y-1.502)/.102,sand)*(z<-.174)
    if "skid" in key:
        hit=.81*(z<-.08)+.21*(x>0)
        band=(x<0)&(z<-.088)&(name=="ochre")
    if "cuff" in key:
        hit=.32*(y<1.09)+.49*(z<-.119)
        band=(y>.961)&(y<1.007)&(x>0)
    if "bib" in key:
        hit=.85*np.exp(-((np.hypot(x-.133,y-1.45)-.105)/.026)**2)
    if "barrel" in key or "action" in key:
        hit=.45*(z<-.78)+.6*(y<.071)+.18*(x>0)
        if name in ("oil","petrol","enamel"):
            color*=1.43
            rough+=.056
        if "barrel" in key:
            band=(z<-.679)&(z>-.819)&(y<.09)
        elif name=="oil":
            # Scribed scale beside the magazine feed. The centre tick
            # is longer so the line is readable under a gloved thumb.
            tick=np.rint((z+.195)/.012)
            chalk=((abs(tick)<4)&(abs(z+.195-.012*tick)<.00165)&
                   (y>.046)&(y<.058+.008*(tick==0)))*(x>0)*(.5+.53*sand)
    if "pack" in key:
        band=(y<1.266)&(z>.269)
    if np.any(band):
        u=z if "barrel" in key or "skid" in key else x
        stripe=((u-.71*y+.12*z)*18%1<.46)
        color=mix(color,(.594,.275,.013),band*.98)
        color=mix(color,(.022,.025,.027),band*stripe*.96)
        alloy*=1-band*.99
    # The stencil on light livery is black oxide. Keep it legible in red.
    color=mix(color,(.014,.018,.021),ink)
    color=mix(color,(.687,.658,.565),chalk)
    alloy*=1-chalk
    rough+=.13*ink
    # A few long rock strikes and local rubs, specified in metres in
    # the bind pose. Direction and width follow the tool or contact.
    def strike(ax,ay,bx,by,w,u=x,v=y):
        dx,dy=bx-ax,by-ay
        t=(((u-ax)*dx+(v-ay)*dy)/(dx*dx+dy*dy)).clip(0,1)
        err=np.hypot(u-ax-dx*t,v-ay-dy*t)
        return np.clip(1-err/(w*(.54+.73*speck+.91*patches)),0,1)
    marks=np.zeros_like(x)
    if "tow" in key:
        marks=seat*(.7+.66*speck+.51*patches)*(.66+.44*n[:,1])
    if "shoulder" in key or "skid" in key:
        marks+=strike(.556,1.666,.604,1.583,.0055)*.86
        marks+=strike(.542,1.702,.615,1.581,.0023)
        marks+=strike(.561,1.673,.597,1.63,.0026)
        marks+=strike(-.568,1.518,-.493,1.646,.0045)
        marks+=strike(-.567,1.538,-.516,1.626,.0024)
        marks*=z<-.079
        hit+=.54*(y>1.775)
    if "toe" in key:
        marks+=strike(-.119,.131,-.171,.138,.003,z,y)
        marks+=strike(.3,.114,.344,.177,.0041,x,y)
        marks+=strike(.317,.118,.347,.156,.0017,x,y)
        marks+=strike(-.386,.156,-.296,.136,.0035,x,y)
        marks+=strike(-.376,.158,-.328,.15,.0018,x,y)
        marks*=z<.02
    if "thigh" in key:
        marks+=strike(.229,.76,.268,.822,.0038)
        marks+=strike(.223,.761,.247,.808,.0016)
        marks*=z<.025
    if "shin" in key:
        marks+=strike(.195,.552,.261,.471,.011,x,y)
        marks+=strike(.231,.564,.277,.501,.0028,x,y)
        marks+=strike(-.246,.453,-.181,.463,.0054)
        marks+=strike(-.253,.465,-.223,.471,.003)
        marks+=strike(-.249,.315,-.211,.26,.006)
        marks*=z<-.122
    if "cuff" in key:
        marks+=strike(.55,1.135,.482,1.025,.004)
        marks+=strike(-.497,1.084,-.524,1.066,.006)
    if "action" in key or "barrel" in key:
        marks+=strike(-.46,.149,-.234,.045,.002,z,y)
        marks+=strike(-.817,.223,-.741,.181,.006,z,y)
        marks+=strike(.045,.092,-.031,.059,.0031,z,y)*(x>0)
        marks+=strike(-.269,.172,-.308,.135,.0019,z,y)*(x<0)
    # Abrasion fronts break first at the contacted edge, then cross paint layers.
    # Abnormal curvature and the AO gradient around fasteners pick up a
    # chipped perimeter. Noise roughens the boundary of each impact only.
    lip=np.sqrt(edge)*(.25+hit*.84)
    lip+=np.clip((1-ao)*2.6-.66,0,.47)*(.35+hit)
    lip*=.2+patches*.47+speck*.61+.45*streak
    if "action" in key or "thigh" in key or "toe" in key:
        # Polished arrises at the feed, thigh straps and toe caps.
        rub=np.clip(edge*4+.46*hit-.55,0,1)*(.14+.65*patches+.17*speck)
        color=mix(color,(.47,.465,.421),rub)
        rough-=.13*rub
    steel_loss=np.maximum(lip,marks*(.51+.25*sand+.16*speck+.14*patches))
    primer=((steel_loss-.398)*34).clip(0,1)
    cut=((steel_loss-.421-.04*speck)*43).clip(0,1)
    new=((.53*broad+.25*speck+.22*streak-.41)*5).clip(0,1)
    if "toe" in key:
        new=np.maximum(new,.37+.52*speck)
    if "shin" in key and not key.endswith("-1"):
        new*=.33
    if np.any(band):
        cut*=1-band*.22
    if mat.get("side") or name=="ochre" or np.any(band):
        color=mix(color,(.255,.068,.03),primer)
        alloy=np.maximum(alloy,cut)
    bare=mix(np.tile((.132,.061,.026),(len(x),1)),(.55,.584,.603),new)
    color=mix(color,bare,cut)
    rough=mix(rough[:,None],(.63-.36*new)[:,None],cut).ravel()
    # Paint thickness 0.3 mm. The pressed fields are smooth. Brushed steel
    # carries a finer directional tool finish.
    brush=noise(p,[.001,.038,.002],seed+26)
    height=-.0003*cut-.000061*primer-.00032*marks+.000034*ink
    height+=(brush-.5)*.000083*alloy
    dust=((1-ao)**1.52)*(.62+.48*speck)
    dust+=((streak-.73)*1.9).clip(0,1)*.22*(1-n[:,1])*patches
    if "toe" in key or "shin" in key:
        dust+=np.clip((.35-y)*1.76,0,.56)*(.21+speck)
    if "pack" in key or "barrel" in key or "shoulder" in key:
        soot=((y-1.342)*4 if "pack" in key else (-z-.65)*3 if "barrel" in key
              else (y-1.61)*6*(z>0)).clip(0,1)
        color=mix(color,(.009,.008,.007),soot*(patches*.4+streak*.31+.12))
    color=mix(color,(.124,.09,.051),dust)
    if mat.get("side"):
        # Exposed steel and the oxide stencil both retain a metallic response.
        alloy=np.maximum(alloy,ink)
    else:
        alloy*=1-.67*dust
    return color,(rough+.24*dust).clip(.19,.95),alloy,height,(0,0,0)


def finish(key,rgb,roughness,metal,h):
    dy,dx=np.gradient(h)
    normal=unit(np.column_stack((-dx.ravel(),-dy.ravel(),np.ones(dx.size))))
    return image_maps(key,{"color":rgb.reshape(-1,3),
                           "stuff":np.column_stack((np.ones(dx.size),roughness.ravel(),
                                                    np.broadcast_to(metal,dx.shape).ravel())),
                           "slope":normal*.5+.5})


def face_map():
    """Paint the visible front projection at 4000 samples per metre."""
    w=art.SKIN
    v,u=np.mgrid[:w,:w].astype(np.float32)/w
    x,y=(u-.5)*.25,1.739+(v-.5)*.25
    rng=np.random.default_rng(47)
    pore=rng.random(x.shape,dtype=np.float32)
    loc=np.column_stack((x.ravel(),y.ravel(),pore.ravel()*.0003))
    flush=noise(loc,.008,71).reshape(x.shape)
    grain=noise(loc,.0018,4).reshape(x.shape)
    rgb=(.62+.3*flush+.24*grain+.18*pore)[:,:,None]*[.56,.298,.186]
    def oval(cx,cy,rx,ry):
        return np.exp(-((abs(x)-cx)/rx)**2-((y-cy)/ry)**2)
    def glaze(color,factor):
        nonlocal rgb
        t=factor.clip(0,1)[:,:,None]
        rgb=rgb*(1-t)+np.array(color)*t
    glaze([.48,.114,.078],.45*oval(.046,1.722,.022,.016)+.42*oval(0,1.716,.015,.012))
    glaze([.21,.095,.082],.72*oval(.034,1.747,.025,.012)+.43*oval(.026,1.76,.023,.011))
    beard=np.maximum(oval(.05,1.671,.029,.033),oval(0,1.659,.044,.021))
    beard=np.maximum(beard,oval(0,1.698,.023,.006))
    stubble=beard*(.42+.51*(pore>.78)+.23*grain)
    glaze([.065,.051,.045],stubble)
    glaze([.085,.044,.026],.34*oval(.052,1.769,.019,.026)*flush)
    glaze([.37,.093,.074],oval(.004,1.687,.021,.007))
    glaze([.069,.022,.013],.96*oval(0,1.687,.022,.0012))
    glaze([.11,.044,.027],.81*oval(.007,1.709,.003,.003))
    scar=oval(.047,1.743,.008,.029)*np.exp(-((x-.047+.47*(y-1.743))/.0016)**2)
    glaze([.62,.327,.26],.86*scar)
    # Coal in the crow's feet and just inside the edge of the pressure seal.
    glaze([.088,.06,.052],.42*oval(.065,1.732,.019,.076)*(.66+grain))
    glaze([.18,.068,.041],.42*oval(.021,1.695,.004,.01))
    glaze([.32,.19,.123],.26*oval(.035,1.734,.017,.003))
    glaze([.24,.128,.089],.64*oval(.03,1.759,.019,.005))
    crease=oval(.03,1.743,.018,.006)*np.exp(-((y-1.739-.017*((abs(x)-.032)/.031)**2)/.0011)**2)
    glaze([.123,.045,.024],.34*crease)
    glaze([.14,.04,.015],.46*oval(.013,1.686,.015,.0014))
    glaze([.088,.052,.036],.22*oval(.027,1.691,.003,.008))
    # Coal transfer off a glove and sweat tracks which have lifted it.
    grit=np.clip(.65*grain+.35*flush+.37*pore-.27,0,1)
    soot=(.87*oval(.055,1.743,.022,.034)+.68*oval(.024,1.785,.04,.012)+
          .5*oval(.052,1.685,.022,.026))*grit
    soot+=.67*np.exp(-((x+.038)/.024)**2-((y-1.717-.56*(x+.04))/.006)**2)*grit
    wet=oval(.004,1.72,.014,.024)*.8+oval(.026,1.777,.04,.025)*grain
    for q,top in [(-.047,1.756),(.043,1.75),(.058,1.727)]:
        wet+=np.exp(-((x-q-.0018*np.sin(y*180))/.0016)**2-((y-top+.024)/.024)**2)
    glaze([.032,.021,.017],soot*(1-wet*.72))
    glaze([.077,.043,.033],.26*beard)
    glaze([.1,.041,.031],.51*oval(.03,1.741,.02,.007))
    for i in range(3):
        fold=abs(y-(1.753+i*.003+(abs(x)-.044)*(.2*i-.46)))
        glaze([.122,.054,.036],np.exp(-(fold/.00072)**2)*oval(.05,1.753,.011,.011)*.45)
    roughness=(.51+.16*grain-.43*wet+.14*soot).clip(.18,.87)
    return finish("portrait",rgb,roughness,0,.136*pore+.17*stubble+.23*scar-.18*crease+.13*wet)


def tile(mat):
    """Common stock. A continuous field of fine detail at fastener scale."""
    name=mat.name.split(".")[0]
    w=art.SKIN
    v,u=np.mgrid[:w,:w].astype(np.float32)/w
    rng=np.random.default_rng(sum(map(ord,name)))
    grain=rng.random((w,w),dtype=np.float32)
    def cloud(size):
        tile=rng.random((size,size),dtype=np.float32)
        x,y=u*size,v*size
        i,j=x.astype(int),y.astype(int)
        t,s=x-i,y-j
        return ((tile[j,i]*(1-t)+tile[j,(i+1)%size]*t)*(1-s)+
                (tile[(j+1)%size,i]*(1-t)+tile[(j+1)%size,(i+1)%size]*t)*s)
    a,b,c=cloud(6),cloud(40),cloud(192)
    value=.625+.31*a+.18*b+.20*c+.095*grain
    h=.027*grain+.036*c+.051*b
    rough=mat["finish"]+.17*(b-.5)+.13*(grain-.5)+.17*(a-.5)
    if name=="weave":
        twill=np.sin(tau*(u*69+v*75))**4*np.sin(tau*(v*69-u*75))**4
        h+=.51*twill
        value*=.64+1.3*twill
    if name=="blacked":
        h+=.11*c+.093*grain
    if mat["alloy"]>.5:
        abrasion=np.sin(2*tau*(v*101+u*4+.19*c))**8
        h+=abrasion*.041
        value*=.88+.31*abrasion
    return finish("stock-"+name,value[:,:,None]*np.asarray(mat["tint"]),rough,mat["alloy"],h)

def unwrap_stock(obj,scale):
    mesh=obj.data
    # Blender joins UVs by name. Curves converted to meshes can have a
    # different default name and would put some of the stock on TEXCOORD_1.
    while mesh.uv_layers:
        mesh.uv_layers.remove(mesh.uv_layers[0])
    uv=mesh.uv_layers.new(name="UVMap")
    ids=read(mesh.loops,"vertex_index",1,np.int32).ravel()
    p=read(mesh.vertices,"co",3)[ids]
    if obj["skin"]=="face":
        xy=(p[:,:2]-(0,1.739))*4+.5
    else:
        axis=np.abs(read(mesh.polygons,"normal",3)).argmax(1)
        axis=np.repeat(axis,read(mesh.polygons,"loop_total",1,np.int32).ravel())
        xy=np.column_stack((np.where(axis==0,p[:,2],p[:,0]),
                            np.where(axis==1,p[:,2],p[:,1])))*scale
    uv.data.foreach_set("uv",xy.astype(np.float32).ravel())
    mesh.update()


def coat(name,parts,high):
    import time
    import os
    art.SKIN=int(os.getenv("MAP_SIZE","1024"))
    # Restrict the BVH to fittings that can shadow a plate. A closed head
    # inside its liner cannot occlude anything out on a pauldron.
    tree=sky_tree([part for part in parts if part["skin"] not in ("face","features")])
    stock={}
    # For constant colours the importer only reads keeps on a skin.
    # Share a single neutral normal map across the fixed optical, hair,
    # hardware and emissive materials. Preserve their glTF factors.
    neutral=bpy.data.images.new("flat-normal",4,4,alpha=False)
    neutral.colorspace_settings.name="Non-Color"
    neutral.pixels[:]=[.5,.5,1,1]*16
    neutral.update()
    neutral.pack()
    for part in parts:
        key=part["skin"]
        start=time.time()
        if key=="face":
            unwrap_stock(part,4)
            art._dress(part,art.keeps(face_map()))
        elif key.startswith("press-"):
            if not part.data.uv_layers:
                art._lay_out([part])
            else:
                outer_density(part.data,key)
            print("ART layout",key,round(time.time()-start,2),flush=True)
            mat=bake(key,part,high[key],tree)
            side=any(m.get("side") for m in part.data.materials)
            art._dress(part,mat if side else art.keeps(mat))
        else:
            unwrap_stock(part,3.25 if name.endswith("-rifle") else 2.21)
            for i,mat in enumerate(part.data.materials):
                kind=mat.name.split(".")[0]
                if kind in ("gasket","blacked","oil","ochre","petrol","enamel","weave"):
                    if kind not in stock:
                        stock[kind]=art.keeps(tile(mat))
                    part.data.materials[i]=stock[kind]
                elif not mat.get("keeps"):
                    art.keeps(mat)
                    tree_nodes=mat.node_tree.nodes
                    normal=tree_nodes.new("ShaderNodeNormalMap")
                    image=tree_nodes.new("ShaderNodeTexImage")
                    image.image=neutral
                    mat.node_tree.links.new(image.outputs[0],normal.inputs["Color"])
                    shader_node=next(node for node in tree_nodes if node.type=="BSDF_PRINCIPLED")
                    mat.node_tree.links.new(normal.outputs[0],shader_node.inputs["Normal"])
        assert len(part.data.uv_layers)==1, key
        part.data.uv_layers[0].name="UVMap"
        print("ART finish",key,round(time.time()-start,2),flush=True)


def outer_density(mesh,key):
    """Report the exposed panel alone, excluding its lining and returns.
    Compare with the importer, which averages every face in the skin."""
    points,ids,loops,_ = mesh_data(mesh)
    uv = read(mesh.uv_layers.active.data,"uv",2)[loops]
    t = uv[:,:,1].mean(axis=1)
    split = .62 if "shin" in key else .65 if "toe" in key else 1
    outer = np.where(t<split,t/split,(t-split)/max(1-split,.001))<.817
    a,b,c = points[ids[outer]].transpose(1,0,2)
    area = np.linalg.norm(np.cross(b-a,c-a),axis=1).sum()
    d,e,f = uv[outer].transpose(1,0,2)
    i,j = (e-d).T
    l,m = (f-d).T
    coverage = abs(i*m-j*l).sum()
    print("ART outer",key,round(art.SKIN*sqrt(coverage/area)),"px/m")
