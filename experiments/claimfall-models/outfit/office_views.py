from films import *
from _office_route import eye
import os

out=ROOT/"site-office"/sys.argv[1]
out.mkdir(exist_ok=True)
folder=out/"route"
folder.mkdir(exist_ok=True)
final=sys.argv[1]=="films"
n=108 if final else 12
os.environ.update(SETTLE="5")
bulbs=" ".join(f"lamp {x},5.39,{z} 1,.848,.659 28 7.6"
               for x in (-3.51,3.51) for z in (-6.44,-2.826,.788,4.402,8.016))
bulbs+=" lamp 1.21,3.13,5.21 1,.68,.41 12 4"
shots=[]
for i in range(n+1):
    a,b=eye(i/n)
    shots.append(f"{folder}/{i}.png {vec(a)} {vec(b)} 0 1.251 .25,.65,-.74 {COLORS['blue']} site-office open 2 0,0,0 0 {bulbs}")
for j,(at,target) in enumerate([((-5.06,2,15),(-5.06,2.76,10.35)),((4.173,2.91,-10.428),(4.173,2.91,-9.81)),
                 ((-1.259,2.768,-1.421),(-1.259,2.33,-.756)),((3,5.14,-24.54),(0,4,0))]):
    shots.append(f"{folder}/p{j}.png {vec(at)} {vec(target)} 0 1.14 .28,.61,{.76 if j==0 else -.76} {COLORS['blue']} site-office open 2 0,0,0 0 {bulbs}")
render(shots,[ROOT/"site-office.pack"],676,410)
frames=[Image.open(s.split()[0]).convert("RGB") for s in shots]
if final:
    gif(out/"walk.gif",frames[:n+1],10.9)
sheet=Image.new("RGB",(3*363,4*220))
for i,k in enumerate([0,.21,.34,.445,.52,.77,.89,1,-4,-3,-2,-1]):
    sheet.paste(frames[round(k*n) if k>=0 else k].resize((363,220)),(i%3*363,i//3*220))
sheet.save(out/"tour.jpg",quality=93)

if final:
    for label,params in (("works",("work",3)),("motors",("launch",4))):
        take,secs=params
        lines=[]
        for i in range(37):
            path=folder/f"{label}-{i:02}.png"
            if label=="works":
                lines.append(camera(path,"site-office",take,i*secs/36,58,3,5.82,(-.65,3.56,6.35),also=bulbs))
            else:
                lines.append(camera(path,"site-office",take,i*secs/36,27,-37,15,(8.786,3,-6.702),-16))
        render(lines,[ROOT/"site-office.pack"],576,426)
        gif(out/(label+".gif"),[Image.open(s.split()[0]).convert("RGB") for s in lines],secs)
        combined=Image.new("RGB",(3*332,246))
        for j in range(3):
            im=Image.open(lines[18*j].split()[0])
            combined.paste(im.resize((332,246)),(j*332,0))
        combined.save(out/(label+".jpg"),quality=94)
