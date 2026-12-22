"""Measure contact between the mounted rifle and the rigid armour in the first idle frame."""
from _drill import movement
from _forge import *
from _paint import read


def tree(parts):
    vv,ff=[],[]
    offset=0
    for mesh,transform in parts:
        mesh.calc_loop_triangles()
        ids=read(mesh.loop_triangles,"vertices",3,np.int32)
        pos=read(mesh.vertices,"co",3)
        mat=np.asarray(transform)
        vv.append(pos@mat[:3,:3].T+mat[:3,3])
        ff.append(ids+offset)
        offset+=len(pos)
    points,triangles=np.vstack(vv),np.vstack(ff)
    return BVHTree.FromPolygons(points.tolist(),triangles.tolist(),all_triangles=True),points[triangles]


def check(rifle,suit):
    gun=tree([(rifle.data,Matrix.Identity(4))])
    idle=movement("idle",0)
    unmount=idle["base"].inverted()
    def worn(name):
        return tree([(o.data,unmount @ idle[name]) for o in suit if o["bone"]==name])

    def inspect(label,a,b):
        pairs=a[0].overlap(b[0])
        print("ART contact",label,len(pairs),end=" ")
        if pairs:
            p=a[1][[i for i,j in pairs]].mean(axis=1)
            print("rifle-local range (mm)",np.rint(p.min(0)*1000),np.rint(p.max(0)*1000))
        else:
            print()
    body=worn("chest")
    inspect("receiver / chest",gun,body)
    for side in (".l",".r"):
        fore=worn("fore"+side)
        hand=worn("hand"+side)
        inspect("receiver / fore"+side,gun,fore)
        inspect("fore / chest"+side,fore,body)
        inspect("glove / grip"+side,gun,hand)
