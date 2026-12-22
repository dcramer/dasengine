"""Level-zero camera suite. Unscaled crops for the 60 m check."""
from pathlib import Path
from subprocess import run
from math import sin,cos,radians
from time import monotonic
import os
import sys

root=Path("target/outfit")
dest=root/os.getenv("ROUND","breaker")
dest.mkdir(exist_ok=True)
pack=os.getenv("PACK",str(root/"breaker.pack"))
paints={"blue":".18,.52,.98","red":".96,.19,.14","teal":".06,.82,.73","yellow":"1,.84,.07",
        "neutral":"1,1,1"}

def shot(label,a,dist,aim,up=20,spread=1.1,tint="blue",step=None,clip="shot",sun=None,other=None):
    if sys.argv[1:] and label not in sys.argv[1:]:
        return
    az,el=radians(71),radians(up)
    yaw=71-180+a
    c,s=cos(radians(yaw)),sin(radians(yaw))
    x,y,z=aim
    pivot=0 if other else .054
    to=(x*c+(z-pivot)*s,y,(z-pivot)*c-x*s+pivot)
    at=tuple(v+dist*d for v,d in zip(to,(sin(az)*cos(el),sin(el),cos(az)*cos(el))))
    h=1440 if dist>=20 else int(os.getenv("SIZE","704"))
    w=200 if dist>=60 else 446 if dist>=20 else int(h*spread)
    vec=lambda p:','.join("%.6f"%v for v in p)
    name=other or 'breaker'
    route=str(root/(other+'.pack')) if other else pack
    base='base' if name=='anvil' else 'hips'
    cmd=["taskset","-c","8-15",os.getenv("DAS_SHOT","target/release/das_shot"),"pack="+route,"shape="+name,
         f"bend={base}:0,{yaw},0","at="+vec(at),"to="+vec(to),"level=0",
         f"size={w}x{h}","floor=0","sun="+str(sun or min(66,max(24,up+14))),
         "look=faded","tint="+paints[tint],"name=mill-"+label]
    if step is not None:
        cmd+=["take="+clip,"time="+str(step)]
    start=monotonic()
    run(cmd,check=True)
    path=dest/(label+".png")
    Path("target/reports/mill-"+label+".png").replace(path)
    if dist>=20:
        run(["taskset","-c","8-15","convert",path,"-gravity","center","-crop","390x390+0+0" if dist<60 else "148x140+0+0","+repage",path],check=True)
    print(label,round(monotonic()-start,2),flush=True)


shot("front",29,3.16,(0,1.132,-.043),12)
shot("neutral",29,3.16,(0,1.132,-.043),12,tint="neutral")
shot("red",29,3.16,(0,1.132,-.043),12,tint="red")
shot("headon",0,3.14,(0,1.139,0),3)
shot("side",90,3.13,(0,1.129,0),7)
shot("left",-71,3.28,(0,1.14,0),17)
shot("rear",-147,3.26,(0,1.15,0),17)
shot("roof",139,3.13,(0,1.2,0),62)
shot("small",28,20,(0,1.14,0),25)
shot("plain",0,20,(0,1.14,0),9,tint="neutral")
for tint in ("blue","red","teal","yellow"):
    shot(tint+"-60m",35,60,(0,1.18,0),44,tint=tint)
shot("mask",9,.5,(0,1.78,-.512),-3,1.29,sun=17)
shot("gun",52,.5,(.813,.494,-.49),-23,1.32)
shot("heel",-158,.5,(-.369,.17,.172),3,1.22)
shot("toe",41,.5,(.436,.143,-.328),9,1.24)
shot("fan",92,.5,(.935,1.62,0),23,1.29)
shot("panel",37,.5,(.685,1.838,-.382),28,1.23)
shot("rearward",160,.5,(.243,1.824,.532),6,1.23)
shot("shot",54,3.32,(0,1.136,-.194),7,1.2,step=20/30)
shot("aim",26,3.32,(0,1.134,-.186),14,1.2,step=.55)
shot("muzzle",23,.5,(.801,1.202,-1.03),-12,1.36,step=.546)
shot("glass",-21,.5,(0,1.81,-.524),12,1.37)
shot("panel-red",37,.5,(.685,1.838,-.382),28,1.23,tint="red")
shot("stand",29,3.16,(0,1.132,-.043),12,step=.73,clip="stand")
shot("lower",-43,1.41,(-.225,.387,-.169),4)
shot("return",54,3.32,(0,1.136,-.194),7,1.2,step=33/30)
shot("ready",54,3.32,(0,1.136,-.194),7,1.2,step=16/30)
shot("rest",54,3.32,(0,1.136,-.194),7,1.2,step=0)
shot("match",29,3.16,(0,1.132,-.043),12,other="roughneck")
shot("truck",29,9.25,(0,1.42,-.43),12,1.2,other="anvil")
for i in range(8):
    shot("stride"+str(i),76,3.39,(0,1.112,0),5,step=i*.2,clip="walk")
for i in range(8):
    shot("run"+str(i),62,3.63,(0,1.073,-.17),6,step=i*2/30,clip="run")
if not sys.argv[1:] or "walk" in sys.argv:
    run(["taskset","-c","8-15",os.getenv("DAS_SHOT","target/release/das_shot"),"pack="+pack,
         "shape=breaker","level=0","take=walk","floor=0","sun=35","tint="+paints["blue"],
         "size=1920x960","look=faded","name=mill-walk"],check=True)
    Path("target/reports/mill-walk.png").replace(dest/"walk.png")

# Optional motion studies. das_shot samples the actual pack. Convert only
# for playback, preserving the duration of both takes to a centisecond.
for label,clip,frames,duration,a in (("sprint","run",16,53,66),("loop","walk",24,160,59),("fire","shot",24,150,53)):
    if label not in sys.argv[1:]:
        continue
    cmd=["taskset","-c","8-15","convert","-loop","0"]
    folder=dest/label
    folder.mkdir(exist_ok=True)
    for i in range(frames):
        frame=label+"%02d"%i
        sys.argv.append(frame)
        shot(frame,a,3.55,(0,1.093,-.135),8,1.19,step=i/30 if clip=="run" else i*duration/(100*frames),clip=clip)
        path=folder/(frame+".png")
        (dest/path.name).replace(path)
        delay=round((i+1)*duration/frames)-round(i*duration/frames)
        cmd.extend(["-delay",str(delay),str(path)])
    run(cmd+[str(dest/(label+".gif"))],check=True)
