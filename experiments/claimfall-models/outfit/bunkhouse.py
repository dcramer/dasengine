"""Eight bunks inside a road lift. The curb and its lamps stay on the surface."""
from _pit import *
REST={"base":("",I),"lift":("base",T((0,.1,0)))}
for s,k in SIDES_NAMED:
    REST["fan"+k]=("lift",T((2.537*s,4.812,.328)))
    REST["lock"+k]=("base",T((4.853*s,0,.328)))
CLIPS=dict(idle=90,sink=75,rise=75)


def motion(name,t):
    down=t if name=="sink" else 1-t if name=="rise" else 0
    depth=5*ramp(down,.083,.952)
    q={"base":I,"lift":T((0,-depth,0))}
    for s,k in SIDES_NAMED:
        a=360*(t if name=="idle" else 2*down-down*down)
        q["fan"+k]=q["lift"] @ about(REST["fan"+k][1].translation,turn(s*a,"Y"))
        lock=ramp(down,0,.083)*(1-ramp(down,.952,1))
        q["lock"+k]=T((s*.124*lock,0,0))
    return q


def well(s,k):
    with face(2.537*s,0,.328):
        # Inscribe the impeller in a square pressing, retaining a through hole.
        def forging(mesh):
            rings=[]
            for rad,y,flat in ((1.26,4.65,False),(1.26,5,False),(1.525,5,True),(1.525,4.65,True)):
                ring=[]
                for i in range(96):
                    a=i*tau/96
                    x,z=cos(a),sin(a)
                    r=rad/max(abs(x),abs(z)) if flat else rad
                    ring.append(mesh.verts.new((r*x,y,r*z)))
                rings.append(ring)
            for u,v in zip(rings,rings[1:]+rings[:1]):
                for i in range(96):
                    mesh.faces.new((u[i-1],u[i],v[i],v[i-1]))
        obj=art._new(art._mesh(forging),team,None,"deck-ring")
        art._round(obj,.016,3,27)
        tube(.165,.349,(0,4.752,0),sides=48,stuff=vent)
        vent_well((0,4.997,0),1.396,11,"fan"+k,True)


def build():
    with section("feet"):
        for s,k in SIDES_NAMED:
            low(s*4.846,.013,0,.308,.026,7.997,mid,.085,.005)
            low(0,.013,s*3.887,9.449,.026,.226,mid,.052,.005)
            with bone("lock"+k):
                strip(s*4.723,.018,.328,.253,.034,.713,ochre)
    with bone("lift"):
        with section("gear"):
            low(0,.343,0,9.261,.656,7.374,vent,.788,.053)
            low(0,.837,.188,8.683,.488,6.254,cast,.613,.077)
            low(0,4.377,0,9.302,.551,7.383,graph,.791,.046)
            slab(0,2.55,2.784,7.87,3.619,.778,vent)
            slab(0,2.59,-.039,6.988,3.49,.36,graph)
            slab(0,2.74,-2,.256,3.362,2.531,mill)
            for s in SIDES:
                slab(s*3.399,2.602,-.141,.383,3.516,5.561,graph)
                for j in SIDES:
                    crown((3.867*s,0,2.219*j),[(.517,1.511,2.091,.261),(.988,1.45,1.973,.394),
                         (1.61,1.138,1.744,.231),(3.771,1.318,1.989,.321),
                         (4.617,1.524,2.307,.401)],cast,"Y",.064)
                with face(s*3.692,2.781,-2.981):
                    slab(0,0,0,1.212,3.597,.711,mill,.27,.062)
                    slab(0,0,-.344,.936,2.609,.299,team,.189,.042)
                pin((s*3.49,2.577,.135),(s*4.316,2.577,.135),1.33,graph,64)
            slab(0,1.238,-3.056,6.461,.583,.714,mid)
            slab(0,3.987,-3.118,6.784,.718,.679,vent)
            strip(0,3.762,-3.463,4.846,.157,.083,led)
        with section("towers"):
            for s,k in SIDES_NAMED:
                well(s,k)
                for z,d in ((-2.307,2.198),(2.642,1.541)):
                    low(s*2.537,4.775,z,3.051,.382,d,cast,.079)
                low(s*4.354,4.779,0,.549,.386,6.653,cast,.176)
            low(0,4.789,0,1.989,.366,6.833,mill)
            for j in SIDES:
                low(0,4.805,3.543*j,7.779,.39,.231,mid,.061)
        if DETAIL:
            dorm()
            service()
            if DETAIL>1:
                furniture()




