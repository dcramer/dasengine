"""Compare both meshes at each nominal change distance, including the clumped tail."""
from films import *
from math import atan
from PIL import ImageOps, ImageFont
import os

out=ROOT/"range"
out.mkdir(exist_ok=True)
# target, width to allow, take and clock
views={"roughneck":((0,.94,-.21),2.74,"idle",1),
       "roughneck-rifle":((0,.065,-.4),1.69,"-",0),
       "breaker":((0,1.12,-.18),3.25,"stand",.5),
       "anvil":((0,1.52,0),10.8,"-",0),
       "anvil-planted":((0,2.67,-.44),12,"-",0),
       "medlift":((0,2.82,0),18,"hover",1),
       "muster-hall":((0,5.51,0),32,"open",2.5)}
size=512
os.environ.update(SETTLE="5",MASKS="1")
for pack in sys.argv[1:]:
    path=ROOT/(pack+".pack")
    lines=run([YARD,"32","32",path],input="",text=True,stdout=-1,check=True).stdout
    (out/(pack+".ranges")).write_text(lines)
    changes={}
    for line in lines.splitlines():
        if line.startswith("range "):
            _,name,i,dist=line.split()
            changes.setdefault(name,[]).append(float(dist))
    cameras=[]
    for name,distances in changes.items():
        if len(distances)<2:
            continue
        target,span,take,t=views[name]
        for i,d in enumerate(distances[:-1]):
            # Keep the whole shape for near cuts, then use the centre 512
            # pixels of a 1440-line view with a 0.9 rad vertical angle.
            near=d<span*.95
            width=span*(2.7 if d<span*.35 else 2.1 if name=="roughneck" and near else 1.55 if near else 1.1)
            fov=2*atan(max(.171762,width/(2*d)))
            az=69 if name.endswith("rifle") else 34
            if name=="anvil-planted" and near:
                az=71
            pitch=(-88 if d<span*.35 else 75 if near else 29) if name=="medlift" else (15 if near else 29)
            eye=tuple(x+y*d for x,y in zip(target,polar(az,pitch)))
            for label,tint in [("paint",COLORS["blue"]),("mask","black")]:
                for j in (i,i+1):
                    file=out/f"{name}-{i}-{j}-{label}.png"
                    extra=""
                    if name=="roughneck":
                        gun=next(k for k,limit in enumerate(changes["roughneck-rifle"]) if d<=limit)
                        extra=f" roughneck-rifle@{gun} {take} {t} 0,0,0 0"
                    cameras.append(f"{file} {vec(eye)} {vec(target)} -90 {fov} {vec(polar(az+16,58))} {tint} {name}@{j} {take} {t} 0,0,0 0{extra}")
    render(cameras,[path],size,size)
    for name,distances in changes.items():
        if len(distances)<2:
            continue
        cell=274
        sheet=Image.new("RGB",(4*cell+12,(cell+30)*(len(distances)-1)+39),(23,27,30))
        draw=ImageDraw.Draw(sheet)
        font=ImageFont.truetype("DejaVuSansMono.ttf",16)
        draw.text((8,6),f"{name.upper()}   /   PAINT    fine → coarse                             OUTLINE    fine → coarse",font=font,fill="#ffc354")
        for i,d in enumerate(distances[:-1]):
            y=36+(cell+30)*i
            draw.text((8,y),f"L{i} → L{i+1}    {d:.2f} m",font=font)
            for k,label in enumerate(("paint","mask")):
                for j in (i,i+1):
                    im=Image.open(out/f"{name}-{i}-{j}-{label}.png").convert("RGB")
                    if label=="mask":
                        im=ImageOps.grayscale(im).point(lambda v: 255 if v>59 else 0).convert("RGB")
                    width=min(size,max(cell,round(span*1500/d)))
                    margin=(size-width)//2
                    im=im.crop((margin,margin,margin+width,margin+width)).resize((cell,cell),Image.Resampling.LANCZOS)
                    sheet.paste(im,((k*2+j-i)*(cell+3),y+24))
        sheet.save(out/(name+".jpg"),quality=95)
