"""Full-size line-up and a closer view of the workers from the same yard."""
from films import *
import os

out=ROOT/"first-base"
out.mkdir(exist_ok=True)
packs=[ROOT/(name+".pack") for name in ("roughneck","rigger","site-office","bunkhouse","gas-rig")]
os.environ.update(SETTLE="23")
# Place near and far objects inside a shallow arc, with an unobstructed ramp.
yard="site-office open 2 0,0,5 0 gas-rig open 2 -20.7,0,-1 -22 bunkhouse idle 0 19.12,0,-3 18"
yard+=" rigger idle 1 4.6,0,-14 23 roughneck idle 1 1.93,0,-14 -4 roughneck-rifle idle 1 1.93,0,-14 -4"
yard+=" "+" ".join(f"lamp {x},5.391,{z} 1,.82,.6 28 7" for x in (-3.51,3.51) for z in (-1.44,2.174,5.788))
lines=[f"{out}/yard.png 1,20,-44 0,4.5,-1 0 .666 .49,.79,-.64 {COLORS['blue']} {yard}",
       f"{out}/workers.png 2.9,1.83,-19.7 3.16,1.29,-14 0 .703 .49,.79,-.64 {COLORS['blue']} {yard}"]
render(lines,packs,2220,1152)
for key in ("yard","workers"):
    image=Image.open(out/(key+".png")).convert("RGB")
    image.resize((1120,581),Image.Resampling.LANCZOS).save(out/(key+".jpg"),quality=95)
