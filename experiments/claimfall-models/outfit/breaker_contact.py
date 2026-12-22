"""Sample the exported GLB in the moving frame, before in-place conversion.
Check two points on each rigid sole against the floor and their last sample.
Use normalized linear quaternion interpolation between the sampled keys.
"""
from bisect import bisect_right
from pathlib import Path
import json
import math
import struct
import sys


def add(a,b):
    return tuple(x+y for x,y in zip(a,b))


def multiply(q,r):
    a,b,c,d=q
    i,j,k,l=r
    return d*i+l*a+b*k-c*j,d*j+l*b+c*i-a*k,d*k+l*c+a*j-b*i,d*l-a*i-b*j-c*k


def inverse(q):
    return -q[0],-q[1],-q[2],q[3]


def rotate(q,p):
    return multiply(multiply(q,(*p,0)),inverse(q))[:3]


def load(path):
    with path.open("rb") as f:
        f.seek(12)
        n,_=struct.unpack("<II",f.read(8))
        h=json.loads(f.read(n))

        def data(index):
            acc=h["accessors"][index]
            view=h["bufferViews"][acc["bufferView"]]
            f.seek(n+28+view.get("byteOffset",0)+acc.get("byteOffset",0))
            fmt="<"+{"VEC3":"3","VEC4":"4","SCALAR":"1"}[acc["type"]]+"f"
            return list(struct.iter_unpack(fmt,f.read(struct.calcsize(fmt)*acc["count"])))

        clips={}
        for action in h["animations"]:
            channels={}
            for ch in action["channels"]:
                s=action["samplers"][ch["sampler"]]
                tar=ch["target"]
                times=[p[0] for p in data(s["input"])]
                channels[tar["node"],tar["path"]]=times,data(s["output"])
            clips[action["name"]]=channels
    return h["nodes"],clips


def sample(times,values,t):
    t+=times[0]
    hi=bisect_right(times,t)
    if hi==len(times):
        return values[-1]
    lo=hi-1
    k=(t-times[lo])/(times[hi]-times[lo])
    a,b=values[lo],values[hi]
    if len(a)==4 and sum(x*y for x,y in zip(a,b))<0:
        b=[-v for v in b]
    v=tuple(x+(y-x)*k for x,y in zip(a,b))
    if len(v)==4:
        length=math.hypot(*v)
        return tuple(x/length for x in v)
    return v


nodes,clips=load(Path(sys.argv[1]))
root=next(i for i,n in enumerate(nodes) if n["name"]=="hips")


def pose(clip=None,t=0):
    channels=clips.get(clip,{})
    points={}
    def world(j,at,q):
        node=nodes[j]
        def get(key,default):
            if (j,key) in channels:
                return sample(*channels[j,key],t)
            return node.get(key,default)
        p=add(at,rotate(q,get("translation",(0,0,0))))
        r=multiply(q,get("rotation",(0,0,0,1)))
        points[node["name"]]=(p,r)
        for child in node.get("children",[]):
            world(child,p,r)
    world(root,(0,0,0),(0,0,0,1))
    return points


rest=pose()
def sole(frame,k):
    p,r=frame["foot."+k]
    q=multiply(r,inverse(rest["foot."+k][1]))
    return [add(p,rotate(q,(0,-.143,z))) for z in (-.36,.16)]


for clip,n,contact in (("walk",48,28),("run",16,4)):
    for rate in (1,4):
        frames=[pose(clip,i/(30*rate)) for i in range(n*rate+1)]
        for k in "lr":
            points=[sole(m,k) for m in frames]
            offsets=[]
            for i in range(n*rate):
                phase=(i+(n*rate//2 if k=="l" else 0))%(n*rate)
                if phase<contact*rate:
                    for a,b in zip(points[i],points[i+1]):
                        offsets.extend([math.dist(a,b),abs(a[1]),abs(b[1])])
            low=min(p[1] for pair in points for p in pair)
            print(clip,30*rate,k,"max contact error mm",max(offsets)*1000,"lowest mm",low*1000)
            assert max(offsets)<.002 and low>-.002
    print("root travel",math.dist(frames[0]["hips"][0],frames[-1]["hips"][0]))
for i in (0,16,20,24,30):
    p=pose("shot",i/30)
    print("frame",i,"elbow-wrist",math.dist(p["fore.r"][0],p["hand.r"][0]))
