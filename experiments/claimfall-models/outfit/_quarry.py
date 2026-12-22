"""Foundry patterns shared by both ends of the crawler."""
from _stroke import *
from pathlib import Path

MILL=Path.home()/".local/share/claimfall-models/anvil"
deep=enamel("petrol","6d7174",.5,1)
cast=enamel("casting","6d7174",.51,1)
earth=enamel("silt","5a4230",.86)
track=enamel("track","574e44",.58,1)
stripe=enamel("warning","c98f1e")
seal=enamel("shale","201f1c",.73)
pad=enamel("pads","2d2c29",.83)
port=enamel("block","182327",.13,1)
front=enamel("apron","707579",.435,1)
boom=enamel("dipper","b68121",.47)
sleeve=enamel("flue","565756",.45,1)
fleet=enamel("fleet","d5d5d5",.396)
iron=enamel("forging","898d91",.42,1)
oilseal=enamel("grease","666467",.49,1)
shoulder=enamel("return","d5d5d5",.43)
lid=enamel("lid","82868a",.44,1)
axle=enamel("journal","989da0",.42,1)
pattern={}

def forge(name,method,*params):
    """Make one pattern in its own coordinates. Stamp copies before skinning."""
    if name not in pattern:
        old=set(art._all())
        with group(name):
            method(*params)
        parts=list(o for o in art._all() if o not in old)
        assert len(parts)==1,(name,len(parts))
        obj=parts[0]
        pattern[name]=obj.data
        bpy.data.objects.remove(obj,do_unlink=True)
    return pattern[name]


def place(key,name,method,*params,flip=(1,1,1),offset=None):
    data=forge(name,method,*params).copy()
    transform=Matrix.Diagonal((*flip,1))
    if offset is not None:
        transform=offset @ transform
    data.transform(transform)
    if transform.determinant()<0:
        data.flip_normals()
    obj=bpy.data.objects.new(key,data)
    bpy.context.scene.collection.objects.link(obj)
    obj["das"]=1
    obj["skin"],obj["bone"]=name,key
    obj.matrix_world=REST[key][1]
    return obj

REST=frames(0)


def octagon(w,h,c):
    x,y=w/2,h/2
    return [(-x+c,-y),(x-c,-y),(x,-y+c),(x,y-c),(x-c,y),(-x+c,y),(-x,y-c),(-x,-y+c)]


def rim(sections,mat,r=.009,steps=3):
    """A section consists of z, width, height, corner cut and optional offsets.
    Follow the outside and return on the inside for an open casting."""
    def build(mesh):
        rings=[]
        for z,w,h,c,*off in sections:
            u,v=off or (0,0)
            rings.append([mesh.verts.new((x+u,y+v,z)) for x,y in octagon(w,h,c)])
        for left,right in zip(rings,rings[1:]+rings[:1]):
            for j in range(8):
                mesh.faces.new((left[j-1],left[j],right[j],right[j-1]))
    obj=art._new(art._mesh(build),mat,None,'rim')
    art._round(obj,r,steps,20)
    return obj


def channel(z0,z1,w,h,c,gauge,mat,r=.007):
    inside=max(.012,c-gauge*.52)
    return rim([(z0,w,h,c),(z1,w,h,c),(z1,w-2*gauge,h-2*gauge,inside),
                (z0,w-2*gauge,h-2*gauge,inside)],mat,r)


def crown(at,rows,mat,along='Z',r=.014):
    """Deep drawn case, changing both flare and corner radius along its axis."""
    def build(mesh):
        rings=[]
        for z,w,h,c,*off in rows:
            u,v=off or (0,0)
            ring=[]
            for x,y in octagon(w,h,c):
                p={'Z':(x+u,y+v,z),'Y':(x+u,z,y+v),'X':(z,y+v,x+u)}[along]
                ring.append(mesh.verts.new(V(at)+V(p)))
            rings.append(ring)
        for a,b in zip(rings,rings[1:]):
            for j in range(8):
                mesh.faces.new((a[j-1],a[j],b[j],b[j-1]))
        mesh.faces.new(rings[0])
        mesh.faces.new(rings[-1])
    part=art._new(art._mesh(build),mat,None,"cast")
    art._round(part,r,4,23)
    return part


def cap(at,n,r,stuff=mid):
    with axis(at,n):
        tube(r,.39*r,(0,0,0),sides=24,round=.0016,stuff=stuff)
        tube(.617*r,.33*r,(0,.299*r,0),sides=8,round=.0019,stuff=steel)
        tube(.32*r,.021*r,(0,.464*r,0),sides=6,round=0,stuff=dark)


def repeats(count,axis_name,make):
    """A polar pattern, including bevels, only cut once."""
    old=set(art._all())
    make()
    one=join([o for o in art._all() if o not in old])
    for j in range(1,count):
        other=one.copy()
        other.data=one.data.copy()
        bpy.context.scene.collection.objects.link(other)
        other.matrix_world=rot(j*360/count,axis_name)


def handles(a,b,d,r=.018,mat=steel):
    a,b,d=V(a),V(b),V(d)
    v=b-a
    hose([a,a+d*.82,a+d+v*.14,b+d-v*.14,b+d*.82,b],r,20,stuff=mat)
    for p in (a,b):
        pin(p-d*.26,p+d*.31,r*1.75,dark,24)
