"""The rig and the two sets of shop masters for the relief watch."""
from _pit import *
from _metal import seam,ribs,dark,deep
import _drill as gait
from _shaft_motion import BIND
from _shaft_parts import bronze,trimring
from _shaft_finish import furnace
from math import exp
import numpy as np

strap=enamel("strap","4e3227",.62)
HOME=Path.home()/".local/share/claimfall-models"
CENTRE=V((0,1.816,-.198))
BELL=T(CENTRE) @ Matrix.Scale(.746,4)
REST=dict(gait.REST)
REST["base"]=("root",I)
REST["head"]=("neck",T(CENTRE))
for key in ("slide1","slide2","magazine"):
    REST[key]=("carrier",gait.WEAPON[key][1])


def movement(name,t):
    q=gait.movement(name,t)
    q["base"]=q["root"]
    # Turn on the adapter, with less nod than the smaller helmet permits.
    d=q["chest"].inverted() @ q["head"]
    a=d.to_euler("YXZ")
    q["head"]=q["chest"] @ about(CENTRE,turn(degrees(a.y)*.83,"Y") @ turn(degrees(a.x)*.37,"X"))
    for s,k in gait.SIDED:
        joint=REST["shell"+k][1].translation
        phase=(t-.048*30/gait.CLIPS[name])*tau
        swing=sin(phase-.68) if name in gait.PACE else 0
        if name=="idle":
            swing=.41*sin(phase*2+.61*s)
        if name=="fall":
            swing=-gait.arc(t,.12,.35,.55,.88)
        pivot=q["shell"+k]
        q["shell"+k]=pivot @ about(joint,turn(7*swing,"X") @ turn(s*6*swing,"Z") @ turn(4*swing,"Y"))
    return q


def stock():
    # Read the pre-reduction control meshes, retaining their original pivots.
    for file in ("roughneck","roughneck-rifle","roughneck-2"):
        name="roughneck" if file.endswith("rifle") else file
        with bpy.data.libraries.load(str(HOME/name/(file+".blend"))) as (src,out):
            out.objects=src.objects
        for obj in out.objects:
            if obj is None or obj.type!="MESH" or not obj.get("das"):
                continue
            b,k=obj["bone"],obj["skin"]
            frame=I
            if file=="roughneck":
                if b in ("head","neck","shell.l","fore.l") or k in ("compressor","press-pack"):
                    continue
                if b=="shell.r":
                    def recut(p):
                        # Plane off the lower sweep for wrist clearance.
                        p[:,0]=.459+.87*(p[:,0]-.459)
                        p[:,1]=1.572+.89*(p[:,1]-1.572)
                        p[:,1]+=.39*np.maximum(0,1.515-p[:,1])
                    p=np.empty((len(obj.data.vertices),3),np.float32)
                    obj.data.vertices.foreach_get("co",p.ravel())
                    recut(p)
                    obj.data.vertices.foreach_set("co",p.ravel())
            elif file=="roughneck-2":
                if b!="head":
                    continue
                frame=BELL @ BIND["head"].inverted()
            elif b=="base":
                obj["bone"]="carrier"
            obj.parent=None
            obj.modifiers.clear()
            obj.vertex_groups.clear()
            obj.matrix_world=frame
            if k.startswith(("press-shoulder","press-bib","press-shin")):
                obj["skin"]="mount"
            bpy.context.scene.collection.objects.link(obj)
    bpy.context.view_layer.update()


@contextmanager
def fitting(key,kind="repair"):
    with bone(key),section(kind):
        yield


def surface(name,n,m,fn,mat,gauge):
    def build(bm):
        for j in range(m+1):
            row=[bm.verts.new(fn(i/n,j/m)) for i in range(n+1)]
            if j:
                for a in range(n):
                    bm.faces.new((prev[a],prev[a+1],row[a+1],row[a]))
            prev=row
    o=art._new(art._mesh(build),mat,None,name)
    mod=o.modifiers.new("gauge","SOLIDIFY")
    mod.thickness=gauge
    mod.offset=0
    return o


def text_stamp(text,at,size,mat=stencil):
    with move(T(at) @ turn(180,"Y")):
        sign(text,O,size,mat)


