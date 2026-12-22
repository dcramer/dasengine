"""GPU review of the four models at level zero, including the private comparisons."""
from films import *
from PIL import ImageOps
import os
names=["rigger","site-office","bunkhouse","gas-rig"]
scale=[(4.53,1.26,-.31),(40,6,0),(15,2.33,0),(20,5.1,0)]
poses=["idle 0","open 2","idle 0","idle 0"]
rough="roughneck idle 0 {x},0,0 0 roughneck-rifle idle 0 {x},0,0 0"
other=["breaker","muster-hall","muster-hall","muster-hall"]
os.environ.update(SETTLE="6")
name,mode=sys.argv[1:3]
def pack(n):
    return ROOT/(n+".pack")


def montage(files,cols,w,path):
    images=[Image.open(f).convert("RGB") for f in files]
    h=round(w*images[0].height/images[0].width)
    out=Image.new("RGB",(cols*w,h*((len(files)+cols-1)//cols)))
    for i,im in enumerate(images):
        out.paste(im.resize((w,h),Image.Resampling.LANCZOS),(i%cols*w,i//cols*h))
    out.save(path,quality=94)


def lighting(n):
    if n=="bunkhouse":
        return "lamp 1.54,3.411,-2.916 1,.765,.443 8 3.2 lamp -1.54,3.411,-2.916 1,.765,.443 8 3.2"
    return ""


def review():
    ix=names.index(name)
    d,h,z=scale[ix]
    out=ROOT/name/mode
    out.mkdir(exist_ok=True,parents=True)
    a,b=poses[ix].split()
    lines=[]
    for j,(az,el) in enumerate(((31,24),(0,4),(88,10),(-139,23),(-32,54),(180,5))):
        lines.append(camera(out/f"v{j}.png",name,a,b,az,el,d,(0,h,z),also=lighting(name)))
    near=[[(0,1.763,-.85),(-1.08,.87,-1.047),(.54,1.636,-.66)],[(4.173,2.85,-9.86),(-1.26,2.36,-.944),(0,11.841,-5.892)],[(1.398,2.122,-2.772),(3.717,2.821,-3.568),(.71,.89,-3.552)],[(2.288,2.759,-4.657),(4.064,4.225,-3.884),(-2.176,2.663,-4.674)]][ix]
    for j,point in enumerate(near):
        lines.append(camera(out/f"detail{j}.png",name,a,b,13,8,.54,point,also=lighting(name)))
    for teamname in list(COLORS)[:4]:
        lines.append(camera(out/f"{teamname}.png",name,a,b,38,53,60,(0,h,z),team=teamname))
    render(lines,[pack(name)],760,640)
    n=other[ix]
    spacing=[3.45,28,18,19][ix]
    width=spacing*3.75
    centre=(0,[1.3,6,5,5][ix],0)
    entries=f"{n} - 0 {-spacing*.71},0,0 0 {name} {a} {b} {spacing*.215},0,0 0 "+rough.format(x=spacing*.984)
    os.environ.update(MASKS="1")
    lines=[]
    for key,tint in (("black","black"),("neighbours",COLORS["blue"])):
        eye=(.02,centre[1]+width*.163,-width*.374)
        lines.append(f"{out}/{key}.png {vec(eye)} {vec(centre)} 0 .9 .4,.8,-.45 {tint} {entries}")
    render(lines,[pack(name),pack(n),pack("roughneck")],1160,500)
    mask=ImageOps.grayscale(Image.open(out/"black.png")).point(lambda v:255 if v>59 else 0)
    mask.save(out/"black.png")
    montage([out/"black.png",out/"neighbours.png"],1,710,out/"line.jpg")
    ImageOps.grayscale(Image.open(out/"v0.png")).save(out/"grey.png")
    montage([out/f"v{j}.png" for j in range(6)]+[out/f"detail{j}.png" for j in range(len(near))],3,360,out/"look.jpg")
    colors=[]
    for teamname in list(COLORS)[:4]:
        im=Image.open(out/f"{teamname}.png")
        r=int(d*6+5)
        colors.append(out/f"{teamname}-crop.png")
        im.crop((380-r,320-r,380+r,320+r)).save(colors[-1])
    montage(colors,4,165,out/"sides.jpg")


if __name__=="__main__":
    review()
