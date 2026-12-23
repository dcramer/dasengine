"""Packed Roughneck inspections at fixed range, including side paint coverage."""
from films import *
import os
from PIL import ImageChops

name="roughneck-3"
out=ROOT/name/sys.argv[1]
out.mkdir(exist_ok=True,parents=True)
pack=ROOT/(name+".pack")
os.environ["SETTLE"]="6"
teams=list(COLORS)[:4]


def sheet(files,w,h,n,key):
    pic=Image.new("RGB",(n*w,((len(files)+n-1)//n)*h))
    for j,f in enumerate(files):
        with Image.open(out/f) as im:
            pic.paste(im.resize((w,h),Image.Resampling.LANCZOS),(j%n*w,j//n*h))
    pic.save(out/(key+".jpg"),quality=95)


def views():
    os.environ["MASKS"]="1"
    lines=[]
    size=1000 if sys.argv[1] in ("r4","final") else 680
    near=[(-6,4,(0,1.79,-.448)),(-21,16,(-.565,1.637,-.325)),
          (25,16,(.478,1.216,-.45)),(151,14,(.041,1.612,.354)),
          (-81,1,(-.542,1.082,-.257)),(26,15,(0,1.539,-.399))]
    for i,(a,e,at) in enumerate(near):
        lines.append(camera(out/f"c{i}.png",name,"idle",0,a,e,.502,at))
    angles=[(0,4),(-90,6),(180,9),(26,60),(22,10),(-145,12),(-26,7),(85,6)]
    for i,(a,e) in enumerate(angles):
        for d,prefix in ((5,"v"),(40,"f"),(2.97,"h")):
            line=camera(out/f"{prefix}{i}.png",name,"idle",0,a,e,d,(0,1.014,-.099),team=teams[i%4] if prefix!="h" else "blue")
            lines.append(line)
        lines.append(line.replace(COLORS["blue"],"black").replace(f"h{i}.png",f"b{i}.png"))
    for k in teams:
        lines.append(camera(out/f"{k}.png",name,"idle",0,26,60,2.97,(0,1.014,-.099),team=k))
    render(lines,[pack],size,size)
    for i in range(len(angles)):
        p=out/f"b{i}.png"
        Image.open(p).convert("L").point(lambda v:255 if v>59 else 0).save(p)
        p=out/f"f{i}.png"
        x=size//2
        Image.open(p).crop((x-50,x-50,x+50,x+50)).save(out/f"far{i}.png")
    for p,s,n,label in (("h",311,4,"forms"),("v",166,8,"five"),("b",115,8,"black"),
                        ("far",100,8,"forty"),("c",342,3,"close")):
        sheet([f"{p}{i}.png" for i in range(len(near) if p=="c" else len(angles))],s,s,n,label)
    sheet([f"{k}.png" for k in teams],370,370,4,"teams")
    mask=Image.open(out/"b3.png").convert("L")
    red,blue=[Image.open(out/(k+".png")).convert("RGB") for k in teams[:2]]
    diff=ImageChops.difference(red,blue).getchannel("R")
    print("Overhead silhouette in side paint",sum(diff.histogram(mask=ImageChops.invert(mask))[36:])/mask.histogram()[0])


def compare():
    os.environ["MASKS"]="1"
    same="roughneck idle 0 1.89,0,0 0 roughneck-rifle idle 0 1.89,0,0 0 roughneck-2 idle 0 0,0,0 0 roughneck-3 idle 0 -1.89,0,0 0"
    render([f"{out}/{file}.png 0,1.79,-6.03 0,1.017,-.115 0 .434 .33,.63,-.79 {tint} {same}"
            for file,tint in (("three",COLORS["blue"]),("cut","black"))],
           [ROOT/"roughneck.pack",ROOT/"roughneck-2.pack",pack],2450,1000)
    p=out/"cut.png"
    Image.open(p).convert("L").point(lambda v:255 if v>59 else 0).save(p)
    sheet(["three.png","cut.png"],976,398,1,"comparison")


if __name__=="__main__":
    views()
    compare()
