"""Shared ramp, works and lifters. The central roof and rib bays are replaceable."""
from _pit import *
DETAIL=int(os.getenv('PHASE','3'))
REST={"base":("",I),"apron":("base",T((0,1.25,-9))),"wheel":("base",T((-.65,3.4,6.35)))}
for s,k in SIDES_NAMED:
    REST["gate"+k]=("base",T((s*1.9,3.56,-8.4)))
    for j,u in SIDES_NAMED:
        REST["jack"+k+u]=("base",T((s*9.385,2.33,1.26+j*8.06)))
        REST["burn"+k+u]=("base",T((s*9.385,2.33,1.26+j*8.06)))
CLIPS=dict(open=60,close=60,launch=120,dock=120,work=90)


def motion(name,t):
    q={k:I for k in REST}
    fly=t if name=="launch" else 1-t if name=="dock" else 0
    gate=ramp(t if name=="open" else 1-t,0,1) if name in ("open","close") else float(name=="work")
    q["base"]=T((0,3.6*ramp(fly,.24,.89),0))
    q["apron"]=about(REST["apron"][1].translation,turn(107.35*ramp(fly,.02,.48),"X"))
    if name=="work":
        q["wheel"]=about(REST["wheel"][1].translation,turn(360*t,"Y"))
    for s,k in SIDES_NAMED:
        q["gate"+k]=T((s*3.82*gate,0,0))
        for j,u in SIDES_NAMED:
            q["jack"+k+u]=T((0,1.21*ramp(fly,.51,.94),0))
            q["burn"+k+u]=T((0,-.66*ramp(fly,.13,.29),0))
    return q


def rooms(simple):
    wall=proxy if simple else slab
    with section("gear"):
        wall(0,.922,1,16.2,.656,20,deck)
        wall(0,6.53,1,16.28,.58,20,vent)
        for s,k in SIDES_NAMED:
            wall(8*s,3.74,1,.42,5,19.9,vent)
            for z in (-8.91,-7.93):
                wall(5.93*s,3.75,z,4.26,5,.3,cast)
        wall(0,6.026,-8.407,8.03,.55,1.236,vent)
        # Rear staff door and blast return. Sightlines hit the return first.
        wall(-7.04,3.748,10.76,2.12,5,.48,graph)
        wall(1.98,3.748,10.76,12.24,5,.48,graph)
        wall(-5.06,4.952,10.76,1.85,2.604,.48,graph)
        wall(-3.25,3.746,8.79,9.51,5,.41,vent)
        for i in range(7):
            wall(-5.06,1.25*(7-i)/14,11.141+i*.285,1.834,1.25*(7-i)/7,.288,mid)
        wall(-1.929,3.742,1.404,12.14,5,.461,graph)
        wall(-1.26,1.803,-.149,6.44,1.106,1.384,cast)
        wall(-1.26,2.396,-.149,6.711,.142,1.552,mid)
        for x,z in [(-5.821,-4.431),(5.892,-2.441),(5.916,6.421),(-5.673,3.606)]:
            wall(x,1.894,z,2.081,1.288,2.893,mill)
        if simple:
            wall(-.65,3.77,6.35,3.74,5,3.82,mid)
            wall(6.351,3.75,10,2.8,5,1.1,mid)
    for s,k in SIDES_NAMED:
        with bone("gate"+k),section("gate"):
            wall(s*1.901,3.5,-8.404,3.8,4.485,.409,vent)
            if DETAIL and not simple:
                bulkhead(s)
    with bone("apron"),section("gate"):
        plate([(-4,-1.25),(-3.48,-1.25),(0,-.188),(0,0)],7.53,(0,1.25,-9),
              along="X",round=0 if simple else .013,stuff=deck)
        if DETAIL and not simple:
            threshold()
    if not simple:
        with section("works"):
            for y,r,h,m in [(1.66,2.04,.82,cast),(2.26,1.763,.447,vent),(3.56,1.119,2.57,bright),
                            (5.23,1.672,.91,mid),(5.992,2.154,.627,graph)]:
                tube(r,h,(-.65,y,6.35),sides=80,round=.071,stuff=m)
            with bone("wheel"),face(-.65,3.61,6.35):
                repeats(10,"Y",lambda:slab(0,0,1.33,.389,2.34,.22,vent))
            if DETAIL:
                with section("cabin"):
                    exchange()


