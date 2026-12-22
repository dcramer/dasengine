"""Anvil. A split quarry crawler carrying the recoil bed of a rock breaker."""
from _bench import *
import _patina

wear_size(1.34)
ochre=paint((.92,.475,.031),wear=.65,primer=(.36,.105,.035))
mustard=paint((.647,.292,.021),wear=.72,seed=11)
slate=paint((.111,.145,.146),wear=.55)
steel=bare((.36,.349,.32),rough=.44)
tire=plastic((.038,.034,.026),rough=.82)
track=bare((.171,.134,.09),rough=.69)
chrome=bare((.58,.611,.605),rough=.18,brushed="Y")
sides=(-1,1)
pivot=V((0,2.274,.466))


def repeat(items,frames):
    """Batch castings without thousands of objects in Blender's dependency graph."""
    source=join(items)
    mesh=source.data
    verts=[v.co.copy() for v in mesh.vertices]
    faces=[tuple(p.vertices) for p in mesh.polygons]
    mats=[p.material_index for p in mesh.polygons]
    points,polys=[],[]
    for frame in frames:
        start=len(points)
        points.extend([frame@v for v in verts])
        polys.extend([tuple(start+k for k in face) for face in faces])
    material=list(mesh.materials)
    mesh=bpy.data.meshes.new("castings")
    mesh.from_pydata(points,[],polys)
    mesh.update()
    for m in material:
        mesh.materials.append(m)
    mesh.polygons.foreach_set("material_index",np.tile(np.asarray(mats,np.int32),len(frames)))
    source.data=mesh
    return source


def pitch(x,z):
    # 12 shoes per straight and 8 per half turn.
    for q in (1,-1):
        for i in range(12):
            yield Matrix.Translation((x,.585+.51*q,z+q*(i-5.5)*.205)) @ Matrix.Rotation(0 if q==1 else pi,4,"X")
        for i in range(8):
            a=(i+.5)*pi/8
            p=(x,.585+.51*cos(a)*q,z+q*(1.23+.51*sin(a)))
            yield Matrix.Translation(p) @ Matrix.Rotation(a+(0 if q==1 else pi),4,"X")


def shoe():
    return [
        plate([(-.367,-.09),(.369,-.09),(.391,-.06),(.391,.062),(.361,.09),(-.369,.09),
               (-.391,.06),(-.391,-.06)],.084,along="Y",round=.009,steps=1,stuff=track),
        box((.724,.045,.062),(0,.053,0),round=.009,steps=1,stuff=steel),
        tube(.043,.823,(0,0,.101),along="X",sides=14,round=.005,steps=1,stuff=track),
        box((.093,.101,.107),(0,-.083,0),round=.011,steps=1,stuff=track,taper=(1.6,1.37)),
        *[tube(.026,.019,(s*.416,0,.101),along="X",sides=10,round=.003,steps=1,stuff=steel) for s in sides]]


