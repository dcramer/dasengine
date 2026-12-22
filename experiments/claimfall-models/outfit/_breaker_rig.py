"""World-space pivots, gait and recoil for the two-drill pressure suit."""
from _metal import *
from _foundry import armature, bind

T=Matrix.Translation
I=Matrix.Identity(4)
def turn(angle,axis):
    return Matrix.Rotation(radians(angle),4,axis)


def about(at,m):
    return T(at) @ m @ T(-V(at))


def ramp(x,a,b):
    v=min(1,max(0,(x-a)/(b-a)))
    return v*v*(3-2*v)


def bell(t,a,b,c):
    return ramp(t,a,b)*(1-ramp(t,b,c))


SIDES_BY_NAME=[(-1,".l"),(1,".r")]
HIPS=V((0,.989,.054))
CHEST=V((0,1.267,-.012))
HEAD=V((0,1.652,-.201))
REST={"hips":("",T(HIPS)),"spine":("hips",T((0,1.117,.031))),
      "chest":("spine",T(CHEST)),"neck":("chest",T((0,1.59,-.13))),
      "head":("neck",T(HEAD))}
ANGLE=-54
for s,k in SIDES_BY_NAME:
    REST["leg"+k]=("hips",T((s*.191,.965,.051)))
    REST["shin"+k]=("leg"+k,T((s*.302,.565,-.167)))
    REST["foot"+k]=("shin"+k,T((s*.373,.143,.024)))
    REST["arm"+k]=("chest",T((s*.504,1.621,-.026)))
    REST["fore"+k]=("arm"+k,T((s*.703,1.135,.008)) @ turn(ANGLE,"X"))
    REST["hand"+k]=("fore"+k,REST["fore"+k][1] @ T((0,0,-.362)))


def origin(bone):
    return REST[bone][1].translation


def set_bones():
    skeleton("../../../games/lowlight/client/models/warden.model")
    assert dict((bone,parent) for bone,parent,_ in art.BONES)=={k:p for k,(p,_) in REST.items()}
    art.BONES[:]=[(k,p,tuple(origin(k))) for k,p,_ in art.BONES]
    art.ENDS.clear()


STRIDE=1.36
CLIPS={"stand":90,"walk":48,"shot":45}
CONTACT=28/48

def step(t,s):
    """Linear stance at the speed of the ground. Bring the sole back
    with a smooth swing and only roll the ankle while the foot is clear."""
    p=(t+(.5 if s<0 else 0))%1
    v=max(0,(p-CONTACT)/(1-CONTACT))
    lift=sin(pi*v)**2
    z=STRIDE*(p-CONTACT/2-ramp(v,0,1))
    return V((s*.017*lift,.143*lift,z)),13*lift*sin(2*pi*v)


def leg(q,k,ankle):
    hip,knee,foot=(origin(n+k) for n in ("leg","shin","foot"))
    top=q["hips"] @ hip
    end=ankle @ foot
    direction=(end-top).normalized()
    distance=(end-top).length
    a,b=(hip-knee).length,(knee-foot).length
    assert abs(a-b)<distance<a+b,(k,distance,a+b)
    along=(a*a-b*b+distance**2)/(2*distance)
    pole=V((.068 if k==".r" else -.068,0,-1))
    bend=(pole-direction*direction.dot(pole)).normalized()
    mid=top+direction*along+bend*sqrt(a*a-along*along)
    for name,p,r,x,y in (("leg",hip,knee,top,mid),("shin",knee,foot,mid,end)):
        q[name+k]=T(x) @ (r-p).rotation_difference(y-x).to_matrix().to_4x4() @ T(-p)
    q["foot"+k]=ankle


def motion(clip,t):
    walk=clip=="walk"
    w=tau*t
    idle=sin(w) if clip=="stand" else 0
    fire=bell(t,.395,.445,.68) if clip=="shot" else 0
    aim=bell(t,0,.33,1) if clip=="shot" else 0
    if clip=="shot" and t>.33:
        aim=1-ramp(t,.662,1)
    if walk:
        sway=.055*sin(w-.215)
        drop=.055+.04*cos(w*2-.38)
        z=-STRIDE*t
    else:
        sway=0
        drop=.037*fire+.007*idle
        z=.039*fire
    q={"hips":T((sway,-drop,z))}
    q["spine"]=q["hips"] @ about(origin("spine"),turn(-1.8*aim+4*fire+.71*idle,"X"))
    q["chest"]=q["spine"] @ about(CHEST,turn(4.1*cos(w) if walk else -4*aim,"Y"))
    q["neck"]=q["chest"]
    q["head"]=q["neck"] @ about(HEAD,turn(4*idle+4*aim,"Y") @ turn(-3*fire,"X"))
    for s,k in SIDES_BY_NAME:
        foot=origin("foot"+k)
        travel,rock=step(t,s) if walk else (V((0,0,0)),0)
        ankle=T(travel+V((0,0,-STRIDE*t if walk else 0))) @ about(foot,turn(rock,"X"))
        leg(q,k,ankle)
        forward=(s*9*cos(w) if walk else (10 if s>0 else 2)*aim-.9*idle)
        # Swing the heavy rails past the rising knee. The socket carries
        # the weight and the vent half stays with the breastplate.
        spread=s*(5.2-3.2*s*sin(w)) if walk else 0
        q["arm"+k]=q["chest"] @ about(origin("arm"+k),turn(spread,"Z") @ turn(forward,"X"))
        elevate=(4+4*s*cos(w-.53) if walk else (46 if s>0 else 17)*aim)
        q["fore"+k]=q["arm"+k] @ about(origin("fore"+k),turn(elevate+(3*fire if s>0 else 0),"X"))
        setback=.114*fire if s>0 else 0
        q["hand"+k]=q["fore"+k] @ T(turn(ANGLE,"X").to_3x3() @ V((0,0,setback)))
    return q


def key(rig):
    scene=bpy.context.scene
    scene.render.fps=30
    scene.frame_start,scene.frame_end=1,91
    tracks=[]
    for name,n in CLIPS.items():
        previous={}
        for i in range(n+1):
            world=motion(name,i/n)
            for label,(parent,m) in REST.items():
                bone=rig.pose.bones[label]
                d=world[label]
                if parent:
                    d=world[parent].inverted() @ d
                c=m.translation
                local=art.ACROSS @ T(-c) @ d @ T(c) @ art.ACROSS
                bone.location=local.translation
                r=local.to_quaternion()
                if label in previous and previous[label].dot(r)<0:
                    r.negate()
                previous[label]=r
                bone.rotation_quaternion=r
                bone.keyframe_insert("location",frame=1+i)
                bone.keyframe_insert("rotation_quaternion",frame=1+i)
        data=rig.animation_data
        action=data.action
        action.name=name
        data.action=None
        track=data.nla_tracks.new()
        track.name=name
        strip=track.strips.new(name,1,action)
        strip.action_slot=action.slots[0]
        track.mute=True
        tracks.append(track)
    tracks[0].mute=False
    scene.frame_set(1)
