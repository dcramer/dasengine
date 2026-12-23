"""Small steel exposures where the wearer scrapes a rib or kneels to work."""
from _relief import *
from mathutils.bvhtree import BVHTree
import random

primer=enamel("brownlead","794129",.62,.24)
fresh=enamel("exposed","d8d2bf",.29,.82)


def scratch(surf,start,run,width,seed):
    """Irregular primer lip around a single chip. Follow the original pressing."""
    rng=random.Random(seed)
    dx,dy=run
    length=math.hypot(dx,dy)
    count=max(6,min(25,int(length/.003)))
    path=[]
    shift=0
    for j in range(count+1):
        t=j/count
        h=width*(.04+sin(pi*t)**.64)*(.36+rng.random()**1.45)
        shift=.52*shift+.38*width*(rng.random()-.5)
        path.append((start[0]+dx*t,start[1]+dy*t,h,shift))
    for layer,(m,w) in enumerate(((primer,1.47),(fresh if seed%5 else mid,.85))):
        points=[]
        for x,y,h,shift in path:
            row=[]
            for sign in SIDES:
                d=shift+h*(sign*w+layer*.17)
                p=surf(x-d*dy/length,y+d*dx/length,.0006+layer*.00045)
                if p is None or (points and (V(points[-1][0])-V(p)).length>.016):
                    return
                row.append(p)
            points.append(row)
        surface("rock",1,count,lambda u,v:points[round(v*count)][int(u)],m,.00046)


def old_plate():
    areas={
        "shell.r":[(.362,1.552,.042,-.007),(.476,1.607,-.061,.018),
                   (.453,1.737,-.04,-.021),(.389,1.676,.054,-.015)],
        "chest":[(.204,1.491,-.03,-.036),(-.18,1.427,.037,.02)],
        "shin.l":[(-.295,.501,.043,-.021),(-.216,.487,-.027,.01),(-.301,.263,.052,.008)],
        "shin.r":[(.217,.542,.062,-.014),(.211,.558,.03,-.017),(.248,.33,-.053,.033)]}
    blanks=[o for o in art._all() if o["skin"]=="ram" and o["bone"] in areas]
    for n,o in enumerate(blanks):
        tree=BVHTree.FromPolygons([v.co[:] for v in o.data.vertices],
                                  [tuple(p.vertices) for p in o.data.polygons])
        def point(x,y,d):
            p,no,idx,dist=tree.ray_cast((x,y,-1),B)
            if p is not None and no.z<-.46:
                return p+no*d
        rng=random.Random(47+n)
        with fitting(o["bone"],"ram"):
            for j,(x,y,dx,dy) in enumerate(areas[o["bone"]]):
                for i in range(7):
                    scale=rng.uniform(.17,.93)
                    start=(x+rng.uniform(-.012,.012),y+rng.uniform(-.009,.009))
                    scratch(point,start,(dx*scale,dy*scale),.0028 if i%4==0 else .00096,115*n+9*j+i)


def pipe_gouges():
    _,e,rest,_,_=gait.ARMS[".l"]
    with fitting("fore.l","ram"),move(T(e) @ art._facing(rest)):
        def cast_point(x,y,d):
            a=x/.149
            r=.1495+d
            return (r*sin(a),y,-r*cos(a))
        for j in range(8):
            for i in range(3):
                scratch(cast_point,(j*.117+.004*i,.2+.004*i+.046*(j%2)),(.046-.016*i,.007),
                        .002 if i==0 else .00088,j*13+i)
        for y in (.083,rest.length-.076):
            for j in range(6):
                with move(turn(j*60+9,"Y")):
                    tube(.009,.011,(0,y,-.161),"Z",sides=14,stuff=steel)
                    tube(.004,.005,(0,y,-.166),"Z",sides=6,stuff=dark)
