"""Review sheets from the hall run and the Outfit silhouettes. Add bus for its wear sheet."""
from PIL import Image,ImageDraw,ImageFont,ImageOps
from pathlib import Path
import sys
folder=Path("target/outfit/muster-hall")


def load(fn):
    return Image.open(folder/(fn+".png")).convert("RGB")


def font(size,bold=False):
    return ImageFont.truetype("DejaVuSansMono"+("-Bold" if bold else "")+".ttf",size)


def make(out,labels,num,width,height,title,sub,white=False):
    border=18
    rows=len(labels)//num
    row=height+43
    sheet=Image.new('RGB',((width+border)*num+border,row*rows+88),(23,27,30))
    d=ImageDraw.Draw(sheet)
    d.text((border,15),title,font=font(22,True),fill='#ffc354')
    d.text((border,45),sub,font=font(15),fill='#cbd2d8')
    for i,el in enumerate(labels):
        fn,label=el.split('|')
        image=load(fn)
        if white:
            image=ImageOps.contain(image,(width,height),Image.Resampling.LANCZOS)
        else:
            image=ImageOps.fit(image,(width,height),Image.Resampling.LANCZOS)
        x=border+i%num*(width+border)
        y=80+i//num*row
        if white:
            d.rectangle((x,y,x+width-1,y+height-1),'white')
        sheet.paste(image,(x+(width-image.width)//2,y+(height-image.height)//2))
        d.text((x,y+height+6),label,font=font(15),fill="#dedfde")
    sheet.save(folder/(out+'.png'))

ImageOps.grayscale(load('neutral')).save(folder/'grey.png')
load('issue').crop((327,74,671,418)).save(folder/'detail.png')
make('maintenance',['street|Street entrance with Roughneck','step|Sealed service door','landing|Rear ladder and fan bays','roof|Roof walk'],2,646,426,'HALL 17    /    MAINTENANCE','Street and roof    /    Level zero')
make('wear',['impact|Damaged bumper','intake|Intake','fan|Return air','boots|Lane to the counter','desk|Counter rail','visor|Drying rack'],3,474,329,'HALL 17    /    AFTER SHIFT','Details at 0.50 m    /    Floor at 3.48 m')
make('portrait',['front|Gate and air intakes','above|From 60 m','back|Cooling stacks','below|In flight'],2,665,439,'OUTFIT    /    MUSTER HALL    17','22 × 18 × 12 m    /    Level zero')
make('inside',['door|Issue counter from the ramp','lockers|Suit lockers','bypass|Open bypass','works|Reactor past the screen'],2,646,427,'OUTFIT    /    MUSTER HALL    17','Interior    /    From the gate to the works')
make('inspection',['issue|Rifle and rest','spinner|Turnstile','visor|Suit','book|Register','press-detail|Breastplate','grate|Stack'],3,474,355,'MUSTER HALL    /    0.50 m','Engine views    /    Level zero')
make('neighbours',['../roughneck/silhouette|Roughneck','../breaker/silhouette|Breaker','../anvil/outline-drive|Anvil','../medlift/upper-black|Medlift','outline|Muster Hall'],5,194,187,'OUTFIT    /    OUTLINES','Orthographic views    /    Each scaled to fit',True)
make('colours',[t+'-60m|'+t.title() for t in ['blue','red','teal','yellow']],2,800,700,'MUSTER HALL    /    60 m','0.9 rad vertical field    /    Actual pixels')
if "bus" in sys.argv:
    folder=folder.parent/"medlift"
    make('wear',['outlet|Thrust collar','dust|Belly','scuffs|Boarding door',
                 'edge|Ramp guide','chips|Nose','runoff|Wing root'],3,426,306,
         'MEDLIFT    /    OFF SHIFT','Door, belly, guide and nose at 0.50 m    /    Level zero')
