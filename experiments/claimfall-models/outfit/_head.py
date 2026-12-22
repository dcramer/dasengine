"""A raised flip shield leaves the eyes and the bridge of the nose in daylight."""
from _metal import *
import das_people as people

FACE_Z = -.288


def weather(face):
    """Settle the old operator's jowls and bring the orbital pads up
    behind the lids. A small hollow under each pad breaks up the cheek."""
    press(face,[
        ((.032,1.766,-.078),(0,-.002,-.0048),(.023,.011,.02),"both"),
        ((.032,1.747,-.078),(0,.0015,-.0048),(.021,.011,.02),"both"),
        ((.032,1.741,-.08),(0,-.001,-.0016),(.024,.008,.021),"both"),
        ((.033,1.735,-.081),(0,-.001,.0012),(.022,.006,.019),"both"),
        ((.045,1.722,-.076),(0,-.004,.0028),(.022,.021,.026),"both"),
        ((.025,1.691,-.089),(0,-.004,.0014),(.009,.013,.02),"both"),
        ((.042,1.688,-.076),(0,-.006,-.003),(.021,.029,.028),"both"),
        ((-.021,1.685,-.087),(0,-.0015,-.0015),(.008,.012,.013)),
        ((.012,1.781,-.092),(0,-.002,.0016),(.003,.013,.016),"both")])
    # A week's worth of uneven dark and silver stubble seated in the skin.
    rng=np.random.default_rng(127)
    grey=stock("whisker",(.228,.184,.15),.6)
    def grow(mesh):
        for x,y in rng.uniform([-.064,1.649],[.064,1.712],(6100,2)):
            if y>1.671+.024*(abs(x)/.06) and not (1.694<y<1.702 and abs(x)<.022):
                continue
            if np.hypot(x/.031,(y-1.685)/.012)<1:
                continue
            ok,root,n,_=face.ray_cast(V((x,y,-.16)),V((0,0,1)))
            if not ok or n.z>-.27:
                continue
            dy=rng.uniform(.0008,.0023)
            tip=root+(n+V((.35*x/.06,-.95,0))).normalized()*dy
            r=rng.uniform(.000092,.000193)
            base=root-n*.00029
            ring=[mesh.verts.new(base+V((cos(a)*r,sin(a)*r,0))) for a in (0,2.094,4.189)]
            end=mesh.verts.new(tip)
            mat=int(rng.random()<.25)
            for k in range(3):
                mesh.faces.new((ring[k-1],ring[k],end)).material_index=mat
            mesh.faces.new(ring).material_index=mat
    whiskers=art._new(art._mesh(grow),hair,None,"stubble")
    whiskers.data.materials.append(grey)


