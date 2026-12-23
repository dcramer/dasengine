"""Close inspection of the drill slide, three shots and reload at quarter speed."""
from shaft_views import *
os.environ["SETTLE"]="6"
frames=out/"action"
frames.mkdir(exist_ok=True)
lines=[]
for i in range(91):
    take="fire" if i<18 else "reload"
    t=i%6/60 if i<18 else (i-18)/60
    target=(.05,1.32,-.692) if i<18 else (-.006,1.231,-.701)
    lines.append(camera(frames/f"{i}.png",NAME,take,t,63 if i<18 else 12,5,
                        1.47,target))
render(lines,[pack],606,398)
seq=[Image.open(p.split()[0]).convert("RGB") for p in lines]
gif(out/"mechanism.gif",seq,len(seq)/15)
sheet([lines[i].split()[0] for i in (0,2,4,18,34,43,51,62,86)],303,199,3,"mechanism")
