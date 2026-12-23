"""The rig and the two sets of shop masters for the relief watch."""
from _pit import *
from _metal import seam,ribs,dark,deep
import _drill as gait
from _shaft_motion import BIND
from _shaft_parts import bronze,trimring
from _relief_paint import brush,bark,hide,plant,young,ochresign,coatings
import _field_repairs as shop
import bmesh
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


# The original glove is a single object, with separate shells for each
# knuckle. Group the intact shells by their centre in handle coordinates.
_,_,_,POSE,GRASP=gait.ARMS[".l"]
PALM=POSE.inverted() @ GRASP
PIVOTS={"fingers.l":(.046,-.059,-.073),"thumb.l":(-.059,-.088,-.071)}
for key,at in PIVOTS.items():
    REST[key]=("hand.l",T(PALM @ V(at)))


def split_glove(obj):
    bm=bmesh.new()
    bm.from_mesh(obj.data)
    inv=PALM.inverted()
    for v in bm.verts:
        v.tag=False
    for v in bm.verts:
        if v.tag:
            continue
        queue=[v]
        v.tag=True
        for p in queue:
            for edge in p.link_edges:
                w=edge.other_vert(p)
                if not w.tag:
                    w.tag=True
                    queue.append(w)
        c=inv @ (sum((p.co for p in queue),V())/len(queue))
        part=1 if c.x>.038 and c.z>-.081 else 2 if c.x<-.046 and c.z>-.055 else 0
        for p in queue:
            p.index=part
    group=[p.index for p in bm.verts]
    for i,key in enumerate(("hand.l",*PIVOTS)):
        copy=bm.copy()
        bmesh.ops.delete(copy,geom=[v for v,n in zip(copy.verts,group) if n!=i],context="VERTS")
        mesh=bpy.data.meshes.new(key)
        for m in obj.data.materials:
            mesh.materials.append(m)
        copy.to_mesh(mesh)
        copy.free()
        assert mesh.polygons
        if i:
            separate=bpy.data.objects.new(key,mesh)
            separate["das"],separate["skin"],separate["bone"]=1,"ram",key
            bpy.context.scene.collection.objects.link(separate)
        else:
            obj.data=mesh
    bm.free()


