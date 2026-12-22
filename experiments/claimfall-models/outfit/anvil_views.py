"""Level-zero camera suite. Unscaled crops for the 60 m check."""
from pathlib import Path
from subprocess import run
from math import sin,cos,radians
from time import monotonic
import os
import sys

root=Path("target/outfit")
dest=root/os.getenv("ROUND","anvil")
dest.mkdir(exist_ok=True)
pack=os.getenv("PACK",str(root/"anvil.pack"))
paints={"blue":".18,.52,.98","red":".96,.19,.14","teal":".06,.82,.73","yellow":"1,.84,.07",
        "neutral":"1,1,1"}

def shot(label,a,dist,aim,up=20,spread=1.44,planted=False,tint="blue",step=None,sun=None):
    if sys.argv[1:] and label not in sys.argv[1:]:
        return
    az,el=radians(71),radians(up)
    yaw=71-180+a
    c,s=cos(radians(yaw)),sin(radians(yaw))
    x,y,z=aim
    to=(x*c+z*s,y,z*c-x*s)
    at=tuple(v+dist*d for v,d in zip(to,(sin(az)*cos(el),sin(el),cos(az)*cos(el))))
    h=1440 if dist>=60 else int(os.getenv("SIZE","704"))
    w=354 if dist>=60 else int(h*spread)
    vec=lambda p:','.join("%.6f"%v for v in p)
    name="anvil-planted" if planted else "anvil"
    cmd=["taskset","-c","8-15",os.getenv("DAS_SHOT","target/release/das_shot"),"pack="+pack,"shape="+name,
         "bend=base:0,%s,0"%yaw,"at="+vec(at),"to="+vec(to),"level=0",
         f"size={w}x{h}","floor=0","sun="+str(sun or min(66,max(24,up+14))),
         "look=faded","tint="+paints[tint],"name=pit-"+label]
    if step is not None:
        cmd+=["take="+("recoil" if label=="recoil" else os.getenv("TAKE","deploy")),"time="+str(step)]
    start=monotonic()
    run(cmd,check=True)
    path=dest/(label+".png")
    Path("target/reports/pit-"+label+".png").replace(path)
    if dist>=60:
        run(["taskset","-c","8-15","convert",path,"-gravity","center","-crop","300x272+0+0","+repage",path],check=True)
    print(label,round(monotonic()-start,2),flush=True)


shot("plain20",42,20,(0,1.41,-.31),26,1,tint="neutral")
shot("planted20",37,20,(0,2.63,-.81),26,1,True,"neutral")
shot("drive",42,8.46,(0,1.28,-.42),23)
shot("planted",24,13.58,(0,2.47,-.88),27,1.28,True)
for i in (1,2,3):
    shot("stroke"+str(25*i),39,12.45,(0,2.06,-.73),27,1.28,step=i)
shot("side",90,7.58,(0,1.41,0),7,1.55)
shot("back",-138,8.85,(0,1.26,.48),24)
shot("planted-side",90,12.4,(0,3.35,-.77),8,1.36,True)
shot("top",90,13.8,(0,2.2,-2.24),78,1.4,True)
shot("wheel",78,.5,(1.711,.834,-3.626),10,1.4)
shot("arm",-45,.5,(1.06,.925,-1.35),32,1.38,True)
shot("ram",-15,.5,(1.403,.916,-1.961),-32,1.38,True)
shot("mantlet",-19,.5,(.638,2.78,-1.985),56)
shot("pivot",62,.5,(1.539,2.417,-1.649),11)
shot("hatch",130,.5,(.988,2.954,.66),63)
shot("shoe",35,.5,(1.343,.507,-3.97),10)
shot("chair",134,1.41,(.062,1.753,2.992),51)
shot("recoil",82,4.1,(0,2.401,-2.42),12,step=.067)
shot("red",42,8.46,(0,1.28,-.42),23,tint="red")
shot("neutral",42,8.46,(0,1.28,-.42),23,tint="neutral")
for deployed in [False,True]:
    for tint in ("blue","red","teal","yellow"):
        shot(("planted-" if deployed else "drive-")+tint+"-60m",37,60,
             (0,2.2 if deployed else 1.52,-.42),44,planted=deployed,tint=tint)
    shot(("planted" if deployed else "drive")+"-100m",40,100,(0,2,-.3),30,planted=deployed)
