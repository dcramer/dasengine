"""A two-camera contact print and full-speed engine reel of the relief watch."""
from relief_views import *
from subprocess import Popen,PIPE

clips=dict(idle=120,walk=36,run=16,sprint=14,aim=24,fire=3,reload=36,fall=45)
speed=dict(walk=1.35,run=6.5,sprint=8.775)
trial=out.name!="films"
folder=out/"frames"
folder.mkdir(exist_ok=True)
size=238 if trial else 512
os.environ["SETTLE"]="4"
shots=[]
timeline=[]
stills=[]
for k,n in clips.items():
    times=sorted({round(i*n/4) for i in range(5)}) if trial else range(n+1)
    seq=[]
    for i in times:
        seq.append((k,i))
        t=i/30
        z=speed.get(k,0)*t
        ground=" ".join(f"mark 0,-.004,{z+.5*j} 2.5,.01,.016 .84,.62,.24 0"
                        for j in range(-18,8) if abs(z+.5*j)<3) if k in speed else ""
        angles=((13,7),(-86,7))
        at=(0,1,-.249)
        dist=2.99
        if k in ("aim","fire","reload"):
            angles=((-34,8),(43,8))
            at=(0,1.36,-.46)
            dist=2.209
        if k=="fall":
            angles=((7,26),(-82,8))
            at=(0,.951,.471)
            dist=3.73
        for j,(a,e) in enumerate(angles):
            file=folder/f"{k}-{i:03d}-{j}.png"
            shots.append(camera(file,name,k,t,a,e,dist,at,also=ground))
    stills.extend((k,round(j*n/4)) for j in range(5))
    repeats=dict(walk=2,run=4,sprint=5,fire=10).get(k,1)
    timeline+=seq[:-1]*repeats
    if k in ("fall","aim"):
        timeline+=[seq[-1]]*(20 if k=="fall" else 6)
render(shots,[pack],size,size)


def frame(k,i):
    im=Image.new("RGB",(size*2,size+32),(20,24,27))
    for j in range(2):
        with Image.open(folder/f"{k}-{i:03d}-{j}.png") as c:
            im.paste(c,(size*j,0))
    speed_label=(f"     {speed[k]:.2f} m/s" if k in speed else "")
    ImageDraw.Draw(im).text((14,size+8),f"ROUGHNECK  03      /      {k.upper()}     {i/30:.2f} s{speed_label}",fill="#f6cd82")
    return im


pic=Image.new("RGB",(5*290,8*164))
for i,key in enumerate(stills):
    pic.paste(frame(*key).resize((290,164)),(290*(i%5),164*(i//5)))
pic.save(out/"motion.jpg",quality=95)
if not trial:
    stream=Popen(["ffmpeg","-v","error","-y","-f","rawvideo","-pix_fmt","rgb24",
                  "-s",f"{size*2}x{size+32}","-r","30","-i","-","-threads","6",
                  "-pix_fmt","yuv420p","-crf","15","-movflags","+faststart",out/"roughneck-3.mp4"],stdin=PIPE)
    small=[]
    for i,key in enumerate(timeline):
        image=frame(*key)
        stream.stdin.write(image.tobytes())
        if i%2==0:
            small.append(image.resize((448,238),Image.Resampling.LANCZOS))
    stream.stdin.close()
    assert stream.wait()==0
    gif(out/"roughneck-3.gif",small,len(timeline)/30)
