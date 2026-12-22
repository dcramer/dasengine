"""Trace the two approaches and fire lanes through the same hall in both meshes."""
from _office import *
from _office_route import eye
from _paint import read
from mathutils.bvhtree import BVHTree
import numpy as np

def check(simple):
    if simple:
        art._export=lambda *_:art.MADE.append(("test",0))
        office(True)
        parts=art._all()
    else:
        path=Path.home()/".local/share/claimfall-models/site-office/site-office.blend"
        with bpy.data.libraries.load(str(path)) as (src,dest):
            dest.objects=src.objects
        parts=[o for o in dest.objects if o.type=="MESH"]
    print("ART", "solid" if simple else "detail")
    opened=motion("open",1)
    trees=[]
    for part in parts:
        m=part.data
        m.calc_loop_triangles()
        q=np.asarray(opened[part["bone"]])
        p=read(m.vertices,"co",3)@q[:3,:3].T+q[:3,3]
        f=read(m.loop_triangles,"vertices",3,np.int32)
        trees.append((part.name,BVHTree.FromPolygons(p.tolist(),f.tolist(),all_triangles=True)))
    paths=[[eye(i/160)[0] for i in range(161)],[]]
    for i in range(65):
        z=13.776-.067*i
        paths[1].append((-5.06,1.7+min(7,max(0,math.ceil((13.172-z)/.285)))*1.25/7,z))
    paths[1]+=[(-5.06+.092*i,2.95,9.49) for i in range(91)]
    paths[1]+=[(3.22,2.95,9.49-.082*i) for i in range(38)]
    for j,route in enumerate(paths):
        hits={}
        for i,(x,y,z) in enumerate(route):
            for name,tree in trees:
                for dy in (-1.068,-.56,-.085,.19):
                    loc,*_=tree.find_nearest((x,y+dy,z),.358)
                    if loc is not None:
                        hits.setdefault(name,(i,[round(a,2) for a in loc]))
        print("ART route",j,len(route),hits)
    # Only count the baffle itself, so the glowing receiver cannot mask a hit.
    for start_z,x0,w,z in ((-8.4,-3.795,7.59,1.404),(10.76,-5.97,1.82,8.79)):
        missed=0
        for i in range(41):
            for j in range(24):
                a=tau*j/24
                target=V((-.65+1.86*cos(a),3.15,6.35+1.86*sin(a)))
                origin=V((x0+w*i/40,2.95,start_z))
                d=(target-origin).normalized()
                if not any(tree.ray_cast(origin,d,(target-origin).length)[0] is not None for name,tree in trees if name.startswith("gear")):
                    missed+=1
        print("ART",start_z,missed,"open of 984")

check(False)
check(True)
