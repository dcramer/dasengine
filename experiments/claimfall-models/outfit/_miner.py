"""Roughneck. A deep breast yoke carries the winch housings over free upper arms."""
from _metal import *
from das_armour import _between
from _rifle import rifle
from _head import helmet
from _harness import foundation,bracer,calf,femur,overshoe

GRIP = V((.166,1.092,-.494))
CARRY = Matrix.Translation(GRIP) @ Matrix.Rotation(radians(80),4,"Y")


def canopy(s):
    """Double-walled winch housing. One section function locates both the
    overlapping outer pressings and their fittings on the hollow saddle."""
    rows = [
        (0, .261,1.743, .329,1.534,.201),
        (.17,.351,1.785, .389,1.485,.238),
        (.36,.458,1.789, .469,1.447,.245),
        (.61,.573,1.723, .563,1.414,.232),
        (.83,.64,1.618, .62,1.4,.197),
        (1, .658,1.418, .632,1.404,.148)]

    def point(u,t):
        x,y,edge,bottom,d = _between(rows,u)
        a = t*pi/2
        v = 1-max(cos(a),0)**.82
        return V((s*(x+(edge-x)*v),y+(bottom-y)*v,
                  -.046+d*math.copysign(abs(sin(a))**.86,a)))

    def surf(u,t):
        eps = .001
        tangent = point(u+eps,t)-point(u-eps,t)
        across = point(u,t+eps)-point(u,t-eps)
        return point(u,t),across.cross(tangent).normalized()*s

    def casting(left,right,span,raise_by,thick,mat,n,mark=None):
        def build(mesh):
            last = []
            for k in range(n+1):
                strip = []
                for j in range(-36,37):
                    t = j/36
                    u = left+(right-left)*k/n
                    p,norm = surf(u,t*span)
                    strip.append(mesh.verts.new(p+norm*raise_by))
                if last:
                    for j in range(1,len(strip)):
                        mesh.faces.new([last[j-1],last[j],strip[j],strip[j-1]])
                last = strip
        cap = art._new(art._mesh(build),mat,None,"saddle")
        sample = cap.data.polygons[36+72*(n//2)]
        if sample.normal.dot(surf((left+right)*.5,0)[1])<0:
            cap.data.flip_normals()
        cap.data.materials.append(mid)
        wall = cap.modifiers.new("Cast wall","SOLIDIFY")
        wall.thickness = thick
        wall.offset = -1
        wall.material_offset = wall.material_offset_rim = 1
        if mark:
            art._settle(cap)
            register(cap,73,mark+str(s))
        art._round(cap,.004,3,angle=42)
    with group("saddle"+str(s)):
        casting(0,1,1,-.004,.026,dark,34)
        casting(.013,.146,.99,.007,.015,ochre,9)
        casting(.161,.979,.941,.01,.019,team,58,"shoulder")
        # The replaceable skid takes the scrape against tunnel walls.
        casting(.641,.892,.694,.017,.012,dark,18)
        casting(.658,.878,.669,.026,.012,ochre if s<0 else mid,18,"skid")
        trim([(p+n*.01,n) for p,n in (surf(.625,i/20) for i in range(-17,18))])
        for k in SIDES:
            p,n=surf(.759,k*.574)
            bolt(p+n*.026,n,.009)
        p,n=surf(.397,.017*s)
        service_lid(p+n*.012,n,.142,.113,ochre if s>0 else mid,eye=s>0)
        for k in SIDES:
            hose([point(u,k) for u in (0,.16,.36,.58,.78,.93,1)],.009,stuff=steel)
            for u in (.086,.227,.541,.815):
                p,n = surf(u,k*.87)
                bolt(p+n*.009,n,.011)
        for k in (-1,1):
            seam([point(u,.983*k) for u in (.36,.46,.56)],.004,(0,0,k))
        for u in (.165,.84):
            hose([p+n*.009 for p,n in
                  [surf(u,i/16) for i in range(-14,15)]],.0035,stuff=mid)
        p,n = surf(.831,.026)
        hub(p+n*.025,n,.082,dark,6)
        # A lock pin below the recovery eye.
        pin((s*.496,1.431,-.203),(s*.496,1.488,-.239),.044,mid)
        hub((s*.496,1.455,-.258),(0,-.4,-1),.046,ochre)
    with bone("chest"):
        pin((s*.214,1.513,-.056),(s*.481,1.513,-.056),.117,joint)
        ribs((s*.322,1.522,-.051),(s*.494,1.522,-.051),.121,6,dark)


def life_support():
    with group("compressor"):
        loft([(1.174,.124,.07,.191),(1.247,.191,.109,.207),
              (1.468,.216,.118,.183),(1.576,.183,.11,.155),
              (1.634,.131,.069,.135)],dark,3.7,bevel=.018)
        register(shell((0,1.203,.205),(0,1.572,.171),[(0,.154,.102,-61,61),
              (.19,.202,.134,-87,87),(.71,.226,.143,-97,97),(1,.172,.117,-75,75)],
              front=(0,0,1),square=3.65,thick=.022,lip=.003,stuff=deep),34,"pack")
        for s in SIDES:
            bottom = V((s*.101,1.443,.193))
            top = V((s*.229,1.86,.089))
            direction = (top-bottom).normalized()
            pin(bottom,top-direction*.067,.08,dark)
            with axis(top,direction):
                ribs((0,-.247,0),(0,-.091,0),.089,8,mid)
                lathe([(.062,-.12),(.081,-.12),(.092,-.082),(.094,-.023),
                       (.088,.003),(.062,.003),(.062,-.12)],sides=64,round=.005,stuff=ochre)
                tube(.093,.026,(0,-.013,0),hole=.061,sides=64,round=.003,stuff=mid)
                tube(.062,.016,(0,-.064,0),stuff=joint)
                ring(.092,.005,(0,-.082,0),stuff=steel)
                for i in range(6):
                    a = tau*i/6
                    bolt((.077*sin(a),0,.077*cos(a)),(0,1,0),.006)
            hose([(s*.164,1.707,.192),(s*.217,1.61,.252),(s*.21,1.456,.236),
                  (s*.243,1.268,.14),(s*.139,1.181,.109)],.023,16,stuff=joint)
            hose([(s*.176,1.709,.182),(s*.241,1.597,.235),(s*.233,1.448,.211),
                  (s*.274,1.262,.115),(s*.138,1.164,.097)],.011,stuff=copper)
            # A folded restraint either side of the heat exchanger.
            hose([(s*.142,1.233,.292),(s*.142,1.285,.345),(s*.142,1.396,.338),
                  (s*.142,1.47,.321),(s*.142,1.509,.268)],.017,16,stuff=mid)
            pin((s*.141,1.291,.342),(s*.141,1.4,.335),.018,ochre)
            for y in (1.264,1.478):
                hub((s*.141,y,.347-(y-1.26)*.088),(0,0,1),.026,mid,3)
            for y in (1.255,1.492):
                pin((s*.093,y,.286),(s*.093,y,.331),.009,led if s<0 else copper)

        for y,z in [(1.276,.34),(1.477,.32)]:
            pin((-.142,y,z),(.142,y,z),.009,steel)
        for i in range(8):
            y = 1.294+i*.024
            plate([(-.122,-.008),(.122,-.008),(.106,.012),(-.106,.012)],
                  .036,(0,y,.341-i*.0018),turn=(25,0,0),round=.004,stuff=mid)
        hub((0,1.548,.299),(0,.32,1),.058,ochre)


def breast():
    with group("bib"):
        # Split cap above a dark, deep pressure shell.
        register(shell((0,1.245,-.129),(0,1.629,-.186),[(0,.154,.155,-45,45),
              (.176,.218,.187,-51,51),(.59,.346,.196,-68,68),
              (.869,.353,.177,-74,74),(1,.291,.157,-64,64)],
              ridge=.012,lip=.004,thick=.022,square=2.56,across=48,along=28,stuff=team),52,"bib")
        # Shutoff under the intake, with a pair of pressed drain channels.
        service_lid((-.024,1.366,-.351),(0,-.267,-1),.132,.078,mid)
        for s in SIDES:
            trim([(V((s*x,y,z)),V((s*.17,-.22,-.96))) for x,y,z in [
                (.04,1.281,-.305),(.079,1.319,-.33),(.107,1.354,-.34),
                (.172,1.385,-.327),(.219,1.417,-.31)]],.0045)
            # Each shoulder harness fastens over the top of the bib.
            hose([(s*.229,1.46,-.259),(s*.24,1.487,-.312),(s*.273,1.561,-.292),
                  (s*.254,1.618,-.236),(s*.225,1.632,-.149)],.022,16,stuff=dark)
            hose([(s*.053,1.269,-.285),(s*.102,1.328,-.316),
                  (s*.223,1.47,-.337),(s*.274,1.603,-.298),(s*.248,1.613,-.229)],.009,stuff=mid)
            for x,y,z in [(.079,1.299,-.303),(.236,1.545,-.337),(.263,1.586,-.31)]:
                pin((s*x,y,z+.052),(s*x,y,z),.016,mid,24)
                bolt((s*x,y,z),(s*.32,-.1,-1),.011)
        with axis((.13,1.458,-.374),(.217,-.23,-1)):
            tube(.101,.112,(0,-.041,0),sides=64,round=.009,stuff=dark)
            tube(.09,.047,(0,.026,0),sides=64,hole=.061,round=.004,stuff=ochre)
            tube(.062,.018,(0,.017,0),sides=48,stuff=joint)
            ring(.05,.005,(0,.027,0),stuff=copper)
            for i in range(6):
                a = tau*i/6
                bolt((.076*sin(a),.05,.076*cos(a)),(0,1,0),.008)
            for j in range(-2,3):
                w = sqrt(.044**2-(j*.017)**2)
                pin((-w,.029,j*.017),(w,.029,j*.017),.003,steel,12)
        hub((-.153,1.501,-.378),(-.31,-.124,-1),.058,mid)
        for i in range(3):
            with axis((-.12-.027*i,1.571,-.368+i*.003),(-.17,0,-1)):
                tube(.013,.046,(0,-.012,0),stuff=mid)
                tube(.009,.007,(0,.013,0),stuff=led,round=.001)
        for k in range(2):
            hose([(-.183,1.502,-.366),(-.184-k*.026,1.432,-.376),
                  (-.143-k*.032,1.299,-.288),(-.193-k*.019,1.196,-.042),
                  (-.129,1.194,.142)],.016,16,stuff=joint if not k else copper)


def trunk():
    with bone("chest"),group("chassis"):
        # Forward rake is built into the sections. The undercut leaves an
        # opening for the inner edge of the gauntlet on the way to the grips.
        loft([(1.144,.183,.152,-.025),(1.241,.226,.195,-.041),
              (1.359,.292,.223,-.057),(1.487,.354,.226,-.071),
              (1.573,.352,.208,-.081),(1.65,.314,.194,-.11),
              (1.686,.236,.167,-.124)],dark,2.55)
        loft([(1.246,.158,.109,-.135),(1.324,.226,.15,-.163),
              (1.44,.306,.142,-.17),(1.56,.317,.124,-.167),
              (1.599,.282,.104,-.169),(1.623,.208,.082,-.172)],mid,2.68)
        # A flared, hollow seat for the helmet.
        lathe([(.155,-.053),(.205,-.053),(.229,.026),(.228,.056),
               (.196,.066),(.171,.034),(.155,-.053)],
              at=(0,1.599,-.167),turn=(-18,0,0),sides=96,round=.009,stuff=mid)
        ring(.213,.009,(0,1.657,-.186),turn=(-18,0,0),sides=96,stuff=joint)
        breast()
        life_support()
        for side in SIDES:
            with bone("shell.r" if side>0 else "shell.l"):
                canopy(side)
    helmet()
    foundation()
    with bone("spine"),group("belt"):
        loft([(1.002,.175,.154,.064),(1.111,.204,.168,.028),
              (1.168,.199,.162,-.008),(1.26,.188,.149,-.029)],joint)
        shell((0,1.04,.063),(0,1.2,-.021),[(0,.203,.178,-66,66),
              (.55,.221,.188,-72,72),(1,.208,.184,-61,61)],thick=.04,
              square=2.4,lip=0,stuff=mid)
    loft([(.827,.111,.109,.108),(.931,.233,.178,.097),
          (1.012,.244,.175,.081),(1.083,.213,.158,.066)],dark,3.1)


def lower(s,side):
    # Stagger the feet. Each knee is forward of its ankle and inside its toe.
    hip = V((s*.119,.948,.097))
    knee = V((s*.233,.526,-.067+s*.061))
    ankle = V((s*.292,.109,.055+s*.092))
    with bone("leg"+side):
        with move(Matrix.Translation(knee) @ art._facing(hip-knee)):
            loft([(0,.087,.091),(.09,.103,.116),(.281,.126,.143),
                  (.391,.131,.141),(.48,.089,.104)],mid,2.6)
            femur(s)
            ball((.221,.223,.224),(0,.021,0),stuff=joint)
    with bone("shin"+side),move(Matrix.Translation(ankle) @ art._facing(knee-ankle)):
        calf(s)
        loft([(0,.107,.123),(.133,.123,.141,.018),(.266,.147,.167,.021),
              (.365,.139,.15),(.431,.102,.11)],dark,2.85)
        shell((0,.038,.01),(0,.396,0),[(0,.121,.156,-72,72),
              (.47,.157,.189,-83,83),(.83,.162,.192,-76,76),
              (1,.131,.167,-53,53)],ridge=.014,lip=0,square=2.65,thick=.04,stuff=pale)
        loft([(.314,.061,.07,-.146),(.423,.124,.095,-.122),
              (.508,.106,.078,-.094),(.541,.063,.054,-.081)],mid,3.3)
    with bone("foot"+side),move(Matrix.Translation((ankle.x,0,ankle.z))
                                @ Matrix.Rotation(radians(-s*16),4,"Y")):
        overshoe(s)
        loft([(.022,.122,.21,-.061),(.041,.136,.23,-.063),(.089,.139,.227,-.057)],joint,3.8)
        loft([(.068,.128,.207,-.055),(.143,.121,.195,-.05),
              (.204,.124,.164,-.016),(.232,.097,.11,.02)],mid,3.6)
def glove(s):
    # The knuckles curl around the flat sides of the two vertical handles.
    loft([(-.134,.048,.021,s*.068),(-.114,.077,.027,s*.066),
          (-.024,.082,.026,s*.069),(.013,.061,.022,s*.066)],weave,3.4)
    shell((-.009,-.131,s*.038),(-.012,.008,s*.036),
          [(0,.057,.056,-57,57),(.24,.078,.067,-76,76),
           (.83,.079,.068,-82,82),(1,.063,.063,-64,64)],
          front=(0,0,s),square=3.1,thick=.014,stuff=deep)
    for i in (-1,1):
        bolt((.029,.054*i-.061,s*.102),(0,0,s),.006)
    for i in range(4):
        y = -.008-i*.035
        width = .0168 if i<3 else .0146
        knots = [(.046,y,s*.073),(.066,y,s*.041),(.06,y,-s*.031),(.029,y,-s*.066)]
        for a,b in zip(knots,knots[1:]):
            limb(a,b,width,sides=14,stuff=dark)
        with move(Matrix.Translation((.06,y,0)) @ Matrix.Rotation(pi/2,4,"X")):
            shell((0,-.04,0),(0,.044,0),[(0,.015,.019,-57,57),
                  (.31,.016,.024,-83,83),(.85,.016,.025,-83,83),
                  (1,.013,.021,-58,58)],front=(1,0,0),square=2.7,
                  thick=.008,across=12,along=7,stuff=mid)
        for k in SIDES:
            tube(.012,.018,(.077,y,k*.041),along="X",sides=20,round=.002,stuff=steel)
            tube(.006,.004,(.086,y,k*.041),along="X",sides=6,round=.0005,stuff=dark)
        limb((.044,y,s*.081),(.065,y,s*.05),.016,.013,sides=16,stuff=ochre if not i else mid)
        limb((.044,y,-s*.064),(.06,y,-s*.04),.015,.014,sides=16,stuff=dark)
    limb((-.059,-.088,s*.071),(-.071,-.025,-s*.012),.031,.025,stuff=dark)
    limb((-.071,-.025,-s*.012),(-.041,-.021,-s*.058),.025,.021,stuff=mid)


def reach(s):
    """Rotate the upper arm forward, then swing the gauntlet at the
    warden elbow. The entire hand and bracer share the second rotation."""
    a = V((s*.215,1.475,.02))
    e = V((s*.4212,1.276,.03))
    upper = (e-a).rotation_difference(V((s*.247,-.165,.023)))
    pivot = a+upper@(e-a)
    grip = CARRY @ Matrix.Translation((0,0,0 if s>0 else -.324))
    wrist = grip @ V((-.136,-.181,s*.149))
    reach = wrist-pivot
    rest = V((s*.139,-1,-.266)).normalized()*reach.length
    fore = (upper@rest).rotation_difference(reach)
    pose = Matrix.Translation(pivot) @ (fore@upper).to_matrix().to_4x4() @ Matrix.Translation(-e)
    return a,e,rest,pose,grip,upper,fore


def arms(s,side):
    a,e,rest,pose,grip,upper,fore = reach(s)
    for key,q in [("arm",upper),("fore",fore)]:
        text = ",".join(f"{degrees(v):.5f}" for v in q.to_euler("XYZ"))
        print("ART pose",key+side+":"+text)
    with bone("arm"+side):
        limb(a,e,.112,.094,stuff=joint)
        ribs(a.lerp(e,.27),a.lerp(e,.84),.122,8,weave)
        pin(a.lerp(e,.37),a.lerp(e,.49),.135,deep)
        pin(a.lerp(e,.75),a.lerp(e,.86),.125,mid)
        hub(e+V((s*.092,0,0)),(s,0,0),.081,mid)
        for z in (-.048,.048):
            offset = V((s*.072,-.064,z))
            hose([a.lerp(e,t)+offset for t in (.28,.5,.84)],.014,stuff=joint)
    with bone("fore"+side):
        ball(.211,e,stuff=joint)
        L = rest.length
        with move(Matrix.Translation(e) @ art._facing(rest)):
            bracer(s,L)
            loft([(.044,.102,.103),(.091,.129,.134),(.15,.144,.143),
                  (L-.101,.116,.112),(L-.023,.094,.096)],dark,2.65)
            pin((0,L-.047,0),(0,L+.004,0),.096,dark)
    with bone("hand"+side),move(pose.inverted() @ grip):
        # Glove bellows flex below the inclined socket.
        wrist=V((-.136,-.181,s*.149))
        palm=V((-.048,-.087,s*.081))
        limb(wrist,palm,.069,.061,stuff=joint)
        ribs(wrist.lerp(palm,.06),wrist.lerp(palm,.91),.075,7)
        pin(wrist.lerp(palm,.51),wrist.lerp(palm,.68),.077,mid,48)
        glove(s)


def worker():
    with group("hips"):
        trunk()
    for s,side in [(-1,".l"),(1,".r")]:
        with group("leg"+side):
            lower(s,side)
        with group("arm"+side):
            arms(s,side)