def truck(s,end):
    x,z=s*1.332,end*1.893
    repeat(shoe(),list(pitch(x,z)))
    # Randomised lumps on the track shoulders away from the running surface.
    chunks=[]
    for k,frame in enumerate(pitch(x,z)):
        if (k+end*3+s)%4:
            at=frame @ V((s*.322,.041,.049))
            chunks.append(ball((.117+.049*sin(k),.047+.022*cos(k),.081),at,
                               turn=(k*19,25*sin(k),k*11),sides=10,stuff=clay))
    rough_up(join(chunks),.018,.064,seed=end+s+6)
    case((x,.656,z),.572,.536,2.732,slate,.109,.038)
    for j in range(5):
        drive=j in (0,4)
        r=.374 if drive else .264
        y=.585 if drive else .422
        w=z+(j-2)*(.615 if drive else .563)
        for i in sides:
            at=(x+i*.196,y,w)
            tube(r,.223,at,along="X",sides=36,round=.014,stuff=track if drive else tire)
        if drive:
            frames=[Matrix.Translation((x+s*.273,y,w)) @ Matrix.Rotation(i*pi/8,4,"X") for i in range(16)]
            repeat([box((.118,.083,.103),(0,.405,0),taper=(.83,.76),round=.012,steps=1,stuff=steel)],frames)
        # Dished wheel with tyre, pressed centre and an axle.
        lathe([(0,0),(r*.91,0),(r*.89,.07),(r*.77,.074),(r*.73,.034),(.139,.038),
               (.123,.089),(.088,.099),(0,.099)],at=(x+s*.286,y,w),turn=(0,0,-90*s),
               round=.009,sides=40,stuff=mustard if drive else slate)
        tube(.077,.118,(x+s*.336,y,w),along="X",sides=20,round=.009,stuff=steel)
        frames=[Matrix.Translation((x+s*.388,y,w)) @ Matrix.Rotation(i*tau/7,4,"X") for i in range(7)]
        repeat([tube(.019,.023,(0,.102,0),along="X",sides=6,round=.003,steps=1,stuff=steel)],frames)
        # Greased recesses at the axle flange.
        frames=[Matrix.Translation((x+s*.337,y,w)) @ Matrix.Rotation(i*tau/8,4,"X") for i in range(8)]
        repeat([tube(.034 if drive else .021,.014,(0,r*.59,0),along="X",sides=12,round=.003,steps=1,stuff=oil)],frames)
        if not drive:
            # Rocker plate and coil-over suspension.
            foot=V((x+s*.18,y+.056,w))
            mount=V((x+s*.18,.857,w+.153))
            rod(foot,mount,.064,steel)
            points=[mount.lerp(foot,t/80)+V((.094*cos(t*.53),0,.094*sin(t*.53))) for t in range(81)]
            hose(points,.021,sides=8,smooth=1,stuff=track)
            rod((x+s*.282,y+.035,w),(x+s*.28,.793,w-.157),.062,mustard)
        tube(.094,.61,(x-s*.357,y,w),along="X",sides=20,stuff=steel)


oxide=paint((.39,.092,.022),wear=.63,seed=5)
stripe=paint((.042,.324,.3),wear=.51)
coal=paint((.052,.052,.043),wear=.72)
canvas=cloth((.226,.135,.059),dirt=.58)
glassware=glass((.02,.082,.092),rough=.097,metal=.24)
lens=glass((1,.606,.159),rough=.21)
oil=plastic((.062,.028,.008),rough=.16)
clay=stone((.203,.122,.061),rough=.917)


def weather(material,p,normal,ao,edge):
    from _patina import noise, mix
    color,rough,metal,height,glow=_patina.factory(material,p,normal,ao,edge)
    x,y,z=p.T
    # Caked clay collects behind grousers and over the lower bogie.
    dirt=noise(p,.092,9)
    fleck=noise(p,.029,6)
    soil=noise(p,.226,4)
    level=(.44*soil+.34*dirt+.22*fleck+.41*(1-ao)+.22*(1-y)-.65)*6.5
    mud=level.clip(0,1)*((1.365-y)*3).clip(0,1)
    # Damp runs start at the wheel bearing and underneath the turret race.
    bearing=np.abs((abs(z)-1.893+.293)%.586-.293)
    streak=noise(p,[.027,.426,.019],7)
    grease=((streak-.34)*2).clip(0,1)*np.exp(-((bearing/.123)**2))
    grease*=((.61-y)*6).clip(0,1)+np.exp(-((y-1.741)/.111)**2)
    if material in (glassware,chrome,lens):
        return color,rough,metal,height,glow
    color=mix(color,((.61+.43*fleck+.26*dirt)[:,None]*(.194,.113,.057)),mud)
    color=mix(color,(.033,.018,.009),grease*.89)
    return color,rough*(1-grease*.68)+mud*.24,metal*(1-mud),height+mud*.008+.0013*fleck,glow


_patina.install(weather)


def handle(at,w=.253,height=.059):
    p=V(at)
    pipe([p+V((x,h,0)) for x,h in [(-w/2,-.015),(-w/2,height),
                                     (w/2,height),(w/2,-.015)]],.016,bend=.031,sides=10,stuff=steel)


