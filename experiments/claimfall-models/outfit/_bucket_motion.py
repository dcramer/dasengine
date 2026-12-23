"""The boots follow the existing contact arcs. The hat, face and starter move independently."""
from _pit import *
from _shaft_motion import links,ankle,CLIPS,PACE,H,bell

EYE=V((0,1.753,-.054))
GUN=V((.244,1.17,-.391))
GRIPS={"r":V((0,0,.032)),"l":V((-.015,-.067,-.414))}
START=V((-.117,.003,-.185))
BONES={"base":"","hips":"base","chest":"hips","head":"chest","pail":"head",
       "blower":"base","starter":"blower"}
for j in range(5):
    BONES["cord"+str(j)]="blower"
for s,k in SIDES_NAMED:
    BONES.update({"leg"+k:"hips","shin"+k:"leg"+k,"foot"+k:"base",
                  "arm"+k:"chest","fore"+k:"arm"+k,"hand"+k:"base"})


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
    lean=1.24*breath+2-5*aim+2.2*impact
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
        hip=T((0,-.016-.701*fall-.212*fold+.046*bounce,.284*fall))
        lean=65*fall-32*fold-4*bounce
    q["hips"]=hip @ about(H,turn(.25*twist,"Y") @ turn(32*fall,"X"))
    body=hip @ about(H,turn(twist,"Y") @ turn(lean,"X") @ turn(roll,"Z"))
    q["chest"]=body
    # The first beat of idle doubles as the exit from a run.
    slip=bell(t,0,.079,.238) if name=="idle" else 0
    catch=bell(t,.068,.168,.314) if name=="idle" else 0
    wave=sin(w-.61) if moving else .48*breath
    head=body @ T(EYE) @ turn(20*aim+6*idle,"Y") @ turn(3-5*load-.58*lean-12*fall,"X")
    q["head"]=head
    q["pail"]=head @ T((0,-.029*slip+.005*wave,0)) @ turn(-9*slip+2*wave,"X") @ turn(-3+3*wave+4*fall,"Z")
    grip=GUN.lerp(V((.275,1.415,-.316)),aim)
    grip+=V((.015*wave,.018*wave+.095*load,.043*kick-.031*load))
    yaw=70-27*aim
    pitch=7*(1-aim)+5*kick+2.8*wave-7*load
    if fast:
        grip+=V((.014,.051,-.018))
        yaw=77 if dash else 64
        pitch=27+4*wave if dash else -6+5*wave
    held=T(grip) @ turn(yaw,"Y") @ turn(pitch,"X")
    blower=body @ held
    if name=="fall":
        f=ramp(t,.181,.646)
        bump=bell(t,.646,.713,.829)
        p=blower.translation.lerp(V((.595,.192,-.992)),f)
        p.y+=.47*bell(t,.16,.368,.646)+.093*bump
        blower=T(p) @ blower.to_quaternion().slerp(turn(101,"Y").to_quaternion(),f).to_matrix().to_4x4()
    tug=bell(t,.31,.533,.786) if name=="reload" else 0
    draw=V((-.251,.181,-.107))*tug
    q["blower"]=blower
    q["starter"]=blower @ T(START+draw)
    for j in range(5):
        q["cord"+str(j)]=blower @ T(START+draw*(1-j/5))
    for s,k in SIDES_NAMED:
        foot=ankle(t,name,s,fall)
        q["foot"+k]=foot
        links(q,"leg"+k,"shin"+k,q["hips"] @ (H+V((s*.122,0,0))),
              foot.translation,(s*.21,0,-1),.487,.496)
        hand=held @ T(GRIPS[k])
        offset=V((.064*s,-.012,.058))
        if k=="r" and catch:
            h=body.inverted() @ q["pail"] @ T((.176,-.135,-.082))
            hand=T(hand.translation.lerp(h.translation,catch)) @ turn(yaw-38*catch,"Y") @ turn(pitch+36*catch,"X")
        if k=="l" and load:
            hand=held @ T(GRIPS[k].lerp(START+draw,load)+V((-.115*sin(pi*load),0,0)))
        wrist=hand @ offset
        if name=="fall":
            # Hold a hand up to the heavens until the last possible moment.
            reach=bell(t,.17,.57,.92)
            wrist=wrist.lerp(V((s*(.602-.185*reach),1.16+.69*reach,-.133-.26*reach)),release)
            hand=T(wrist) @ turn(s*68*release,"Z") @ turn(yaw*(1-release),"Y") @ T(-offset)
        q["hand"+k]=body @ hand
        links(q,"arm"+k,"fore"+k,V((s*.273,1.453,.018)),wrist,
              (s*1.32,-.91,.43),.358,.348)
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
