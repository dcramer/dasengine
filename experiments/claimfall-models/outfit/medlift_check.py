"""Check hard part sweeps and make a bottom projection of the master."""
from _medlift_shop import MASTER
from _airframe import *
from _paint import read,triangles

def assembly():
    if os.getenv("CONTROL"):
        import runpy
        art._export=lambda *args: art.MADE.append(("audit",0))
        runpy.run_path(str(Path(__file__).with_name("medlift.py")))
        return art._all()
    with bpy.data.libraries.load(str(MASTER)) as (data,into):
        into.objects=data.objects
    return into.objects
source={}
for obj in assembly():
    if obj.type!="MESH":
        continue
    m=obj.data
    m.calc_loop_triangles()
    source[obj.name]=(obj["skin"],obj["bone"],read(m.vertices,"co",3),read(m.loop_triangles,"vertices",3,np.int32),
                      np.array([mat.get("side",0) for mat in m.materials])[read(m.loop_triangles,"material_index",1,np.int32).ravel()])


def project(name,az,el):
    width=512
    az,el=radians(az),radians(el)
    x=(-cos(az),0,-sin(az))
    y=(-sin(el)*sin(az),cos(el),sin(el)*cos(az))
    plane=np.asarray((x,y,np.cross(x,y)))
    depth=np.full((2,width*width),-np.inf)
    for _,_,p,idx,mask in source.values():
        xy=(p-(0,2.72,0)) @ plane.T
        for pixel,i,b in triangles((xy[:,:2]*26+width*.5)[idx],width):
            z=np.einsum("ij,ij->i",xy[idx[i],2],b)
            np.maximum.at(depth,(mask[i],pixel),z)
    visible=np.isfinite(depth.max(0))
    print("SIDE",name,(depth[1]>depth[0]).sum()/visible.sum())
    out=bpy.data.images.new(name,width,width,alpha=False)
    rgba=np.ones((width*width,4),np.float32)
    rgba[visible,:3]=0
    out.pixels.foreach_set(rgba.ravel())
    out.update()
    out.filepath_raw=str(Path(art.OUT)/(name+".png"))
    out.file_format="PNG"
    out.save()


def sweep():
    # Seats and contacts within the same moving assembly are excluded.
    test=[]
    for a,(skin,bone,p,tri,_) in source.items():
        if bone.startswith(("strut","fan","shoe","ramp")):
            for b,(key,fixed,q,faces,_) in source.items():
                if fixed=="base" and key not in ("mount","lightshaft"):
                    test.append((a,b))
    fixed={}
    records={}
    for clip in ("flight","open","lift"):
        for i in range(9):
            moves=motion(clip,i/8)
            dynamic={}
            def data(tag):
                key,bone,p,tri,_=source[tag]
                cache=fixed if bone=="base" else dynamic
                if tag not in cache:
                    m=np.asarray(moves[bone])
                    pos=p@m[:3,:3].T+m[:3,3]
                    cache[tag]=[pos.min(0),pos.max(0),pos,tri,None]
                return cache[tag]
            def tree(d):
                if d[4] is None:
                    d[4]=BVHTree.FromPolygons(d[2].tolist(),d[3].tolist(),all_triangles=True)
                return d[4]
            for a,b in test:
                if not source[a][1].startswith({"flight":"fan","open":"ramp","lift":("strut","shoe")}[clip]):
                    continue
                A,C=data(a),data(b)
                if (A[0]>C[1]).any() or (C[0]>A[1]).any():
                    continue
                pairs=tree(A).overlap(tree(C))
                if pairs:
                    u=A[2][A[3][[j for j,_ in pairs]]]
                    v=C[2][C[3][[j for _,j in pairs]]]
                    low=np.maximum(u.min(1),v.min(1)).min(0)
                    high=np.minimum(u.max(1),v.max(1)).max(0)
                    records.setdefault((a,b),[]).append((i,len(pairs),low,high))
    for key in ("ramp","shoe.lf","shoe.la"):
        parts=[p for _,bone,p,_,_ in source.values() if bone==key]
        pts=np.vstack(parts)
        for i in (0,.5,1):
            move=motion("open" if key=="ramp" else "lift",i)[key]
            y=pts@np.asarray(move)[1,:3]+move.translation.y
            print("FLOOR",key,i,y.min(),pts[y.argmin()])
    for tags,entries in records.items():
        i,n,low,high=max(entries,key=lambda row:row[1])
        print("CONTACT",tags,len(entries),"poses, peak",i,n,low.round(3),high.round(3))


def riders():
    """Move the entire Breaker control mesh into each cradle. The game
    does not supply a seated action, so keep the fitting pose explicit."""
    import _breaker_rig as r
    from _breaker_shop import MASTER as SUIT
    with bpy.data.libraries.load(str(SUIT)) as (data,into):
        into.objects=data.objects
    q={k:T((0,-.165,-.124)) for k in r.REST}
    for s,k in r.SIDES_BY_NAME:
        r.leg(q,k,T((-s*.038,.055,-.49)))
        q["fore"+k]=q["hand"+k]=q["hips"]@about(r.origin("fore"+k),turn(8,"X"))
    pts=[]
    faces=[]
    count=0
    for obj in into.objects:
        if obj.type!="MESH":
            continue
        m=obj.data
        m.calc_loop_triangles()
        p=read(m.vertices,"co",3)
        xform=np.asarray(q[obj["bone"]])
        pts.append(p@xform[:3,:3].T+xform[:3,3])
        faces.append(count+read(m.loop_triangles,"vertices",3,np.int32))
        count+=len(p)
    p,tri=np.vstack(pts),np.vstack(faces)
    print("SEATED envelope",p.min(0),p.max(0),"pitch margin",ROWS[1]-ROWS[0]-np.ptp(p[:,0]))
    for z in np.arange(-.52,.5,.08):
        band=p[(abs(p[:,0])<.53)&(abs(p[:,2]-z)<.04)]
        if len(band):
            print("PAN",round(z,3),round(float(band[:,1].min()),3))
    tree=BVHTree.FromPolygons(p.tolist(),tri.tolist(),all_triangles=True)
    for s,k in SIDES_NAMED:
        for i,z in enumerate(ROWS):
            xf=np.asarray((T((s*1.853,DECK,z))@turn(s*90,"Y")).inverted())
            for label,(skin,bone,a,ids,mask) in source.items():
                if bone!="base" and bone!="ramp":
                    continue
                v=a@xf[:3,:3].T+xf[:3,3]
                if (v.max(0)<p.min(0)).any() or (v.min(0)>p.max(0)).any():
                    continue
                other=BVHTree.FromPolygons(v.tolist(),ids.tolist(),all_triangles=True)
                pairs=tree.overlap(other)
                if pairs:
                    mesh=p[tri[[j for j,_ in pairs]]]
                    print("RIDER",k,i,label,len(pairs),mesh.min((0,1)).round(2),mesh.max((0,1)).round(2))


project("below-black",0,-90)
project("upper-black",32,44)
sweep()
if os.getenv("RIDERS"):
    riders()
art.MADE.append(("audit",0))
