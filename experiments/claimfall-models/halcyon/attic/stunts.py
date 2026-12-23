"""Kinematic fight. The plugs and terminals set both ends of a constant length lead."""
from form import *
from march import translated, solve, pivot
from mathutils import Vector, Matrix
from pace import swing
from props import wire
from movement import smooth
support={}
N=14

def lead(tag):
    return "flex"+tag

def names(tag):
    return [lead(tag)+str(i) for i in range(N+1)]

def cable(p,q,s):
    # Inextensible circular bow, sampled in equal angles from the plug to the battery.
    p,q=V(p),V(q)
    d=unit(q-p)
    v=V([.58*s,-1,.115])
    v=unit(v-d*np.dot(v,d))
    length=np.linalg.norm(q-p)
    slack=.3335 if s>0 else .776
    lo,hi=.001,3.12
    for _ in range(17):
        t=(lo+hi)*.5
        if slack*sin(t)/(N*sin(t/N))>length:lo=t
        else:hi=t
    a=np.linspace(-t,t,N+1)
    span=length/(2*sin(t))
    return (p+q)*.5+span*(d*sin(a[:,None])+v*(cos(a[:,None])-cos(t)))

def flex(s,tag,end):
    p=([267,1251,-135] if s>0 else [-167,1180,25])
    line=cable(V(p)*.001,end*.001,s)*1000
    for key,pt in zip(names(tag),line):bone(key,"hips",pt)
    wire(names(tag)[0],"scarlet" if s>0 else "rubber",line,5.7,n=16,m=84,front=F)
    if s<0:
        wire("hips","rubber",[(267,1251,27),(174,1216,148),(15,1194,178),(-115,1186,118),p],6,m=31,front=Y)

def hang(obj,src,n,m):
    b=src["bone"]
    if b.startswith("flex"):
        obj.vertex_groups.clear()
        t=np.repeat(np.linspace(0,N,m+1),n)
        art.hang(obj,lambda x,y,z:{k:np.maximum(0,1-abs(t-j)) for j,k in enumerate(names(b[-3:-1]))})
    if b=="curtain":
        obj.vertex_groups.clear()
        def weights(x,y,z):
            t=np.clip((1.461-y)*2.97,0,3)
            return {k:np.maximum(0,1-abs(t-j)) for j,k in enumerate(["curtain","pleat0","pleat1","pleat2"])}
        art.hang(obj,weights)

def aim(hand,point,axis,direction):
    return Matrix.Translation(point)@((hand.to_3x3()@axis).rotation_difference(direction).to_matrix().to_4x4())@Matrix.Translation(-point)@hand

