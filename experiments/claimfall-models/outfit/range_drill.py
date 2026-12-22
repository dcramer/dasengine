"""Additional packed views for the small motions and an uncut firing sequence."""
from films import *

out=ROOT/"roughneck/drill"
frames=out/"frames"
frames.mkdir(parents=True,exist_ok=True)
pack=ROOT/"roughneck.pack"
# Start with both hands on the grips, raise, fire five rounds, service
# the feed and fire twice again. Successive poses match at the cuts.
sequence=[("aim",i) for i in range(24)]+[("fire",i%3) for i in range(15)]
sequence+=[("reload",i) for i in range(36)]+[("fire",i%3) for i in range(6)]
sequence+=[("aim",i) for i in range(24,-1,-1)]
jobs=[]
for label,steps,az,el,dist,aim in [
        ("cycle",sequence,48,6,2.23,(.225,1.267,-.267)),
        ("feed",[("reload",i) for i in range(37)],21,-14,1.57,(.218,1.05,-.49))]:
    lines=[]
    for j,(clip,i) in enumerate(steps):
        t=i/30
        path=frames/f"{label}-{j:03}.png"
        lines.append(camera(path,"roughneck",clip,t,az,el,dist,aim,also=f"roughneck-rifle {clip} {t} 0,0,0 0"))
    jobs.append((label,lines))
render([line for _,lines in jobs for line in lines],[pack],736,448)
for label,lines in jobs:
    pictures=[Image.open(s.split()[0]).convert("RGB") for s in lines]
    gif(out/(label+".gif"),pictures,len(pictures)/30)
    sheet=Image.new("RGB",(3*396,4*241))
    for j in range(12):
        f=round((len(lines)-1)*j/11)
        sheet.paste(pictures[f].resize((396,241)),(j%3*396,j//3*241))
    sheet.save(out/(label+".jpg"),quality=95)
    if label=="cycle":
        gif(out/"preview.gif",[p.resize((488,297),Image.Resampling.LANCZOS) for p in pictures],len(pictures)/30)
