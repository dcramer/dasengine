"""Outfit field shop. All placements are in the repairer's local frame, in metres.

Work the original shells and their liners together. Finish the damaged surfaces
before mounting patches. Exposed undercoats use fixed stock even on a team panel.
"""
import bmesh
import numpy as np
from mathutils.bvhtree import BVHTree
from _metal import *
from _paint import read

oxide=enamel("leadground","744e34",.68,.21)
under=enamel("zincground","89806c",.66,.32)
rubbed=enamel("groundsteel","a8a596",.57,.68)
scuff=enamel("wornmetal","726d63",.59,.72)
hemp=enamel("hemp","b49360",.79)
canvas=enamel("waxedduck","635342",.81)


def form(obj,frame,fn):
    """Apply a press or reshape a complete assembly including its fastenings."""
    m=obj.data
    transform=np.asarray(frame.inverted() @ obj.matrix_world)
    p=read(m.vertices,"co",3)@transform[:3,:3].T+transform[:3,3]
    fn(p)
    q=(p-transform[:3,3])@np.linalg.inv(transform[:3,:3]).T
    m.vertices.foreach_set("co",q.astype("f").ravel())
    m.update()


def beat(p,at,radii,travel,return_depth=.32):
    """The back of the hammer leaves a raised lip around the compressed centre."""
    r2=(((p-at)/radii)**2).sum(1)
    dent=np.exp(-2.9*r2)-return_depth*np.exp(-7*(r2-.73)**2)
    p+=dent[:,None]*travel


def grind(obj,at,normal,stock=rubbed):
    """Saw off the damaged corner. Cap the severed walls and ease the new edges."""
    m=obj.data
    bm=bmesh.new()
    bm.from_mesh(m)
    cut=bmesh.ops.bisect_plane(bm,geom=bm.verts[:]+bm.edges[:]+bm.faces[:],
              plane_co=at,plane_no=normal,clear_outer=True,dist=.000001)
    edges=[e for e in cut["geom_cut"] if isinstance(e,bmesh.types.BMEdge) and e.is_boundary]
    if edges:
        caps=bmesh.ops.holes_fill(bm,edges=edges)["faces"]
        m.materials.append(stock)
        for f in caps:
            f.material_index=len(m.materials)-1
        bmesh.ops.triangulate(bm,faces=caps)
        bm.normal_update()
        bmesh.ops.bevel(bm,geom=[e for e in edges if e.is_valid and e.is_manifold],
                        offset=.0018,segments=3,clamp_overlap=True,material=len(m.materials)-1)
        bm.to_mesh(m)
        m.update()
    bm.free()


def punch(sheets,spots):
    """Bore all layers before assembly. Each spot is (centre, radius, oval ratio).
    Bores run along Z in shop space. The jig is discarded after the cut."""
    def jig(bm):
        for (x,y,z),r,aspect in spots:
            bmesh.ops.create_cone(bm,cap_ends=True,segments=32,radius1=r,radius2=r,
                depth=.109,matrix=Matrix.Translation((x,y,z)) @ Matrix.Diagonal((1,aspect,1,1)))
    tool=art._new(art._mesh(jig),mid,None,"drill jig")
    try:
        for o in sheets:
            cut=o.modifiers.new("through bore","BOOLEAN")
            cut.operation="DIFFERENCE"
            cut.solver="EXACT"
            cut.object=tool
            art._settle(o)
            if not len(o.data.vertices):
                raise ValueError("Cut removed whole sheet. Check bore depths and sheet winding.")
    finally:
        bpy.data.objects.remove(tool,do_unlink=True)


def projection(obj,frame=Matrix.Identity(4),start=-1):
    """Front of a curved pressing, viewed along the local positive Z axis."""
    q=frame.inverted() @ obj.matrix_world
    tree=BVHTree.FromPolygons([q @ v.co for v in obj.data.vertices],
                              [tuple(f.vertices) for f in obj.data.polygons])
    def point(x,y,h=0):
        p,n,_,_=tree.ray_cast((x,y,start),(0,0,1))
        if p is not None and abs(n.z)>.265:
            return p+V((0,0,-h/abs(n.z)))
    return point