def adapters():
    leather=enamel("hideoil","7c4529",.56)
    with fitting("chest"),face(0,1.644,-.198):
        for y,r,d,h,m in ((-.008,.283,.052,.2,vent),(.026,.284,.023,.2,mid),
                           (.041,.231,.019,.182,trimring),(.062,.223,.042,.179,leather),
                           (.081,.227,.014,.185,bronze)):
            tube(r,d,(0,y,0),hole=h,sides=104,round=.005,steps=3,stuff=m)
        for i in range(18):
            with move(turn(20*i,"Y")):
                bolt((0,.039,-.256),U,.014)
        for y in (.049,.072):
            ring(.222,.003,(0,y,0),sides=96,stuff=strap)
    with fitting("head"),face(.131,1.987,-.314,13,5):
        pin((0,0,.082),(0,0,-.018),.048,vent)
        lamp(0,0,-.029,.061)
        tube(.06,.019,(0,0,-.027),"Z",hole=.051,sides=52,stuff=ochre)


def pump():
    with fitting("chest"),face(0,1.421,.21,180):
        slab(0,0,0,.443,.437,.241,vent,.072,.03)
        slab(0,-.031,-.096,.408,.328,.095,mid,.058,.016)
        for s in SIDES:
            pin((.176*s,-.183,-.156),(.176*s,.15,-.156),.027,ochre)
            for y in (-.172,.13):
                pin((s*.176,y,-.18),(s*.176,y,-.068),.036,vent)
                bolt((s*.176,y,-.181),F,.017)
        tube(.144,.084,(0,-.02,-.15),"Z",sides=72,round=.009,stuff=cast)
        hub((0,-.02,-.202),F,.113,ochre,10)
        ribs((.056,.131,-.072),(.056,.263,-.072),.084,9,mid)
        tube(.09,.041,(.056,.265,-.072),sides=64,stuff=vent)
        conduit([(.056,.266,-.072),(.056,.326,-.065),(.009,.368,.067),(.003,.361,.218)],.034)
        for s in SIDES:
            hose([(.121*s,.054,-.153),(.118*s,.108,-.19),
                  (.057*s,.17,-.164),(.042,.176,-.101)],.016,16,stuff=copper)
    with fitting("chest"):
        pin((-.216,1.52,-.061),(-.469,1.516,-.067),.114,joint)
        ribs((-.294,1.524,-.061),(-.47,1.521,-.067),.127,6,dark)


def pipe_arm():
    _,e,rest,_,_=gait.ARMS[".l"]
    length=rest.length
    with fitting("fore.l","ram"),move(T(e) @ art._facing(rest)):
        ball(.219,stuff=joint)
        tube(.109,length,(0,length/2,0),sides=80,round=.014,stuff=vent)
        tube(.148,length-.078,(0,length/2,0),hole=.121,sides=96,round=.007,stuff=mill)
        for y in (.083,length-.076):
            tube(.161,.044,(0,y,0),hole=.14,sides=96,round=.005,stuff=ochre)
            for s in SIDES:
                slab(-.163,y,.022*s,.062,.044,.019,mid,.007,.003)
            pin((-.18,y,-.044),(-.18,y,.044),.011,steel,20)
            bolt((-.18,y,-.035),F,.012)
        for j in range(6):
            tube(.149,.01,(0,.117+j*.011,0),hole=.131,sides=80,stuff=dark)
        ribs((0,length-.046,0),(0,length+.009,0),.124,6,dark)


def spade():
    wood=enamel("hickory","a26535",.54)
    with fitting("carrier","ram"):
        pin((0,.149,.171),(0,.149,.321),.032,wood)
        for z in (.226,.292):
            tube(.041,.031,(0,.149,z),"Z",sides=56,stuff=vent)
            bolt((.041,.149,z),(1,0,0),.012)
        for s in SIDES:
            hose([(0,.149,.296),(0,.149+s*.021,.347),(0,.149+s*.081,.399),
                  (0,.149+s*.086,.449)],.016,16,stuff=ochre)
        pin((0,.052,.449),(0,.246,.449),.026,wood)
        for s in SIDES:
            pin((-.028,.149+s*.082,.446),(.028,.149+s*.082,.446),.014,steel,20)
        with face(.139,.134,-.744):
            tube(.044,.212,along="Z",sides=64,stuff=vent)
            lamp(0,0,-.105,.056)
            for z in (-.049,.064):
                tube(.049,.028,(0,0,z),"Z",sides=60,stuff=strap)
                slab(-.038,0,z,.059,.081,.032,strap,.009,.004)
                bolt((.049,0,z),(1,0,0),.007)
