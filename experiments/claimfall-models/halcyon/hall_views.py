"""Cameras in metres, one scene with the actual 1.9 m roughneck."""
import sys
sys.dont_write_bytecode=True
from films import *
root=out/"threshold"/sys.argv[1]
rough=Path(os.getenv("ROUGHNECK",str(out.parent/"outfit/roughneck.pack")))
packs=[out/"threshold.pack",rough]
hidden=(0,0,0,0,0)
guard=(-3.98,0,-8.62,12,1)
lamps=[(.6,3.41,-.08,.53,.81,1,16,6),(1.86,3,4.91,.38,.82,1,24,6),(-4.6,3.4,-2.22,1,.74,.45,11,5),(4.6,3.4,-2.22,1,.74,.45,11,5)]
shots=[]
def view(name,eye,to,clip="gate",time=1,man=hidden,fov=.9,tint=blue,sun=(.68,.96,-.72)):
    shots.append(still(root/(name+".png"),clip,eye,to,time,fov=fov,tint=tint,sun=sun,bodies=(origin,man),lamps=lamps))

def pictures():
    for name,az,el,d,clip in [("front",-28,27,25,"idle"),("wide",28,33,25,"open"),("rear",150,20,26,"idle"),("side",-88,14,24,"idle"),("above",5,72,31,"idle"),("high",26,48,60,"idle"),("flat",26,48,60,"open"),("back-open",-149,26,27,"open-gate")]:
        a=radians(az)
        view(name,orbit(az,el,d,(0,6.7,0)),(0,6.7,0),clip,man=guard,sun=(sin(a),.94,-cos(a)))
    view("stairs",(-.64,2,-16.85),(0,3.42,-4),man=guard)
    view("portal",(0,2.67,-8.65),(0,3,-1),fov=1.16)
    view("postern",(-12.9,2.25,4.72),(-6.2,2.24,3.9),sun=(-1,.5,.4))
    view("nave",(-.1,2.66,-3.95),(.5,3.05,1),fov=1.12,man=(3.1,.96,-1.8,18,1))
    view("altar",(-2.32,2.67,-1.37),(.48,2.73,.77),fov=1.28)
    view("heart",(-.637,2.66,3.03),(1.86,3,4.91),fov=1.04)
    view("east",(4.22,2.66,4.11),(1.86,3.1,4.91),fov=1.25)
    view("return",(-3.5,2.66,2.31),(-1,2.7,-4.1))
    view("door",(-7.65,2.4,3.91),(-5,2.4,3.91))
    view("scale",(6,3.7,-17),(0,3.2,-5),"idle",man=guard)
    view("fold",(2.8,5.2,-14.5),(.3,3.2,-4.5),"idle")
    view("veil",(0,12.1,-9.3),(.48,11.8,.84),"idle")
    view("stitch",(1.086,.64,-7.04),(1.086,.34,-6.64))
    view("hem",(.932,.59,-7.53),(.932,.19,-7.23))
    view("rail",(-1.34,2.42,.15),(-1.34,2.02,.45))
    view("socket",(1.62,1.85,3.48),(1.62,1.55,3.88))
    view("gilt",(-.951,3.27,-5.626),(-.951,3.27,-5.126),"idle")
    view("stone",(-2.3,.46,-7.55),(-2.3,.16,-7.15))
    if sys.argv[1]=="h5":
        for key,tint in [("blue",blue),("red",(.97,.14,.1)),("teal",(.04,.83,.76)),("yellow",(1,.85,.03)),("neutral",(1,1,1))]:
            view(key,orbit(26,48,60,(0,6.7,0)),(0,6.7,0),"idle",tint=tint)
    run(packs,shots,(1056,704))
if __name__=="__main__" and len(sys.argv)==2:pictures()