def hatch(x,y,z,r):
    for radius,h,mat in [(r,.0,coal),(r*.88,.035,steel),(r*.74,.052,slate)]:
        tube(radius,.047,(x,y+h,z),sides=52,round=.011,stuff=mat)
    handle((x,y+.066,z-r*.42),.209,.044)
    rod((x-r*.45,y+.049,z+r*.76),(x+r*.45,y+.049,z+r*.76),.042,coal)
    repeat([tube(.016,.022,(0,.06,.82*r),sides=6,round=.002,steps=1,stuff=steel)],
           [Matrix.Translation((x,y,z)) @ Matrix.Rotation(i*tau/14,4,"Y") for i in range(14)])


def roof():
    with bone("gunner"):
        hatch(.406,2.905,1.85,.35)
    hatch(-.48,2.811,1.228,.327)
    for i in range(3):
        case((-.51,2.81,1.811+.264*i),.693,.092,.245,slate,.038,.021)
        for dx in (-.26,.26):
            tube(.026,.027,(-.51+dx,2.862,1.81+.264*i),sides=8,stuff=steel)
    case((.504,2.815,.963),.529,.202,.378,slate,.044,.032)
    case((.501,2.84,.775),.382,.098,.053,coal,.021)
    case((.501,2.84,.747),.353,.062,.017,glassware,.016)
    for s in sides:
        # Grab rails with socketed bases.
        pipe([(s*.999,2.61,1.113),(s*1.141,2.745,1.133),(s*1.176,2.769,2.334),
              (s*.96,2.6,2.481)],.029,bend=.087,stuff=steel)
        tube(.216,.092,(s*.986,2.274,.472),along="X",sides=52,round=.012,stuff=slate)
        tube(.127,.035,(s*1.037,2.274,.472),along="X",sides=44,round=.008,stuff=steel)
        tube(.084,.019,(s*1.055,2.274,.472),along="X",sides=10,round=.005,stuff=coal)
        tube(.029,.017,(s*1.068,2.274,.472),along="X",sides=6,stuff=steel)
        repeat([tube(.022,.027,(s*1.036,.171,0),along="X",sides=8,round=.003,steps=1,stuff=coal)],
               [Matrix.Translation((0,2.274,.472)) @ Matrix.Rotation(i*tau/12,4,"X") for i in range(12)])
        for j in range(3):
            z=1+j*.707
            for k in sides:
                tube(.049,.044,(s*1.296,2.317,z+k*.198),along="X",sides=8,stuff=steel)
    # A folding chair stowed flat on the turret bustle.
    for s in sides:
        x=-.304+s*.225
        pipe([(x,2.695,3.221),(x,2.916,3.18),(x,2.916,2.539),(x,2.692,2.539)],
             .019,bend=.044,stuff=steel)
        rod((x,2.732,3.197),(x,2.943,2.611),.016,steel)
        tube(.032,.056,(x,2.858,2.886),along="X",stuff=coal)
    box((.436,.061,.426),(-.304,2.887,2.763),round=.031,turn=(6,0,0),stuff=canvas)
    box((.427,.053,.173),(-.304,2.893,3.094),round=.022,stuff=canvas)
    for x in (-.395,-.216):
        box((.049,.031,.839),(x,2.943,2.883),round=.012,stuff=tire)
        box((.076,.045,.077),(x,2.969,2.873),stuff=steel)
    case((.493,2.701,3.062),.7,.273,.494,stripe,.049,.019)
    handle((.493,2.835,3.062))
    for x in (.295,.694):
        case((x,2.685,3.318),.089,.151,.047,steel,.016)