def movement(name,t):
    q=gait.movement(name,t)
    q["base"]=q["root"]
    if name=="fall":
        # The pump is deeper than the original exchanger. Land on it with
        # a little flex at the waist, leaving the leg and foot solution alone.
        tilt=about(q["hips"] @ gait.H,turn(-9.96*gait.ease(t,.41,.708),"X"))
        for b in q:
            if b not in ("root","base","ground","hips") and not b.startswith(("foot","leg","shin")):
                q[b]=tilt @ q[b]
        # Let the support hand fall clear of the forward grip before
        # the forearm swings out. Keep both rigid parts on the same elbow.
        elbow=q["chest"].inverted() @ q["fore.l"] @ gait.ARMS[".l"][1]
        open_hand=gait.ease(t,.173,.323)
        swing=.28*gait.ease(t,.173,.382)+.72*gait.ease(t,.365,.768)-.058*gait.arc(t,.77,.823,.83,.95)
        move_arm=q["chest"] @ about(elbow,turn(130*swing,"Y") @
                 turn(-8*open_hand+9*swing,"X")) @ q["chest"].inverted()
        for key in ("fore.l","hand.l"):
            q[key]=move_arm @ q[key]
    spread=gait.ease(t,.077,.19)-.46*gait.ease(t,.702,.929) if name=="fall" else 0
    for key,deg in (("fingers.l",68),("thumb.l",-43)):
        q[key]=q["hand.l"] @ PALM @ about(V(PIVOTS[key]),turn(deg*spread,"Y")) @ PALM.inverted()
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
    oldcoat=enamel("recoat","b4aa9a",.52)
    oldcoat["side"]=True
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
                if b=="hand.l":
                    split_glove(obj)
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
                obj["skin"]="ram"
                for i,m in enumerate(obj.data.materials):
                    if m.name.split(".")[0]=="livery":
                        obj.data.materials[i]=oldcoat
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
    leather=hide
    with fitting("chest"),face(0,1.644,-.198):
        for y,r,d,h,m in ((-.023,.265,.031,.2,vent),(.025,.289,.021,.2,mid),
                           (.002,.269,.026,.211,leather),
                           (.041,.231,.019,.182,trimring),(.062,.223,.042,.179,leather),
                           (.081,.227,.014,.185,bronze)):
            tube(r,d,(0,y,0),hole=h,sides=104,round=.005,steps=3,stuff=m)
        for i in range(18):
            with move(turn(20*i,"Y")):
                bolt((0,.039,-.256),U,.014)
        for i in range(14):
            with move(turn(360*i/14,"Y")):
                slab(0,.002,-.269,.032,.051,.023,trimring,.006,.003)
                bolt((0,.001,-.281),F,.008)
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
        for i in range(8):
            with face(0,-.02,-.17),move(turn(i*45+12,"Z")):
                pin((0,.101,-.018),(0,.134,-.018),.015,vent,20)
                bolt((0,.129,-.034),F,.008)
        for y in (.147,-.189):
            slab(0,y,-.132,.283,.044,.068,team,.014,.006)
            seam([(-.108,y-.02,-.162),(.108,y-.02,-.162)],.003,F)
        for s in SIDES:
            with face(.21*s,-.01,.043,-s*90):
                slab(0,0,0,.145,.271,.043,mid,.038,.011)
                slab(0,0,-.023,.119,.246,.013,team,.031,.005)
                for j in range(7):
                    slab(0,.069-j*.023,-.033,.081,.012,.009,vent,.004,.003)
                for y in (-.102,.102):
                    bolt((0,y,-.033),F,.009)
        # Hold-downs transfer the load into rails behind the pump.
        for s in SIDES:
            with face(.188*s,-.054,-.15):
                slab(0,.016,0,.041,.091,.063,vent,.011,.005)
                for y in (-.011,.036):
                    bolt((0,y,-.033),F,.009)
        # The line terminates on the stationary half of the swivel.
        knots=[V(a) for a in ((.056,.266,-.072),(.056,.341,-.06),(.158,.366,.022),
                 (.228,.352,.144),(.252,.303,.256),(.184,.21,.325))]
        def point(t):
            j=int(t)
            v=t-j
            a,b=knots[j:j+2]
            u=.5*(b-knots[max(0,j-1)])
            w=.5*(knots[min(5,j+2)]-a)
            return a+(b-a)*v*v*(3-2*v)+u*v*(1-v)**2-w*v*v*(1-v)
        conduit([point(i/8) for i in range(40)]+[knots[-1]],.034)
        for i in range(22):
            t=.9+i*.172
            with axis(point(t),point(t+.036)-point(t-.036)):
                ring(.034,.0035,sides=36,stuff=vent)
        from _relief_wear import hose_fix
        hose_fix(point)
        pin((.181,.205,.322),(.164,.19,.36),.056,trimring)
        for s in SIDES:
            hose([(.121*s,.054,-.153),(.118*s,.108,-.19),
                  (.057*s,.17,-.164),(.042,.176,-.101)],.016,16,stuff=copper)
    with fitting("chest"):
        # Split hose from the delivery valve up to the rotating seal.
        with face(-.194,1.511,-.345,-19):
            tube(.049,.08,along="Z",sides=56,stuff=vent)
            tube(.053,.029,(0,0,-.036),"Z",sides=56,stuff=trimring)
        conduit([(-.173,1.509,-.368),(-.234,1.461,-.39),(-.302,1.479,-.307),
                 (-.282,1.558,-.227),(-.224,1.628,-.203)],.026)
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
    wood=bark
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
            # The muzzle end lost its webbing. Draw four turns of sash
            # cord over the lamp and through a D staple on the receiver.
            for i in range(4):
                z=-.064+.011*i
                shop.twist([(-.076,-.033,z),(-.025,-.046,z),(.013,-.046,z),
                            (.041,-.026,z),(.048,0,z),(.038,.029,z),(.009,.047,z),
                            (-.035,.044,z),(-.076,.027,z)],.006,.024)
            shop.twist([(.038,.028,-.072),(.049,.016,-.057),(.042,.026,-.038),
                        (.029,.041,-.022)],.007,.022)
            for z in (.064,):
                tube(.049,.028,(0,0,z),"Z",sides=60,stuff=strap)
                slab(-.038,0,z,.059,.081,.032,strap,.009,.004)
                bolt((.049,0,z),(1,0,0),.007)