def dorm():
    for s in SIDES:
        with section("cabin"),face(s*1.608,0,-2.094):
            # Two double stacks per window, with the nearer pair seen broadside.
            for row in range(2):
                z=.083+1.109*row
                for a in SIDES:
                    for b in SIDES:
                        x=1.204*a
                        pin((x,1.033,z+.422*b),(x,3.914,z+.422*b),.053,mid)
                        for y in (1.698,2.766):
                            tube(.079,.124,(x,y,z+.422*b),sides=28,stuff=ochre)
                for y in (1.698,2.766):
                    low(0,y,z,2.487,.149,.992,vent,.127,.034)
                    with face(0,y,z):
                        loft([(.059,1.158,.425),(.106,1.191,.464),(.19,1.172,.451),
                              (.218,1.129,.409)],stencil,6,48,.009)
                        with face(s*.876,.257,0,0,6):
                            loft([(-.067,.216,.338),(0,.272,.379),(.078,.226,.326),(.112,.057,.121)],stencil,3.1)
                        with face(-s*.338,0,0):
                            loft([(.021,.776,.49),(.219,.761,.499),(.298,.739,.426),(.321,.644,.351)],cushion,6)
                            low(-.419*s,.199,0,.131,.27,1.011,ochre,.036,.017)
                    pin((-1.207,y+.484,z+.417),(1.203,y+.484,z+.417),.028,mid)
                    if row==0:
                        pin((-.969,y-.017,z-.471),(.411,y-.017,z-.471),.041,ochre)
                        for a in SIDES:
                            bolt((a*1.122,y,z-.501),F,.027)
            for a in SIDES:
                pin((.767+a*.211,1.097,-.58),(.767+a*.211,3.194,-.58),.024,piston)
            for j in range(7):
                pin((.553,1.284+.309*j,-.58),(.979,1.284+.309*j,-.58),.023,mill)
            for y in (1.843,2.778,3.505):
                strip(0,y,1.847,2.19,.121,.08,led)
            slab(0,3.581,-.317,2.359,.189,.193,graph)
            strip(0,3.482,-.317,2.081,.067,.159,bright)
            with face(0,2.56,-1.157):
                channel(-.13,.064,3.038,2.344,.269,.132,mid,.028)
                channel(-.157,.009,2.847,2.137,.171,.061,joint,.011)
                for y in (-.334,.407):
                    pin((-1.427,y,-.144),(1.429,y,-.144),.034,vent)
                for x in (-.873,.873):
                    pin((x,-1.067,-.141),(x,1.067,-.141),.022,mill)
        with section("gate"):
            x=3.697*s
            slab(x,2.711,-3.495,.699,1.986,.153,graph,.188,.037)
            lamp(x,3.334,-3.598,.167)
            grille(x,2.351,-3.566,.571,.681,6)
            legend("08",x,2.947,-3.578,.193)
            for j in SIDES:
                pin((x+.382*j,1.597,-3.433),(x+.382*j,3.937,-3.433),.046,mid)
                bolt((x+.292*j,1.908,-3.478),F,.049)
            grille(s*2.316,1.159,-3.423,1.445,.498,4)
            strip(s*2.063,3.992,-3.477,1.544,.254,.087,stripe)
    with section("gate"):
        slab(0,3.967,-3.54,3.907,.342,.29,graph,.137)
        legend("NIGHT SHIFT",0,3.968,-3.689,.211)
        slab(0,1.19,-3.437,2.671,.511,.173,vent)
        strip(0,1.208,-3.534,2.137,.128,.077,ochre)
        for j in range(7):
            slab((j-3)*.952,.581,-3.579,.921,.322,.212,graph)
            strip((j-3)*.952,.618,-3.673,.673,.136,.027,mid)