def ladder_and_stores():
    # Fold-up catwalk, steps and inboard rungs are all inside the track envelope.
    for z in [-.178,.178]:
        pipe([(-1.492,1.74,z),(-1.831,1.748,z),(-1.831,.857,z),
              (-1.539,.857,z)],.026,bend=.064,stuff=steel)
    for i in range(5):
        rod((-1.827,.901+.19*i,-.206),(-1.827,.901+.19*i,.206),.028,steel)
    repeat(shoe(),[Matrix.Translation((1.456,1.787,-1.028)) @ Matrix.Rotation(pi/2,4,"Y")])
    # Stowed tow chain, with alternating links and real interlocking eyes.
    chain=[]
    for i in range(23):
        t=i/22
        p=(1.448+.137*cos(t*tau),1.829,-.786+t*2.769)
        link=ring(.066,.014,p,turn=((0,0,71) if i%2 else (0,0,0)),sides=20,stuff=track)
        link.scale.z=1.35
        chain.append(link)
    join(chain)
    for z in (-.729,.408,1.827):
        pipe([(1.253,1.698,z),(1.276,1.93,z),(1.679,1.93,z),(1.679,1.698,z)],
             .022,bend=.053,stuff=steel)
    for s in sides:
        # Top grilles, filler ports, brake lines and guard bars.
        for j in range(2):
            z=2.445+.627*j
            case((s*1.427,1.723,z),.575,.054,.59,slate,.019,.013)
            repeat([box((.463,.044,.032),round=.007,steps=1,stuff=steel)],
                   [Matrix.Translation((s*1.427,1.76,z+(i-4)*.057)) for i in range(9)])
        pipe([(s*1.736,1.666,2.081),(s*1.745,1.919,2.192),
              (s*1.745,1.919,3.268),(s*1.701,1.624,3.477)],.029,bend=.068,stuff=slate)
        pipe([(s*1.718,1.56,-3.213),(s*1.718,1.864,-2.539),
              (s*1.698,1.864,-1.567),(s*1.698,1.668,-1.514)],.026,bend=.065,stuff=steel)
        rod((s*1.264,1.798,-2.496),(s*1.264,1.798,-1.77),.14,oxide)
        for z in [-1.87,-2.38]:
            cuff((s*1.264,1.798,z),(0,0,1),.14,.073,steel,.013)
    with bone("exhaust"):
        pipe([(-1.343,1.659,2.924),(-1.343,1.985,3.364),(-1.343,2.225,3.448)],.137,bend=.165,stuff=track)
        for i in range(5):
            cuff((-1.343,1.968+i*.079,3.366+i*.018),(0,1,.21),.15,.053,coal,.019)
        tube(.142,.037,(-1.343,2.296,3.443),stuff=tire)


def service():
    for i in range(6):
        box((1.91,.122,.78),(0,.451,-2.353+.938*i),round=.043,stuff=track)
        for x in (-.722,.722):
            tube(.068,.056,(x,.385,-2.353+.938*i),sides=8,stuff=steel)
    for x in (-.396,.396):
        box((.095,.155,5.89),(x,.406,0),round=.028,stuff=steel)
    with bone("driver"):
        # Low periscope to the right of the recoil channel.
        case((.842,1.655,-2.786),.632,.347,.624,slate,.084,.036)
        case((.842,1.726,-3.101),.491,.157,.067,coal,.021)
        case((.842,1.726,-3.139),.421,.106,.021,glassware,.014)
        hatch(.841,1.824,-2.721,.29)
    for s in sides:
        case((s*1.562,1.464,-3.621),.37,.281,.174,slate,.061,.027)
        for offset in (-.074,.074):
            tube(.068,.126,(s*1.563+offset,1.468,-3.729),along="Z",stuff=steel)
            tube(.054,.014,(s*1.563+offset,1.468,-3.797),along="Z",stuff=lens)
        case((s*1.596,1.414,3.687),.283,.184,.107,coal,.04)
        case((s*1.596,1.414,3.749),.216,.117,.037,oxide,.027)
        for end in sides:
            case((s*.787,.886,end*3.456),.25,.34,.171,steel,.047)
            ring(.124,.034,(s*.782,.807,end*3.543),turn=(90,0,0),stuff=track)
    for end in sides:
        panel=case((0,1.074,end*3.471),.811,.342,.088,ochre,.052,.018)
        words("STAND CLEAR",(0,1.078,end*3.516),(0,0,end),panel,high=.086,color=(.054,.028,.011))
        bolts([(x,y,end*3.515) for x in (-.366,.366) for y in (.964,1.18)],(0,0,end),panel,.021,steel,"round")
    # Strapped case on the glacis opposite the driver.
    case((-.793,1.74,-2.364),.563,.309,.921,stripe,.057,.027,turn=(-10,0,0))
    for z in (-2.681,-2.107):
        box((.574,.342,.065),(-.793,1.74+(z+2.36)*.174,z),turn=(-10,0,0),stuff=coal)
    for s in sides:
        rod((s*.065,1.531,-3.412),(s*.065,1.767,-1.991),.034,steel)
    for i in range(4):
        box((.511,.04,.055),(0,1.547+i*.053,-3.29+i*.306),turn=(-10,0,0),stuff=mustard)


