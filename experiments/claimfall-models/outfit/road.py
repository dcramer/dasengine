"""A service road test with the Roughneck's packed pace on the lowered centre lane."""
from films import *
import os
out=ROOT/"bunkhouse/films"
frames=out/"cross"
frames.mkdir(parents=True,exist_ok=True)
lines=[]
os.environ.update(SETTLE="4")
for i in range(161):
    t=i/12
    desc=min(2.5,t)
    rise=max(0,min(2.5,t-10.8))
    walk=max(0,min(t-2.5,8.3))
    pose=f"walk {walk%1.2}" if 0<walk<8.3 else "idle 0"
    man=f"{pose} 0,0,{5.57-1.35*walk} 0"
    also=f"roughneck {man} roughneck-rifle {man}"
    lines.append(camera(frames/f"step{i}.png","bunkhouse","rise" if rise else "sink",rise or desc,63,21,12.1,(0,1.589,0),ground=-.035,also=also))
render(lines,[ROOT/"bunkhouse.pack",ROOT/"roughneck.pack"],560,334)
pics=[Image.open(l.split()[0]).convert("RGB") for l in lines]
gif(out/"cross.gif",pics,len(pics)/12)
im=Image.new("RGB",(996,591))
for j,k in enumerate((0,16,31,50,80,104,129,145,160)):
    im.paste(pics[k].resize((332,197)),(332*(j%3),197*(j//3)))
im.save(out/"cross.jpg",quality=95)
