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
    size=1000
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
    if size>=1000:
        # One constant camera for every tint at each range.
        for tint in teams:
            for j,(a,e) in enumerate(angles[:4]):
                for d,label in ((5,"medium"),(40,"farther")):
                    lines.append(camera(out/f"{label}-{tint}-{j}.png",name,"idle",0,a,e,d,(0,1.014,-.099),team=tint))
            for j,(a,e,at) in enumerate([near[1],near[4],near[3],(-18,67,(-.554,1.821,-.11))]):
                lines.append(camera(out/f"swap-{tint}-{j}.png",name,"idle",0,a,e,.502,at,team=tint))
        for i,(a,e,at) in enumerate([(50,4,(.49,1.588,-.261)),(-60,4,(-.666,1.528,-.137)),
                                 (-12,13,(-.562,1.574,-.47)),(151,10,(.146,1.754,.238)),
                                 (5,21,(.09,1.881,-.384)),(103,9,(.369,1.175,-.326))]):
            lines.append(camera(out/f"p{i}.png",name,"idle",0,a,e,.5,at))
    close=[(15,2,(.258,.463,-.226)),(46,18,(.394,.112,-.096)),
           (41,3,(.523,1.374,-.157)),(-163,26,(-.189,1.752,.132)),
           (-38,16,(-.585,1.201,-.809)),(26,11,(.544,1.589,-.229)),
           (0,-1,(0,1.818,-.462)),(-24,39,(.022,1.958,-.39)),
           (-8,14,(-.548,1.659,-.31)),(-48,3,(-.393,.913,-.51)),
           (-30,68,(-.445,1.26,-.597)),(73,23,(.412,.143,-.025))]
    for i,(a,e,at) in enumerate(close):
        lines.append(camera(out/f"repair{i}.png",name,"idle",0,a,e,.502,at))
    for j,t in enumerate((.22,.33,.43,.56,.78,1)):
        lines.append(camera(out/f"release{j}.png",name,"fall",1.5*t,5,57,3.1,(0,.81,.356)))
    for j,t in enumerate((.073,.181,.223,.268)):
        lines.append(camera(out/f"glove{j}.png",name,"fall",1.5*t,12,-8,.685,(-.217,.854,-.572)))
    render(lines,[pack],size,size)
    sheet([f"glove{j}.png" for j in range(4)],392,392,4,"grip")
    sheet([f"repair{i}.png" for i in range(len(close))],414,414,3,"repairs")
    sheet([f"release{j}.png" for j in range(6)],330,330,3,"release")
    # Both packs export the same shape name, so draw them in separate runs.
    for key,source in (("clean",ROOT/(name+"-clean.pack")),("worn",pack)):
        render([camera(out/f"{key}{i}.png",name,"idle",0,a,el,d,(0,1.014,-.099))
                for i,(a,el,d) in enumerate(((12,9,2.93),(8,8,10),(27,58,2.97)))],
               [source],size,size)
    for i,label in enumerate(("before-after","ten","overhead")):
        paths=[]
        for key in ("clean","worn"):
            file=out/f"{key}{i}.png"
            if i==1:
                Image.open(file).crop((361,361,639,639)).save(file)
            paths.append(file.name)
        n=278 if i==1 else 860
        sheet(paths,n,n,2,label)
    if size>=1000:
        sheet([f"p{i}.png" for i in range(6)],361,361,3,"detail")
        for label,s in (("medium",221),("farther",85),("swap",273)):
            paths=[]
            for tint in teams:
                for i in range(4):
                    p=out/f"{label}-{tint}-{i}.png"
                    if label=="farther":
                        image=Image.open(p)
                        p=out/("crop-"+p.name)
                        x=size//2
                        image.crop((x-42,x-42,x+43,x+43)).save(p)
                    paths.append(p.name)
            sheet(paths,s,s,4,label)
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
