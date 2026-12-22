"""Run in the root after review.sh. One set of camera stations for all passes."""
from films import *
import os

name="muster-hall"
out=ROOT/os.getenv("ROUND",name)
out.mkdir(exist_ok=True)
pack=Path(os.getenv("PACK",ROOT/(name+".pack")))
size=int(os.getenv("SIZE",688))
lamps=HALL_LIGHTS
lines=[]
def view(label,a,el,dist,aim,take="open",t=2.5,room=False,tint="blue",extra=""):
    if sys.argv[1:] and label not in sys.argv[1:]:return
    fill=lamps if room else ""
    lines.append(camera(out/(label+".png"),name,take,t,a,el,dist,aim,
                        -17 if el<0 else 0,tint,fill+" "+extra))

view("step",9,7,5.16,(-5.095,1.97,-6.56))
view("landing",148,6,9.41,(3.316,5.325,7.978))
view("impact",9,13,.5,(8.347,3.347,-7.582))
view("roof",35,21,5.594,(4.088,8.39,-3.399))
view("intake",41,9,.5,(7.809,6.475,-7.49))
view("fan",156,4,.5,(-2.435,2.42,8.856))
view("boots",5,69,3.48,(-.505,1.108,-1.466),room=True)
view("front",35,28,34.1,(0,5.36,-.12),extra="roughneck - 0 -2,0,-9.36 0")
view("small",18,13,25,(0,3.851,-.22))
view("street",5,8,23,(0,5.31,-2),room=True,extra="roughneck - 0 -2,0,-9.41 0")
view("back",151,24,29,(0,5.17,0))
view("side",88,14,28,(0,5.452,.351))
view("closed",-30,23,28,(0,5.369,0),t=0)
view("above",31,52,60,(0,5.41,0))
view("below",26,-39,31,(0,6.294,0),"launch",4)
view("door",0,3,8,(0,2.371,-2.45),room=True)
view("lobby",-4,3,5.4,(-.16,2.724,1.223),room=True)
view("press-detail",14,3,.5,(-4.55,2.874,5.271),"press",1.51,True)
view("works",62,4,4.919,(-.292,3.141,5.771),room=True)
view("gear",88,9,.5,(9.652,3.725,-6.141))
view("desk",-12,8,.5,(-.77,2.17,.338),room=True)
view("issue",-7,9,.5,(-1.778,2.558,.633),room=True)
view("spinner",45,33,.5,(2.35,2.454,1.491),room=True)
view("press",6,6,3.01,(-4.55,3.237,5.721),"press",1.54,True)
view("lockers",90,6,4.432,(-5.271,2.593,-2.086),room=True)
view("book",-23,57,.5,(-.482,2.32,.581),room=True)
view("doorstep",95,5,7.766,(6.235,2.229,-2.08),room=True)
view("reactor",39,7,.5,(.84,2.623,4.828),room=True)
view("grate",20,38,.5,(6.019,10.777,4.592))
view("circuit",10,11,.5,(3.927,3.217,-6.674))
view("visor",90,9,.5,(-4.663,3.361,-2.793),room=True)
view("motor",25,-49,4.86,(8.563,3.894,.324),"launch",4)
view("bypass",1,10,3.894,(3.536,2.175,1.754),room=True)
view("neutral",35,28,34.1,(0,5.36,-.12),tint="neutral")
if not os.getenv("ROUND") and (not sys.argv[1:] or "proxy" in sys.argv):
    lines.append(camera(out/"proxy.png","muster-hall-walk","open",2.5,35,28,34.1,(0,5.36,-.12)))
if lines:
    render(lines,[pack,ROOT/"roughneck.pack"],round(size*1.52),size)
if not sys.argv[1:] and not os.getenv("ROUND"):
    colors=("blue","red","teal","yellow")
    render([camera(out/(t+"-60m.png"),name,"open",2.5,31,52,60,(0,5.41,0),team=t)
            for t in colors],[pack],896,1440)
    for t in colors:
        p=out/(t+"-60m.png")
        Image.open(p).crop((48,370,848,1070)).save(p)