def feet(simple):
    for s,k in SIDES_NAMED:
        for j,u in SIDES_NAMED:
            suffix=k+u
            x,z=s*9.385,1.26+j*8.06
            with section("gear"),face(x,0,z,-s*(45 if j<0 else 135)):
                if simple:
                    proxy(0,4.77,0,4.525,5.73,4.44,vent)
                else:
                    crown(O,[(2.18,3.85,3.85,.81),(3.225,5.23,5.37,1.217),
                        (5.91,5.257,5.227,1.04),(7.16,4.773,4.707,1.083,0,.211),
                        (8.471,3.771,3.975,.98,0,.674),(9.139,2.418,3.417,.626,0,1.12)],cast,"Y",.12)
                    tube(2.121,1.36,(0,2.511,0),hole=1.572,round=.106,sides=72,stuff=graph)
                    if DETAIL:
                        with section("gear"):
                            housing(s,j)
                with bone("jack"+suffix):
                    if simple:
                        proxy(0,1.23,0,3.787,2.46,3.787,mid)
                    else:
                        tube(2.241,.541,(0,.271,0),hole=1.32,round=.075,sides=80,stuff=mid)
                        tube(1.544,2.56,(0,1.635,0),hole=1.284,sides=72,stuff=piston)
                        if DETAIL:
                            pad()
                with bone("burn"+suffix):
                    tube(1.219,1.088,(0,2.153,0),sides=12 if simple else 60,round=0,stuff=vent)
                    if not simple:
                        tube(1.084,.219,(0,1.599,0),sides=64,stuff=bright)


def casing(simple):
    with section("spine"):
        crown((0,0,1),[(6.354,25.08,19.588,4.167),(7.661,24.819,20.131,4.191),
                (9.695,21.465,18.215,4.309),(11.127,16.62,14.47,3.454),
                (11.506,13.32,11.781,3.11)],vent,"Y",0 if simple else .116)
        for s in SIDES:
            crown((s*10.293,0,1),[(1.241,4.564,11.441,1.1),(2.764,4.626,13.603,1.267),
                   (6.743,4.786,13.042,1.471),(8.023,4.626,11.896,1.276)],graph,"Y",0 if simple else .105)
            if simple:
                continue
            for i in range(3):
                with face(s*12.051,0,1+(i-1)*3.841,-90*s):
                    with section("towers"):
                        rib(i)
            with face(s*4.977,0,-8.793):
                with section("towers"):
                    rib(0,True)
            with face(s*2.046,0,11.503,180):
                with section("towers"):
                    rib(1,True)
        if not simple:
            for s in SIDES:
                slab(4.178*s,3.783,-9.149,.691,5.052,.773,mid,.151,.056)
            slab(0,6.572,-9.093,8.529,1.417,1.07,cast,.252,.091)
            slab(0,6.302,-9.608,6.617,.241,.156,led)
            if DETAIL:
                with section("service"):
                    portico()
                if DETAIL>1:
                    with section("service"):
                        cladding()


def rib(i,end=False):
    # Removable shoulder guard outside the pressure hull.
    w=2.12 if end else 3.657
    crown(O,[(2.06,w-.24,.819,.227,0,.049),(3.682,w,1.084,.261),
       (6.827,w,1.053,.219),(8.565,w,1.617,.212,0,.71),
       (10.232,w-.158,2.201,.371,0,2.17),(11.383,w-.376,1.948,.378,0,3.898)],
       team if i==1 else mill,"Y",.099)
    if DETAIL:
        rib_detail(i,w)


