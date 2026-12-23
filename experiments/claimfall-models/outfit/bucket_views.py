"""Render one round from the packed model in the GPU review driver."""
from films import *
import os

NAME="bucket"
out=ROOT/NAME/sys.argv[1]
out.mkdir(exist_ok=True,parents=True)
pack=ROOT/"bucket.pack"
os.environ["SETTLE"]="6"


def sheet(files,w,h,n,name):
    pic=Image.new("RGB",(n*w,((len(files)+n-1)//n)*h))
    for j,f in enumerate(files):
        with Image.open(out/f) as im:
            pic.paste(im.resize((w,h),Image.Resampling.LANCZOS),(j%n*w,j//n*h))
    pic.save(out/(name+".jpg"),quality=95)


def views():
    os.environ["MASKS"]="1"
    lines=[]
    size=980 if sys.argv[1] in ("r5","final") else 680
    near=[(-7,4,(0,1.709,-.218)),(-46,8,(-.061,1.391,-.247)),
          (27,16,(.138,1.113,-.515)),(164,9,(.01,1.38,.49)),
          (-42,8,(-.255,.48,-.164)),(69,25,(.163,1.669,-.074))]
    for i,(a,e,at) in enumerate(near):
        lines.append(camera(out/f"c{i}.png",NAME,"idle",0,a,e,.504,at))
    for i,(a,e) in enumerate(((0,5),(90,4),(180,9),(26,71),(-34,8),(146,11))):
        for d,prefix in ((5,"v"),(40,"f"),(2.67,"h")):
            line=camera(out/f"{prefix}{i}.png",NAME,"idle",0,a,e,d,(0,.97,-.046))
            lines.append(line)
        lines.append(line.replace(COLORS["blue"],"black").replace(f"h{i}.png",f"b{i}.png"))
    for k in list(COLORS)[:4]:
        lines.append(camera(out/f"{k}.png",NAME,"idle",0,32,51,3,(0,.99,-.036),team=k))
    render(lines,[pack],size,size)
    for i in range(6):
        p=out/f"b{i}.png"
        Image.open(p).convert("L").point(lambda v:255 if v>59 else 0).save(p)
        p=out/f"f{i}.png"
        x=size//2
        Image.open(p).crop((x-50,x-50,x+50,x+50)).save(out/f"far{i}.png")
    for p,s,n,label in (("h",322,3,"forms"),("v",217,6,"five"),("b",116,6,"black"),
                        ("far",100,6,"forty"),("c",340,3,"close")):
        sheet([f"{p}{i}.png" for i in range(6)],s,s,n,label)
    sheet([f"{k}.png" for k in list(COLORS)[:4]],351,351,4,"teams")


if __name__=="__main__":
    views()
