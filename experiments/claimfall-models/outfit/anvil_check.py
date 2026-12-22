"""Sample cross-part triangle contacts in the archived master. Print the
bounds of each contact patch for distinguishing bearing seats from strikes."""
from _quarry import *
from _paint import read
from _foundry import MASTER
from itertools import combinations

with bpy.data.libraries.load(str(MASTER)) as (data,into):
    into.objects=data.objects

source={}
for obj in into.objects:
    if obj.type=="MESH":
        m=obj.data
        m.calc_loop_triangles()
        source[obj["bone"]]=(read(m.vertices,"co",3),read(m.loop_triangles,"vertices",3,np.int32))


def test(t):
    delta=changes(t,REST)
    geom={}
    for tag,(p,tri) in source.items():
        m=np.asarray(delta[tag])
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
        # Mechanical contacts within the same wheel truck repeat as a unit.
        if t and a.partition(".")[2][:2]==b.partition(".")[2][:2] and (a.split('.')[0] in ('drive','idler','link','pod','bogeyA','bogeyB')
                  and b.split('.')[0] in ('drive','idler','link','pod','bogeyA','bogeyB')):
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
            print("CONTACT",t,a,b,*hits[a,b])
    print("POSE",t,"contacts",len(hits),"low",min(v[0][1] for v in geom.values()),flush=True)

for t in [0,.25,.5,.75,1]:
    test(t)
art.MADE.append(("audit",0))


def silhouette(t):
    """Orthographic checks at a common scale. Only the reference contours
    of our meshes are drawn. Engine views are the material check."""
    from _paint import triangles
    from pathlib import Path
    width=384
    a,b=radians(44),radians(39)
    right=(-cos(a),0,-sin(a))
    up=(-sin(b)*sin(a),cos(b),sin(b)*cos(a))
    project=np.asarray([right,up],np.float32)
    flat=np.ones(width*width,dtype=np.float32)
    for key,delta in changes(t,REST).items():
        if key not in source:
            continue
        p,tri=source[key]
        xform=np.asarray(delta)
        projected=p @ (project @ xform[:3,:3]).T
        projected+=project @ (xform[:3,3]-(0,2.,-.7))
        xy=projected*25+width*.5
        for pixel,_,_ in triangles(xy[tri],width):
            flat[pixel]=0
    out=bpy.data.images.new("outline",width,width,alpha=False)
    rgba=np.ones((width*width,4),np.float32)
    rgba[:,:3]=flat[:,None]
    out.pixels.foreach_set(rgba.ravel())
    out.update()
    dest=Path(art.OUT)
    dest.mkdir(parents=True,exist_ok=True)
    out.filepath_raw=str(dest/("outline-planted.png" if t else "outline-drive.png"))
    out.file_format="PNG"
    out.save()


if os.getenv("OUTLINES"):
    for t in (0,1):
        silhouette(t)


def clear_view():
    """Find a 0.5 m camera in the slot between the frame and truck.
    Count the first visible part along a grid of rays across the sensor."""
    import collections
    moves=changes(1,REST)
    groups={"crank":[],"caps":[],"ram":[],"other":[]}
    for key,(p,tri) in source.items():
        m=np.asarray(moves[key])
        world=p @ m[:3,:3].T+m[:3,3]
        close=(abs(world-(1.23,.895,-1.56))<1.58).all(axis=1)
        if close.any():
            label={"arm.rf":"crank","slide.rf":"caps","push.rf1":"ram","push.rf0":"ram"}.get(key,"other")
            groups[label].append((world,tri[close[tri].any(axis=1)]))
    trees={}
    for key,parts in groups.items():
        points,faces=[],[]
        for world,tri in parts:
            faces.extend((tri+len(points)).tolist())
            points.extend(world.tolist())
        trees[key]=BVHTree.FromPolygons(points,faces,all_triangles=True)
    candidates=[]
    for aim in [(1.06,.925,-1.35),(1.192,.86,-1.57),(1.403,.916,-1.961)]:
        for yaw in range(-165,181,15):
            for pitch in (-32,-15,6,19,32,44,56,69):
                x,y=radians(yaw),radians(pitch)
                away=V((sin(x)*cos(y),sin(y),-cos(x)*cos(y)))
                across=V((-cos(x),0,-sin(x)))
                eye=V(aim)+.5*away
                up=away.cross(across)
                if any(tree.find_nearest(eye,.061)[0] is not None for tree in trees.values()):
                    continue
                counts=collections.Counter()
                for i in range(-5,6):
                    for j in range(-4,5):
                        ray=-away+across*i*.117+up*j*.111
                        distance,hit=min((tree.ray_cast(eye,ray,.92)[3] or 100,key)
                                         for key,tree in trees.items())
                        if distance<.17:
                            counts["clip"]+=1
                        elif distance<.92:
                            counts[hit]+=1
                score=sum(min(counts[tag],30) for tag in ("crank","caps","ram"))
                score+=min(counts["crank"],37)-3*counts["clip"]
                candidates.append((score,yaw,pitch,aim,counts))
    for entry in sorted(candidates,reverse=True)[:8]:
        print("VIEW",entry)


if os.getenv("CAMERA"):
    clear_view()