def dispatch(simple):
    with section("towers"):
        crown((0,0,.772),[(10.863,10.278,12.791,2.12),(11.815,9.956,12.529,1.743),
           (12.569,8.319,11.926,1.335),(13.063,7.418,10.437,1.141)],mid,"Y",0 if simple else .093)
        if simple:
            proxy(0,13.369,0,5.202,1.26,10,graph)
            return
        low(0,12.711,-.043,7.767,1.661,11.05,team,1.42,.134)
        low(0,13.273,.31,5.912,.997,10.054,team,1.318,.138)
        low(0,13.591,1.26,3.042,.336,6.896,mill,.573,.079)
        slab(0,11.87,-5.563,5.411,.635,.341,led)
        if DETAIL:
            control()


def office(simple=False,roof=dispatch,shell=casing):
    def assemble():
        rooms(simple)
        feet(simple)
        shell(simple)
        roof(simple)
    make("site-office-solid" if simple else "site-office",REST,CLIPS,motion,assemble,simple)


def bulkhead(s):
    x=s*1.901
    for i in range(5):
        y=1.77+i*.868
        slab(x,y,-8.635,3.643,.805,.17,mill if i!=3 else team,.094,.034)
        strip(x,y,-8.731,3.074,.403,.039,graph)
    for j in SIDES:
        slab(x+j*1.741,3.494,-8.695,.211,4.241,.173,cast)
    slab(x,1.508,-8.749,3.552,.29,.061,stripe)
    legend("06",x,3.498,-8.756,.346)


def threshold():
    with face(0,1.25,-9,0,-17.354):
        for i in range(14):
            z=-.164-.268*i
            strip(0,.013,z,7.423,.034,.077,mid)
        for s in SIDES:
            slab(s*3.51,.022,-2.061,.412,.062,4.094,ochre)
            for j in range(5):
                strip(s*3.509,.056,-.479-j*.818,.121,.021,.501,led)
        for x in (-2.529,2.529):
            slab(x,.012,-2.067,.916,.033,4.103,vent)
            for i in range(11):
                strip(x,.031,-.189-i*.365,.897,.022,.04,steel)
        if DETAIL>1:
            for s in SIDES:
                for z in (-.228,-3.809):
                    bolt((3.224*s,.019,z),U,.052)
                pin((2.66*s,-.082,0),(3.749*s,-.082,0),.112,mid)
                for i in range(5):
                    tube(.137,.157,(s*(2.796+.203*i),-.082,0),along="X",stuff=cast)


def pad():
    tube(2.354,.245,(0,.237,0),hole=1.422,sides=80,round=.045,stuff=joint)
    tube(1.914,.339,(0,.603,0),hole=1.432,sides=80,round=.055,stuff=cast)
    def toe():
        low(0,.423,1.961,.849,.63,1.101,graph,.193,.064)
        low(0,.624,2.052,.71,.303,.839,mill,.149,.043)
        bolt((0,.769,2.061),U,.105)
        if DETAIL>1:
            strip(0,.397,2.511,.447,.174,.027,ochre)
    repeats(8,"Y",toe)
    for y in (.92,1.241,1.523):
        tube(1.662,.124,(0,y,0),hole=1.481,sides=68,round=.019,stuff=mid)


def housing(s,j):
    # A recessed shin with the load bearing passing through its centre.
    with face(0,4.884,-2.591):
        slab(0,0,0,2.701,3.376,.643,graph,.369,.09)
        channel(-.38,-.013,2.522,3.026,.342,.144,mid,.031)
        slab(0,-.027,-.349,1.673,2.698,.461,mill,.294,.102)
        strip(0,0,-.585,.201,2.591,.053,ochre)
        hub((0,.297,-.599),F,.598,cast,9)
        for a in SIDES:
            pin((a*1.129,-1.959,-.207),(a*1.129,1.254,-.207),.151,piston)
            pin((a*1.129,-1.021,-.207),(a*1.129,1.269,-.207),.195,vent)
        windows(0,1.822,.041,5)
        if DETAIL>1:
            for a in SIDES:
                for i in range(5):
                    bolt((a*.711,-.829+.389*i,-.567),F,.047)
                conduit([(a*.84,-1.09,-.311),(a*.948,-1.623,-.197),
                         (a*.832,-2.194,.274),(a*.521,-2.296,1.012)],.113)
            tag(.247,-.842,-.599,"61")
    with face(0,7.931,-1.915,0,32):
        slab(0,0,0,2.422,2.179,.713,vent,.424,.071)
        slab(0,0,-.373,2.25,1.981,.216,team,.403,.068)
        grille(0,0,-.487,1.467,1.089,6)
    if DETAIL>=3:
        for s in SIDES:
            with face(2.584*s,4.071,0,-90*s):
                hatch_plate(0,0,0,1.695,1.416)
                grille(0,1.165,0,1.476,.574,4)


