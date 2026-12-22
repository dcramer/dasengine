"""Local review only. Never place the private comparisons in build output."""
from claim_views import *
folder=Path.home()/".local/share"
out=folder/"claimfall-models"/"first-base"
out.mkdir(parents=True,exist_ok=True)
rows=[]
for item in names if name=="all" else [name]:
    ref=folder/"claimfall-reference"/item
    original=next(ref.glob("0"+("2" if item=="gas-rig" else "1")+"-*"))
    final=mode if name!="all" else {"bunkhouse":"r4","site-office":"r3","gas-rig":"r4"}.get(item,"r2")
    sheet=Image.new("RGB",(1220,530),(20,22,24))
    for j,f in enumerate((original,ROOT/item/final/"v0.png")):
        img=Image.open(f).convert("RGB")
        img.thumbnail((604,512),Image.Resampling.LANCZOS)
        sheet.paste(img,(305+610*j-img.width//2,265-img.height//2))
    sheet.save(out/(item+".jpg"),quality=96)
    rows.append(sheet)
if len(rows)==4:
    both=Image.new("RGB",(1220,len(rows)*530))
    for i,row in enumerate(rows):
        both.paste(row,(0,530*i))
    both.save(out/"comparisons.jpg",quality=94)