def act(clip,i,n,p):
    t=i/n
    a=t*2*pi
    travel=clip in ("walk","run")
    run=clip=="run"
    length=(6.5 if run else 1.32)*n/30 if travel else 0
    duty=(4 if run else 17)/n
    root=translated(z=-length*t)
    thrust=smooth((t-.086)/.265)*smooth((.955-t)/.354) if clip=="lunge" else 0
    catch=smooth((t-.355)/.084)*smooth((.915-t)/.38) if clip=="lunge" else 0
    bow=smooth(min(t/.41,(1-t)/.37)) if clip=="bow" else 0
    fall=clip=="fall"
    faint=smooth(t/.30) if fall else 0
    drop=smooth((t-.306)/.367) if fall else 0
    bob=cos(2*(a-pi*duty))
    low=(.206+.022*bob if run else .067+.025*bob) if travel else .021+.009*cos(a)
    hip=root@translated(.024*cos(a-pi*duty) if travel else .041*thrust,-low-.242*thrust-.097*bow-.054*faint,-.233*thrust)
    lean=-(18 if run else 4 if travel else 0)-bow*47-thrust*21+catch*14+faint*7
    chest=hip@pivot(p["chest"],lean,"X")@pivot(p["chest"],2*sin(a)-thrust*14+catch*22,"Y")
    head=chest@pivot(p["head"],5-lean*.7-36*bow+2*sin(a)-8*thrust+9*faint,"X")@pivot(p["head"],-6-5*sin(a),"Y")
    r=dict(root=root,hips=hip,chest=chest,head=head,shade=head)
    for j,tag in enumerate((".r",".l")):
        s=1-2*j
        h,k,f=[p[z+tag] for z in ("leg","shin","tin")]
        if travel:
            z,lift,u=swing((t+j*.5)%1,duty,length)
            foot=root@translated(-s*.045,(.428 if run else .171)*lift,z-f.z)@pivot(f,-lift*(20 if run else 10),"X")
        else:
            foot=translated(y=.113*sin(pi*thrust)*(1-j),z=-.337*thrust*(1-j))
        r["leg"+tag],r["shin"+tag]=solve(h,k,f,hip@h,foot@f,Vector((.24*s,0,-1)))
        r["tin"+tag]=foot
        u,v,w=[p[z+tag] for z in ("arm","elbow","fist")]
        reach=(s*(.134 if run else .062)*sin(a)+(.12 if run else 0)) if travel else .013*cos(a)
        target=w+Vector((s*(-.07*thrust+.085*bow),.262*thrust-.167*catch+.155*bow if not j else .048*bow,reach+(-.419*thrust+.347*catch if not j else .161*thrust)))
        target=chest@target
        if j: target=target.lerp(head@Vector((-.108,1.854,-.198)),faint)
        else: target=target.lerp(chest@Vector((.44,1.10,-.253)),faint)
        shoulder=chest@u
        dist=(u-v).length+(w-v).length-.001
        if (target-shoulder).length>dist:target=shoulder+(target-shoulder).normalized()*dist
        pole=Vector((s*.63,-1,.41))
        r["arm"+tag],r["elbow"+tag]=solve(u,v,w,shoulder,target,pole)
        axis=Vector((s*.60,.62 if s>0 else .371,-.654)).normalized()
        dest=axis.lerp(Vector((.16,.033,-1) if not j else (-.86,.14,-.19)),thrust).lerp(Vector((.59,.84,-.54)),catch)
        dest=dest.lerp(Vector((s*.83,.019,-.73)),bow)
        dest=dest.lerp(Vector((.18,-.591,-.87) if not j else (-.14,.726,-.61)),faint)
        if j:dest=dest.lerp(Vector((.53,.06,-.93)),smooth(drop*2))
        dest=dest+Vector((0,.068*sin(a+j),reach*.6))
        hand=aim(Matrix.Translation(target-w),target,axis,dest.normalized())
        r["fist"+tag]=hand
        if not j:
            off= (i%31 in (5,6,9) or (clip=="lunge" and .362<t<.52))
            x=axis.cross(Vector((0,1,0))).normalized()
            y=axis.cross(x)
            for l in range(4):
                angle=l*pi/2
                r["gas"+str(l)]=hand@Matrix.Translation((cos(angle)*x+sin(angle)*y)*(-.012 if off else 0))
        # Rotate the cross section of each lead as its tangent changes.
        keys=names(tag)
        old=V([list(p[b]) for b in keys])
        new=cable(hip@p[keys[0]],hand@p[keys[-1]],s)
        for b,d,e,q in zip(keys,np.gradient(old,axis=0),np.gradient(new,axis=0),new):
            turn=Vector(d).rotation_difference(Vector(e))
            r[b]=Matrix.Translation(Vector(q))@turn.to_matrix().to_4x4()@Matrix.Translation(-p[b])
    sheet=chest
    for j,b in enumerate(["curtain","pleat0","pleat1","pleat2"]):
        pitch=-(5 if run else 1)-1.2*sin(a-j*.83)
        if j==0:pitch+=-lean*.71
        sheet=sheet@pivot(p[b],pitch,"X")@pivot(p[b],2.31*sin(a-j*.58),"Z")
        r[b]=sheet
    if fall:
        roll=pivot(hip@p["hips"],99*drop,"Z")
        for b in r:
            if b!="root":r[b]=roll@r[b]
        floor=min((xyz@np.array(r[b][1])[:3]).min()+r[b][1][3] for b,xyz in support.items() if b!="shade")
        for b in r:
            if b!="root":r[b]=translated(y=-floor)@r[b]
        # Slip off the head, bounce on the beaded rim and roll on the sloping side.
        q=smooth((t-.43)/.283)
        spin=smooth((t-.595)/.405)
        c=p["shade"]
        centre=r["head"]@c
        centre.x-=.521*q
        centre.z+=.43*spin
        orient=r["head"].to_quaternion().slerp(Matrix.Rotation(1.19,4,"Z").to_quaternion(),q)
        hat=Matrix.Translation(centre)@orient.to_matrix().to_4x4()@pivot(Vector((0,0,0)),108*spin,"Y")@Matrix.Translation(-c)
        floor=(support["shade"]@np.array(hat[1])[:3]).min()+hat[1][3]
        r["shade"]=translated(y=max(-floor,-q*floor)+.062*sin(2*pi*spin)**2)@hat
    return r

takes={"idle":72,"walk":30,"run":16,"lunge":36,"bow":60,"fall":72}
score={"tubes":(act,list(takes.items()))}
