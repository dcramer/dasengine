"""Check clearance around the walking knees and the drills. Also draw a
black silhouette from the same assembly without evaluating the relief."""
from _breaker_shop import MASTER
from _breaker_rig import *
from _paint import read, BVHTree
import os

from itertools import combinations

def geometry():
    if os.getenv("CONTROL"):
        from pathlib import Path
        import runpy
        art._export=lambda *args: art.MADE.append(("audit",0))
        runpy.run_path(str(Path(__file__).with_name("breaker.py")))
        return art._all()
    with bpy.data.libraries.load(str(MASTER)) as (data,into):
        into.objects=data.objects
    return into.objects


source={}
colours={}
for obj in geometry():
    if obj.type=="MESH":
        m=obj.data
        m.calc_loop_triangles()
        label=obj["skin"]+" "+obj["bone"]
        source[label]=(read(m.vertices,"co",3),read(m.loop_triangles,"vertices",3,np.int32))
        colours[label]=np.array([1 if mat.get("side") else 2 if mat.name.startswith("ochre")
                                 else 3 if mat.name.startswith(("bulb","running")) else 0
                                 for mat in m.materials])[read(m.loop_triangles,"material_index",1,np.int32).ravel()]


def test(clip,t):
    delta=motion(clip,t)
    geom={}
    for tag,(p,tri) in source.items():
        m=np.asarray(delta[tag.split()[-1]])
        world=p @ m[:3,:3].T+m[:3,3]
        geom[tag]=[world.min(0),world.max(0),world,tri,None]
    def tree(g):
        if g[4] is None:
            g[4]=BVHTree.FromPolygons(g[2].tolist(),g[3].tolist(),all_triangles=True)
        return g[4]
    hits={}
    for a,b in combinations(sorted(geom),2):
        A,B=geom[a],geom[b]
        if (A[0]>B[1]).any() or (B[0]>A[1]).any():
            continue

        u,v=a.split()[-1],b.split()[-1]
        if u==v:
            continue
        if {u.split(".")[0],v.split(".")[0]}=={"foot","shin"} and u[-1]==v[-1]:
            continue
        # Omit the intentional seats for neighbouring joints.
        if (REST[u][0]==v or REST[v][0]==u) and not u.startswith('hand') and not v.startswith('hand'):
            continue
        if os.getenv('DRILLS') and not any(k.startswith(('hand','fore','arm')) for k in (u,v)):
            continue
        pairs=tree(A).overlap(tree(B))
        if pairs:
            # Intersection of both triangle bounding boxes. A large
            # triangle's centroid can lie well outside the mating surface.
            first=A[2][A[3][[i for i,j in pairs]]]
            second=B[2][B[3][[j for i,j in pairs]]]
            low=np.maximum(first.min(1),second.min(1)).min(0)
            high=np.minimum(first.max(1),second.max(1)).max(0)
            hits[a,b]=[len(pairs),list(np.round(low*1000).astype(int).tolist()),list(np.round(high*1000).astype(int).tolist())]
            print("CONTACT",clip,t,a,b,*hits[a,b])
            if "hammer" in a+b:
                fore=u if u.startswith("fore") else v
                m=np.asarray((delta[fore] @ REST[fore][1]).inverted())
                hits_local=second if b.startswith("hammer") else first
                loc=hits_local.reshape(-1,3)@m[:3,:3].T+m[:3,3]
                print("HAMMER",fore,(loc.min(0)*1000).round(),(loc.max(0)*1000).round())
    print("POSE",t,"contacts",len(hits),"low",min(v[0][1] for v in geom.values()),flush=True)


if os.getenv("RUN_ONLY"):
    for i in range(16):
        test("run",i/16)
elif os.getenv("CONTACT"):
    for i in range(0,48,int(os.getenv('STEP','6'))):
        test("walk",i/48)
    for i in (0,5,9,13,15,18,19,20,21,23,30,38):
        test("shot",i/45)
art.MADE.append(("audit",0))


def silhouette():
    """Measure base finishes in a three-quarter orthographic view.
    This omits wear and hazard paint added by the texture program."""
    from _paint import triangles
    from pathlib import Path
    width=384
    a,b=radians(32),radians(16)
    right=(-cos(a),0,-sin(a))
    up=(-sin(b)*sin(a),cos(b),sin(b)*cos(a))
    project=np.asarray([right,up],np.float32)
    depth=np.full((4,width*width),-np.inf)
    axis=np.cross(project[0],project[1])
    for tag,(p,tri) in source.items():
        xy=(p-(0,1.16,0))@project.T*134+width*.5
        z=p@axis
        for pixel,ids,weights in triangles(xy[tri],width):
            d=np.einsum('ij,ij->i',z[tri[ids]],weights)
            np.maximum.at(depth,(colours[tag][ids],pixel),d)
    flat=np.isneginf(depth.max(0))
    visible=depth[:,~flat].argmax(0)
    print("Projected areas, % for stock, side, ochre and light",
          np.round(np.bincount(visible,minlength=4)*100/len(visible),2))
    out=bpy.data.images.new("outline",width,width,alpha=False)
    rgba=np.ones((width*width,4),np.float32)
    rgba[:,:3]=flat[:,None]
    out.pixels.foreach_set(rgba.ravel())
    out.update()
    dest=Path(art.OUT)
    dest.mkdir(parents=True,exist_ok=True)
    out.filepath_raw=str(dest/"silhouette.png")
    out.file_format="PNG"
    out.save()


silhouette()
