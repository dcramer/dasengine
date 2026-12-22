"""Film the paired shapes with fixed ground indices every half metre."""
from films import *
import os

durations=dict(idle=120,walk=36,run=16,sprint=14,aim=24,fire=3,reload=36,fall=45)
speed=dict(walk=1.35,run=6.5,sprint=8.775)
angles=((14,6),(90,5),(176,9),(22,78))
out=ROOT/os.getenv("ROUND","roughneck/drill")
out.mkdir(parents=True,exist_ok=True)
pack=Path(os.getenv("PACK",ROOT/"roughneck.pack"))
trial="ROUND" in os.environ
size=218 if trial else 386
frames=out/"frames"
frames.mkdir(exist_ok=True)
jobs=[]
for take,n in durations.items():
    if sys.argv[1:] and take not in sys.argv[1:]:
        continue
    count=(10 if trial else max(n//2,16)) if take not in ("fire","sprint","run") else (12 if take=="fire" else n)
    steps=[]
    for i in range(count+1):
        t=n*i/(count*30)
        z=-speed.get(take,0)*t
        # The scene follows the soldier. Each painted index stays in place.
        marks=" ".join(f"mark 0,-.005,{j*.5-z} 2,.012,.019 .79,.68,.39 0"
                       for j in range(-15,6) if abs(j*.5-z)<2.51)
        row=[]
        for j,(a,el) in enumerate(angles):
            file=frames/f"{take}-{j}-{i:03}.png"
            target=(0,.94,-.353) if take!="fall" else (0,.89,.47)
            extra=f"roughneck-rifle {take} {t} 0,0,0 0 {marks}"
            row.append(camera(file,"roughneck",take,t,a,el,3.52 if take=="fall" else 3.26,
                              target,team="neutral" if trial else "blue",also=extra))
        steps.append(row)
    jobs.append((take,n,steps))
render([line for _,_,steps in jobs for row in steps for line in row],[pack],size,size)
for take,n,steps in jobs:
    pictures=[]
    sheet=Image.new('RGB',(size*4,5*size))
    for i,row in enumerate(steps):
        frame=Image.new("RGB",(2*size,2*size+24),(22,27,31))
        for j,line in enumerate(row):
            p=Image.open(line.split()[0]).convert("RGB")
            frame.paste(p,(size*(j%2),size*(j//2)))
            for k in range(5):
                if i==round((len(steps)-1)*k/4):
                    sheet.paste(p,(j*size,k*size))
        ImageDraw.Draw(frame).text((10,size*2+5),
            f"ROUGHNECK    /    {take.upper()}    {n*i/30/(len(steps)-1):.3f} s    "+("1/6 speed" if take=="fire" else ""),fill="#f9c36c")
        pictures.append(frame)
    sheet.thumbnail((1112,1390))
    sheet.save(out/(take+".jpg"),quality=93)
    if take in ("idle","walk","run","sprint","fire"):
        pictures.pop()
    else:
        pictures+=pictures[-1:]*max(2,len(pictures)//4)
    gif(out/(take+".gif"),pictures,len(pictures)*n/(30*(len(steps)-1))*(6 if take=="fire" else 1))
