"""One reel at 30 fps with a second camera and distance marks on the ground."""
from bucket_views import *
from PIL import ImageFont
from subprocess import Popen, PIPE

clips=dict(idle=108,walk=36,run=16,sprint=14,aim=24,fire=3,reload=36,fall=48)
pace=dict(walk=1.35,run=6.5,sprint=8.775)
preview=sys.argv[1]!="films"
size=244 if preview else 512
frames=out/"frames"
frames.mkdir(exist_ok=True)
lines=[]
sequence=[]
os.environ["SETTLE"]="3" if preview else "5"
for k,n in clips.items():
    times=[round(n*t) for t in (.08,.167,.32,.55,.754,1)] if preview else range(n+1)
    ids=[]
    for i in times:
        t=i/30
        delta=t*pace.get(k,0)
        marks=" ".join(f"mark 0,-.004,{delta+.5*z} 2.5,.01,.016 .87,.68,.34 0"
                       for z in range(-17,7) if abs(delta+.5*z)<3) if k in pace else ""
        angles=((2,3),(81,7)) if k!="fall" else ((-13,21),(74,12))
        if k in ("aim","fire","reload"):
            angles=((-44,6),(36,11))
        for j,(a,e) in enumerate(angles):
            path=frames/f"{k}-{i:03d}-{j}.png"
            at=(0,.94,.05)
            dist=2.69
            if k=="fall":
                at=(0,.84,.199)
                dist=3.72
            if k in ("aim","reload","fire"):
                dist=2.06
                at=(0,1.28,-.211)
            lines.append(camera(path,NAME,k,t,a,e,dist,at,also=marks))
        ids.append((k,i))
    if k in ("walk","run","sprint","fire") and not preview:
        ids=ids[:-1]*dict(walk=2,run=4,sprint=4,fire=9)[k]
    if k=="fall" and not preview:
        ids+=[ids[-1]]*21
    sequence.extend(ids)
render(lines,[pack],size,size)


def frame(k,i):
    image=Image.new("RGB",(size*2,size+32),(36,35,33))
    for j in range(2):
        with Image.open(frames/f"{k}-{i:03d}-{j}.png") as cam:
            image.paste(cam,(j*size,0))
    ImageDraw.Draw(image).text((16,size+8),f"BUCKET    /    {k.upper()}     {i/30:.2f} s",fill="#ffdc85")
    return image


if preview:
    preview_sheet=Image.new("RGB",(6*276,8*156))
    for j,pair in enumerate(sequence):
        preview_sheet.paste(frame(*pair).resize((276,156)),(276*(j%6),156*(j//6)))
    preview_sheet.save(out/"acting.jpg",quality=94)
else:
    stream=Popen(["ffmpeg","-v","error","-y","-f","rawvideo","-pix_fmt","rgb24",
                  "-s",f"{size*2}x{size+32}","-r","30","-i","-","-threads","6",
                  "-pix_fmt","yuv420p","-crf","15","-movflags","+faststart",out/"bucket.mp4"],stdin=PIPE)
    small=[]
    for j,pair in enumerate(sequence):
        pic=frame(*pair)
        stream.stdin.write(pic.tobytes())
        if not j%2:
            small.append(pic.resize((448,238),Image.Resampling.LANCZOS))
    stream.stdin.close()
    assert stream.wait()==0
    gif(out/"bucket.gif",small,len(sequence)/30)
