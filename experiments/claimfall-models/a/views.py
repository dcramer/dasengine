"""Reproduce the grey review views from the repo root. Supply shape names to select."""
from concurrent.futures import ThreadPoolExecutor
from math import sin, cos, radians
from pathlib import Path
from subprocess import run
import os
import sys

root = Path("target/rework")
directory = root / os.getenv("ROUND","outline")
directory.mkdir(exist_ok=True)
preview = directory.name != "outline"
pose = ("arm.l:27.05828,-37.66065,19.98905;fore.l:11.73476,-15.88036,10.61738;"
        "arm.r:15.54134,21.88509,-21.06141;fore.r:11.27597,18.27721,-17.50272;")
jobs = []
angles = [("front",38),("side",90),("back",139),("left",-90),("face",0),("rear",180)]


def view(name, label, a, dist, aim, size, elevation=11):
    scale = dist >= 40
    shape = name + ("-scale" if scale else "")
    pack = os.getenv("PACK", "review")
    stem = f"{name}-{label}"
    az, el = radians(74), radians(elevation)
    # Rotate the root to keep the fixed sun azimuth on the camera side.
    yaw = 74-180+a
    c,s = cos(radians(yaw)), sin(radians(yaw))
    x,y,z = aim
    height = {"anvil-planted":6.88, "anvil":3, "nipper":1.9 if scale else 1.12,
              "roughneck-rifle":.4}.get(name,1.9)
    to = x*c+z*s, y+.04*height, z*c-x*s
    at = tuple(v+dist*d for v,d in zip(to,(sin(az)*cos(el),sin(el),cos(az)*cos(el))))
    w,h = size
    if preview and not scale:
        w,h = w//2,h//2
    bone = "hips" if name in ("roughneck","carry") else "base"
    bend = (pose if name=="carry" else "") + f"{bone}:0,{yaw},0"
    # See _grey.stage for the equal and opposite rotations.
    bend += f";{bone}:180,0,0;stage:180,0,0"
    vec = lambda p: ",".join("%.6f"%v for v in p)
    jobs.append((stem,["cargo","das","shot",f"pack={root}/{pack}.pack",f"shape={shape}",
                       "at="+vec(at),"to="+vec(to),f"size={w}x{h}","sun=32","look=faded",
                       "bend="+bend,"name=grey-"+stem],scale))


def shots(name):
    if name in ("roughneck","carry"):
        target = (-.135,1,-.198) if name=="carry" else (0,.974,0)
        for label,a in angles:
            distance = 2.84 if name=="carry" and label in ("side","back") else 2.63
            view(name,label,a,distance,target,(640,640),10)
        if name=="carry":
            view(name,"40m",42,40,(.395,.95,.36),(240,1152),5)
            view(name,"grips",-24,1.8,(-.149,1.24,-.375),(712,560),-9)
    if name=="roughneck-rifle":
        for label,a in angles[:4]:
            view(name,label,a,1.14,(0,.044,-.412),(736,440),17)

    if name=="nipper":
        for label,a in [("front",32)]+angles[1:]:
            view(name,label,a,2.1,(.04,.525,.152),(752,536),10 if label=="side" else 14)
        view(name,"40m",42,40,(.53,.871,.478),(240,1152),6)
    if name.startswith("anvil"):
        up = name.endswith("planted")
        for label,a in angles:
            if up:
                angle = {"front":26, "back":149}.get(label,a)
                if label in ("back","rear"):
                    view(name,label,angle,13.45,(0,2.52,-.18),(752,648),19)
                else:
                    view(name,label,angle,12.55,(0,3.25,-.79),(752,648),19)
            else:
                if label in ("front","back"):
                    view(name,label,a,9.45,(0,.98,0),(792,528),21)
                else:
                    view(name,label,a,8.85,(0,1.42,0),(792,528),21)
        for distance in (40,100):
            view(name,f"{distance}m",42,distance,(.66,3.38 if up else 1.52,.59),(416,1152),12)
        if not up:
            view(name,"chain",92,1.7,(1.58,.63,-3.39),(640,576),4)


def lane(cpu, work):
    for stem,args,crop in work:
        if os.getenv("RESUME") and (directory/(stem+".png")).exists():
            continue
        print(stem,flush=True)
        run(["taskset","-c",cpu]+args,check=True)
        src = Path("target/reports/grey-"+stem+".png")
        dst = directory/(stem+".png")
        if crop:
            height = 320 if "anvil" in stem else 144
            run(["taskset","-c",cpu,"convert",src,"-gravity","center","-crop",
                 f"x{height}+0+0","+repage",dst],check=True)
        else:
            src.replace(dst)


for name in sys.argv[1:] or ["carry","roughneck","roughneck-rifle","nipper","anvil","anvil-planted"]:
    shots(name)
if os.getenv("SELECT"):
    jobs = [j for j in jobs if j[0].split("-")[-1] in os.getenv("SELECT").split()]
with ThreadPoolExecutor(max_workers=2) as pool:
    list(pool.map(lane,["8-11","12-15"],[jobs[::2],jobs[1::2]]))