def deck():
    shape=[(-3.465,.868),(-3.252,.443),(3.22,.443),(3.455,.835),
           (3.455,1.535),(3.326,1.742),(-1.631,1.742),(-3.46,1.325)]
    plate(shape,2.14,along="X",round=.112,steps=6,stuff=slate)
    NOW["skin"]="skirts"
    for s in sides:
        plate([(-3.685,1.155),(3.625,1.155),(3.707,1.549),(3.472,1.72),
               (-2.365,1.72),(-3.566,1.478)],.745,at=(s*1.412,0,0),along="X",round=.056,stuff=ochre)
    NOW["skin"]="hull"
    box((1.92,.176,1.81),(0,1.548,-2.57),turn=(-10,0,0),round=.057,stuff=ochre)


    for s in sides:
        for i in range(6):
            z=-2.706+i*1.094
            NOW["skin"]="skirts"
            panel=plate([(-.481,-.16),(.421,-.18),(.513,-.061),(.47,.161),(-.422,.16),(-.5,.088)],
                  .077,(s*1.775,1.412,z),along="X",round=.025,stuff=slate if i in (2,4) else mustard)
            if i==2:
                words("LIFT  8T",(s*1.814,1.404,z),(s,0,0),panel,high=.111,color=(.93,.82,.52))
            # Rolled fillet and repeated weld scallops.
            bead=repeat([ball((.031,.036,.041),sides=10,stuff=steel)],
                        [Matrix.Translation((s*1.807,1.275,z-.37+t*.022)) for t in range(34)])
            bead["on"]=panel.name
            for d in sides:
                tube(.042,.052,(s*1.814,1.445,z+d*.332),along="X",sides=8,stuff=steel)
        NOW["skin"]="hull"
        case((s*.84,.931,0),.449,.637,6.3,track)
        case((s*.756,1.755,-.926),.359,.101,1.23,steel)
    for i in range(11):
        box((1.251,.081,.053),(0,1.762,-1.479+i*.104),turn=(26,0,0),stuff=slate)


def turret():
    tube(1.196,.208,(0,1.784,1.542),sides=72,round=.034,stuff=steel)
    outline=[(-.747,-1.292),(.747,-1.292),(1.194,-.829),(1.325,.323),
             (1.186,1.311),(.826,1.602),(-.826,1.602),(-1.186,1.311),(-1.325,.323),(-1.194,-.829)]
    shell=plate(outline,.959,(0,2.336,1.542),along="Y",round=.134,steps=6,stuff=ochre)
    for v in shell.data.vertices:
        if v.co.y>0:
            v.co.x*=.86
            v.co.z*=.9
    for s in sides:
        for j in range(4):
            box((.054,.257,.128),(s*1.319,2.318,1.437+.128*j),turn=(0,0,s*18),stuff=coal)
    tube(.372,.184,(.406,2.856,1.85),sides=48,round=.035,stuff=slate)


    for y,r,mat in [(1.804,1.239,slate),(1.866,1.213,steel),(1.913,1.157,track)]:
        cuff((0,y,1.542),(0,1,0),r,.064,mat,.026)
    for s in sides:
        case((s*.72,2.315,.553),.356,.846,.98,slate,.131,.061)
        for i in range(3):
            plate([(-.33,-.309),(.301,-.291),(.385,.067),(.237,.335),(-.28,.282),(-.369,-.117)],
                  .142,(s*1.222,2.33,1+i*.707),turn=(0,0,s*10),along="X",round=.04,
                  stuff=mustard if i!=1 else slate)
        tube(.266,.177,(s*.885,2.274,.472),along="X",sides=44,round=.024,stuff=steel)
    case((0,2.336,3.006),1.976,.739,.753,slate,.158,.05)
    for i in range(5):
        box((1.552,.049,.16),(0,2.117+i*.104,3.396),turn=(-23,0,0),stuff=mustard)


