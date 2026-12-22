"""Shared stock, inspection fittings and export for the first claim."""
import os
from functools import partial
from _hall import *
from _access import trim as strip, guard, windows, tag, hatch
from _quarry import cap
from _depot import paths
paths.update({"V":"06204066","X":"0660 0066","J":"266661500010","Q":"011050616556160501 3360","Z":"06660060"})
DETAIL=int(os.getenv("PHASE","2"))
I=Matrix.Identity(4)
O=(0,0,0)


def make(name,rest,clips,sample,build,proxy=False):
    art.BONES.clear()
    art.ENDS.clear()
    art.BONES.extend((k,p,tuple(m.translation)) for k,(p,m) in rest.items())
    if art._export.__name__=="_export":
        home=Path.home()/".local/share/claimfall-models"/name
        animate=partial(actions,rest=rest,clips=clips,sample=sample)
        art._export=partial(save,master=home/(name+".blend"),rest=rest,animate=animate,
                            proxy=proxy or not DETAIL)
    with asset(name,bend=34),bone("base"):
        build()


def face(x,y,z,angle=0,tilt=0):
    return move(T((x,y,z)) @ turn(angle,"Y") @ turn(tilt,"X"))


def grille(x,y,z,w,h,n,mat=mill):
    with face(x,y,z):
        slab(0,0,0,w,h,.103,joint,.068,.012)
        channel(-.064,.024,w+.023,h+.023,min(.055,w*.19,h*.19),min(.034,.11*w),mat,.006)
        pitch=(h-.063)/n
        for j in range(n):
            with face(0,(j-(n-1)*.5)*pitch,-.054,0,-28):
                slab(0,0,0,w-.078,pitch*.43,pitch*.85,vent,.008,.005)


def lamp(x,y,z,r):
    with face(x,y,z):
        for rad,d,offset,m in [(1,.54,0,vent),(.87,.26,-.27,steel),(.76,.22,-.34,joint),(.651,.183,-.399,bright)]:
            tube(r*rad,r*d,(0,0,r*offset),"Z",sides=56,round=r*.071,stuff=m)
        for j in (-1,0,1):
            pin((r*j*.35,-.726*r,-.5*r),(r*j*.35,.726*r,-.5*r),.043*r,mid,16)


def bank(at,normal,r,n=8,stock=mid):
    with axis(at,normal):
        tube(r,.19*r,hole=.75*r,sides=64,round=.016*r,stuff=stock)
        def one():
            bolt((0,.09*r,r*.868),U,.056*r)
        repeats(n,"Y",one)


def conduit(points,r,mat=joint):
    hose(points,r,24,stuff=mat,smooth=8)
    for start,end in ((points[0],points[1]),(points[-1],points[-2])):
        a=V(start)
        u=(V(end)-a).normalized()
        pin(a,a+u*r*2.17,1.43*r,mid,24)
        pin(a+u*r*1.9,a+u*r*2.62,1.26*r,ochre,24)


def hatch_plate(x,y,z,w,h,m=mill):
    with face(x,y,z):
        slab(0,0,0,w,h,.062,joint,.089,.009)
        slab(0,0,-.036,w*.94,h*.94,.047,m,.087,.009)
        for a in SIDES:
            for b in SIDES:
                bolt((a*w*.365,b*h*.362,-.061),F,min(w,h)*.042)
        handles((-.166*w,0,-.056),(.166*w,0,-.056),(0,0,-.09*h),.018*h)


