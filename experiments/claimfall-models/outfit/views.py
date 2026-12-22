"""Level-zero inspections. Supply view names to render a subset."""
from math import sin, cos, radians
from pathlib import Path
from subprocess import run
import os
import sys
import time

root = Path("target/outfit")
directory = root / os.getenv("ROUND","roughneck")
directory.mkdir(exist_ok=True)
pose = ("arm.l:-2.10027,1.34902,-10.23092;fore.l:32.95503,-23.63167,18.31546;"
        "arm.r:-2.10027,-1.34902,10.23092;fore.r:24.29655,22.91551,-26.39433;")
palette = {"neutral":"1,1,1", "blue":".18,.52,.98", "red":".96,.19,.14",
           "teal":".06,.82,.73", "yellow":"1,.84,.07"}


def view(label,a,dist,aim,elevation=9,name="carry",ratio=1,tint="blue"):
    if sys.argv[1:] and label not in sys.argv[1:]:
        return
    az, el = radians(74), radians(elevation)
    yaw = 74-180+a
    c,s = cos(radians(yaw)), sin(radians(yaw))
    x,y,z = aim
    pack = "review" if name=="carry" else "roughneck"
    to = x*c+z*s, y+(.076 if name=="carry" else 0), z*c-x*s
    at = tuple(v+dist*d for v,d in zip(to,(sin(az)*cos(el),sin(el),cos(az)*cos(el))))
    h = 1440 if dist==60 else int(os.getenv("SIZE",896))
    w = int(h*ratio)
    pivot = "base" if name=="roughneck-rifle" else "hips"
    bend = (pose if name=="carry" else "") + f"{pivot}:0,{yaw},0"
    if name=="carry":
        # The review rig has an extra parent for a 76 mm vertical offset.
        # shot places its floor four percent of the way up the bounding box.
        bend += ";hips:180,0,0;stage:180,0,0"
    vec = lambda p: ",".join("%.6f"%v for v in p)
    t = time.monotonic()
    run(["taskset","-c","8-15","cargo","das","shot",f"pack={root}/{pack}.pack",
         f"shape={name}","level=0","tint="+palette[tint],"at="+vec(at),"to="+vec(to),f"size={w}x{h}",
         ("sun=16" if label=="helmet" else "sun=32"),"look=faded","bend="+bend,"name=miner-"+label],check=True)
    output = directory/(label+".png")
    Path(f"target/reports/miner-{label}.png").replace(output)
    if dist==60:
        run(["taskset","-c","8-15","convert",output,"-gravity","center","-crop",
             "140x120+0+0","+repage",output],check=True)
    print(label,round(time.monotonic()-t,2),flush=True)


view("front",33,2.72,(-.105,.962,-.165))
for tint in ("red","neutral"):
    view(tint,33,2.72,(-.105,.962,-.165),tint=tint)
for tint in ("blue","teal","red","yellow"):
    view(tint+"-60m",35,60,(-.10,.98,-.12),44,ratio=.145,tint=tint)
view("side",90,2.75,(0,.96,-.185))
view("back",145,2.78,(-.105,.96,-.145))
view("idle",4,2.67,(0,.957,-.025),6,"roughneck")
view("helmet",10,.5,(0,1.732,-.374),-1,ratio=1.25)
view("shoulder",47,.5,(.546,1.586,-.213),15,ratio=1.3)
view("hand",24,.5,(.169,1.07,-.548),-19,ratio=1.35)
view("boot",44,.5,(.328,.177,-.068),9,ratio=1.24)
view("shackle",165,.5,(0,.979,.319),-7,ratio=1.25)
view("grip",-43,1.84,(-.19,1.129,-.409),-10,ratio=1.44)

view("rifle",71,1.15,(0,.053,-.415),17,"roughneck-rifle",1.65)
view("muzzle",41,.5,(0,.125,-.924),12,"roughneck-rifle",1.5)
