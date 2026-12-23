"""The four sides of a fitting on the stage."""
import sys
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from films import *
from PIL import Image
from math import atan
folder=out/"tubes"/("r"+sys.argv[1])
pack=out/"tubes.pack"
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
        add(name,a,e,5,2.885)
        add("far"+name,a,e,40,40)
    for name,a,e,p in [
        ("ticket",16,7,(.262,1.804,-.176)),("face",-8,2,(0,1.775,-.181)),
        ("gold",16,12,(.068,1.431,-.248)),("tin",27,9,(.195,.118,-.297)),
        ("grip",-39,11,(-.456,1.164,-.304)),("seam",158,3,(.01,1.52,.203)),
        ("wire",6,76,(0,2.14,.058)),("plug",66,12,(.286,1.196,-.05))]:
        add(name,a,e,.5,.266,p)
    for clip,sec in [("lunge",.41),("run",.23),("bow",1.01),("fall",2.32)]:
        add(clip,47,12,5,3.71,(-.47,.781,-.26) if clip=="fall" else (0,1.12,-.354),clip,sec)
    for tag,tint in [("blue",blue),("red",(.94,.083,.12)),("teal",(.08,.79,.66)),("yellow",(1,.85,.018))]:
        add(tag,21,48,60,3.24,tint=tint)
    run([pack],sets,(720,720))
    board("fitting",["front","side","back","above","lunge","run","bow","fall"],4,440)
    board("hands","ticket face gold tin grip seam wire plug".split(),4,418)
    board("distance",["far"+name for name,*_ in sides],4,380)
    board("teams","blue red teal yellow".split(),4,556)
if __name__=="__main__":fitting()