def barrel():
    tube(.534,1.416,pivot,along="X",sides=60,round=.065,stuff=slate)
    y=pivot.y
    tube(.279,2.955,(0,y,-1.13),along="Z",sides=56,hole=.184,round=.03,stuff=steel)
    # Annular barrel jacket, rings, muzzle counterbore and the recessed bore.
    lathe([(.278,0),(.393,0),(.422,.137),(.422,.667),(.373,.76),(.368,1.17),(.311,1.27),
           (.278,1.27),(.278,0)],at=(0,y,.034),turn=(-90,0,0),sides=56,round=.018,stuff=ochre)
    for i in range(7):
        cuff((0,y,-.251-i*.084),(0,0,1),.421 if i<5 else .371,.036,slate,.014)
    for q in (-1.29,-1.76,-2.085):
        cuff((0,y,q),(0,0,1),.282,.077,slate,.024)
    lathe([(.238,0),(.383,0),(.427,.07),(.427,.195),(.466,.232),(.466,.532),
           (.431,.596),(.431,.677),(.378,.71),(.254,.71),(.211,.65),(.211,.568),(.184,.524),
           (.184,.096),(.238,0)],at=(0,y,-2.079),turn=(-90,0,0),sides=72,round=.014,stuff=mustard)
    tube(.182,2.5,(0,y,-1.12),along="Z",sides=44,hole=.156,stuff=tire)
    with bone("muzzle"):
        cuff((0,y,-2.702),(0,0,1),.431,.091,steel,.009)
        frames=[Matrix.Translation((0,y,-2.79)) @ Matrix.Rotation(i*tau/16,4,"Z") for i in range(16)]
        repeat([tube(.022,.023,(0,.32,0),along="Z",sides=8,round=.004,stuff=track)],frames)
    for s in sides:
        pipe([(s*.389,2.327,-.079),(s*.604,2.435,-.273),(s*.614,2.427,-.755),
              (s*.509,2.344,-.834)],.024,bend=.082,stuff=tire)
        x=s*.475
        rod((x,y,.213),(x,y,-.924),.129,slate)
        rod((x,y,-.881),(x,y,-1.592),.081,chrome)
        case((s*.333,y,-1.587),.524,.237,.152,ochre,.054,.021)
        for z in [-.84,-.203,-1.598]:
            cuff((x,y,z),(0,0,1),.128,.105,steel,.017)
        tube(.067,.059,(x,y,-1.676),along="Z",sides=10,stuff=slate)


def outrigger(s,end,suffix):
    z=3.711*end
    hinge=V((s*1.24,1.36,z))
    toe=V((s*.362,.455,z))
    case((s*1.094,1.366,z-.179*end),.598,.527,.275,slate,.112,.032)
    tube(.251,.47,hinge,along="Z",sides=44,round=.033,stuff=ochre)
    NOW["bone"]="brace"+suffix
    delta=toe-hinge
    mid=(hinge+toe)*.5
    angle=math.degrees(math.atan2(-delta.x,delta.y))
    case(mid,.34,delta.length,.31,slate,.065,.022,turn=(0,0,angle))
    for i in sides:
        case(mid+V((0,0,i*.155)),.305,delta.length*.95,.072,ochre,.079,.015,turn=(0,0,angle))
    NOW["bone"]="foot"+suffix
    case(toe-V((0,.102,0)),.574,.165,.523,slate,.056,.027)
    case(toe-V((0,.124,0)),.608,.075,.555,steel,.031,.013)
    tube(.166,.441,toe,along="Z",stuff=mustard)
    for p,r in [(hinge,.185),(toe,.116)]:
        NOW["bone"]="hull" if p==hinge else "foot"+suffix
        tube(r,.072,p+V((0,0,end*.226)),along="Z",stuff=steel)
        tube(r*.53,.042,p+V((0,0,end*.248)),along="Z",sides=8,stuff=slate)
    top=V((s*.363,1.49,z+end*.174))
    low=hinge.lerp(toe,.68)+V((0,0,end*.174))
    NOW["bone"]="hull"
    case(top-V((0,0,end*.165)),.241,.262,.393,slate,.05,.014)
    NOW["bone"]="ram"+suffix
    rod(top,top.lerp(low,.81),.103,mustard)
    cuff(top.lerp(low,.78),low-top,.1,.063,slate,.014)
    tube(.106,.155,top,along="Z",stuff=steel)
    NOW["bone"]="sleeve"+suffix
    rod(top.lerp(low,.156),top.lerp(low,.883),.084,steel)
    NOW["bone"]="piston"+suffix
    rod(top.lerp(low,.205),low,.063,chrome)
    tube(.106,.155,low,along="Z",stuff=steel)
    NOW["bone"]="hull"
    hose([top,top+V((s*.077,.121,-end*.095)),hinge+V((0,.268,-end*.145)),
          hinge+V((s*.18,.125,0))],.031,stuff=tire)