def repairs():
    with fitting("chest","ram"):
        with face(-.023,1.487,-.377,-3,-2):
            slab(0,0,0,.157,.139,.029,vent,.016,.005)
            slab(0,0,-.016,.148,.127,.01,team,.012,.002)
            for s in SIDES:
                for k in SIDES:
                    bolt((s*.062,k*.051,-.022),F,.0056)
            for j in range(8):
                x=.049-(j%3)*.042
                y=.031-(j//3)*.032+.002*sin(j*14)
                for i in range(5 if j!=7 else 3):
                    dx=.0013*sin(i*42+j*1.4)
                    if i==4:
                        a,b=(x+.004,y-.011),(x-.031,y+.011)
                    else:
                        u=x-.008*i+dx
                        a,b=(u+.002,y+.012+dx),(u-.001,y-.011)
                    path=[(*a,-.021),((a[0]+b[0])/2+dx,y,-.021),(*b,-.021)]
                    hose(path,.00134,8,stuff=dark,smooth=3)
                    hose([(x1+.00031,y1,z1-.00165) for x1,y1,z1 in path],.00091,8,stuff=stencil,smooth=3)
    with fitting("shell.r","ram"):
        # The shear cut is closed with a straight welded return.
        with face(.417,1.474,-.254):
            slab(0,0,.047,.14,.076,.062,vent,.013,.007)
            slab(0,0,.006,.144,.043,.025,mid,.004,.004)
            seam([(-.067,.016,-.007),(.064,.016,-.007)],.004,F)
            for s in SIDES:
                bolt((s*.051,-.002,-.006),F,.011)
    _,e,rest,_,_=gait.ARMS[".l"]
    with fitting("fore.l","ram"),move(T(e) @ art._facing(rest)):
        h=rest.length
        def stroke(u,v):
            a=u*tau
            y=.19+(h-.303)*v+.006*sin(a*3)+.0018*sin(71*a)
            return (.1489*sin(a),y,-.1489*cos(a))
        surface("band",202,9,stroke,brush,.0009)
        for i in range(12):
            a=tau*i/12
            pin((.128*cos(a),.066,.128*sin(a)),(.128*cos(a),.014,.128*sin(a)),.011,mid,12)
        for y in (.186,h-.114):
            tube(.151,.008,(0,y,0),hole=.14,sides=80,stuff=copper)
        for i in (1,3):
            with move(turn(90*i+23,"Y")):
                with face(0,h*.52,-.152):
                    slab(0,0,0,.112,.061,.009,vent,.007,.002)
                    text_stamp("D 8",(0,0,-.006),.019)
                    for s in SIDES:
                        bolt((s*.046,0,-.006),F,.006)
    with fitting("carrier","ram"):
        for y in (-.063,.063):
            pin((0,.149+y-.007,.449),(0,.149+y+.007,.449),.028,strap)
        with face(0,.149,.449):
            # A black twill winding over the palm area of the scoop.
            for i in range(6):
                with face(0,(i-2.5)*.017,0,0,-8):
                    tube(.0278,.018,hole=.024,sides=36,round=.001,stuff=strap)
            for s in SIDES:
                pin((-.036,s*.082,-.003),(.036,s*.082,-.003),.009,trimring,16)
        for z in (.064,):
            with face(.139,.134,-.744+z):
                slab(.044,-.006,0,.021,.052,.045,mid,.005,.003)
                pin((.057,-.021,0),(.057,.021,0),.008,steel,16)
                for i in range(5):
                    pin((.045,-.004+.007*i,.009),(.054,-.004+.007*i,.009),.0022,vent,12)