def rib_detail(i,w):
    for a in SIDES:
        x=(w/2-.243)*a
        pin((x,3.518,-.448),(x,6.742,-.466),.131,graph)
        pin((x,6.703,-.444),(x,8.463,-.006),.127,mid)
        pin((x,8.396,-.018),(x,9.989,1.169),.124,mid)
    with face(0,8.128,-.236,0,17):
        slab(0,0,0,w-.361,1.506,.234,vent,.187,.053)
        grille(0,0,-.131,w-.673,1.041,6)
    with face(0,9.95,1.02,0,44):
        slab(0,0,0,w-.336,2.373,.244,graph,.172,.044)
        slab(0,0,-.122,w-.554,2.219,.215,team if i==1 else cast,.168,.045)
        if DETAIL>1:
            hatch_plate(0,.311,-.239,1.134,.827)
            for a in SIDES:
                for b in SIDES:
                    bolt(((w/2-.469)*a,b*.863,-.236),F,.068)
    if w>3:
        hatch_plate(0,4.937,-.552,2.688,2.851,team if i==1 else mill)
        windows(0,6.611,-.562,5)
        if DETAIL>1:
            grille(0,4.259,-.631,1.982,.704,4)
            strip(0,5.596,-.634,1.533,.328,.058,dark)
            legend("RETURN",0,5.59,-.667,.154)
            for j in SIDES:
                tag(j*.884,3.035,-.447,"42")


def portico():
    for s in SIDES:
        x=4.179*s
        slab(x,3.741,-9.439,.753,4.912,.409,graph,.147,.067)
        slab(x,3.693,-9.636,.584,4.619,.146,mill,.113,.044)
        for i in range(3):
            slab(x,4.256+i*.527,-9.712,.137,.361,.061,led)
        pin((4.394*s,1.157,-9.433),(4.394*s,5.946,-9.433),.117,ochre)
        windows(s*5.809,5.761,-9.318,5)
        if DETAIL>1:
            hatch_plate(5.186*s,3.802,-9.361,1.537,1.512)
            tag(5.186*s,4.136,-9.425,"06")
            for j in SIDES:
                bolt((x,3.683+j*2.09,-9.703),F,.088)
    slab(0,6.93,-9.601,6.951,.937,.354,joint)
    legend("SITE OFFICE",0,6.938,-9.784,.461)
    # Mechanical punch clock under the left gate lamp.
    with face(4.173,2.865,-9.757):
        slab(0,0,0,.551,1.076,.243,ochre,.081,.032)
        tube(.211,.084,(0,.219,-.128),"Z",sides=60,stuff=graph)
        tube(.182,.092,(0,.219,-.14),"Z",sides=60,stuff=stencil)
        for i in range(12):
            with face(0,.219,-.19),move(turn(i*30,"Z")):
                strip(0,.148,0,.009,.029,.009,mid)
        for angle in (11,-124):
            with face(0,.219,-.199),move(turn(angle,"Z")):
                strip(0,.064,0,.018,.149,.011,joint)
        strip(0,-.189,-.129,.432,.192,.054,cast)
        strip(0,-.168,-.158,.366,.041,.012,joint)
        strip(0,-.239,-.158,.276,.136,.015,stencil)
        legend("IN",0,-.429,-.127,.079,joint)
    with face(0,0,11,180):
        windows(0,5.442,0,4)
        windows(-4.901,4.991,0,6)
        ladder(-6.76,.838,-.316,20)
        slab(5.06,3.881,-.019,2.238,.362,.38,vent)
        strip(5.06,3.857,-.221,1.631,.086,.051,led)
        for a in SIDES:
            pin((5.06+a*.949,1.064,-.041),(5.06+a*.949,3.989,-.041),.091,ochre)
            pin((5.06+a*.929,2.235,-.054),(5.06+a*.929,1.079,-1.968),.04,ochre)
            pin((5.06+a*.929,.121,-1.957),(5.06+a*.929,1.082,-1.957),.04,mid)
        if DETAIL>1:
            for i in range(2):
                hatch_plate(-5.415+1.911*i,2.933,0,1.893,2.602)
            for j in range(7):
                strip(5.06,1.255-j*1.25/7,-.246-j*.285,1.79,.021,.084,ochre)


