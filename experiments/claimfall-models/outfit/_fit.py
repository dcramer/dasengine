"""Measure contact between the mounted rifle and the rigid armour in the hold."""
from _miner import CARRY,reach,SIDES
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
    unmount=CARRY.inverted()
    def worn(name,transform):
        return tree([(o.data,unmount @ transform) for o in suit if o["bone"]==name])

    def inspect(label,a,b):
        pairs=a[0].overlap(b[0])
        print("ART contact",label,len(pairs),end=" ")
        if pairs:
            p=a[1][[i for i,j in pairs]].mean(axis=1)
            print("rifle-local range (mm)",np.rint(p.min(0)*1000),np.rint(p.max(0)*1000))
        else:
            print()
    body=worn("chest",Matrix.Identity(4))
    inspect("receiver / chest",gun,body)
    for s,side in [(-1,".l"),(1,".r")]:
        _,_,_,pose,*_=reach(s)
        fore=worn("fore"+side,pose)
        hand=worn("hand"+side,pose)
        inspect("receiver / fore"+side,gun,fore)
        inspect("fore / chest"+side,fore,body)
        inspect("glove / grip"+side,gun,hand)
