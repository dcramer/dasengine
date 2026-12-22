"""Compare master surfaces after applying packed poses from review.rs poses."""
from _drill import *
from _mill import HOME
from _paint import read,BVHTree,np
from collections import defaultdict
from pathlib import Path
import os

data=defaultdict(dict)
for line in (Path(art.OUT)/"pose").read_text().splitlines():
    name,i,pace,label,*m=line.split()
    if abs(float(pace)-PACE.get(name,(0,))[0])>1e-5:
        raise ValueError(f"Check root travel for {name}, packed pace was {pace}")
    data[name,int(i)][label]=Matrix([list(map(float,m[j:j+4])) for j in (0,4,8)]).to_4x4()

parts=defaultdict(list)
for name in ("roughneck","roughneck-rifle"):
    with bpy.data.libraries.load(str(HOME/(name+".blend"))) as (db,into):
        into.objects=db.objects
    for obj in into.objects:
        m=obj.data
        m.calc_loop_triangles()
        parts[obj["bone"]].append((read(m.vertices,"co",3),read(m.loop_triangles,"vertices",3,np.int32)))
mesh={}
for label,chunks in parts.items():
    v,f=zip(*chunks)
    mesh[label]=np.vstack(v),np.vstack([t+offset for t,offset in zip(f,np.cumsum([0]+list(map(len,v))))])

def packed(level):
    # Each shape has its own joint numbering. Make one independent
    # triangle soup per bone, ignoring unreferenced points.
    out={}
    for path in Path(art.OUT).glob(f"mesh-*-{level}"):
        with path.open("rb") as f:
            length,*bones=f.readline().decode().split()
            p=np.frombuffer(f.read(int(length)),dtype=np.uint8).reshape(-1,40)
            tri=np.frombuffer(f.read(),dtype="<u4").reshape(-1,3)
            assert (p[:,36]==255).all()
            groups=p[tri,32]
            assert (groups==groups[:,0,None]).all()
            xyz=p[:,:12].copy().view("<f4")
            for j,name in enumerate(bones):
                idx=tri[groups[:,0]==j]
                if len(idx):
                    ids,remap=np.unique(idx.ravel(),return_inverse=True)
                    out[name]=xyz[ids],remap.reshape(-1,3)
    return out


def sole(k):
    p=mesh["foot"+k][0]
    return np.array([p[p[:,axis].argmin()] for axis in range(3)]+[p[p[:,axis].argmax()] for axis in range(3)])

def transform(v,m):
    q=np.array(m,dtype=np.float32)
    return v @ q[:3,:3].T+q[:3,3]

faults=[]

def travel():
    for clip,n in CLIPS.items():
        drift=grip=0
        height=9
        low=""
        for s,k in SIDED:
            pose=ARMS[k][3]
            test=sole(k)
            released=True
            local=V((0,-.065,0 if s>0 else -.324))
            hand=pose.inverted() @ CARRY @ local
            for i in range(n*4+1):
                q=data[clip,i]
                grip=max(grip,(q["base"] @ local - q["hand"+k] @ hand).length)
                speed,down,_=PACE.get(clip,(0,n,0))
                contact=(i/4+(n/2 if s<0 else 0))%n<=down
                foot=q["foot"+k]
                pos=transform(test,foot)
                pos[:,2]-=speed*i/120
                if contact:
                    if released:
                        here=pos
                    drift=max(drift,np.linalg.norm(pos-here,axis=1).max())
                released=not contact
                for tag in ["foot"+k,"shin"+k]+(["hips","chest","arm"+k,"fore"+k,"shell"+k,"head","base"] if clip=="fall" else []):
                    v=mesh[tag][0]
                    row=np.array(q[tag][1],dtype=np.float32)
                    h=(v @ row[:3]).min()+row[3]
                    if h<height:
                        height=h
                        low=(tag,i)
        print("ART errors mm",clip,"drift %.4f grip %.4f lowest %.3f"%(1000*drift,1000*grip,1000*height),low)
        if max(drift,grip,-height)>.0001:
            faults.append(f"{clip} exceeded 0.1 mm on footing, grip or floor clearance")

def clearance(shells_only=False):
    # Test in the second part's rest space, so its tree can be reused.
    trees={}
    def tree(p,f):
        return BVHTree.FromPolygons(p.tolist(),f.tolist(),all_triangles=True)
    def intersects(a,b,q):
        p,f=mesh[a]
        v=transform(p,q[b].inverted() @ q[a])
        if b not in trees:
            x,y=mesh[b]
            trees[b]=tree(x,y),x.min(0),x.max(0)
        other,lo,hi=trees[b]
        # Cull only if all three corners are outside the same plane.
        if (v.min(0)>hi).any() or (v.max(0)<lo).any():
            return 0
        code=((v<lo)*[1,2,4]+(v>hi)*[8,16,32]).sum(axis=1)
        faces=f[(code[f[:,0]] & code[f[:,1]] & code[f[:,2]])==0]
        if len(faces)==0:
            return 0
        return len(tree(v,faces).overlap(other))
    test=[("base","chest"),("base","head")]
    for s,k in SIDED:
        test.extend([("shell"+k,"chest"),("shell"+k,"head"),("fore"+k,"chest"),
                     ("fore"+k,"base"),("fore"+k,"shell"+k),("fore"+k,"shin"+k),
                     ("hand"+k,"shin"+k)])
    if shells_only:
        test=[(a,b) for a,b in test if a.startswith("shell")]
    step=int(os.getenv("STEP",4))
    for clip,n in CLIPS.items():
        worst={}
        for i in range(4*n+1):
            q=data[clip,i]
            for a,b in test:
                if i%step and i!=4*n and not a.startswith("shell"):
                    continue
                num=intersects(a,b,q)
                if num:
                    worst[a,b]=max((num,i),worst.get((a,b),(0,0)))
        print("ART contact",clip,worst,flush=True)
        if worst:
            faults.append(f"{clip} armour contacts {worst}")

print("ART controls")
travel()
level=0
while True:
    surfaces=packed(level)
    if "chest" not in surfaces:
        if level==0:
            clearance()
        break
    mesh=surfaces
    print("ART packed",level)
    if level==0:
        travel()
    clearance(level>0)
    level+=1
if faults:
    raise ValueError("Check joint keys and bearing placement. "+" ".join(faults))
art.MADE.append(("test",0))
