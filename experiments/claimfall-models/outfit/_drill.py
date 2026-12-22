"""Common clock, grip space and rigid two-link solvers for both Roughneck shapes."""
from _miner import reach, CARRY, GRIP
from _forge import *

T=Matrix.Translation
I=Matrix.Identity(4)
SIDED=((-1,".l"),(1,".r"))
CLIPS=dict(idle=120,walk=36,run=16,sprint=14,aim=24,fire=3,reload=36,fall=45)
# (metres per second, frames on ground, step height)
PACE=dict(walk=(1.35,21,.118),run=(6.5,3,.266),sprint=(6.5*1.35,2,.293))
H=V((0,.948,.097))
C=V((0,1.275,-.04))
N=V((0,1.646,-.185))
REST={"root":("",I),"carrier":("root",I),"hips":("root",T(H)), "spine":("hips",T((0,1.109,.04))), "chest":("spine",T(C)),
      "neck":("chest",T(N)), "head":("neck",T(N))}
# The other shape's ground origin stays with the wearer during a fall.
# Without this marker the importer guesses walking speed from the magazine.
WEAPON={"root":("",I),"ground":("root",I),"base":("root",I)}
for key in ("slide1","slide2","magazine"):
    WEAPON[key]=("base",T((0,-.055,-.159)))
ARMS={}
for s,k in SIDED:
    REST["leg"+k]=("hips",T((s*.119,.948,.097)))
    REST["shin"+k]=("leg"+k,T((s*.233,.526,-.067+s*.061)))
    REST["foot"+k]=("root",T((s*.292,.109,.055+s*.092)))
    a,e,rest,pose,grip,*_=reach(s)
    ARMS[k]=(a,e,rest,pose,grip)
    REST["arm"+k]=("chest",T(a))
    REST["fore"+k]=("arm"+k,T(e))
    REST["hand"+k]=("carrier",T(e+rest))
    REST["shell"+k]=("chest",T((s*.42,1.57,-.05)))


def rot(axis,v):
    return Matrix.Rotation(radians(v),4,axis)


def about(p,r):
    return T(p) @ r @ T(-p)


def ease(x,a,b):
    t=max(0,min(1,(x-a)/(b-a)))
    return t*t*(3-2*t)


def arc(x,a,b,c,d):
    return ease(x,a,b)*(1-ease(x,c,d))


def swivel(p,q,x,y):
    return T(x) @ (q-p).rotation_difference(y-x).to_matrix().to_4x4() @ T(-p)


def solve(top,end,pole,a,b):
    axis=end-top
    length=axis.length
    axis.normalize()
    if length>a+b+.0001 or length<abs(a-b):
        raise ValueError(f"joint limits {length:.4f} outside {abs(a-b):.4f}..{a+b:.4f}")
    along=(length*length+a*a-b*b)/(2*length)
    bend=(pole-axis*axis.dot(pole)).normalized()
    return top+axis*along+bend*sqrt(max(0,a*a-along*along))


def boot(name,t,s,k):
    if name not in PACE:
        return I
    speed,frames,height=PACE[name]
    n=CLIPS[name]
    f=(t*n+(n/2 if s<0 else 0))%n
    v=max(0,(f-frames)/(n-frames))
    lift=sin(pi*v)**1.25
    stride=speed*n/30
    z=stride*(f/n-frames/(2*n)-ease(v,0,1))
    walk=name=="walk"
    if not walk:
        # A high heel behind the hip, then tuck the knee below the weapon.
        lift*=1+.47*sin(tau*v)
        z+=.066*arc(v,.51,.82,.852,1)
    shift=V((s*((-.043 if walk else -.085)+.021*lift),
             height*lift,z+.042-s*.092))
    ankle=REST["foot"+k][1].translation
    return T(shift) @ about(ankle,rot("Y",s*10) @ rot("X",-(14 if walk else (42 if v<.5 else 19))*lift*sin(tau*v)))


def leg(q,s,k,ankle):
    a,b,c=(REST[n+k][1].translation for n in ("leg","shin","foot"))
    top,end=q["hips"] @ a,ankle @ c
    knee=solve(top,end,V((s*.133,0,-1)),(a-b).length,(c-b).length)
    q["leg"+k]=swivel(a,b,top,knee)
    q["shin"+k]=swivel(b,c,knee,end)
    q["foot"+k]=ankle


def arm(q,s,k,local):
    a,e,rest,pose,_=ARMS[k]
    carry=local @ CARRY.inverted()
    wrist=carry @ pose @ (e+rest)
    # The elbow travels on a constant radius about the grip. The top of
    # the rig slides inside the ribbed bearing below the shoulder shell.
    dx=s*.533-wrist.x
    dy=min(1.228-wrist.y,.364)
    elbow=wrist+V((dx,dy,sqrt(rest.length**2-dx*dx-dy*dy)))
    anchor=V((s*.333,1.492,-.064))
    socket=elbow+(anchor-elbow).normalized()*(e-a).length
    q["arm"+k]=q["chest"] @ swivel(a,e,socket,elbow)
    q["fore"+k]=q["chest"] @ swivel(pose @ e,pose @ (e+rest),elbow,wrist) @ pose
    q["hand"+k]=q["chest"] @ carry @ pose


