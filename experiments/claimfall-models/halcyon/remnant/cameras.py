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
        ("axle",42,17,(.445,1.845,-.074)),("face",13,4,(0,2.045,-.202)),
        ("gold",16,12,(.151,1.601,-.215)),("cut",-45,13,(-.302,.39,.152)),
        ("straps",-56,18,(-.714,1.312,-.129)),("seam",164,9,(-.443,1.068,.394)),
        ("rings",-21,18,(-.337,1.847,-.114)),("yoke",153,7,(.276,1.756,.164))]:
        add(name,a,e,.5,.368,p)
    for clip,sec in [("attack",.18),("run",.23),("bow",1.01),("fall",1.28),("idle",.96)]:
        add(clip,47,12,5,3.41,(0,.715,-.276) if clip=="fall" else (0,1.12,-.294),clip,sec)
    for tag,tint in [("blue",blue),("red",(.94,.083,.12)),("teal",(.08,.79,.66)),("yellow",(1,.85,.018))]:
        add(tag,21,48,60,2.87,tint=tint)
    run([pack],sets,(720,720))
    board("fitting",["front","side","back","above","attack","run","bow","fall"],4,440)
    board("hands","axle face gold cut straps seam rings yoke".split(),4,418)
    board("distance",["far"+name for name,*_ in sides],4,380)
    board("teams","blue red teal yellow".split(),4,556)
if __name__=="__main__":fitting()