# Both poses are assembled from these same local frames. Named pivots also
# give the pack eight attachment points (the importer has no spot table).
drop=Matrix.Translation((0,-.075,0))
pitch_up=Matrix.Translation(pivot) @ Matrix.Rotation(radians(23),4,"X") @ Matrix.Translation(-pivot)
motions={}


def joint(name,parent,at,movement):
    art.BONES.append((name,parent,tuple(at)))
    motions[name]=movement
    return name


def leg_frames(s,end):
    suffix=(".front" if end<0 else ".back")+(".l" if s<0 else ".r")
    z=end*3.711
    pivot=V((s*1.24,1.36,z))
    toe=V((s*.362,.455,z))
    foot=V((s*1.856,.258,z))
    def swing(p,a,b):
        return Matrix.Translation(p) @ (a-p).rotation_difference(b-p).to_matrix().to_4x4() @ Matrix.Translation(-p)
    arm=swing(pivot,toe,foot)
    joint("brace"+suffix,"hull",pivot,drop @ arm)
    joint("foot"+suffix,"brace"+suffix,toe-V((0,.183,0)),drop @ Matrix.Translation(foot-toe))
    top=V((s*.363,1.49,z+end*.174))
    a=pivot.lerp(toe,.68)+V((0,0,end*.174))
    b=pivot.lerp(foot,.68)+V((0,0,end*.174))
    rotate=swing(top,a,b)
    for name,t in [("ram",0),("sleeve",.5),("piston",1)]:
        shift=(b-rotate@a)*t
        joint(name+suffix,"hull",top.lerp(a,t),drop @ Matrix.Translation(shift) @ rotate)
    return suffix


def rig():
    art.BONES.clear()
    joint("frame","",(0,.6,0),Matrix.Identity(4))
    joint("hull","frame",(0,1.19,0),drop)
    joint("driver","hull",(.842,1.726,-3.139),drop)
    joint("exhaust","hull",(-1.343,2.31,3.443),drop)
    joint("turret","hull",(0,1.784,1.542),drop)
    joint("gunner","turret",(.406,2.974,1.85),drop)
    joint("gun","turret",pivot,drop @ pitch_up)
    joint("muzzle","gun",(0,2.274,-2.789),drop @ pitch_up)


def grouped():
    # Group repeated hardware by atlas and moving frame.
    decorated={p.get("on") for p in art._all()}
    chosen={}
    for part in art._all():
        if part.get("on") or part.name in decorated:
            continue
        chosen.setdefault((part["bone"],part["skin"],part.data.materials[0]),[]).append(part)
    for parts in chosen.values():
        if len(parts)>1:
            join(parts)


