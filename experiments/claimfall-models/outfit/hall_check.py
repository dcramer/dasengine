"""Moving contact patches and visibility of the control assembly."""
from _hall import *
from _paint import read,triangles
from mathutils.bvhtree import BVHTree
import numpy as np
import os


def controls():
    if os.getenv("CONTROL") or os.getenv("WALK"):
        art._export=lambda *_:art.MADE.append(("audit",0))
        build(simple=bool(os.getenv("WALK")))
        return art._all()
    with bpy.data.libraries.load(str(MASTER)) as (data,into):
        into.objects=data.objects
    return into.objects


class Piece:
    def __init__(self,obj):
        self.bone=obj["bone"]
        self.name=obj.name
        m=obj.data
        m.calc_loop_triangles()
        self.p=read(m.vertices,"co",3)
        self.idx=read(m.loop_triangles,"vertices",3,np.int32)
        self.mask=np.asarray([mat.get("side",0) for mat in m.materials])[read(m.loop_triangles,"material_index",1,np.int32).ravel()]
        self.position(Matrix.Identity(4))

    def position(self,matrix):
        m=np.asarray(matrix)
        self.q=self.p@m[:3,:3].T+m[:3,3]
        self.lo=self.q.min(0)
        self.hi=self.q.max(0)
        self._tree=None

    def tree(self):
        if self._tree is None:
            self._tree=BVHTree.FromPolygons(self.q.tolist(),self.idx.tolist(),all_triangles=True)
        return self._tree


parts=[Piece(obj) for obj in controls() if obj.type=="MESH"]
print("BOUNDS",np.min([p.lo for p in parts],axis=0),np.max([p.hi for p in parts],axis=0))


def project(name,az,el):
    w=600
    az,el=radians(az),radians(el)
    x=(-cos(az),0,-sin(az))
    y=(-sin(el)*sin(az),cos(el),sin(el)*cos(az))
    plane=np.asarray((x,y,np.cross(x,y)))
    depth=np.full((2,w*w),-np.inf)
    for obj in parts:
        xy=(obj.p-(0,6,0))@plane.T
        for pixel,i,b in triangles((xy[:,:2]*18+w*.5)[obj.idx],w):
            z=np.einsum("ij,ij->i",xy[obj.idx[i],2],b)
            np.maximum.at(depth,(obj.mask[i],pixel),z)
    visible=np.isfinite(depth.max(0))
    print("SIDE",name,(depth[1]>depth[0]).sum()/visible.sum())
    out=bpy.data.images.new(name,w,w,alpha=False)
    rgba=np.ones((w*w,4),np.float32)
    rgba[visible,:3]=0
    out.pixels.foreach_set(rgba.ravel())
    out.update()
    out.filepath_raw=str(Path(art.OUT)/(name+".png"))
    out.file_format="PNG"
    out.save()


def sweep():
    for clip,tags in [("open",("gate",)),("launch",("leg","pad","shutter","bridge")),
                      ("press",("die",)),("pass",("spinner",))]:
        hits={}
        moving=[p for p in parts if p.bone.startswith(tags)]
        for i in range(13):
            q=motion(clip,i/12)
            for a in moving:
                a.position(q[a.bone])
            for a in moving:
                for b in parts:
                    if a.bone==b.bone or (b in moving and b.name<a.name):continue
                    if np.any(a.lo>b.hi) or np.any(a.hi<b.lo):continue
                    pairs=a.tree().overlap(b.tree())
                    if not pairs:continue
                    v=a.q[a.idx[[j for j,_ in pairs]]]
                    u=b.q[b.idx[[j for _,j in pairs]]]
                    low=np.maximum(v.min(1),u.min(1)).min(0)
                    high=np.minimum(v.max(1),u.max(1)).max(0)
                    hits.setdefault((a.name,b.name),[]).append((i,len(pairs),low,high))
        for key,rows in hits.items():
            print("CONTACT",key,len(rows),min(r[0] for r in rows),max(r[0] for r in rows),
                  np.min([r[2] for r in rows],0).round(2),np.max([r[3] for r in rows],0).round(2))
        for a in moving:
            a.position(Matrix.Identity(4))


def clearance():
    from _route import step
    for p in parts:
        p.position(motion("open",1)[p.bone])
    # Waist, shoulders and head. Ground contact is separate from the
    # clearance of the moving rider. Radius includes a 0.1 m allowance.
    route=[step(i/130)[0] for i in range(131)]
    # Side door, from the ground past the steps onto the open floor.
    # Use the height of the highest tread under the front of the boot.
    for i in range(56):
        x=9.44-i*.09
        level=max(0,min(6,1+int(math.floor((8.673-x+.171)/.342))))
        route.append((x,1.7+level*Y/6,-2.1))
    for i,(x,y,z) in enumerate(route):
        for part in parts:
            if x<part.lo[0]-.39 or x>part.hi[0]+.39 or z<part.lo[2]-.39 or z>part.hi[2]+.39:
                continue
            for dy in (-1.071,-.63,-.167,.21):
                loc,_,_,distance=part.tree().find_nearest((x,y+dy,z),.39)
                if loc is not None:
                    print("BLOCK",part.name,i,tuple(round(v,3) for v in loc),distance)
                    break
    # Is the core exposed through either entrance at eye level?
    for gate in ("street","side"):
        hits=0
        for i in range(19):
            start=V((-3.55+i*7.1/18,2.8,-5.58) if gate=="street" else (6.6,2.8,-2.79+i*.076))
            for x in (-1.1,0,1.1):
                target=V((x,3.16,5.53))
                if not any(part.tree().ray_cast(start,(target-start).normalized(),(target-start).length)[0] is not None for part in parts if part.name.startswith("frame")):
                    hits+=1
        print("SIGHT",gate,hits,"unblocked of 57")


if not os.getenv("WALK"):
    project("outline",33,39)
sweep()
clearance()
art.MADE.append(("audit",0))