def movement(name,t):
    w=tau*t
    walk=name=="walk"
    fast=name in ("run","sprint")
    dash=name=="sprint"
    idle=sin(w*2) if name=="idle" else 0
    breathe=sin(w) if name=="idle" else 0
    def sight(at):
        if name=="aim":
            return ease(at,.06,.86)
        if name=="reload":
            return 1-.87*arc(at,0,.27,.73,1)
        return float(name=="fire")
    aim=sight(t)
    lagged=sight(t-.065*30/CLIPS[name])
    load=arc(t,0,.27,.73,1) if name=="reload" else 0
    shot=arc(t,0,1/3,1/3,1) if name=="fire" else 0
    kick=arc(t,0,2/3,2/3,1) if name=="fire" else 0
    fall=ease(t,.11,.708) if name=="fall" else 0
    bounce=arc(t,.708,.775,.775,.95) if name=="fall" else 0
    fold=arc(t,0,.31,.31,.68) if name=="fall" else 0
    drop=.017+.023*aim+.017*kick+.006*idle
    x=.033*breathe
    back=.022*kick
    pitch=-3*aim+1.8*kick+.84*idle
    yaw=-63*aim+2*breathe
    bank=-1.2*breathe
    if walk:
        drop=.089+.027*cos(2*w-.55)
        x=.048*sin(w-.26)
        yaw=-6*cos(w-.25)
        bank=-2*sin(w)
    if fast:
        lag=.88 if dash else 1.18
        drop=(.101 if dash else .083)+.045*cos(2*w-lag)
        x=.027*cos(w-.55)
        yaw=-8*cos(w-.59)
        pitch=(-12 if dash else -9)-3*cos(2*w-lag-.68)
        bank=3*sin(w-.51)
    travel=T((0,0,-PACE[name][0]*CLIPS[name]*t/30)) if name in PACE else I
    q={"root":travel,"ground":travel,"hips":travel @ T((x,-drop,back))}
    if name=="fall":
        q["hips"]=T((0,-.017-.648*fall-.14*fold+.032*bounce,.61*fall)) @ about(H,rot("X",69*fall))
        pitch=22.75*fall-7*bounce-11*fold
    q["spine"]=q["hips"] @ about(H,rot("Y",.54*yaw) @ rot("X",pitch))
    q["chest"]=q["spine"] @ about(C,rot("Y",.46*yaw) @ rot("Z",bank))
    q["neck"]=q["chest"]
    q["head"]=q["chest"] @ about(N,rot("Y",53*aim+5*breathe) @ rot("X",-pitch*.61-7*load-3*shot))
    sway=sin(w-.7) if walk or fast else 0
    grip=GRIP.lerp(V((.31,1.356,-.676)),aim)+V((.011*sway,.018*idle+.018*sway+.123*load,-.038-.034*load))
    if fast:
        grip+=V((.007,.297 if dash else .273,-.207))
    lift=(3 if walk else 4)*sway-3*dash+4*shot
    gun=T(grip) @ rot("Y",80-17*aim-5*load) @ rot("X",lift) @ rot("Z",14*load) @ T((0,0,.047*shot))
    q["carrier"]=q["base"]=q["chest"] @ gun
    feed=arc(t,.21,.46,.581,.752) if name=="reload" else 0
    for i,key in enumerate(("slide1","slide2","magazine"),1):
        q[key]=q["base"] @ T((0,-.095*i*feed,.0102*i*feed))
    for s,k in SIDED:
        ankle=travel @ boot(name,t,s,k)
        leg(q,s,k,ankle)
        if fast:
            # The heel ram shortens as the shin rolls over the toe.
            roll=(q["shin"+k].to_3x3() @ V((0,1,0))).z
            q["shin"+k]=T((0,.019*ease(-roll,.35,.66),0)) @ q["shin"+k]
        arm(q,s,k,gun)
        delayed=sin(w-.7-.062*tau*30/CLIPS[name]) if walk or fast else sin(2*w-.21) if name=="idle" else -fold
        shoulder=REST["shell"+k][1].translation
        q["shell"+k]=q["chest"] @ T((s*.054,.022+.014*delayed+.022*lagged,.014*kick)) @ about(
            shoulder,rot("X",5*delayed+7*lagged+2*kick) @ rot("Z",s*(3*delayed+4*lagged)))
    return q


def key(rig,rest):
    scene=bpy.context.scene
    scene.render.fps=30
    scene.frame_start,scene.frame_end=1,1+max(CLIPS.values())
    tracks=[]
    for name,n in CLIPS.items():
        previous={}
        for i in range(n+1):
            world=movement(name,i/n)
            for label,(parent,m) in rest.items():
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