def build(down):
    rig()
    name="anvil-planted" if down else "anvil"
    with asset(name,triangles=300000):
        with bone("frame"):
            for s in sides:
                for end in sides:
                    with skin(f"truck{s}{end}"):
                        truck(s,end)
                        grouped()
        with skin("hull"),bone("hull"):
            deck()
        with skin("turret"),bone("turret"):
            turret()
        with skin("gun"),bone("gun"):
            barrel()
        grouped()
        with skin("feet"),bone("hull"):
            for s in sides:
                for end in sides:
                    outrigger(s,end,leg_frames(s,end))
        with skin("roof"),bone("turret"):
            roof()
        with skin("service"),bone("hull"):
            service()
        grouped()
        with skin("stowed"),bone("hull"):
            ladder_and_stores()
        grouped()
        # Measure the complete travel envelope including bolt heads, then
        # carry the same unit correction through both poses and all pivots.
        for part in art._all():
            art._settle(part)
            if part["skin"].startswith("truck"):
                for v in part.data.vertices:
                    v.co.y=max(v.co.y,0.)
        extent=np.concatenate([_patina.read(p.data.vertices,"co",3) for p in art._all()])
        fit=Matrix.Diagonal((*map(float,np.array([3.6,3.,8.])/np.ptp(extent,axis=0)),1))
        art.BONES[:]=[(key,parent,tuple(fit @ V(p))) for key,parent,p in art.BONES]
        for key in motions:
            motions[key]=fit @ motions[key] @ fit.inverted()
        for part in art._all():
            part.data.transform(fit)
            if down:
                part.matrix_world=motions[part["bone"]] @ part.matrix_world
            for mat in part.data.materials:
                up_close(mat,"worn")


def turntable(name,parts):
    inspect_model(name,parts)
    # From outside the pivot cover, at half a metre.
    scene=bpy.context.scene
    back=V((1,.26,-.19)).normalized()
    right=V((0,1,0)).cross(back).normalized()
    at=V((.981,2.274-.075*name.endswith("planted"),.472))
    scene.camera.matrix_world=Matrix.Translation(at+.5*back) @ Matrix((right,back.cross(right),back)).transposed().to_4x4()
    scene.render.filepath=os.path.join(OUT,f"{name}-{stage}-7.png")
    bpy.ops.render.render(write_still=True)


def also_planted():
    """Transfer the same UVs, casting flaws and chips with each rigid assembly.
    The inspection and checking paths build both full source poses separately."""
    planted="anvil-planted"
    source=bpy.data.objects["anvil"]
    part=source.copy()
    part.data=source.data.copy()
    part.parent=None
    part.modifiers.clear()
    part.name=planted
    bpy.context.scene.collection.objects.link(part)
    mesh=part.data
    normals=_patina.read(mesh.corner_normals,"vector",3)
    rotation=np.zeros((len(mesh.vertices),3,3),np.float32)
    transforms=[art.ACROSS @ motions[g.name] @ art.ACROSS.inverted() for g in part.vertex_groups]
    for v in mesh.vertices:
        movement=transforms[v.groups[0].group]
        v.co=movement @ v.co
        rotation[v.index]=movement.to_3x3()
    corners=_patina.read(mesh.loops,"vertex_index",1,np.int32).ravel()
    normals=np.einsum("ijk,ik->ij",rotation[corners],normals)
    mesh.update()
    mesh.normals_split_custom_set(normals.tolist())
    art.BONES[:]=[(key,parent,tuple(motions[key] @ V(p))) for key,parent,p in art.BONES]
    holder=art._rig(planted,part)
    art._select([part,holder],part)
    bpy.ops.export_scene.gltf(filepath=os.path.join(OUT,planted+".glb"),export_format="GLB",
                              use_selection=True,export_apply=False,export_yup=True,
                              export_image_format="AUTO",export_tangents=False,export_extras=True)
    art.MADE.append((planted,art._count([part])))


if QUICK or art._export.__name__!="_export":
    if QUICK and "ROUND" in os.environ:
        art._picture=turntable
    for pose in (False,True):
        build(pose)
else:
    # Keep both sides of every pivot and ram, including stowed surfaces that
    # will become visible after lowering the feet or raising the muzzle.
    cull=art._hide_inside

    def stationary(parts,slides):
        return cull([p for p in parts if p["bone"] in ("frame","hull","driver","turret","gunner","exhaust")],slides)

    # Material passes share the immutable occlusion tree of the source.
    sky=_patina.sky_tree
    scenery=None
    def scene_tree(parts):
        global scenery
        if isinstance(parts,list):
            return sky(parts)
        if scenery is None:
            scenery=sky(parts)
        return scenery

    _patina.sky_tree=scene_tree
    art._hide_inside=stationary
    build(False)
    also_planted()
