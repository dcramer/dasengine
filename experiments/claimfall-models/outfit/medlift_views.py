"""Level-zero camera suite. Unscaled crops for the 60 m check."""
from pathlib import Path
from subprocess import run
from math import sin,cos,radians
from time import monotonic
import os
import sys

root=Path("target/outfit")
dest=root/os.getenv("ROUND","medlift")
dest.mkdir(exist_ok=True)
pack=os.getenv("PACK",str(root/"medlift.pack"))
paints={"blue":".18,.52,.98","red":".96,.19,.14","teal":".06,.82,.73","yellow":"1,.84,.07",
        "neutral":"1,1,1"}

def shot(label,a,dist,aim,up=20,spread=1.44,take=None,tint="blue",step=None,sun=None):
    if sys.argv[1:] and label not in sys.argv[1:]:
        return
    az,el=radians(71),radians(up)
    yaw=71-180+a
    c,s=cos(radians(yaw)),sin(radians(yaw))
    x,y,z=aim
    to=(x*c+z*s,y,z*c-x*s)
    at=tuple(v+dist*d for v,d in zip(to,(sin(az)*cos(el),sin(el),cos(az)*cos(el))))
    h=1440 if dist>=25 else int(os.getenv("SIZE","704"))
    w=528 if dist>=60 else int(h*spread)
    vec=lambda p:','.join("%.6f"%v for v in p)
    name="medlift"
    cmd=["taskset","-c","8-15",os.getenv("DAS_SHOT","target/release/das_shot"),"pack="+pack,"shape="+name,
         "bend=base:0,%s,0"%yaw,"at="+vec(at),"to="+vec(to),"level=0",
         f"size={w}x{h}","floor="+str(-450 if up<0 else -8 if take in ("heal","hover","flight","cruise") else 0),"sun="+str(sun or min(66,max(8,up+14))),
         "look=faded","tint="+paints[tint],"name=ship-"+label]
    if step is not None:
        cmd+=["take="+take,"time="+str(step)]
    start=monotonic()
    run(cmd,check=True)
    path=dest/(label+".png")
    Path("target/reports/ship-"+label+".png").replace(path)
    if dist>=60:
        run(["taskset","-c","8-15","convert",path,"-gravity","center","-crop","494x460+0+0","+repage",path],check=True)
    print(label,round(monotonic()-start,2),flush=True)


shot("scuffs",157,.5,(2.161,2.146,4.172),7,1.45,"open",step=1.8)
shot("dust",27,.5,(.787,.589,-.513),-53)
shot("chips",24,.5,(1.225,1.848,-6.693),15)
shot("outlet",125,3.9,(4.99,1.391,1.73),-24,1.43,"hover",step=0)
shot("runoff",86,3.45,(2.969,2.716,-2.581),12)
shot("match",29,18.5,(0,2.49,-.67),12,1.18)
shot("gauge",8,.5,(.365,3.168,-6.104),38,1.39)
shot("glass",8,.5,(.347,3.296,-6.591),12,1.39)
shot("edge",165,.5,(1.529,.399,6.296),45,1.39,"open",step=1.8)
shot("front",34,18.1,(0,2.47,-.73),29,1.3)
shot("nose",5,13.5,(0,2.36,-.85),10)
shot("side",90,15.4,(0,2.39,0),8,1.63)
shot("rear",-149,16.7,(0,2.26,.23),25)
shot("below",8,20,(0,2.16,.03),-81,1.23)
shot("belly",135,16.5,(0,2.18,.45),-24,1.56)
shot("small",32,25,(0,2.29,-.2),28,1.05)
shot("end",180,12.2,(0,3.36,3.79),-2)
shot("top",0,21,(0,2.1,.55),79,1.06)
shot("neutral",34,16.8,(0,2.21,-.33),26,tint="neutral")
shot("flying",36,17.96,(0,2.46,-.71),29,1.4,"flight",step=1.8)
shot("speed",72,16.86,(0,2.52,-.43),11,1.43,"cruise",step=1.25)
shot("unload",161,14.3,(0,2.026,1.36),10,1.49,"open",step=1.8)
shot("aisle",179,6.1,(0,2.48,-.68),2,1.6,"open",step=1.8)
shot("row",-85,3.12,(2.19,2.304,.112),1,1.83)
shot("ramp",176,5.35,(0,.583,5.42),42,1.49,"open",step=1.8)
shot("cab",-13,5.2,(0,2.98,-5.65),14,1.55)
shot("fan",29,5.62,(5,2.98,1.8),36,1.38,"flight",step=1.8)
shot("healing",29,16.2,(0,.14,-1.32),-13,1.51,"heal",step=1.)
shot("seat",-105,.5,(2.413,2.073,.851),-6,1.39)
shot("wing",44,.5,(3.857,3.688,-4.783),49,1.33)
shot("tyre",96,.5,(2.62,.393,-3.68),13,1.38)
shot("turbo",96,.5,(6.434,3.23,1.415),16,1.45)
for tint in ("blue","red","teal","yellow"):
    shot(tint+"-60m",32,60,(0,2.23,0),44,tint=tint)

# Render from the pack at a fixed time on each take. The encoder just
# sets the playback delay. Reverse the frame order to show a return.
for label,clip,a,dist,aim,el,n,duration,reverse in [
        ("swivel","flight",67,17,(0,2.48,.11),24,16,180,True),
        ("ramp-cycle","open",153,12.85,(0,2,2.61),16,16,180,True),
        ("gear","lift",110,14.1,(0,1.42,.26),-9,14,150,True),
        ("breathe","hover",35,17,(0,2.31,-.33),7,24,300,False),
        ("boarding","board",149,17,(0,2.528,.813),14,32,400,False),
        ("ray","heal",29,16.2,(0,.14,-1.32),-13,16,200,False)]:
    if label not in sys.argv[1:]:
        continue
    folder=dest/label
    folder.mkdir(exist_ok=True)
    frames=[]
    for i in range(n+1):
        name=label+"%02d"%i
        sys.argv.append(name)
        shot(name,a,dist,aim,el,1.48,clip,step=i*duration/(100*n))
        path=folder/(name+".png")
        (dest/path.name).replace(path)
        frames.append(path)
    if reverse:
        frames+=frames[-2:0:-1]
    elif clip=="board":
        frames+=frames[-1:]*6
    else:
        frames.pop()
    cmd=["taskset","-c","8-15","convert","-loop","0"]
    for i,path in enumerate(frames):
        cmd+=["-delay",str(round((i+1)*duration/n)-round(i*duration/n)),str(path)]
    run(cmd+[dest/(label+".gif")],check=True)
