"""Batch level-zero playback using review.rs. Input distances are in metres."""
from pathlib import Path
from subprocess import run
from math import cos,sin,radians
from PIL import Image, ImageDraw
import sys

ROOT=Path("target/outfit")
YARD=ROOT/"review/out/release/yard"
COLORS={"blue":".18,.52,.98","red":".96,.19,.14","teal":".06,.82,.73",
        "yellow":"1,.84,.07","neutral":"1,1,1"}


def render(lines,packs,width=512,height=366):
    run([YARD,str(width),str(height),*packs],input="\n".join(lines)+"\n",text=True,check=True)


def vec(p):
    return ",".join("%.6f"%x for x in p)


def polar(a,el):
    a,el=map(radians,(a,el))
    return sin(a)*cos(el),sin(el),-cos(a)*cos(el)


def camera(path,model,take,seconds,a,el,dist,target,ground=0,team="blue",also="",sun=None):
    point=tuple(x+y*dist for x,y in zip(target,polar(a,el)))
    light=polar(a+15,max(6,min(64,el+14))) if sun is None else sun
    return f"{path} {vec(point)} {vec(target)} {ground} .9 {vec(light)} {COLORS[team]} {model} {take} {seconds} 0,0,0 0 {also}"


def gif(path,frames,seconds):
    n=len(frames)
    times=[10*(round(100*seconds*(i+1)/n)-round(100*seconds*i/n)) for i in range(n)]
    frames[0].save(path,save_all=True,append_images=frames[1:],loop=0,duration=times,optimize=False)


def play(model,clips,dist,at):
    out=ROOT/model
    directory=out/"checks"
    directory.mkdir(exist_ok=True)
    paths=[]
    series=[]
    for name,duration in clips.items():
        shape="anvil-planted" if name=="stow" else model
        count=max(8,round(5*duration))
        strip=[]
        for i in range(count+1):
            pair=[]
            for a,el in ((170,7),(139,76)):
                file=directory/f"{name}-{i}-{a}.png"
                pair.append(file)
                aim=at if name!="heal" else (0,.13,-1.55)
                paths.append(camera(file,shape,name,duration*i/count,a,el,dist,aim,
                                    -12 if name in ("heal","cruise","hover") else 0))
            strip.append(pair)
        series.append((name,duration,strip))
    render(paths,[ROOT/(model+".pack")],368,300)
    sample=[]
    for name,duration,strip in series:
        frames=[]
        for i,pair in enumerate(strip):
            frame=Image.new("RGB",(736,326),(25,29,34))
            for j,file in enumerate(pair):
                with Image.open(file) as src:
                    frame.paste(src,(368*j,0))
            ImageDraw.Draw(frame).text((10,306),f"{model}    /    {name}    /    {duration*i/(len(strip)-1):.2f} s        Rear and overhead",fill="#f5c267")
            frames.append(frame)
        gif(directory/(name+".gif"),frames,duration+.15)
        sample.extend(frames[i] for i in (0,len(frames)//2,len(frames)-1))
    sheet=Image.new("RGB",(3*362,161*len(series)))
    for i,pic in enumerate(sample):
        sheet.paste(pic.resize((362,161)),(i%3*362,i//3*161))
    sheet.save(out/"sweep.jpg",quality=92)


def bus():
    out=ROOT/"medlift"
    for label,clip,a,dist,aim,el,n,duration,reverse in [
            ("swivel","flight",67,17,(0,2.48,.11),24,16,1.8,True),
            ("ramp-cycle","open",153,12.85,(0,2,2.61),16,16,1.8,True),
            ("gear","lift",110,14.1,(0,1.42,.26),-9,14,1.5,True),
            ("breathe","hover",35,17,(0,2.31,-.33),7,24,3,False),
            ("boarding","board",149,17,(0,2.528,.813),14,32,4,False),
            ("ray","heal",29,16.2,(0,.14,-1.32),-13,16,2,False)]:
        (out/label).mkdir(exist_ok=True)
        paths=[out/label/f"{label}{i:02d}.png" for i in range(n+1)]
        render([camera(p,"medlift",clip,i*duration/n,a,el,dist,aim,-10 if clip in ("flight","hover","heal") or el<0 else 0) for i,p in enumerate(paths)],
               [ROOT/"medlift.pack"],674,456)
        frames=[Image.open(p).convert("RGB") for p in paths]
        if reverse:
            frames+=frames[-2:0:-1]
        elif clip=="board":
            frames+=frames[-1:]*5
        else:
            frames.pop()
        gif(out/(label+".gif"),frames,duration*len(frames)/n)


if __name__=="__main__":
    if "fleet" in sys.argv:
        play("breaker",dict(stand=3,walk=1.6,shot=1.5,run=16/30),3.53,(0,1.1,0))
        play("anvil",dict(deploy=4,recoil=14/30,stow=4),14,(0,2.53,-1.04))
        play("medlift",dict(hover=3,cruise=2,flight=1.8,land=1.8,open=1.8,close=1.8,
                            lift=1.5,lower=1.5,heal=2,board=4),20,(0,2.86,0))
        bus()
