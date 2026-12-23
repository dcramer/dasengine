"""Pressure suit. Model rigid pieces in their fitting frames and key in world space."""
from _pit import *
from _breaker_rig import bell

CLIPS=dict(idle=108,walk=36,run=16,sprint=14,aim=24,fire=3,reload=36,fall=48)
PACE=dict(walk=(1.35,21,.123),run=(6.5,4,.301),sprint=(8.775,3,.378))
H=V((0,.984,.05))
GLASS=V((0,1.817,-.202))
GUN=V((.341,1.244,-.547))
DRUM=V((0,-.092,-.245))
GRIPS={"r":V((0,-.051,.012)),"l":V((-.089,-.075,-.446))}
BONES={"base":"","hips":"base","chest":"hips","head":"chest","drill":"base",
       "ram":"drill","feed":"drill","drum":"feed"}
for s,k in SIDES_NAMED:
    BONES.update({"leg"+k:"hips","shin"+k:"leg"+k,"foot"+k:"base",
                  "arm"+k:"chest","fore"+k:"arm"+k,"hand"+k:"base","digits"+k:"hand"+k})


def links(q,first,second,a,b,pole,u,v):
    d=b-a
    length=d.length
    if length>u+v+.0001:
        raise ValueError(f"{first} reach {length:.4f} exceeds {u+v:.4f}")
    d.normalize()
    n=(u*u-v*v+length*length)/(2*length)
    side=(V(pole)-d*d.dot(V(pole))).normalized()
    j=a+n*d+side*sqrt(max(0,u*u-n*n))
    for k,x,y in ((first,a,j),(second,j,b)):
        q[k]=T(x) @ V(U).rotation_difference(x-y).to_matrix().to_4x4()


def ankle(t,name,s,fall):
    p=V((s*.276,.132,.064+s*.073))
    if name in PACE:
        speed,stance,height=PACE[name]
        n=CLIPS[name]
        f=(n*t+(n*.5 if s<0 else 0))%n
        v=max(0,(f-stance)/(n-stance))
        swing=sin(pi*v)**1.46
        fast=name!="walk"
        p.z=.05+speed/30*(f-stance*.5-n*ramp(v,0,1))
        p.x=s*((.15 if fast else .211)+.028*swing)
        p.y+=height*swing*(1+(.46 if fast else 0)*sin(tau*v))
        return T(p) @ turn(6*s,"Y") @ turn(-(41 if fast else 14)*swing*sin(tau*v),"X")
    if name=="fall":
        p.z-=fall*(.454-.056*s)
        p.x+=s*.133*fall
        p.y+=.163*sin(radians(43*fall))-.132*(1-cos(radians(43*fall)))
    return T(p) @ turn((11+17*fall)*s,"Y") @ turn(43*fall,"X")