def service():
    with section("gear"),face(0,0,3.223,180):
        hatch(0,2.34,0)
        for i in range(2):
            low(0,.817-.223*i,-.177-.146*i,1.573,.227,.279,vent)
        for s in SIDES:
            x=s*2.109
            slab(x,2.636,0,2.467,3.121,.159,mill,.233,.037)
            windows(x,3.532,-.116,5)
            hatch_plate(x,2.039,-.109,2.011,1.478)
            grille(x,2.21,-.166,1.212,.457,5)
            pin((x+.959*s,.551,-.196),(x+.959*s,4.328,-.196),.081,ochre)
            tag(x,2.753,-.162,"08")
    for s,k in SIDES_NAMED:
        with section("gear"),face(4.195*s,2.577,.135,-90*s):
            for r,d,h,m in [(1.389,.143,.101,vent),(1.239,.141,.164,cast),
                            (1.034,.162,.184,dark),(.743,.121,.209,mid)]:
                tube(r,d,(0,0,-h),"Z",sides=88,round=.034,stuff=m)
            bank((0,0,-.178),F,1.281,14)
            bank((0,0,-.232),F,.794,10,ochre)
            hub((0,0,-.264),F,.53,cast,8)
            for j in SIDES:
                x=j*2.146-.135
                slab(x,0,-.05,1.268,2.853,.321,vent,.228,.056)
                slab(x,0,-.208,1.121,2.691,.161,team,.214,.061)
                grille(x,.477,-.297,.889,1.003,6)
                hatch_plate(x,-.609,-.292,.765,.921)
        with section("service"):
            x=2.54*s
            for j in range(3):
                low(x,4.982,-1.584-j*.716,2.811,.036,.674,mill,.087,.009)
                strip(x,4.983,-1.651-j*.716,2.322,.017,.061,vent)
            for j in SIDES:
                strip(x+j*1.231,4.988,-2.317,.126,.024,1.944,ochre)
            for j in SIDES:
                for i in range(4):
                    with face(x+j*.801,4.989,-2.976+i*.447,j*32):
                        low(0,0,0,.366,.022,.071,graph,.023,.005)
            for i in range(4):
                low(x,4.978,2.047+i*.358,2.845,.044,.299,graph,.052,.008)
            for i in range(9):
                low(4.342*s,4.971,-2.852+i*.718,.441,.042,.698,vent,.047,.008)
                low(4.342*s,4.991,-2.852+i*.718,.287,.016,.445,ochre,.044,.004)
    with section("spine"):
        for i in range(7):
            z=(i-3)*.938
            low(0,4.972,z,1.868,.046,.916,vent,.073,.009)
            for j in SIDES:
                low(.951*j,4.981,z,.049,.038,.621,steel,.014,.004)
        strip(0,2.562,-3.331,.187,2.541,.231,graph)
        for y in (1.811,2.567,3.327):
            bolt((0,y,-3.447),F,.052)