def strip(name,point,stations,mat,depth=.00065,across=3):
    """Lay a ribbon against a measured surface. Terminate at a discontinuity."""
    def make(bm):
        prev=None
        for a,b,h in stations:
            xy=[V(a).lerp(V(b),i/across) for i in range(across+1)]
            row=[point(*uv,h) for uv in xy]
            if any(p is None for p in row) or any((V(p)-V(q)).length>.021 for p,q in zip(row,row[1:])):
                prev=None
                continue
            row=[bm.verts.new(p) for p in row]
            if prev and max((p.co-q.co).length for p,q in zip(row,prev))<.022:
                for i in range(across):
                    bm.faces.new((prev[i],prev[i+1],row[i+1],row[i]))
            prev=row
        bmesh.ops.delete(bm,geom=[v for v in bm.verts if not v.link_faces],context="VERTS")
    mesh=art._mesh(make)
    if not mesh.polygons:
        bpy.data.meshes.remove(mesh)
        return
    obj=art._new(mesh,mat,None,name)
    if depth:
        wall=obj.modifiers.new("edge","SOLIDIFY")
        wall.thickness=depth
        wall.offset=0
    return obj


def rub(point,a,b,r,phase=0,coats=(oxide,under,scuff,rubbed),bow=.06):
    """Directional delamination. Outline the contact, then break through in its
    centre. Nested, low-pass profiles keep the primer attached to the steel."""
    d=V(b)-V(a)
    length=d.length
    normal=V((-d.y,d.x)).normalized()
    steps=max(11,int(length/.00153))
    layers=[[] for m in coats]
    for j in range(steps+1):
        t=j/steps
        s=t*length*111+phase
        axis=V(a)+d*t+normal*(bow*length*sin(pi*t)+r*(.083*sin(s)+.044*cos(1.79*s)))
        shape=.009+sin(t*pi)**.54
        left=shape*r*(.82+.23*cos(.67*s)+.145*sin(1.57*s)+.051*cos(4*s)+.026*sin(9*s))
        right=shape*r*(.76+.19*sin(.49*s)+.21*cos(1.31*s)+.049*sin(4.2*s)+.033*cos(8*s))
        for k,layer in enumerate(layers):
            # The previous coat survives on one side of the chip. The
            # skid polished only a few high points in the direction of travel.
            f=k/max(1,len(layers)-1)
            l=1-.057*k-.21*f*(.5+.5*sin(s*1.04))
            w=1-.042*k-.13*f*(.5+.5*cos(s*1.86))
            if k==len(layers)-1 and k>1:
                l*=.18+.13*cos(s*.44)
                w*=.48+.29*cos(s*.62)
            layer.append((axis-normal*left*l,axis+normal*right*w,.00051+.00029*k))
    for path,m in zip(layers,coats):
        strip("contact",point,path,m,.00029,max(1,int(r/.004)))


def twist(path,r,lay,mat=hemp,cores=3):
    """Laid cable or parcel twine on an arbitrary path. Parallel transport
    prevents a visible reversal of the strands at the next change of direction."""
    lines=[[] for i in range(cores)]
    side=None
    phase=0
    for a,b in zip(path,path[1:]):
        delta=V(b)-V(a)
        n=max(2,int(delta.length*12/lay))
        d=delta.normalized()
        if side is None:
            side=d.orthogonal()
        side=(side-d*d.dot(side)).normalized()
        across=d.cross(side)
        for j in range(n+1):
            if j==0 and lines[0]:
                continue
            for k,line in enumerate(lines):
                w=phase+tau*(j/n*delta.length/lay+k/cores)
                line.append(V(a)+delta*(j/n)+.46*r*(side*cos(w)+across*sin(w)))
        phase+=tau*delta.length/lay
    for line in lines:
        hose(line,.563*r,8,stuff=mat,smooth=1)


def darn(point,width,height,pitch=.014):
    """Patch and lockstitch in the tangent coordinates of a bellows."""
    def patch(x,y,h):
        return point(x,y,h+.0013*cos(y*285+x*21)+.001*sin(162*x+22*y))
    w,b=width/2,height/2
    stations=[]
    for j in range(31):
        y=b*(j/15-1)
        dx=w-.004*sin(159*y)-max(0,abs(y)-b+.011)*.86
        stations.append(((-dx,y),(dx,y),.0024))
    strip("canvas doubler",patch,stations,canvas,.0043,20)
    for s in SIDES:
        for a,c in [((-w+.011,s*(b-.008)),(w-.011,s*(b-.008))),
                     ((s*(w-.009),-b+.011),(s*(w-.009),b-.011))]:
            d=V(c)-V(a)
            n=max(1,int(d.length/pitch))
            cross=V((-d.y,d.x)).normalized()*.004
            for j in range(n):
                p=V(a)+d*((j+.4)/n)
                hose([patch(*(p+cross*i+d*(i*.25/n)),.0065-.0057*i*i)
                      for i in (-1,0,1)],.00145,8,stuff=hemp,smooth=3)


