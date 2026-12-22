"""Anvil deployment. Rigid transformations from the shop frame to world
space. The same solution locates the armature, its keys and the contact test."""
from _metal import *

T = Matrix.Translation
def rot(a,axis):
    return Matrix.Rotation(radians(a),4,axis)

def ease(t,a=0,b=1):
    f=max(0,min(1,(t-a)/(b-a)))
    return f*f*(3-2*f)

N=14
R=.51
PITCH=2*R*sin(pi/N)
SPAN=PITCH*5
HEIGHT=R+.095
Z=4-SPAN-R*cos(pi/N)-.095
X=1.345
WHEEL=R*cos(pi/N)-.024
PODS=[(s,e,('r' if s>0 else 'l')+('f' if e<0 else 'b')) for s in SIDES for e in SIDES]
TABLE=1.727
PIVOT=(0,TABLE+.69,-1.65)
RAM=.486
UPPER=.318
LOWER=.426

def chain():
    """Each chord has the straight-run pitch, including across the closure."""
    nodes=[]
    for sign in SIDES:
        for i in range(10):
            nodes.append((sign*(-SPAN+i*PITCH),sign*R))
        for i in range(N//2):
            a=tau*i/N
            nodes.append((sign*(SPAN+R*sin(a)),sign*R*cos(a)))
    for (z,y),(u,v) in zip(nodes,nodes[1:]+nodes[:1]):
        assert abs(math.hypot(u-z,v-y)-PITCH)<1.e-6
        yield T((0,(y+v)/2,(z+u)/2)) @ Matrix.Rotation(atan2(y-v,u-z),4,'X')

SHOES=list(chain())

def frames(t,recoil=0):
    q={}
    def add(key,parent,frame):
        q[key]=(parent,frame)
        return frame
    def cylinder(name,parent,a,b,length,count):
        vec=b-a
        d=vec.normalized()
        assert length-.005<=vec.length<count*length-.015,(name,vec.length)
        for j in range(count):
            where=a+(vec-d*length)*(j/(count-1))
            add(name+str(j),parent,T(where) @ art._facing(d))

    add('base','',Matrix.Identity(4))
    swing=ease(t,0,.62)
    drop=.256*ease(t,.58,1)
    body=add('keel','base',T((0,-drop,0)))
    add('slew','keel',body @ T((0,TABLE,.25)))
    # A cassette clears its tunnel before the trunnions rotate. The two
    # mining drills retract on the same cradle, leaving the tips exposed.
    rise=ease(t,.45,1)
    tilt=add('tilt','slew',body @ T(PIVOT) @ rot(51*rise,'X'))
    for s,k in [(-1,'l'),(1,'r')]:
        add('short.'+k,'tilt',tilt @ T((s*1.002,0,.21*rise+recoil*.156)))
        for j in range(3):
            z=2.008-1.86*ease(t,.085,.447)-j*1.858*ease(t,.43,.945)
            add('rail.'+k+str(j),'tilt',tilt @ T((s*(.318+.048*rise),0,z)))
        a=V((s*.934,1.055-drop,0))
        deploy=ease(t,.16,1)
        spread=ease(t,.12,.87)
        angle=radians(49*deploy)
        # Keep the hinged sole clear of grade throughout its roll.
        roll=90*(1-ease(t,.26,.873))
        y=.22+.23*(1-deploy)+.276*sin(pi*ease(t,.26,.873))
        f=V((s*(1.47+.86*spread+.994*sin(angle)),y,0))
        b=f+V((-s*.994*sin(angle),.994*cos(angle),0))
        add('kneel.'+k,'keel',T(b) @ rot(s*degrees(angle),'Z'))
        add('sole.'+k,'kneel.'+k,T(f) @ rot(s*roll,'Z'))
        # Leave the bearing radius at both ends. Only the end pins enter
        # the cheeks, even when all stages of a ram are nested.
        up=(b-a).normalized()
        cylinder('boom.'+k,'keel',a+.188*up,b-.151*up,UPPER,4)
        # Parallel jacks run either side of the excavator link.
        down=(f-a).normalized()
        cylinder('jack.'+k,'keel',a+.189*down,f-.108*down,LOWER,5)
    for s,e,k in PODS:
        pivot=V((s*(.803+.227*swing),.764,e*(.944+.365*swing)))
        slide=add('slide.'+k,'keel',T(pivot))
        arm=add('arm.'+k,'slide.'+k,slide @ rot(s*e*33*swing,'Y'))
        pod=add('pod.'+k,'arm.'+k,arm @ T((s*(X-.803),HEIGHT-.764,e*(Z-.944))))
        a=V((s*.736,.882-drop,e*2.5))
        b=arm @ V((-s*.018,.118,e*.85))
        cylinder('push.'+k,'keel',a,b,RAM,2)
        for j,p in enumerate(SHOES):
            add('link.'+k+str(j),'pod.'+k,pod @ p)
        for tag,dy,dz in [('drive',0,e*SPAN),('idler',0,-e*SPAN),
                          ('bogeyA',-.234,-.322),('bogeyB',-.234,.322)]:
            add(tag+'.'+k,'pod.'+k,pod @ T((0,dy,dz)))
    return q


def changes(t,rest,recoil=0):
    return {k:m @ rest[k][1].inverted() for k,(_,m) in frames(t,recoil).items()}


def bones_for(layout):
    art.BONES[:]=[(k,parent,tuple(m.translation)) for k,(parent,m) in layout.items()]
    art.ENDS.clear()
