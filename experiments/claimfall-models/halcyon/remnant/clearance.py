"""Inspect the ground clearance of dominant joints in the pack."""
from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
import contact
from contact import np,Quaternion
contact.model="duelist-3"
bones,takes,points,owner=contact.unpack_model()
for clip,(frames,pace,turns,shifts) in takes.items():
    worst={}
    # Use each rigid piece's support along the inverse-transformed up axis.
    by={i:points[owner==i]-b[2] for i,b in enumerate(bones)}
    for f in range(frames):
        at,rot=[],[]
        for i,(name,parent,rest) in enumerate(bones):
            get=lambda a:a[0] if len(a)==1 else a[f]
            turn=np.array(Quaternion(get(turns[i])).normalized().to_matrix())
            pos=rest+get(shifts.get(i,[np.zeros(3)]))
            if parent>=0:
                pos=at[parent]+rot[parent]@(pos-bones[parent][2])
                turn=rot[parent]@turn
            at.append(pos)
            rot.append(turn)
            if len(by[i]) and not name.startswith(("inner","outer")):
                lo=np.min(by[i]@turn[1])+pos[1]
                worst[name]=min(worst.get(name,(10000,0)),(round(float(lo*1000),2),f))
    print(clip,sorted(worst.items(),key=lambda item:item[1])[:7])