def fray(r,y,depth,at,extent):
    """A folded textile cuff. Leave loose warp only along the torn sector."""
    def edge(a):
        distress=max(0,1-abs(a-at)/extent)
        return y+depth+.0015*sin(19*a)+distress*(.009*sin(27*a)-.004*cos(44*a))
    def point(a,t,h):
        radius=r+h+.002*cos(16*a+2*t)
        return (radius*sin(a),y+(edge(a)-y)*t,-radius*cos(a))
    strip("hem",point,[((a,0),(a,1),0) for a in np.linspace(0,tau,161)],canvas,.003,5)
    for i in range(28):
        a=at+extent*(i/14-1)
        length=.008+.017*(.5+.5*sin(i*1.72))
        p=V(point(a,.98,.0008))
        hose([p,p+V((.002*sin(i),length*.43,-.003)),
              p+V((.005*cos(4*i),length,-.004+.003*cos(i)))],
             .00064+.00033*(1+sin(i)),8,stuff=hemp if i%3 else canvas,smooth=3)


def daylight(obj,frame,base,span,material):
    """Register the paint height on a curved body after reduction. Columns
    wrap once around the part. Each asset supplies its own sheltered datum."""
    m=obj.data
    keys=np.array([mat.name.split(".")[0] for mat in m.materials])
    if material not in keys:
        return
    idx=read(m.loops,"vertex_index",1,np.int32).ravel()
    p=read(m.vertices,"co",3)[idx]
    transform=np.asarray(frame.inverted())
    x,y,z=(p@transform[:3,:3].T+transform[:3,3]).T
    u=np.arctan2(x,-z)/tau+.5
    if material=="hammered":
        # Blend in a slant projection on the deep cylindrical window bosses.
        # Longitude alone projects a radial line through their entire depth.
        y=y+.36*np.maximum(0,np.hypot(x,z)-.308)
    start=read(m.polygons,"loop_start",1,np.int32).ravel()
    count=read(m.polygons,"loop_total",1,np.int32).ravel()
    ix=np.repeat(keys[read(m.polygons,"material_index",1,np.int32).ravel()]==material,count)
    jump=np.repeat(np.maximum.reduceat(u,start)-np.minimum.reduceat(u,start)>.5,count)
    u[jump&(u<.5)]+=1
    uv=m.uv_layers.active.data
    a=read(uv,"uv",2)
    a[ix]=np.column_stack((u,(y-base)/span))[ix]
    uv.foreach_set("uv",a.ravel())


def weathered(mat,bell=None):
    """Old paint shaded below a lip or verdigris at the riveted seams."""
    from _paint import finish
    w=art.SKIN
    y,x=np.mgrid[:w,:w].astype("f")/w
    grit=np.random.default_rng(174).random(x.shape,dtype="f")-.5
    def stripe(n,m):
        return np.sin(tau*(x*n+y*m))
    fleck=stripe(91,43)*stripe(132,-99)+.4*stripe(37,-61)+grit
    mod=.005*stripe(13,3)+.003*stripe(41,13)+.002*fleck
    h=.035*fleck+.03*grit
    if bell is not None:
        # Seam heights and the three window radii use the original bell's
        # fitting coordinates. Water carries oxide down from each rivet row.
        base,span,seams,windows=bell
        v=y*span+base
        a=tau*(x-.5)
        patina=0
        for edge in seams:
            delta=v-edge+mod
            patina+=np.exp(-abs(delta)*44)*(1+.6*np.maximum(0,np.cos(32*a)))
        for centre,r in windows:
            dist=np.hypot(.315*(a-centre),v-.022)-r
            patina+=np.exp(-abs(dist+mod)*51)
        oxide=np.clip(patina*(.731+.17*fleck+.19*stripe(19,4))-.093,0,.86)
        rgb=(1-oxide[:,:,None])*[.342,.115,.047]+oxide[:,:,None]*[.044,.204,.17]
        return finish("aged copper",rgb,.608+.026*fleck+.226*oxide,.75-.47*oxide,h+.22*oxide)
    fade=np.clip((y+.54*mod-.37)*1.97,0,1)
    brush=stripe(8,183)*stripe(19,251)
    # Broken border of an older, darker coat. Top chalks in the sun.
    overlap=np.clip(126*(.45-y+.04*stripe(6,1)+.017*stripe(13,3)+mod),0,1)
    scumble=.023*stripe(12,26)*stripe(24,-21)+.021*stripe(62,81)
    value=.532+.406*fade-.144*overlap+.028*fleck+.068*brush*overlap+scumble
    rgb=value[:,:,None]*[1,.978,.927]
    return finish("recoat",rgb,.524+.139*fade-.073*overlap+.024*grit,0,h+.072*brush*overlap)
