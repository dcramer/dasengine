"""Ground and travel audit from the actual packed poses, one shape at a time."""
import numpy as np
from pathlib import Path
from collections import defaultdict
import os

root=Path(os.environ["CHECK"])
poses=defaultdict(lambda:defaultdict(dict))
for line in (root/"poses").read_text().splitlines():
    name,i,pace,key,*m=line.split()
    poses[name][int(i)][key]=np.array(m,dtype=float).reshape(3,4)
    poses[name][int(i)]["speed"]=float(pace)
with (root/"mesh-0-0").open("rb") as f:
    length,*bones=f.readline().decode().split()
    v=np.frombuffer(f.read(int(length)),np.uint8).reshape(-1,40)
    xyz=v[:,:12].copy().view("<f4")
    groups={k:xyz[v[:,32]==i] for i,k in enumerate(bones) if (v[:,32]==i).any()}
for key,p in groups.items():
    print("bounds",key,p.min(0).round(4),p.max(0).round(4))
for name,series in poses.items():
    high,low={},{}
    error=0
    for key,p in groups.items():
        rows=np.array([q[key][1] for q in series.values()])
        floor,roof=1e6,-1e6
        for b in range(0,len(rows),20):
            r=rows[b:b+20].astype(np.float32)
            a=p@r[:,:3].T+r[:,3]
            floor=min(floor,a.min())
            roof=max(roof,a.max())
        high[key]=round(float(roof),4)
        low[key]=round(float(floor),4)
        if key in ("footl","footr"):
            contact=False
            n=len(series)-1
            for i,q in series.items():
                down={"walk":88,"run":12,"carry":88}.get(name,n)
                if (i+(n//2 if key=="footl" else 0))%n>down:
                    contact=False
                    continue
                test=p[::50]@q[key][:,:3].T+q[key][:,3]-[0,0,q["speed"]*i/120]
                if not contact:
                    origin=test
                error=max(error,np.max(abs(test-origin)))
                contact=True
    print(name,"drift mm",round(error*1000,6),"low",low,"high",max(high.values()))

if "leaf0" in groups:
    # The three leaves slide in Y only. Separation in Z proves they can
    # never scrape one another, even while passing through the same height.
    leaves=[groups["leaf%d"%i] for i in range(3)]
    for i,(a,b) in enumerate(zip(leaves,leaves[1:])):
        print("leaf",i,"gap mm",round(float((b[:,2].min()-a[:,2].max())*1000),3))
    for name in ("open","close"):
        series=poses[name]
        for i,leaf in enumerate(leaves):
            matrices=np.array([q["leaf%d"%i] for q in series.values()])
            assert np.allclose(matrices[:,:,:3],np.eye(3),atol=1e-5)
            assert np.allclose(matrices[:,(0,2),3],0,atol=1e-5)
            heights=matrices[:,1,3]+leaf[:,1].min()-.44
            print(name,i,"above sill",heights[0],heights[-1])