def vent_well(at,r,blades=11,rotating=None,flush=False):
    """Fan well with a removable grille and pitched vanes, top at y=0."""
    with face(*at):
        with move(Matrix.Scale(r,4)):
            for rad,inner,y,h,m in ((1,.846,-.151,.301,cast),(.945,.813,-.073,.118,mid),
                                    (.84,.766,-.157,.173,graph),(.802,0,-.311,.121,joint)):
                tube(rad,h,(0,y,0),hole=inner,sides=80,round=.016,stuff=m)
            def cleat():
                pin((0,-.071,.76),(0,-.071,.97),.022,vent,16)
                bolt((0,-.028,.913),U,.025)
            repeats(14,"Y",cleat)
            def rotor():
                hub((0,-.124,0),U,.242,ochre,6)
                def vane():
                    with face(0,-.175,.45,0,0),move(turn(17,"Z")):
                        plate([(-.069,-.293),(.052,-.274),(.146,.201),
                               (.127,.29),(-.061,.286)],.036,along="Y",round=.011,stuff=mill)
                repeats(blades,"Y",vane)
            if rotating:
                with bone(rotating):
                    rotor()
            else:
                rotor()
            if flush:
                for i in range(-8,9):
                    z=.086*i
                    x=sqrt(.818**2-z*z)
                    pin((-x,-.036,z),(x,-.036,z),.022,vent,16)
            else:
                tube(.61,.049,(0,-.059,0),hole=.57,sides=72,round=.009,stuff=graph)
                repeats(6,"Y",lambda:pin((0,-.059,.06),(0,-.059,.833),.027,vent,20))


def ladder(x,y,z,steps):
    h=.305*steps
    for s in SIDES:
        X=x+s*.313
        pin((X,y,z),(X,y+h,z),.042,ochre,24)
        for i in range(0,steps,4):
            pin((X,y+.305*i+.097,z),(X,y+.305*i+.097,z+.403),.052,mid,20)
            bolt((X,y+.305*i+.097,z-.044),F,.025)
    for i in range(steps):
        pin((x-.318,y+.305*i+.171,z),(x+.318,y+.305*i+.171,z),.032,piston,20)


def pipe_stack(x,y,z,r,h,mat=mill):
    """Pressure bottle with torispherical ends and a screw-in neck."""
    with face(x,y,z):
        profile=[(0,0),(.68*r,0),(.89*r,.09*r),(.974*r,.21*r),(r,.45*r),
                 (r,h-.56*r),(.986*r,h-.41*r),(.921*r,h-.27*r),(.774*r,h-.129*r),
                 (.538*r,h-.046*r),(.293*r,h),(0,h)]
        lathe(profile,sides=80,round=.021*r,steps=4,stuff=mat)
        for height in (.19*h,.77*h):
            tube(1.033*r,.111*r,(0,height,0),hole=.976*r,sides=80,round=.017*r,stuff=vent)
            for s in SIDES:
                slab(.077*s*r,height,-1.019*r,.092*r,.154*r,.139*r,mid,.023*r,.009*r)
            pin((-.165*r,height,-1.063*r),(.165*r,height,-1.063*r),.042*r,steel)
        bank((0,h,0),U,.33*r,8)
        tube(.23*r,.203*r,(0,h+.08*r,0),sides=48,round=.013*r,stuff=vent)


@contextmanager
def section(label):
    """Freeze independent fittings together, updating the scene once per batch."""
    previous=set(art._all())
    with skin(label):
        yield
    groups={}
    for obj in art._all():
        if obj not in previous:
            groups.setdefault((obj["skin"],obj["bone"]),[]).append(obj)
    graph=bpy.context.evaluated_depsgraph_get()
    # Read every evaluated mesh before changing any of their inputs.
    parts=[(o,bpy.data.meshes.new_from_object(o.evaluated_get(graph)))
           for batch in groups.values() for o in batch]
    for o,m in parts:
        m.transform(o.matrix_world)
        o.modifiers.clear()
        o.data=m
        o.matrix_world=I
    bpy.context.view_layer.update()
    for (kind,tag),batch in groups.items():
        first=batch[0]
        if len(batch)>1:
            with bpy.context.temp_override(active_object=first,object=first,
                     selected_editable_objects=batch,selected_objects=batch):
                bpy.ops.object.join()
        first.name=kind+" "+tag
    if len(parts)>100:
        print("ART section",label,len(parts),flush=True)
