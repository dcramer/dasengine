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
                angle,height,distance=a,el,dist
                lights=""
                file=directory/f"{name}-{i}-{a}.png"
                pair.append(file)
                aim=at if name!="heal" else (0,.13,-1.55)
                if model=="muster-hall":
                    lights=HALL_LIGHTS if name in ("pass","press") else ""
                    if name in ("open","close") and el<10:
                        # The rear wall is opaque. Watch the doors from inside.
                        aim=(0,3.232,-5.61)
                        angle,height,distance=179,3,5.628
                        lights=HALL_LIGHTS
                    if name=="pass":
                        aim=(2.35,1.934,1.49)
                        distance=.889 if el<10 else 1.852
                        angle=143 if el<10 else angle
                    if name=="press":
                        # The ram occupies the zenith. Look down past its front lip.
                        aim=(-4.55,3.214,5.723) if el<10 else (-4.55,2.978,5.144)
                        distance=1.973 if el<10 else 2.226
                        angle=166 if el<10 else 5
                        height=el if el<10 else 65
                    if name in ("launch","dock"):
                        aim=(0,6.674,0)
                paths.append(camera(file,shape,name,duration*i/count,angle,height,distance,aim,
                                    -12 if name in ("heal","cruise","hover") else 0,also=lights))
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


HALL_LIGHTS=" ".join(f"lamp {x},5.41,{z} 1,.825,.636 21 6.9" for x in (-2.683,2.683) for z in (-4.63,-1.683,1.579,4.919))
HALL_LIGHTS+=" lamp 0,3.23,4.581 1,.64,.34 10 4.9"


def tour():
    from _route import step
    folder=ROOT/"muster-hall"
    output=folder/"frames"
    output.mkdir(exist_ok=True)
    lines=[]
    names=[]
    for label,clip,secs,a,el,d,target in [
         ("gate","open",2.5,8,5,17,(0,3.311,-4.127)),
         ("ignition","launch",4,21,-62,6.45,(8.563,2.74,.324)),
         ("lift","launch",4,39,-37,32.7,(0,6.584,0)),
         ("landing","dock",4,-41,15,32.6,(0,6.172,0)),
         ("mill","press",2.8,7,6,3.01,(-4.55,3.278,5.715)),
         ("turnstile","pass",1.6,26,18,2.491,(2.35,1.777,1.491)),
         ("walk","open",11,0,0,0,None)]:
        paths=[]
        n=round(secs*10)
        for i in range(n+1):
            file=output/f"{label}{i:03d}.png"
            paths.append(file)
            if target is None:
                eye,focus=step(i/n)
                lines.append(f"{file} {vec(eye)} {vec(focus)} 0 1.19 .3,.55,-.72 {COLORS['blue']} muster-hall open 2.5 0,0,0 0 {HALL_LIGHTS}")
            else:
                lines.append(camera(file,"muster-hall",clip,secs*i/n,a,el,d,target,-20 if el<0 else 0,also=HALL_LIGHTS if el>=0 else ""))
        names.append((paths,label,secs))
    render(lines,[ROOT/"muster-hall.pack"],738,462)
    for paths,label,secs in names:
        frames=[Image.open(p).convert("RGB") for p in paths]
        if label=="gate":
            frames+=frames[-2:0:-1]
        gif(folder/(label+".gif"),frames,.1*len(frames))


def yard():
    # World positions, not a composite. The accepted Roughneck is 1.9 m.
    folder=ROOT/"muster-hall"
    actors="roughneck - 0 -1.7,0,-10.1 0 breaker stand 0 1.03,0,-10.66 0 "
    actors+="medlift hover 0 18.42,3.39,-4.2 18 anvil - 0 -10.153,0,-12.352 -34 "
    actors+="anvil-planted - 0 -19.721,0,-3.95 -24"
    render([camera(folder/"yard.png","muster-hall","open",2.5,2,17,32,(0,4.28,-4.31),also=actors+" "+HALL_LIGHTS)],
           [ROOT/(p+".pack") for p in ("muster-hall","roughneck","breaker","anvil","medlift")],2360,998)


if __name__=="__main__":
    if "yard" in sys.argv:
        yard()
    if "tour" in sys.argv:
        tour()
    if "hall" in sys.argv:
        play("muster-hall",dict(open=2.5,close=2.5,launch=4,dock=4,press=2.8,**{"pass":1.6}),32,(0,5.681,0))
    if "fleet" in sys.argv:
        play("breaker",dict(stand=3,walk=1.6,shot=1.5,run=16/30),3.53,(0,1.1,0))
        play("anvil",dict(deploy=4,recoil=14/30,stow=4),14,(0,2.53,-1.04))
    if "fleet" in sys.argv or "bus" in sys.argv:
        play("medlift",dict(hover=3,cruise=2,flight=1.8,land=1.8,open=1.8,close=1.8,
                            lift=1.5,lower=1.5,heal=2,board=4),20,(0,2.86,0))
        bus()