def control():
    for s in SIDES:
        x=s*5.328
        low(x,11.302,1.213,3.312,1.211,8.051,graph,.863,.084)
        low(x,11.812,1.213,3.115,.657,7.761,team,.779,.077)
        vent_well((x,12.431,2.898),1.341)
        with face(x,12.156,-.711,0,90):
            grille(0,0,0,2.308,2.852,9)
        windows(2.46*s,12.11,-5.587,4)
        if DETAIL>1:
            for i in range(5):
                strip(3.558*s,13.54,-3.338+1.635*i,.522,.047,1.567,cast)
            if DETAIL>=3:
                for j in range(4):
                    low(s*2.12,13.771,-2.771+j*1.789,1.306,.108,1.736,team,.141,.031)
                    bolt((s*2.472,13.826,-2.261+j*1.789),U,.076)
            guard(s*6.64,12.01,-1.817,5.77,5)
            for i in range(3):
                with face(0,13.721,-.819+1.977*i,0,90):
                    hatch_plate(.644*s,0,0,1.152,1.876,vent)
    windows(0,11.841,-5.789,11)


def exchange():
    for s in SIDES:
        pin((s*3.487,6.131,-7.849),(s*3.487,6.131,10.66),.184,cast)
        for i in range(5):
            z=-6.44+3.614*i
            slab(3.516*s,5.921,z,3.211,.311,.751,graph)
            slab(3.516*s,5.764,z,2.819,.074,.406,led)
        for i in range(8):
            strip(3.364*s,1.258,-7.292+1.031*i,.112,.014,.716,ochre)
    for x,z in [(-5.821,-4.431),(5.892,-2.441),(5.916,6.421),(-5.673,3.606)]:
        low(x,2.543,z,2.128,.142,2.936,vent)
        for a in SIDES:
            for b in SIDES:
                slab(x+a*.86,1.921,z+b*1.402,.194,1.303,.24,ochre)
    slab(-1.26,3.971,1.15,6.737,2.496,.24,cast)
    slab(-1.26,3.971,1.002,6.148,2.202,.158,joint)
    legend("CLAIMS", -1.26,4.412,.918,.527)
    legend("TOOLS   ORE   PAY",-1.26,3.577,.918,.204,ochre)
    for j in range(6):
        slab(-3.935+1.066*j,1.863,-.851,1.024,.838,.121,graph)
    pin((-4.507,2.393,-.924),(1.996,2.393,-.924),.066,ochre)
    for i in range(3):
        x=-3.351+i*2.062
        with face(x,2.688,-.227,0,-12):
            slab(0,0,0,.887,.623,.187,vent)
            slab(0,0,-.093,.756,.494,.057,visor)
            for j in range(4):
                strip(-.108,.129-.082*j,-.123,.429-.06*j,.023,.012,led)
        slab(x,2.491,-.665,.701,.067,.277,graph)
    for y in (2.233,4.977):
        bank((-.65,y,6.35),U,1.807,14)
    for j in range(6):
        with face(-.65,0,6.35,j*60):
            slab(0,3.625,-1.558,.329,3.696,.373,cast)
            conduit([(0,1.831,-1.476),(0,2.176,-1.992),(0,5.38,-1.992),(0,5.729,-1.566)],.094,ochre)
    slab(6.351,3.75,10,2.8,5,1.1,mid)
    if DETAIL>1:
        with section("interior"):
            enclosed()