def furniture():
    # The lift slides inside the fixed curb. Nothing on the roadway projects
    # above the fan rings, including the bolt heads and tool sockets.
    with section("spine"):
        for j in range(7):
            z=(j-3)*.938
            for s in SIDES:
                for i in range(6):
                    with face(.446*s,4.987,z-.326+i*.128,17*s):
                        low(0,0,0,.626,.023,.048,mid,.012,.004)
                for i in SIDES:
                    tube(.062,.017,(.803*s,4.989,z+.331*i),sides=24,hole=.039,stuff=joint)
                    tube(.035,.012,(.803*s,4.993,z+.331*i),sides=6,stuff=piston)
        for s in SIDES:
            for i in range(10):
                x=(i-4.5)*.728
                strip(x,4.691,3.634*s,.631,.154,.119,vent)
                bolt((x,4.701,3.693*s),(0,0,s),.037)
    for s,k in SIDES_NAMED:
        with section("service"),face(s*2.537,0,.328):
            with face(0,4.941,0):
                def tab():
                    # Flush hex recesses in the fixed fan shroud.
                    low(0,.016,1.409,.198,.073,.182,mill,.046,.011)
                    tube(.047,.014,(0,.052,1.411),sides=6,stuff=joint)
                repeats(16,"Y",tab)
                repeats(8,"Y",lambda:pin((0,-.046,.28),(0,-.046,1.206),.021,mid,16))
            for a in SIDES:
                for b in SIDES:
                    x,z=a*1.178,b*1.193
                    tube(.143,.046,(x,4.976,z),sides=48,hole=.087,stuff=vent)
                    tube(.076,.031,(x,4.977,z),sides=8,stuff=ochre)
                    pin((x-.067,4.992,z),(x+.067,4.992,z),.008,dark,16)
            with bone("fan"+k):
                tube(.117,.114,(0,4.883,0),sides=48,round=.014,stuff=ochre)
            for i in range(3):
                z=-1.899-i*.716
                for a in SIDES:
                    for b in SIDES:
                        tube(.054,.021,(a*1.095,4.988,z+b*.202),sides=24,stuff=graph)
                        tube(.039,.017,(a*1.095,4.991,z+b*.202),sides=6,stuff=steel)
                for n in range(3):
                    low(0,4.976,z+(n-1)*.133,1.893,.047,.088,vent,.019,.004)
        with section("gear"),face(4.195*s,2.577,.135,-90*s):
            for j in SIDES:
                for i in range(6):
                    bolt((2.145*j-.138,-.907+.107*i,-.354),F,.028)
                for i in SIDES:
                    x=2.146*j-.135+i*.51
                    pin((x,-1.639,-.267),(x,1.656,-.267),.065,mid)
                    for y in (-1.21,-.821,.871,1.21):
                        tube(.093,.144,(x,y,-.267),sides=36,stuff=ochre)
            for i in range(12):
                with move(turn(30*i+15,"Z")):
                    slab(0,.953,-.253,.272,.191,.107,vent,.041,.019)
                    bolt((0,.956,-.316),F,.05)
            for a in SIDES:
                conduit([(a*1.318,.362,.094),(a*1.486,.541,-.044),
                         (a*1.516,.703,-.048),(a*1.533,.914,.187)],.066)
        with section("cabin"),face(s*1.608,0,-2.094):
            for j in SIDES:
                pin((j*1.319,1.201,-.864),(j*1.319,3.68,-.864),.046,vent)
                pin((j*1.319,3.471,-1.119),(j*1.319,3.471,.949),.079,mid)
                for i in range(5):
                    bolt((j*1.453,1.829+.358*i,-1.29),F,.018)
            for i in range(2):
                y=1.698+1.068*i
                for a in SIDES:
                    for b in SIDES:
                        hub((1.19*a,y,.083+.432*b),(0,0,b),.073,cast,4)
                pin((-.991,y+.307,-.456),(.303,y+.307,-.456),.021,mid)
                for x in (-.984,.29):
                    pin((x,y,-.456),(x,y+.31,-.456),.021,steel)
                for j in range(5):
                    x=(j-2)*.285-.311*s
                    with face(x,y+.193,.083):
                        hose([(0,.071,-.46),(.009,.119,-.386),(.012,.131,-.227),
                              (-.009,.129,.242),(0,.084,.451)],.019,20,stuff=cushion)
                strip(-.733,y,-.404,.273,.128,.042,graph)
                legend(str(4+s+2*i),-.733,y,-.43,.073)
        with section("gate"):
            x=s*3.697
            for j in SIDES:
                handles((x+j*.413,2.336,-3.43),(x+j*.413,2.853,-3.43),(0,0,-.115),.026,mid)
                for i in range(3):
                    bolt((x+j*.287,2.781+.386*i,-3.566),F,.027)
            with face(0,0,3.492,180):
                x=2.109*s
                for i in range(4):
                    pin((x-.728,1.589+.084*i,.101),(x+.728,1.589+.084*i,.101),.019,mid)
                for j in SIDES:
                    for i in range(4):
                        bolt((x+.997*j,1.51+.678*i,.192),F,.037)
                conduit([(x+.894,3.111,.19),(x+.947,3.429,.026),(x+.941,3.869,.018),
                          (x+.812,4.17,.277)],.061)
        with section("feet"):
            for i in range(8):
                z=-2.511+i*.701
                with face(4.489*s,.439,z,-90*s):
                    slab(0,0,0,.663,.316,.263,vent,.059,.023)
                    bolt((0,0,-.132),F,.052)
            for i in range(6):
                x=s*(.462+i*.635)
                strip(x,.331,-3.659,.521,.219,.061,mid)
                bolt((x,.339,-3.688),F,.041)


make("bunkhouse",REST,CLIPS,motion,build)