def pose(name,t):
    w=tau*t
    walk=name=="walk"
    dash=name=="sprint"
    fast=dash or name=="run"
    moving=walk or fast
    idle=sin(w) if name=="idle" else 0
    breath=sin(2*w) if name=="idle" else 0
    aim=ramp(t,.033,.87) if name=="aim" else float(name in ("fire","reload"))
    load=ramp(t,0,.238)*(1-ramp(t,.77,1)) if name=="reload" else 0
    aim*=1-load
    kick=bell(t,0,1/3,1) if name=="fire" else 0
    impact=bell(t,0,2/3,1) if name=="fire" else 0
    fall=ramp(t,.125,.742) if name=="fall" else 0
    fold=bell(t,0,.31,.744) if name=="fall" else 0
    bounce=bell(t,.742,.805,.96) if name=="fall" else 0
    release=ramp(t,.145,.523) if name=="fall" else 0
    drop=.016+.009*breath+.043*aim+.012*impact
    lean=1.24*breath-4*aim+2.2*impact
    sway=.036*idle
    twist=-43*aim+3.2*idle
    roll=-1.8*idle
    if moving:
        drop=(.079 if walk else .148 if dash else .099)+(.026 if walk else .046)*cos(2*w-1.38)
        lean=(-3 if walk else -27 if dash else -11)-2.3*cos(2*w-1.79)
        sway=(.046 if walk else .023)*cos(w-.89)
        roll=(2 if walk else 4)*sin(w-.67)
        twist=(6 if walk else 11)*sin(w+.8)
    q={"base":T((0,0,-PACE[name][0]*CLIPS[name]*t/30)) if moving else I}
    hip=T((sway,-drop+.026*impact,.026*impact))
    if name=="fall":
        hip=T((0,-.016-.6335*fall-.212*fold+.046*bounce,.284*fall))
        lean=53*fall-21*fold-4*bounce
    q["hips"]=hip @ about(H,turn(.25*twist,"Y") @ turn(32*fall,"X"))
    body=hip @ about(H,turn(twist,"Y") @ turn(lean,"X") @ turn(roll,"Z"))
    q["chest"]=body
    q["head"]=body @ T(GLASS) @ turn(18*aim+4*idle,"Y") @ turn(4*aim-6*load-.47*lean-8*fall,"X")
    wave=sin(w-.61) if moving else .48*breath
    grip=GUN.lerp(V((.342,1.366,-.425)),aim)
    grip+=V((.015*wave,.018*wave+.093*load,.043*kick-.021*load))
    yaw=63-20*aim
    pitch=-12*(1-aim)+4*kick+3.4*wave
    if fast:
        grip+=V((0,.116 if dash else .102,-.087 if dash else -.038))
        yaw=86 if dash else 62
        pitch=21+5*wave if dash else -7+6*wave
    held=T(grip) @ turn(yaw,"Y") @ turn(pitch,"X") @ turn(25*load,"Z")
    drill=body @ held
    if name=="fall":
        # Lose the tool before the pack hits. It rolls onto the drum.
        f=ramp(t,.167,.601)
        bump=bell(t,.601,.671,.796)
        p=drill.translation.lerp(V((.793,.24813,-1.133)),f)
        p.y+=.196*bell(t,.163,.313,.591)+.085*bump
        drill=T(p) @ drill.to_quaternion().slerp(turn(107,"Y").to_quaternion(),f).to_matrix().to_4x4()
    feed=ramp(t,.17,.416)*(1-ramp(t,.584,.794)) if name=="reload" else 0
    q["drill"]=drill
    q["ram"]=drill @ T((0,0,.056*kick))
    q["feed"]=drill @ T((0,-.117*feed,0))
    q["drum"]=q["feed"] @ T(DRUM) @ T((0,-.118*feed,0)) @ turn(108*feed,"X")
    for s,k in SIDES_NAMED:
        foot=ankle(t,name,s,fall)
        q["foot"+k]=foot
        links(q,"leg"+k,"shin"+k,q["hips"] @ (H+V((s*.143,0,0))),
              foot.translation,(s*.21,0,-1),.487,.496)
        hand=held @ T(GRIPS[k])
        offset=V(((.106 if s>0 else -.142),-.004,.092))
        wrist=hand @ offset
        if name=="fall":
            wrist=wrist.lerp(V((s*.713,.902,.092+s*.127)),release)
            hand=T(wrist) @ turn(42*s*release,"X") @ turn(yaw*(1-release),"Y") @ T(-offset)
        q["hand"+k]=body @ hand
        q["digits"+k]=body @ hand @ about((.076*s,0,.011),turn(s*76*release,"Y"))
        links(q,"arm"+k,"fore"+k,V((s*.337,1.491,.011)),wrist,
              (s*1.23,-.81,.47),.392,.414)
        for b in ("arm","fore"):
            q[b+k]=body @ q[b+k]
    return q


BIND=pose("idle",0)
REST={k:(v,T(BIND[k].translation)) for k,v in BONES.items()}


def motion(name,t):
    q=pose(name,t)
    return {k:m @ BIND[k].inverted() for k,m in q.items()}


@contextmanager
def part(key,skin):
    with bone(key),section(skin),move(BIND[key]):
        yield
