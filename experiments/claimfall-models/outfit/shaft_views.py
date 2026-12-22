"""GPU inspection, with a matched camera, sun and ground plane on both suits."""
from films import *
import os
NAME="roughneck-2"
d=ROOT/NAME
out=d/sys.argv[1]
out.mkdir(exist_ok=True)
pack=ROOT/(NAME+".pack")
old=ROOT/"roughneck.pack"
os.environ["SETTLE"]="7"
compare="roughneck idle 0 -1.015,0,0 0 roughneck-rifle idle 0 -1.015,0,0 0 roughneck-2 idle 0 .97,0,0 0"
clips=dict(idle=108,walk=36,run=16,sprint=14,aim=24,fire=3,reload=36,fall=48)
pace=dict(walk=1.35,run=6.5,sprint=8.775)


def sheet(files,w,h,n,name):
    pic=Image.new("RGB",(n*w,((len(files)+n-1)//n)*h))
    for j,f in enumerate(files):
        im=Image.open(f).convert("RGB")
        pic.paste(im.resize((w,h),Image.Resampling.LANCZOS),(j%n*w,j//n*h))
    pic.save(out/(name+".jpg"),quality=94)


def views():
    lines=[]
    for i,(a,e) in enumerate(((-28,13),(0,2),(90,5),(-90,4),(152,11),(-33,61))):
        lines.append(camera(out/f"v{i}.png",NAME,"idle",0,a,e,3.18,(0,1.149,-.13)))
    for i,(a,e,at) in enumerate(((9,4,(0,1.822,-.565)),(-34,16,(-.545,1.799,-.108)),
                              (-24,7,(-.126,1.243,-.785)),(173,8,(0,1.473,.617)))):
        lines.append(camera(out/f"close{i}.png",NAME,"idle",0,a,e,.545,at))
    for color in list(COLORS)[:4]:
        lines.append(camera(out/f"{color}.png",NAME,"idle",0,31,47,40,(0,1.149,0),team=color))
    render(lines,[pack],850,850)
    sheet([out/f"v{i}.png" for i in range(6)],342,342,3,"sides")
    sheet([out/f"close{i}.png" for i in range(4)],369,369,2,"close")
    cards=[]
    for color in list(COLORS)[:4]:
        p=out/f"{color}-crop.png"
        Image.open(out/f"{color}.png").crop((376,376,474,474)).save(p)
        cards.append(p)
    sheet(cards,116,116,4,"teams")
    os.environ["MASKS"]="1"
    render([f"{out}/{key}.png -.013,1.726,-4.699 0,1.147,-.178 0 .607 -.31,.633,-.79 {tint} {compare}"
            for key,tint in (("pair",COLORS["blue"]),("black","black"))],[old,pack],1780,1036)
    p=out/"black.png"
    Image.open(p).convert("L").point(lambda v:255 if v>59 else 0).save(p)
    sheet([out/"pair.png",p],609,354,1,"compare")


def movies():
    final=sys.argv[1]=="films"
    os.environ["SETTLE"]="4"
    size=323 if final else 188
    frames=out/"frames"
    frames.mkdir(exist_ok=True)
    jobs={}
    for key,n in clips.items():
        count= min(32,n) if final else min(n,8)
        rows=[]
        for i in range(count+1):
            t=n*i/(30*count)
            row=[]
            for j,(a,e) in enumerate(((-12,7),(90,5),(192,12),(-27,72))):
                path=frames/f"{key}-{i:02d}-{j}.png"
                distance=4.21 if key=="fall" else 3.599
                delta=t*pace.get(key,0)
                marks=" ".join(f"mark 0,-.004,{delta+.5*z} 2.5,.01,.016 .87,.68,.34 0"
                       for z in range(-17,7) if abs(delta+.5*z)<3) if key in pace else ""
                row.append(camera(path,NAME,key,t,a,e,distance,(0,1.073,.26 if key=="fall" else -.176),also=marks))
            rows.append(row)
        jobs[key]=rows
    render([p for rows in jobs.values() for row in rows for p in row],[pack],size,size)
    summary=Image.new("RGB",(5*212,224*len(clips)))
    for k,(key,rows) in enumerate(jobs.items()):
        images=[]
        for i,row in enumerate(rows):
            im=Image.new("RGB",(size*2,size*2+22),(20,22,24))
            for j,line in enumerate(row):
                im.paste(Image.open(line.split()[0]).convert("RGB"),(j%2*size,j//2*size))
            ImageDraw.Draw(im).text((12,2*size+4),f"82    {key.upper()}   {clips[key]*i/30/(len(rows)-1):.2f}s",fill="#ffce81")
            images.append(im)
        for j in range(5):
            frame=images[round((len(images)-1)*j/4)]
            summary.paste(frame.resize((212,224)),(212*j,224*k))
        if final:
            step=clips[key]/30/(len(images)-1)
            if key in ("fall","aim","reload"):
                images+=[images[-1]]*7
            else:
                images.pop()
            gif(out/(key+".gif"),images,len(images)*step)
    summary.save(out/"motion.jpg",quality=95)


if sys.argv[-1]=="motion":
    movies()
else:
    views()