def cladding():
    # Windows over the apron and sloping access leaves between the primary ribs.
    with face(0,8.781,-8.699,0,26):
        for j in range(4):
            x=(j-1.5)*1.904
            slab(x,0,0,1.859,2.504,.379,vent,.17,.046)
            slab(x,0,-.194,1.774,2.375,.161,cast,.172,.043)
            windows(x,-.483,-.286,4,.383)
            hatch_plate(x,.477,-.285,1.463,.923)
    for s in SIDES:
        for j in SIDES:
            with face(s*8.143,8.869,1+j*6.924,-s*(45 if j<0 else 135),36):
                slab(0,0,0,4.262,4.264,1.23,graph,.521,.088)
                for i in SIDES:
                    slab(i*1.048,0,-.596,2.037,3.966,.332,vent,.236,.046)
                    slab(i*1.048,0,-.778,1.784,3.648,.184,team,.22,.034)
                    strip(i*1.048,.78,-.875,1.721,.121,.064,graph)
                    hatch_plate(i*1.048,-.154,-.884,1.324,1.069,mid)
                    for a in SIDES:
                        bolt((i*1.048+a*.616,-1.451,-.872),F,.063)
        with face(6.251*s,0,-8.952):
            hatch(0,2.566,-.113)
            for i in range(6):
                strip(0,1.172-i*.198,-.346-i*.339,1.581,.187,.356,mid)
        for j in SIDES:
            with face(8.36*s,3.452,1+j*6.31):
                pin((0,-1.336,0),(0,1.241,0),.359,vent)
                for y in (-1.11,.047,1.006):
                    tube(.396,.201,(0,y,0),sides=48,stuff=mid)
        for y in (1.613,1.973):
            pin((11.245*s,y,-5.242),(11.245*s,y,7.16),.167,vent)
    with face(0,9.061,10.61,180,31):
        for j in SIDES:
            slab(4.022*j,0,.041,3.624,2.457,.601,graph,.296)
            grille(4.022*j,0,-.269,3.013,1.91,8)
    with face(0,0,11,180):
        for x in (4.06,-3.516):
            pin((x,1.254,0),(x,6.277,0),.136,vent)
        for i in range(3):
            hatch_plate(0,2.117+1.324*i,0,1.686,1.241)
        windows(0,6.073,0,4)
    for i in range(3):
        z=-5.51+i*6.162
        low(0,.503,z,14.922,.32,5.916,vent)
        for s in SIDES:
            pin((s*.414,.351,z),(s*8.167,1.421,z),.182,mid)


