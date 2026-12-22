"""Report seating height and clearance to the fixed sill from yard's packed audit."""
import os
from pathlib import Path
import numpy as np
directory=Path(os.environ["CHECK"])
with (directory/"mesh-0-0").open("rb") as f:
    length,*names=f.readline().decode().split()
    points=np.frombuffer(f.read(int(length)),np.uint8).reshape(-1,40)
    def part(name):
        return points[points[:,32]==names.index(name),:12].copy().view("<f4")
poses={}
for line in (directory/"poses").read_text().splitlines():
    name,i,speed,key,*values=line.split()
    if name=="sink":
        poses[int(i),key]=np.array(values,dtype=float).reshape(3,4)
cab=part("lift")
top=cab.max(0)[1]
print("Top down",top+poses[300,"lift"][1,3],"up",top+poses[0,"lift"][1,3])
print("Minimum side gap to curb",np.abs(part("base")[abs(part("base")[:,2])<3.6,0]).min()-abs(cab[:,0]).max())
print("Minimum end gap to curb",np.abs(part("base")[abs(part("base")[:,0])<4,2]).min()-abs(cab[:,2]).max())
for key in ("lockr","lockl"):
    depth=[abs(part(key)[:,0]).min()+poses[i,key][0,3]*(1 if key=="lockr" else -1) for i in (0,150,300)]
    print(key,"open and closed ends of tongue",depth)
for key in ("fanl","fanr"):
    rotor=part(key)
    center=np.array([-2.537 if key=="fanl" else 2.537,.328])
    r=np.linalg.norm(rotor[:,[0,2]]-center,axis=1)
    print(key,"minimum radial clearance",1.26-r.max(),"highest point",rotor[:,1].max())
