"""Measure the packed rig at 120 Hz in metres. Run in Blender after yard poses."""
import os
from pathlib import Path
from collections import defaultdict
import numpy as np
from mathutils.bvhtree import BVHTree

root=Path(os.environ["CHECK"])
frames=defaultdict(lambda:defaultdict(dict))
pace={}
for row in (root/"poses").read_text().splitlines():
    name,i,speed,key,*p=row.split()
    frames[name][int(i)][key]=np.array(p,dtype="f").reshape(3,4)
    pace[name]=float(speed)

with (root/"mesh-0-0").open("rb") as f:
    length,*bones=f.readline().decode().split()
    v=np.frombuffer(f.read(int(length)),np.uint8).reshape(-1,40)
    tri=np.frombuffer(f.read(),"<u4").reshape(-1,3)
    xyz=v[:,:12].copy().view("<f4")
    groups={}
    for j,k in enumerate(bones):
        faces=tri[v[tri[:,0],32]==j]
        if len(faces):
            ids,order=np.unique(faces.ravel(),return_inverse=True)
            groups[k]=(xyz[ids],order.reshape(-1,3))


def project(vertices,pose):
    return vertices@pose[:,:3].T+pose[:,3]


def rel(a,b):
    q=b[:,:3].T@a
    q[:,3]-=b[:,:3].T@b[:,3]
    return q


def tree(p,f):
    return BVHTree.FromPolygons(p.tolist(),f.tolist(),all_triangles=True)


trees={}
def contact(a,b,q):
    p,faces=groups[a]
    v=project(p,rel(q[a],q[b]))
    x,tri=groups[b]
    if b not in trees:
        trees[b]=tree(x,tri),x.min(0),x.max(0)
    other,lo,hi=trees[b]
    if (v.min(0)>hi).any() or (v.max(0)<lo).any():
        return 0
    code=((v<lo)*[1,2,4]+(v>hi)*[8,16,32]).sum(axis=1)
    f=faces[(code[faces[:,0]] & code[faces[:,1]] & code[faces[:,2]])==0]
    return len(tree(v,f).overlap(other)) if len(f) else 0


reference=frames["idle"][0]
bind=np.vstack([project(p,reference[k]) for k,(p,f) in groups.items()])
print("standing span with lamp and rifle",np.ptp(bind,axis=0),flush=True)

for name,series in frames.items():
    low={}
    grip=drift=0
    n=len(series)-1
    for key,(p,_) in groups.items():
        if name!="fall" and not key.startswith(("foot","shin","carrier")):
            continue
        rows=np.array([q[key][1] for q in series.values()])
        low[key]=min((p@r[:,:3].T+r[:,3]).min() for r in np.array_split(rows,1+len(rows)//42))
    for suffix in (".l",".r"):
        foot="foot"+suffix
        hand="hand"+suffix
        p=groups[foot][0][::29]
        tips=groups[hand][0][::47]
        local=project(tips,rel(reference[hand],reference["carrier"]))
        contact_time={"walk":84,"run":12,"sprint":8}.get(name,n)
        here=None
        for i,q in series.items():
            delta=project(tips,rel(q[hand],q["carrier"]))-local
            if name=="fall" and suffix==".l" and i>28:
                if i==n:
                    print("support hand displacement at landing, m",np.linalg.norm(delta.mean(0)))
            else:
                grip=max(grip,np.abs(delta).max())
            if (i+(n//2 if suffix==".l" else 0))%n>contact_time:
                here=None
                continue
            points=project(p,q[foot])-[0,0,pace[name]*i/120]
            if here is None:
                here=points
            drift=max(drift,np.abs(points-here).max())
    print(name,pace[name],"drift mm",round(float(drift*1000),5),"grip mm",round(float(grip*1000),5),
          "min mm",{k:round(float(v*1000),3) for k,v in low.items()},flush=True)
    if name=="fall":
        # Solve the pump landing about the seated pelvis. Use the deepest
        # point anywhere in the assembly, including fittings on the back.
        last=series[n]
        body=project(groups["chest"][0],last["chest"])
        hip=project(np.asarray([[0,.948,.097]],dtype="f"),last["hips"])[0]
        delta=body-hip
        a,b=-.21,.21
        for _ in range(24):
            mid=(a+b)/2
            if np.min(delta[:,1]*np.cos(mid)-delta[:,2]*np.sin(mid)+hip[1])>.00075:
                a=mid
            else:
                b=mid
        print("pitch adjustment degrees",np.degrees(a),flush=True)
    if not int(os.getenv("STEP","16")):
        continue
    pairs=[("carrier","head"),("carrier","chest"),("fore.l","chest"),("fore.l","carrier")]
    pairs.extend(("shell"+k,b) for k in (".r",".l") for b in ("head","fore"+k))
    if name=="fall":
        pairs.extend([("hand.l","chest"),("hand.l","shell.l"),("fore.l","leg.l")])
        for piece in ("hand.l","thumb.l","fingers.l"):
            if piece not in groups:
                continue
            touching=[(i,contact(piece,"carrier",series[i])) for i in range(12,64,2)]
            print(piece,"vs rifle during release",[(i,n) for i,n in touching if n])
        for a,b in [("fore.l","leg.l"),("fore.l","carrier"),("hand.l","leg.l")]:
            hits=[i for i in range(28,101,2) if contact(a,b,series[i])]
            if hits:
                print(a,b,"touch during release",hits)
    for a,b in pairs:
        worst=max((contact(a,b,q),i) for i,q in series.items() if i%int(os.getenv("STEP","16"))==0 or i==n)
        if worst[0]:
            print("  contact",a,b,worst,flush=True)
