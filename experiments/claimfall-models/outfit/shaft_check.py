"""Inspect the packed skeleton in motion including the unrestrained landing."""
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

for name,series in poses.items():
    low={}
    end={}
    error=0
    for key,p in groups.items():
        if name!="fall" and not key.startswith(("foot","shin","drum","drill","ram")):
            continue
        rows=np.array([q[key][1] for q in series.values()])
        floor=1e6
        for b in range(0,len(rows),36):
            r=rows[b:b+36].astype(np.float32)
            a=p@r[:,:3].T+r[:,3]
            floor=min(floor,a.min())
        low[key]=round(float(floor),5)
        end[key]=round(float(a[:,-1].min()),5)
        if key in ("footl","footr"):
            contact=False
            n=len(series)-1
            for i,q in series.items():
                down={"walk":84,"run":16,"sprint":12}.get(name,n)
                if name=="fall" or (i+(n//2 if key=="footl" else 0))%n>down:
                    contact=False
                    continue
                test=p[::37]@q[key][:,:3].T+q[key][:,3]-[0,0,q["speed"]*i/120]
                if not contact:
                    origin=test
                error=max(error,np.max(abs(test-origin)))
                contact=True
    print(name,series[0]["speed"],"drift mm",round(error*1000,6),"low",low)
    if name=="fall":
        print("landing",end)