def portrait():
    prev = set(art._all())
    # Build expression in das_people's own frame before attaching it to head.
    saved = people.bone,people.hang

    @contextmanager
    def expression(name):
        with bone("head"):
            old = set(art._all())
            yield
            for o in set(art._all())-old:
                o["expression"] = name

    people.bone,people.hang = expression,lambda *a:None
    try:
        face = people.person(tone=(.51,.263,.157),age=1.76,stubble=1.48,nose=1.11,
                             strong=.81,brows=.76,lashes=.45,iris=(.115,.164,.099),seed=39)
    finally:
        people.bone,people.hang = saved
    face.name = "portrait"
    face["bone"] = "head"
    weather(face)
    with skin("hair"):
        people.grown(face,people.short_hair,lambda *args:.005,hair)
    for obj in [o for o in art._all() if o not in prev]:
        part,_,side = obj.get("expression","").partition(".")
        if part in ("lid","low","eye"):
            x,y,z = people.EYE
            c = V((x if side=="r" else -x,y,z))
            angle = {"lid":-11 if side=="r" else -8,"low":5,"eye":-4}[part]
            turn = Matrix.Rotation(radians(17 if part=="eye" else 0),4,"Y")
            obj.matrix_world = (Matrix.Translation(c) @ turn @ Matrix.Rotation(radians(angle),4,"X")
                                @ Matrix.Translation(-c) @ obj.matrix_world)
        elif part=="brow":
            obj.location.y -= .0036 if side=="r" else .0024
            for v in obj.data.vertices:
                inward = (1-min(1,abs(v.co.x)/.046))**2
                v.co.y -= .004*inward
        # Leave the central 8 mm of the lower lid in front of the iris
        # throughout the sideways glance. Tuck only the outer roll back.
        if part in ("lid","low") and obj.name.startswith("ball"):
            for v in obj.data.vertices:
                dy = (obj.matrix_world @ v.co).y-1.756
                start = .008 if part=="low" else .006
                v.co.z += min(.003,max(0,(abs(dy)-start)*.49))
            obj.location.z+=.0017
        if part=="eye":
            obj.location.z += .0018
        obj.location.z += FACE_Z
        obj["bone"] = "head"
        obj["skin"] = "face" if obj==face or (part in ("lid","low") and obj.name.startswith("ball")) else "features"
        obj["smooth"] = 1
        if obj["skin"]=="face":
            art._dress(obj,stock_face)
        elif obj.data.materials[0]!=hair:
            if part in ("lid","brow"):
                art._dress(obj,hair)
                if part=="brow":
                    # Mix in grey strands at the outside of the brow.
                    obj.data.materials.append(stock("grey hair",(.167,.115,.077),.66))
                    for poly in obj.data.polygons:
                        if (poly.index//10)%4==0:
                            poly.material_index = 1
            elif part=="eye":
                art._dress(obj,white if obj.name.startswith("ball") else iris if obj.dimensions.x>.008 else pupil)
            else:
                art._dress(obj,ivory)


    # Wet corneal highlights beneath the raised pane. Use a little sky
    # colour in the specular so they survive the shadow of the brow.
    with skin("features"):
        for s in SIDES:
            x,y,z=people.EYE
            ball((.00132,.00103,.00048),(s*x-.002,y+.00015,z+FACE_Z-.01128),
                 sides=16,stuff=catch)


stock_face = stock("skin",(.51,.263,.157),.54)
catch = stock("catch",(.68,.75,.8),.1,0,.74)
white = stock("sclera",(.306,.248,.208),.21)
iris = stock("iris",(.062,.113,.076),.18)
pupil = stock("pupil",(.004,.005,.006),.1)
ivory = stock("teeth",(.62,.525,.44),.46)


def helmet():
    with bone("neck"),group("liner"):
        ribs((0,1.515,-.106),(0,1.653,-.177),.159,7)
    with bone("head"),group("helmet"):
        portrait()
        c = (0,1.729,-.235)
        # Helmet, resilient lining and the rolled edge of the eye port.
        for width,h,d,z,mat,opening,ystart in [
                (.338,.342,.405,-.235,pale,.272,1.739),
                (.314,.318,.371,-.233,ochre,.24,1.743),
                (.294,.298,.332,-.243,joint,.206,1.743),
                (.246,.28,.321,-.24,weave,.178,1.743)]:
            hood = ball((width,h,d),(0,c[1],z),sides=80,stuff=mat)
            cut(hood,ball((width-.019,h-.022,d-.019),(0,c[1],z),sides=72),round=0)
            cut(hood,box((opening,.183,.37),(0,ystart,-.412),round=.057,steps=10),round=.002)
        # The seal follows the intersection of the port cutter and dome.
        # Blend the two corner radii together just under the brow.
        for width,cy,h,d,z,r,mat in [(.136,1.739,.171,.2025,-.235,.0053,dark),
                                     (.12,1.743,.159,.1855,-.233,.0045,ochre)]:
            rim = []
            for i in range(41):
                a = pi*i/40
                x = -width*math.copysign(abs(cos(a))**.62,cos(a))
                # The eye port has a 57 mm radius in its bottom corners.
                y = cy-.0345-sqrt(max(0,.057**2-max(0,abs(x)-width+.057)**2))
                depth = d*sqrt(max(.015,1-(x/(width+.033 if mat==dark else width+.037))**2-
                                    ((y-1.729)/h)**2))
                rim.append((x,y,z-depth))
            for i in range(1,12):
                y = cy-.0345+i*.009
                depth = d*sqrt(max(.015,1-(width/(width+.033 if mat==dark else width+.037))**2-
                                    ((y-1.729)/h)**2))
                rim.insert(0,(-width,y,z-depth))
                rim.append((width,y,z-depth))
            hose(rim,r,12,stuff=mat,smooth=3)
        for s in SIDES:
            hub((s*.17,1.744,-.24),(s,0,0),.067,dark)
            hose([(s*.057,1.809,-.325),(s*.085,1.755,-.325),(s*.073,1.679,-.333),
                  (s*.044,1.651,-.326)],.016,stuff=joint)
            hose([(s*.154,1.757,-.229),(s*.157,1.81,-.279),(s*.136,1.818,-.343)],
                 .013,stuff=steel)
        # The fork pivots on the ear trunnions. The release pins face out.
        for s in SIDES:
            hose([(s*.177,1.747,-.244),(s*.179,1.786,-.278),
                  (s*.156,1.816,-.346)],.017,16,stuff=dark)
            hub((s*.159,1.819,-.339),(s*.74,.17,-.68),.032,ochre,3)
            hose([(s*.091,1.786,-.375),(s*.102,1.803,-.386),
                  (s*.144,1.82,-.338)],.006,stuff=joint)
        # Windshield, rubber surround and brow rail on the raised hinge.
        for y0,y1,off,mat in [(1.79,1.865,0,dark),(1.794,1.86,.006,ochre),
                              (1.799,1.855,.016,glass)]:
            visor=shell((0,y0,-.231),(0,y1,-.231),
                  [(0,.168+off,.207+off,-62,62),(.48,.163+off,.198+off,-67,67),
                   (1,.135+off,.142+off,-59,59)],thick=.012,across=48,lip=.0006,stuff=mat)
            if mat==glass:
                register(visor,52,"glass")
        for y,w,z,r,mat in [(1.794,.168,.204,.005,joint),(1.801,.184,.224,.004,steel),
                             (1.855,.151,.158,.005,mid)]:
            hose([(w*sin(i*.065),y,-.231-z*cos(i*.065)) for i in range(-16,17)],
                 r,16,stuff=mat,smooth=3)
        # Pit lamp on a hinged bracket, with three protective hoops around the reflector.
        pin((.162,1.746,-.233),(.194,1.769,-.334),.048,dark)
        with axis((.194,1.769,-.314),(0,-.065,-1)):
            lathe([(0,-.057),(.04,-.057),(.057,-.039),(.054,.001),
                   (.064,.024),(.064,.059),(.052,.06),(.046,.022),(0,.022)],
                  sides=64,round=.003,stuff=ochre)
            ribs((0,-.032,0),(0,.009,0),.058,5,dark)
            tube(.06,.014,(0,.062,0),hole=.046,sides=64,stuff=mid)
            tube(.05,.027,(0,.053,0),hole=.042,sides=56,round=.0015,stuff=steel)
            ball((.082,.028,.082),(0,.048,0),stuff=bright,sides=64)
            for r in (.016,.026,.036):
                ring(r,.0014,(0,.064-.005*(r/.036)**2,0),sides=56,stuff=steel)
            ball((.031,.018,.031),(0,.061,0),stuff=bright,sides=48)
            for i in (-1,0,1):
                x = i*.022
                z = sqrt(.054**2-x*x)
                hose([(x,.062,-z),(x,.074,-z*.56),(x,.074,z*.56),(x,.062,z)],
                     .002,stuff=dark)
