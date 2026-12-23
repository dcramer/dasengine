"""The four sides of a fitting on the stage."""
import sys
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from films import *
from PIL import Image
from math import atan
folder=out/"duelist-3"/("r"+sys.argv[1])
pack=out/"duelist-3.pack"
sets=[]
def add(label,az,el,d,span,to=(0,1.12,0),take="rest",t=0,tint=blue):
    sets.append(still(folder/(label+".png"),take,orbit(az,el,d,to),to,t,fov=2*atan(.5*span/d),sun=orbit(az-31,35,1,(0,0,0)),tint=tint))
def board(name,items,count,size):
    paper=Image.new("RGB",((size+3)*count,(size+3)*((len(items)+count-1)//count)),"#141314")
    for j,key in enumerate(items):
        img=Image.open(folder/(key+".png"))
        paper.paste(img.resize((size,size),Image.Resampling.LANCZOS),((size+3)*(j%count),(size+3)*(j//count)))
    paper.save(folder/(name+".jpg"),quality=96)
def fitting():
    sides=[("front",18,9),("side",83,7),("back",162,9),("above",-17,59)]
    for name,a,e in sides:
        add(name,a,e,5,2.98)
        add("far"+name,a,e,40,38.64)
    for name,a,e,p in [
        ("crest",148,4,(0,2.071,.062)),("knee",29,11,(.262,.748,-.385)),
        ("axle",4,9,(.282,1.785,-.136)),("face",13,4,(0,2.045,-.202)),
        ("gold",16,12,(.171,1.706,-.186)),("cut",-15,13,(-.308,.337,.233)),
        ("straps",-56,18,(-.714,1.312,-.129)),("seam",164,9,(-.58,.829,.431)),
        ("rings",-21,18,(-.337,1.847,-.114)),("yoke",156,18,(.276,1.756,.164))]:
        add(name,a,e,.5,.368,p,take="rest@0")
    for clip,sec in [("attack",.18),("run",.23),("bow",1.01),("fall",1.28),("idle",1.14)]:
        add(clip,-29 if clip=="idle" else 47,12,5,3.41,(0,.715,-.276) if clip=="fall" else (0,1.12,-.294),clip,sec)
    for tag,tint in [("blue",blue),("red",(.94,.083,.12)),("teal",(.08,.79,.66)),("yellow",(1,.85,.018))]:
        add(tag,21,48,60,2.87,tint=tint)
    run([pack],sets,(720,720))
    board("fitting",["front","side","back","above","attack","run","bow","fall"],4,440)
    board("hands","axle face gold cut straps seam rings yoke".split(),4,418)
    board("distance",["far"+name for name,*_ in sides],4,380)
    board("teams","blue red teal yellow".split(),4,556)



def lineage():
    to=(0,1.112,-.19)
    run([out/(k+".pack") for k in ("duelist","duelist-3","duelist-2")],
        [still(folder/"lineage.png","rest",orbit(2,9,8.87,to),to,fov=.347,
            sun=(.38,.73,-.76),bodies=((2.93,0,0,0,1),origin,(-2.93,0,0,0,1)))],(2760,964))
if __name__=="__main__":
    if "lineage" in sys.argv:lineage()
    else:fitting()