def enclosed():
    # Deposit slots, scales, waiting rail and queue stanchions.
    for x in (-3.351,-1.289,.773):
        slab(x,1.956,-.923,1.183,.491,.244,vent)
        strip(x,1.954,-1.054,.996,.214,.047,joint)
        strip(x,1.822,-1.113,1.092,.067,.191,mid)
        for j in SIDES:
            bolt((x+j*.517,2.123,-1.051),F,.026)
        for i in range(7):
            strip(x-.266+i*.088,2.531,-.702,.068,.026,.138,mid)
        handles((x-.206,2.181,-.924),(x+.206,2.181,-.924),(0,0,-.123),.022)
    for s in SIDES:
        for i in range(9):
            z=-6.729+1.943*i
            with section("service"),face(7.731*s,3.757,z,90*s):
                slab(0,0,0,1.897,4.837,.171,graph,.138)
                slab(0,-.652,-.116,1.717,2.73,.168,cast,.169)
                if i%3:
                    windows(0,1.341,-.109,3)
                else:
                    grille(0,1.341,-.109,1.388,1,5)
                for j in SIDES:
                    pin((.887*j,-2.449,-.164),(.887*j,2.469,-.164),.073,vent,20)
                strip(0,-1.024,-.202,1.683,.146,.044,ochre)
        for z in (-6.131,-4.112,-2.091,2.831,4.792,6.966):
            pin((s*7.571,5.694,z),(s*1.96,6.219,z),.11,graph)
        for z in (-4.599,4.892):
            conduit([(s*7.446,5.341,z-2.514),(s*6.938,5.543,z-1.936),
                     (s*6.96,5.62,z+1.917),(s*7.501,5.447,z+2.51)],.061)
    for i in range(5):
        x=-6.236+2.073*i
        hatch_plate(x,3.727,1.674,1.941,3.622)
    with face(2.998,3.617,1.141):
        slab(0,0,0,1.784,2.598,.203,vent)
        legend("WORKS",0,.478,-.106,.227)
        grille(0,-.464,-.118,1.382,.844,6)
    for i in range(5):
        x=-5.419+i*1.512
        slab(x,3.69,8.543,1.458,4.504,.273,graph)
        grille(x,4.525,8.388,1.168,1.142,7)
    for i in range(4):
        x=5.373+i*.644
        slab(x,3.895,9.406,.612,4.27,.248,vent)
        for j in range(5):
            strip(x,2.649+.286*j,9.266,.547,.236,.078,mid)
            strip(x-.172,2.679+.286*j,9.214,.091,.053,.046,led)
    with face(-.65,0,6.35):
        def latch():
            slab(0,2.39,-1.749,.442,.728,.361,vent)
            hub((0,2.412,-1.981),F,.173,mid,5)
            slab(0,2.129,-1.932,.318,.058,.059,led)
            for y in (1.676,5.567):
                pin((0,y,-1.147),(0,y,-2.102),.121,cast)
        repeats(9,"Y",latch)
    for i in range(4):
        x=-4.396+i*1.811
        strip(x,3.754,8.992,1.439,3.256,.091,graph)
        strip(x,4.873,9.041,.932,.176,.076,led)
    if DETAIL>=3:
        with section("cabin"):
            details()


def details():
    # Punch cards, three different terminals and a mine section board.
    for x in (-3.351,-1.289,.773):
        for i in range(4):
            strip(x+.29,2.661+.071*i,-.36-.015*i,.043,.036,.044,led if i%3 else ochre)
        for j in SIDES:
            bolt((x+j*.301,2.507,-.629),U,.011)
    for i in range(3):
        with face(-2.32,2.482+i*.027,-.569,i*11):
            low(0,0,0,.509,.029,.614,joint if i==0 else stencil,.012,.003)
            for j in range(6):
                strip(.055,.015,-.219+.081*j,.262,.003,.012,mid)
    for s in SIDES:
        x=-1.26+2.93*s
        for j in range(4):
            strip(x,3.482+.289*j,.909,.078,.173,.043,led)
        for j in range(5):
            pin((s*4.187,5.931,-7.663+3.922*j),(s*.14,6.259,-7.663+3.922*j),.095,vent,20)
        for j in range(8):
            strip(s*2.623,1.254,-7.549+j*.87,1.125,.012,.044,mid)
        for j in range(4):
            with face(s*5.104,1.263,3.925+.975*j):
                strip(0,0,0,.068,.048,.883,ochre)
    with face(-.65,0,6.35):
        for j in (2.629,4.622):
            tube(1.482,.165,(0,j,0),hole=1.142,sides=84,round=.027,stuff=copper)
        for j in range(6):
            with face(0,0,0,60*j):
                slab(0,3.476,-1.742,.584,.892,.159,vent,.083,.022)
                slab(0,3.493,-1.844,.466,.754,.13,ochre,.086,.029)
                lamp(0,3.619,-1.947,.099)
                strip(0,3.312,-1.938,.282,.107,.072,joint)
                for i in SIDES:
                    bolt((i*.164,3.778,-1.911),F,.023)
        for y in (2.268,5.134):
            for j in range(8):
                with face(0,y,0,j*45):
                    slab(0,0,-1.822,.533,.393,.212,graph,.061)
                    strip(0,0,-1.937,.374,.147,.033,stripe)
