"""Synchronized inspection cameras. Film each take from all four directions."""
from claim_views import *

clips=[dict(idle=90,walk=40,run=16,build=60,dig=90,carry=40,fall=45),
       dict(open=60,close=60,launch=120,dock=120,work=90),
       dict(idle=90,sink=75,rise=75),dict(idle=90,open=60,close=60)]
ix=names.index(name)
out=ROOT/name/mode
frames=out/"frames"
frames.mkdir(exist_ok=True,parents=True)
draft=mode!="films"
size=196 if draft else 312
jobs=[]
for clip,n in clips[ix].items():
    count=8 if draft else min(26,n)
    speed={"walk":1.08,"run":6,"carry":1.08}.get(clip,0)
    rows=[]
    for i in range(count+1):
        time=i*n/(30*count)
        index=" ".join(f"mark 0,-.005,{j*.5+speed*time} 2.8,.012,.022 .79,.68,.39 0"
                       for j in range(-12,7) if abs(j*.5+speed*time)<3) if speed else ""
        row=[]
        for j,(az,el) in enumerate(((18,10),(89,6),(195,19),(31,72))):
            d,h,z=scale[ix]
            if clip=="fall":
                z=.26
            if clip in ("launch","dock"):
                h+=1.58
            file=frames/f"{clip}-{i:02}-{j}.png"
            row.append(camera(file,name,clip,time,az,el,d*1.063,(0,h,z),ground=-.026 if ix==2 else 0,also=index))
        rows.append(row)
    jobs.append((clip,n,rows))
os.environ.update(SETTLE="3" if draft else "4")
render([l for _,_,rows in jobs for row in rows for l in row],[pack(name)],size,size)
strips=[]
for clip,n,rows in jobs:
    pictures=[]
    for i,row in enumerate(rows):
        frame=Image.new("RGB",(2*size,2*size+22),(26,28,32))
        for j,line in enumerate(row):
            im=Image.open(line.split()[0]).convert("RGB")
            frame.paste(im,((j%2)*size,(j//2)*size))
        ImageDraw.Draw(frame).text((9,size*2+4),f"{name.upper()}    {clip.upper()}    {n*i/(len(rows)-1)/30:.2f} s",fill="#ffcd71")
        pictures.append(frame)
    strip=Image.new("RGB",(5*216,224))
    for j in range(5):
        strip.paste(pictures[round(j*(len(rows)-1)*.25)].resize((216,224)),(216*j,0))
    strips.append(strip)
    if not draft:
        count=len(pictures)-1
        if clip in ("fall","open","close","launch","dock","sink","rise"):
            pictures+=pictures[-1:]*6
        else:
            pictures.pop()
        gif(out/(clip+".gif"),pictures,len(pictures)*n/(30*count))
result=Image.new("RGB",(1080,len(strips)*224))
for j,s in enumerate(strips):
    result.paste(s,(0,224*j))
result.save(out/"film.jpg",quality=95)
