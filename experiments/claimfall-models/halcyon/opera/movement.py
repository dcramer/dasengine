"""The court salute, the extension and the crossing steps. Metres, 30 Hz."""
from math import sin,cos,pi
from mathutils import Matrix,Vector
from march import solve,pivot,translated
from pace import swing
import numpy as np

support={}
def smooth(t):
    t=max(0,min(1,t))
    return t*t*(3-2*t)

def fencer(clip,i,n,p):
    t=i/n
    a=t*2*pi
    travel=clip in ("walk","run")
    run=clip=="run"
    length=(6.5 if run else 1.48)*n/30 if travel else 0
    duty=(4 if run else 18)/n
    root=translated(z=-length*t)
    thrust=smooth((t-.154)/.19)*smooth((.93-t)/.36) if clip=="lunge" else 0
    pull=sin(pi*min(1,t/.25)) if clip=="lunge" else 0
    bow=smooth(min(t/.376,(1-t)/.401)) if clip=="bow" else 0
    fall=smooth(t/.81) if clip=="fall" else 0
    bob=cos(2*(a-pi*duty))
    sink=(.165+.059*bob if run else .082+.026*bob) if travel else .019+.011*cos(a)
    hip=root@translated(.027*cos(a-pi*duty) if travel else .062*thrust,-sink-.301*thrust-.067*bow-.206*fall,.061*pull-.274*thrust)
    lean=-(24 if run else 4 if travel else 0)-bow*53-thrust*21+9*pull
    trunk=hip@pivot(p["bodice"],lean,"X")@pivot(p["bodice"],3*sin(a)+thrust*19,"Y")
    r=dict(base=root,hips=hip,bodice=trunk,head=trunk@pivot(p["head"],-lean*.66-34*bow+2*sin(a),"X")@pivot(p["head"],-12-7*sin(a)-5*thrust,"Y"))
    for j,tag in enumerate((".r",".l")):
        s=1-2*j
        h,k,f=[p[key+tag] for key in ("upper","boot","slipper")]
        if travel:
            z,lift,u=swing((t+j*.5)%1,duty,length)
            foot=root@translated(-s*.095,(.403 if run else .212)*lift,z-f.z)@pivot(f,-lift*(36 if run else 13),"X")
        else:
            foot=translated(y=.091*sin(pi*thrust)*(1-j),z=-.452*thrust*(1-j))
        r["upper"+tag],r["boot"+tag]=solve(h,k,f,hip@h,foot@f,Vector((.233*s,0,-1)))
        r["slipper"+tag]=foot
        shoulder=p["sleeve"+tag]
        reach=52*thrust-12*pull+39*bow if not j else -13*thrust+35*bow
        motion=(s*(26 if run else 11)*sin(a)-(32 if run else 7)) if travel else 0
        arm=trunk@pivot(shoulder,reach+motion+4*cos(a)-33*fall,"X")@pivot(shoulder,s*(21*fall+6*bow),"Z")
        fore=arm@pivot(p["wrist"+tag],(18*thrust-31*bow+(22 if run else 0)) if not j else -17*bow,"X")
        r["sleeve"+tag]=arm
        r["wrist"+tag]=fore
        hand=fore@pivot(p["hand"+tag],s*(14*thrust-11*pull+7*sin(a)),"Y")
        if not j:hand=hand@pivot(p["hand"+tag],-37*thrust+48*bow+23*fall+5*sin(a)+(75-28*sin(a) if run else 18 if travel else 0),"X")
        r["hand"+tag]=hand
        r["steel"+tag]=hand
    cloth=trunk
    for j,key in enumerate(["cape","train1","train2","train3"]):
        pitch=-(3.6 if run else 2 if travel else 0)-1.08*sin(a-j*.83)-2.5*thrust
        if not j:pitch+=-lean-6*bow
        cloth=cloth@pivot(p[key],pitch,"X")@pivot(p[key],2.8*cos(a-j*.84),"Z")
        r[key]=cloth
    if clip=="fall":
        # Fold forward. Seat the lowest point of the blade, fan, or mask.
        roll=pivot(hip@p["hips"],-91*fall,"X")@pivot(hip@p["hips"],-18*fall,"Z")
        for key in r:
            if key!="base":r[key]=roll@r[key]
        floor=min((xyz@np.array(r[b][1])[:3]).min()+r[b][1][3] for b,xyz in support.items())
        for key in r:
            if key!="base":r[key]=translated(y=-floor)@r[key]
    return r

score={"duelist-2":(fencer,[("idle",72),("walk",32),("run",16),("lunge",36),("bow",66),("fall",48)])}
