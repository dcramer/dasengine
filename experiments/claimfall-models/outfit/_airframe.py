"""Medlift shop stations in metres. The cabin deck is the vertical datum."""
from _metal import *
from _foundry import armature, bind
from _breaker_rig import T,turn,about,ramp
from pathlib import Path

DECK=1.19
GATE=4.083
LENGTH=2.97
ROWS=(-3.635,-1.505,.625,2.755)
PIVOT=V((0,DECK,GATE))
TILT=degrees(math.asin((DECK-.0385)/LENGTH))
HUB=V((4.99,2.94,1.73))
REST={"base":("",T((0,0,0))),"ramp":("base",T(PIVOT)),
      "projector":("base",T((0,.887,-4.89)))}
SIDES_NAMED=((-1,"l"),(1,"r"))
for sign,k in SIDES_NAMED:
    REST["fan."+k]=("base",T((sign*HUB.x,HUB.y,HUB.z)))
    for i,z in enumerate(ROWS):
        REST[f"seat.{k}{i}"]=("base",T((sign*1.853,DECK+.62,z)))
    for suffix,z in (("f",-3.68),("a",3.28)):
        key=k+suffix
        REST["strut."+key]=("base",T((sign*2.425,.986,z)))
        REST["shoe."+key]=("strut."+key,T((sign*2.425,.175,z)))
REST["pilot"]=("base",T((0,DECK+.72,-5.26)))
CLIPS={"hover":90,"cruise":60,"flight":54,"land":54,"open":54,"close":54,
       "lift":45,"lower":45,"heal":60,"board":120}


def centre(name):
    return REST[name][1].translation


def motion(name,t):
    q={key:Matrix.Identity(4) for key in REST}
    phase=tau*t
    tilt=0
    door=0
    raised=0
    if name in ("flight","land"):
        progress=t if name=="flight" else 1-t
        tilt=ramp(progress,0,1)
        raised=ramp(progress,0,.77)
    if name in ("open","close"):
        door=ramp(t if name=="open" else 1-t,0,1)
    if name in ("lift","lower"):
        raised=ramp(t if name=="lift" else 1-t,0,1)
    if name=="board":
        tilt=1-ramp(t,0,.28)
        raised=1-ramp(t,.17,.43)
        door=ramp(t,.54,1)
        q["base"]=T((0,1.38*(1-ramp(t,.25,.55)),0))
    if name=="cruise":
        # The importer extracts two seconds of forward travel as pace.
        raised=tilt=1
        q["base"]=T((0,.048*sin(phase),-28*t*CLIPS[name]/30)) @ about(
            (0,2.55,0),turn(.42*sin(phase),"X") @ turn(.9*sin(phase),"Z"))
    if name=="hover":
        raised=1
        q["base"]=T((0,.093*sin(phase),0)) @ about((0,2.55,0),
                    turn(.71*sin(phase-.49),"X") @ turn(1.17*cos(phase),"Z"))
    if name=="heal":
        raised=1
        q["projector"]=T((0,-5.62*ramp(t,0,.17)*(1-ramp(t,.8,1)),0))
    q["ramp"]=about(PIVOT,turn((90+TILT)*door,"X"))
    for s,k in SIDES_NAMED:
        hub=centre("fan."+k)
        q["fan."+k]=about(hub,turn(-90*tilt,"X"))
        for suffix in ("a","f"):
            key=k+suffix
            a,b=centre("strut."+key),centre("shoe."+key)
            angle=60*raised*(1 if suffix=="a" else -1)
            q["strut."+key]=about(a,turn(angle,"X"))
            q["shoe."+key]=T(q["strut."+key]@b-b)
    return q


def actions(rig,rest=REST,clips=CLIPS,sample=motion):
    scene=bpy.context.scene
    scene.frame_start,scene.frame_end=1,max(clips.values())+1
    scene.render.fps=30
    tracks=[]
    for name,n in clips.items():
        for i in range(n+1):
            q=sample(name,i/n)
            for label,(parent,m) in rest.items():
                if label.startswith("seat") or label=="pilot":
                    continue
                d=q[label]
                if parent and parent!="base":
                    d=q[parent].inverted() @ d
                c=m.translation
                local=art.ACROSS @ T(-c) @ d @ T(c) @ art.ACROSS
                b=rig.pose.bones[label]
                b.location=local.translation
                b.rotation_quaternion=local.to_quaternion()
                b.keyframe_insert("location",frame=i+1)
                b.keyframe_insert("rotation_quaternion",frame=i+1)
        data=rig.animation_data
        action=data.action
        action.name=name
        data.action=None
        row=data.nla_tracks.new()
        row.name=name
        strip=row.strips.new(name,1,action)
        strip.action_slot=action.slots[0]
        row.mute=True
        tracks.append(row)
    tracks[0].mute=False
    scene.frame_set(1)
