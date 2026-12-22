"""Airframe, pressings, passenger bay and tilting thrust pods."""
from _airframe import *
from _depot import sign
from _quarry import crown,rim,channel,octagon,cap,handles,repeats,stripe

roll=enamel("porcelain","d5d2c6",.44)
pane=enamel("laminate","718188",.05)
carbon=enamel("soot","373737",.65)
journal=enamel("journal","73797b",.46,1)
cast=enamel("undercoat","b9b9b2",.47)
machine=enamel("machined","858788",.35,1)
deck=enamel("walkway","434549",.55)
graph=enamel("graphite","505457",.53)
band=enamel('harness','373635',.8)
cushion=enamel("strap","423e34",.76)
visor=enamel("smoke","222c2f",.05)
beam=enamel("beam","ffd9a0",.1,0,3)
F=(0,0,-1)
B=(0,0,1)
U=(0,1,0)
D=(0,-1,0)


def case(at,w,h,d,mat,c=.04,r=.009):
    plate(octagon(w,h,min(c,w*.41,h*.41)),d,at,round=r,steps=3,stuff=mat)


def hull():
    with group("tub"):
        crown((0,0,0),[(-6.88,2.83,.41,.13,0,1.235),(-5.82,4.67,.54,.167,0,1.209),
                       (-4.45,5.86,.39,.132,0,1.004),(3.84,5.83,.39,.134,0,1.004),
                       (4.03,5.39,.28,.081,0,1.042)],roll,r=.059)
        case((0,1.193,-.241),5.49,.05,8.52,deck,r=.009)
        crown((0,0,0),[(-5.13,3.82,.38,.131,0,4.02),(-4.51,5.42,.571,.175,0,4.042),
              (-3.22,5.73,.702,.242,0,4.152),(3.82,5.65,.678,.217,0,4.096),
              (4.07,5.36,.33,.099,0,4.264)],roll,r=.075)
        for s in SIDES:
            # The central aisle is open end to end. The side skins close
            # against the roof and keel with real slots for the lights.
            with move(T((s*2.784,0,0))):
                crown((0,0,0),[(-4.62,.303,2.75,.122,0,2.52),(-3.86,.413,2.79,.13,0,2.53),
                      (3.54,.397,2.79,.12,0,2.53),(4.01,.289,2.73,.114,0,2.55)],graph,r=.045)
                for i,z in enumerate(ROWS):
                    crown((0,0,z),[(-1.064,.32,2.73,.11,0,2.55),(-.918,.5,2.947,.194,s*.038,2.587),
                          (.888,.49,2.91,.182,s*.043,2.578),(1.054,.34,2.721,.13,0,2.574)],roll,r=.058)
                for y in (1.39,3.69):
                    pin((s*.24,y,-4.484),(s*.24,y,3.922),.092,mid)
            case((2.25*s,2.621,3.962),1.162,3.062,.225,roll,.142,.035)
            case((1.818*s,2.678,3.915),.154,3.102,.231,dark)
            for z in (-4.546,-2.57,-.44,1.69,3.87):
                case((s*2.534,2.523,z),.129,2.824,.123,mid)
        undertray()
        rear_wall()
        for z in (-3.17,-.75,1.67,3.348):
            case((0,.823,z),4.152,.171,.196,graph,.063,.029)


def cab():
    with group("cockpit"):
        crown((0,0,0),[(-6.936,2.31,.341,.121,0,1.562),(-6.47,3.87,.914,.27,0,1.836),
              (-5.242,5.65,1.107,.33,0,1.913),(-4.787,5.837,1.175,.376,0,1.876)],cast,r=.092)
        crown((0,0,0),[(-6.902,.726,.326,.121,0,2.163),(-6.633,1.95,.693,.221,0,2.244),
              (-5.873,2.315,.735,.228,0,2.362),(-5.632,2.338,.188,.049,0,2.189)],graph,r=.036)
        crown((0,0,0),[(-6.531,1.136,.163,.062,0,3.715),(-5.572,2.228,.351,.146,0,4.183),
              (-4.08,3.1,.688,.242,0,4.122)],roll,r=.057)
        case((0,3.256,-4.846),4.67,1.877,.14,graph,.18,.033)
        # Recessed open windscreen between an armoured brow and cheek posts.
        for s in SIDES:
            crown((0,0,0),[(-6.642,.49,.541,.188,s*1.211,2.028),
                  (-5.482,1.43,1.581,.32,s*1.89,2.399),
                  (-4.77,1.729,2.843,.438,s*2.005,2.632)],roll,r=.09)
            hose([(s*.802,2.478,-6.701),(s*.871,2.941,-6.409),
                  (s*1.017,3.654,-5.879),(s*1.073,4.166,-5.404)],.097,32,stuff=cast)
            pin((s*1.12,2.337,-6.126),(s*1.253,4.14,-4.693),.129,graph)
        hose([(0,2.487,-6.757),(0,3.429,-6.61),(0,3.761,-6.417)],.051,24,stuff=mid)
        case((0,2.824,-5.224),.817,.161,.638,cushion,.061,.052)
        case((0,3.229,-4.977),.827,1.033,.171,graph,.122,.052)
        case((0,3.764,-5.024),.456,.316,.214,cushion,.085,.037)
        for s in SIDES:
            pin((s*.527,2.267,-5.238),(s*.527,2.92,-5.238),.066,mid)
            case((s*.527,2.934,-5.283),.174,.227,.694,dark)
        for s in SIDES:
            pin((s*.302,3.019,-5.079),(s*.141,3.676,-5.083),.036,ochre,16)
        window()
        dashboard()
        chin()
        case((0,1.538,-6.938),1.978,.228,.124,stripe,.062,.026)


def foil(s):
    # The forward sponsons sweep down to protect the underside of the cab.
    with group("foil"):
        def wing(rows,mat):
            crown((0,0,0),[(s*x,chord,thick,c,z,y) for x,chord,thick,c,z,y in rows],
                  mat,along="X",r=.065)
        wing([(2.69,3.818,1.521,.443,-3.929,2.711),(2.866,4.106,2.11,.543,-3.585,2.586),
              (3.97,3.672,1.859,.477,-3.766,2.479),(5.185,2.642,1.18,.372,-4.063,2.062),
              (5.94,1.998,.691,.216,-4.777,1.407)],cast)
        wing([(2.627,3.191,.583,.161,-3.854,3.43),(2.832,3.612,.735,.211,-3.833,3.42),
              (3.78,3.384,.711,.208,-3.923,3.252),(4.701,2.721,.697,.214,-4.127,2.774)],team)
        wing([(4.742,2.746,.982,.318,-4.143,2.414),(5.094,2.77,1.294,.396,-4.222,2.161),
              (5.961,2.08,.811,.255,-4.812,1.48),(6.204,1.368,.605,.195,-5.041,1.26)],team)
        wing([(5.974,2.171,.843,.279,-4.807,1.473),(6.21,1.867,.691,.214,-5.109,1.287),
              (6.31,1.617,.561,.189,-5.118,1.282)],graph)
        wing([(4.205,2.845,.232,.089,-3.915,1.641),(4.824,2.846,.329,.099,-4.067,1.473),(5.218,2.552,.389,.12,-4.048,1.399),
              (5.933,1.991,.308,.101,-4.797,1.177),(6.143,1.491,.29,.099,-5.06,1.081)],team)
        spar(s)
        hub((s*6.205,1.352,-5.949),F,.192,roll)
        tube(.116,.068,(s*6.205,1.352,-6.018),along="Z",sides=46,stuff=bright)


def tail():
    with group("boom"):
        for s in SIDES:
            crown((0,0,0),[(-2.86,.71,.36,.122,s*1.41,4.423),
                  (1.491,1.139,1.168,.338,s*1.597,4.439),(3.51,.972,.953,.273,s*1.496,4.642),
                  (6.834,.72,.652,.186,s*1.578,4.611)],roll,r=.074)
            with move(T((s*2.213,4.529,5.995)) @ turn(s*14,"Z")):
                crown((0,0,0),[(-1.179,.199,.527,.071,0,-.086),(-.404,.401,1.628,.149,0,-.118),
                      (.247,.417,2.123,.177,0,-.138),(1.834,.272,1.321,.107,0,.161),
                      (2.091,.183,.795,.073,0,.278)],cast,along="Y",r=.063)
                plate([(-.772,.247),(.73,.312),(.714,1.642),(-.263,1.517)],
                      .107,(s*.169,0,0),along="X",round=.039,stuff=team)
        dorsal()
        brow()
        crown((0,4.594,6.326),[(-.581,3.826,.346,.102),(-.325,4.544,.558,.132),
              (.412,4.51,.413,.124),(.674,4.257,.223,.074)],graph,r=.054)


def engine(s,k):
    with group("mount"):
        hanger(s)
        pin((s*2.54,2.94,HUB.z),(s*4.247,2.94,HUB.z),.459,mid,56)
        for x in (3.12,3.469,3.696):
            tube(.625,.144,(x*s,2.94,HUB.z),along="X",sides=64,round=.023,stuff=cast)
    with bone("fan."+k),move(REST["fan."+k][1] @ turn(90,"X")),group("rotor"):
        with axis((0,0,0),B):
            path=[(1.08,-1.812),(1.172,-1.732),(1.215,-1.276),(1.112,-.699),
                  (1.083,.151),(1.143,.85),(.967,1.525),(.828,1.804),
                  (.721,1.804),(.734,.694),(.718,-1.457),(.855,-1.792)]
            lathe(path+[path[0]],sides=96,round=.044,steps=4,stuff=roll)
            for z,r,thick,mat in [(-1.788,1.147,.252,cast),(-1.491,1.241,.145,graph),
                                  (-.65,1.162,.134,mid),(.69,1.243,.328,cast),
                                  (1.307,1.081,.182,carbon),(1.793,.925,.314,machine)]:
                tube(r,thick,(0,z,0),sides=84,hole=r-.164,round=.036,stuff=mat)
            tube(.763,.22,(0,-.813,0),sides=72,stuff=joint)
            tube(.802,.29,(0,1.242,0),sides=64,stuff=joint)
            tube(.664,.077,(0,1.386,0),sides=64,hole=.49,stuff=led)
            def vane():
                plate([(-.084,.209),(.048,.183),(.291,.711),(.139,.773)],
                      .064,(0,-1.318,0),along="Y",turn=(0,0,22),round=.016,stuff=machine)
            repeats(17,"Y",vane)
            hub((0,-1.386,0),D,.295,graph,6)
            gearbox()
        for j in SIDES:
            shell((0,0,-1.4),(0,0,1.141),[(0,1.283,1.267,-36,36),(.21,1.326,1.338,-52,52),
                  (.817,1.32,1.311,-52,52),(1,1.202,1.237,-38,38)],front=(0,j,0),
                  thick=.14,square=2.45,across=46,along=14,lip=.031,round=.035,stuff=team)
        crown((s*1.22,0,0),[(-1.681,.192,.894,.076),(-1.154,.358,1.671,.133),
              (.819,.326,1.921,.127),(1.322,.19,1.307,.081)],team,r=.045)
        hub((s*1.389,0,0),(s,0,0),.591,journal,8)
        nacelle(s)
        locks(s)


def bogies(s,k):
    for suffix in ("f","a"):
        key=k+suffix
        a,b=centre("strut."+key),centre("shoe."+key)
        with group("ram"):
            with bone("strut."+key):
                pin(a,b,.128,machine)
                pin(a,a.lerp(b,.621),.193,ochre)
                for u in (.19,.53,.612):
                    tube(.201,.039,a.lerp(b,u),sides=56,round=.007,stuff=mid)
                hub(a+V((s*.125,0,0)),(s,0,0),.18,cast)
            with bone("shoe."+key):
                ankle(b,s)
                crown(b,[(-.175,.656,.92,.102),(-.08,.716,.953,.112),(.056,.571,.817,.071),
                         (.1,.394,.511,.092)],dark,along="Y",r=.027)
                hub(b+V((.235*s,0,0)),(s,0,0),.151,cast)


def door():
    with bone("ramp"),move(T(PIVOT) @ turn(-90,"X")),group("ramp"):
        crown((0,0,0),[(0,3.201,.152,.045,0,-.071),(.182,3.322,.193,.052,0,-.092),
              (2.578,3.332,.191,.055,0,-.091),(LENGTH,3.26,.042,.012,0,-.021)],roll,r=.014)
        threshold()
        case((0,.006,1.314),2.88,.025,2.562,deck)
        # The reader approaches from the tail. The sign normal is up.
        case((0,.034,2.197),2.565,.028,.363,ochre)
        with move(T((0,.049,2.197)) @ turn(-90,"X")):
            sign("MIND THE GAP",(0,0,0),.177,joint)
        for s in SIDES:
            case((s*1.535,.034,1.324),.153,.094,2.56,ochre,.026,.016)
            tube(.114,1.047,(.906*s,0,0),along="X",sides=52,stuff=mid)


def projector():
    with group("lens"):
        for y,r in ((.968,.524),(.869,.427),(.804,.299)):
            tube(r,.151,(0,y,-4.89),sides=64,round=.022,stuff=cast)
        tube(.227,.067,(0,.724,-4.89),sides=64,stuff=bright)
        optic()
    with group("lightshaft"):
        tube(.046,.192,(0,.916,-4.89),sides=32,round=0,stuff=beam)
        for i in range(6):
            a=i*pi/3
            # Fine rays converge near the patient.
            pin((.196*cos(a),1.025,-4.89+.196*sin(a)),
                (.061*cos(a+.51),.818,-4.89+.061*sin(a+.51)),.009,led,14)
    with group("focus"),bone("projector"):
        for y,r in ((.927,.332),(.957,.184),(.961,.14)):
            tube(r,.012,(0,y,-4.89),hole=r-.012,sides=64,stuff=beam)


def row(s,k):
    for i,z in enumerate(ROWS):
        with move(T((s*1.853,DECK,z)) @ turn(90*s,"Y")),group("seats"):
            crown((0,0,.287),[(.018,.696,.618,.126),(.267,.581,.51,.126),
                  (.479,.746,.642,.131)],graph,along="Y",r=.03)
            crown((0,.486,0),[(-.227,.737,.091,.036),(-.151,.826,.179,.079),
                  (.497,.907,.202,.084),(.629,.787,.137,.048)],cushion,r=.039)
            crown((0,1.049,.665),[(-.038,.788,1.163,.158),(.028,.916,1.292,.174),
                  (.102,.817,1.196,.142)],graph,r=.027)
            case((0,1.007,.614),.743,.817,.084,cushion,.121,.021)
            case((0,1.534,.617),.473,.269,.087,band,.07,.024)
            for j in SIDES:
                # Webbing retracts flat to the wall until the rider belts in.
                case((j*.226,1.078,.562),.078,.872,.015,band,.018,.005)
                case((j*.226,.843,.552),.117,.092,.024,mid,.013,.006)
                pin((j*.271,.846,.534),(j*.183,.846,.534),.012,ochre,16)
                pin((j*.355,.393,.071),(j*.355,.393,.566),.043,mid,20)
                pin((j*.414,.397,.427),(j*.414,1.422,.621),.041,roll,20)
                cap((j*.418,.405,.443),(j,0,0),.068)
                hose([(j*.353,.71,.593),(j*.366,.957,.597),
                      (j*.373,1.25,.601),(j*.314,1.401,.598)],.014,12,stuff=ochre)
                seam([(j*.198,.146,.006),(j*.198,.303,.028)],.012,(j,0,-1))
                belt(j)
            with move(T((0,1.532,.571)) @ turn(180,"Y")):
                sign(str(i+1+(4 if s>0 else 0)),(0,0,0),.111,stencil)


def inside():
    with group("interior"):
        for s in SIDES:
            # A continuous grab rail and insulated overhead cable trays.
            pin((s*1.396,3.532,-4.52),(s*1.396,3.532,3.895),.039,steel,28)
            for z in (-4.409,-2.431,-.262,1.881,3.777):
                pin((s*1.396,3.532,z),(s*1.396,3.877,z),.041,mid,28)
                pin((s*1.398,3.765,z),(s*2.633,3.508,z),.048,roll,22)
            case((s*.887,3.768,-.309),.379,.149,8.43,graph,.065,.015)
            pin((s*.617,3.732,-4.55),(s*.617,3.732,3.892),.021,ochre,20)
            for z in ROWS:
                case((s*.89,3.685,z),.303,.072,1.102,mid)
                case((s*.89,3.643,z),.19,.036,.997,led)
                for j in SIDES:
                    case((s*.89,3.638,z+j*.31),.229,.026,.027,graph)
                for y in (2.128,2.815):
                    pin((s*2.473,y,z-.98),(s*2.66,y,z-.98),.041,mid)
                handles((s*2.473,2.172,z-.98),(s*2.473,2.71,z-.98),(-s*.096,0,0),.031)
                pin((s*2.473,2.002,z-.98),(s*2.473,2.922,z-.98),.056,graph)
            case((s*1.079,1.226,-.25),.084,.018,8.202,ochre)
        for z in (-4.44,-2.414,-.265,1.887,3.834):
            case((0,1.221,z),4.59,.023,.055,mid)
        case((0,2.526,-4.73),2.585,2.735,.154,mid,.204,.035)
        locker()
        for s in SIDES:
            case((s*.598,2.406,-4.607),1.178,2.37,.129,roll,.158,.029)
            case((s*.631,2.86,-4.548),.784,.474,.051,visor,.127,.025)
        with move(T((0,3.691,-4.423))):
            sign("18",(0,0,0),.213,stencil)


def gearbox():
    # Recessed compressor with stators ahead of the turbine and a
    # segmented refractory liner at the exhaust.
    pin((0,-1.44,0),(0,-.67,0),.204,mid,48)
    lathe([(0,-1.68),(.069,-1.673),(.151,-1.542),(.165,-1.416),(0,-1.41)],
          sides=56,round=.014,stuff=machine)
    for z,r,t,m in ((-1.935,1.107,.061,mid),(-1.889,.976,.081,machine),
                    (-1.842,.929,.107,dark),(-1.035,1.221,.071,mid),
                    (.212,1.124,.103,graph),(1.007,1.126,.129,roll),
                    (1.57,.994,.119,mid),(1.946,.899,.068,graph)):
        tube(r,t,(0,z,0),hole=r-.073,sides=86,round=.012,stuff=m)
    def stator():
        plate([(-.043,.221),(.063,.221),(.024,.906),(-.062,.876)],
              .066,(0,-1.528,0),along="Y",round=.012,stuff=roll)
        bolt((0,-1.955,1.055),D,.027)
        plate([(-.201,.835),(.2,.835),(.173,1.012),(-.177,1.012)],
              .376,(0,1.691,0),along="Y",round=.035,steps=3,stuff=carbon)
        bolt((0,1.733,1.012),B,.029)
    repeats(12,"Y",stator)
    tube(.697,.422,(0,1.539,0),hole=.586,sides=80,stuff=graph,round=.02)
    tube(.598,.072,(0,1.738,0),hole=.524,sides=80,stuff=led,round=.019)
    hub((0,1.424,0),U,.285,mid,6)


def nacelle(s):
    with axis((s*1.403,0,0),(s,0,0)):
        for r,w in ((.732,.105),(.681,.079),(.52,.068)):
            tube(r,w,(0,-.026,0),sides=72,hole=r-.04,round=.013,stuff=mid)
        def strap():
            case((0,0,.719),.082,.104,.203,roll)
            bolt((0,.049,.716),U,.021)
        repeats(6,"Y",strap)
    for j in SIDES:
        for z in (-.971,.462):
            shell((0,0,z-.046),(0,0,z+.046),[(0,1.334,1.34,-50,50),
                  (1,1.34,1.348,-51,51)],front=(0,j,0),square=2.45,
                  across=28,along=5,lip=.012,thick=.054,round=.011,stuff=graph)
        for z in (-.979,.469):
            case((s*1.144,j*.764,z),.343,.263,.127,graph,.065,.025)
            bolt((s*1.315,j*.764,z),(s,0,0),.037)
        hose([(s*.928,j*.889,-1.487),(s*1.094,j*.915,-1.133),
              (s*1.144,j*.913,-.442),(s*1.147,j*.912,.293),
              (s*1.009,j*.785,1.131),(s*.754,j*.716,1.255)],.045,18,stuff=joint)
    service_lid((s*1.386,0,-1.063),(s,0,0),.34,.668,roll,eye=True)


def dashboard():
    with move(T((0,2.724,-6.15)) @ turn(-16,"X") @ turn(180,"Y")):
        case((0,0,0),1.634,.376,.374,graph,.097,.051)
        case((0,.099,-.181),1.458,.34,.075,mid,.068,.018)
        for x in (-.46,0,.46):
            case((x,.102,-.226),.415,.241,.031,visor,.035,.009)
            for i in range(3):
                pin((x-.141,.041+i*.057,-.242),(x-.029+.081*i,.041+i*.057,-.242),
                    .007,led,12)
    for s in SIDES:
        # Parallel posts flank the windscreen. A dark seal runs back
        # from the brow and the lip projects beyond the open glass line.
        hose([(s*.777,2.497,-6.706),(s*.771,2.96,-6.57),(s*.581,3.641,-6.501),
              (s*.524,3.756,-6.482)],.065,24,stuff=graph)
        hose([(s*.832,2.391,-6.587),(s*1.191,2.893,-5.899),
              (s*1.126,3.601,-5.701),(s*1.017,4.086,-5.485)],.063,22,stuff=mid)
        with move(T((s*.531,3.114,-5.494))):
            pin((0,-.167,0),(0,.131,-.118),.031,mid)
            pin((-.088,.149,-.116),(.088,.149,-.116),.047,joint)
        for j in range(4):
            bolt((s*(.273+.107*j),2.58,-6.621),(s*.13,.4,-1),.021)
        with move(T((s*1.424,1.952,-6.557)) @ turn(-s*14,"Y")):
            case((0,0,0),.569,.41,.443,roll,.094,.032)
            for j in SIDES:
                tube(.118,.097,(j*.114,0,-.222),along="Z",sides=44,stuff=mid)
                ball((.166,.166,.05),(j*.114,0,-.271),sides=32,stuff=bright)
        pin((s*.728,1.913,-6.369),(s*.733,1.892,-6.979),.051,mid,24)
        tube(.073,.199,(s*.73,1.892,-6.819),along="Z",sides=24,stuff=steel)
    with move(T((0,3.968,-5.977)) @ turn(-25,"X")):
        case((0,.121,0),1.219,.142,.992,team,.061,.034)
        for i in range(5):
            pin((-.352,.19,-.351+i*.142),(.352,.19,-.351+i*.142),.042,graph,20)
    tube(.101,1.487,(0,2.673,-6.769),along="X",sides=48,stuff=mid)
    case((0,2.261,-6.83),.518,.482,.21,roll,.13,.034)
    hub((0,2.247,-6.922),F,.189,graph,6)


def dorsal():
    # Auxiliary compressors feed the rotating engines through the wing box.
    crown((0,0,0),[(-5.482,.969,.378,.152,0,4.203),(-3.907,2.586,.953,.431,0,4.321),
          (-1.177,2.128,.963,.367,0,4.453),(2.632,1.745,.831,.339,0,4.377),
          (3.855,1.139,.222,.106,0,4.375)],cast,r=.089)
    for s in SIDES:
        with move(T((s*1.856,4.34,-1.332)) @ turn(-4,"X")):
            for z,r,l,mat,hole in ((-.475,.696,1.171,cast,.486),(-.897,.751,.317,roll,.56),
                                    (-1.191,.645,.292,mid,.51),(-1.343,.626,.097,roll,.57),
                                    (-.112,.672,.853,graph,0),(.751,.691,1.126,roll,0),
                                    (1.44,.651,.609,graph,0),(1.917,.528,.433,mid,0)):
                tube(r,l,(0,0,z),along="Z",sides=64,round=.038,stuff=mat,hole=hole)
            def fin():
                plate([(-.037,.119),(.066,.093),(.162,.56),(.081,.57)],
                      .158,(0,0,-.853),round=.009,stuff=machine)
            repeats(11,"Z",fin)
            pin((0,0,-.45),(0,0,-.994),.184,mid)
            hub((0,0,-1.006),F,.211,ochre)
            for i in range(5):
                tube(.712,.036,(0,0,.012+.106*i),along="Z",sides=62,hole=.63,stuff=mid)
        with move(T((s*1.577,4.666,5.068))):
            for z in (-.866,.626):
                channel(z,z+.211,.86,.762,.194,.074,mid,.021)
            case((0,.291,0),.512,.144,1.313,team)
            for j in SIDES:
                pin((j*.273,.226,-.66),(j*.273,.226,.623),.035,mid)
        tube(.11,1.34,(s*2.025,5.076,6.61),sides=40,stuff=mid)
    for i in range(8):
        with move(T((0,4.868,-2.693+i*.274)) @ turn(-13,"X")):
            case((0,0,0),1.197,.127,.302,graph,.057,.03)
    service_lid((0,4.897,1.279),U,.887,.933,roll,eye=True)
    for s in SIDES:
        bolt((s*.372,4.895,1.654),U,.045)


def undertray():
    # Offset keel rails and the medical projector make the lower view
    # different from the flat top of a freight container.
    for s in SIDES:
        crown((s*1.459,.818,0),[(-4.713,.298,.22,.085),(-3.858,.683,.464,.12),
              (2.715,.601,.385,.12),(3.918,.221,.147,.054)],roll,r=.043)
        for z in (-2.696,1.967):
            tube(.161,.129,(s*1.476,.589,z),sides=40,round=.021,stuff=graph)
            tube(.112,.055,(s*1.476,.518,z),sides=40,round=.019,stuff=bright)
        for i in range(5):
            z=1.591*i-3.461
            case((s*1.474,.611,z),.728,.171,.147,mid)
            bolt((s*1.473,.527,z),D,.039)
        pin((s*.938,.775,-4.452),(s*.938,.775,3.637),.053,mid,32)
    for i in range(3):
        z=-3.021+2.311*i
        case((0,.715,z),1.694,.247,2.15,cast,.117,.038)
        service_lid((0,.59,z),D,1.112,1.682,graph)
    tube(.782,.27,(0,1.086,-4.919),sides=68,hole=.471,round=.035,stuff=mid)


def spar(s):
    # Broad bolted wing saddles over a shadow gap at the leading edge.
    crown((0,0,0),[(s*2.249,2.413,.583,.212,-3.675,3.571),
          (s*2.78,3.011,.74,.246,-3.714,3.535),
          (s*3.331,2.88,.559,.161,-3.846,3.498)],roll,along="X",r=.055)
    with move(T((s*3.713,3.614,-4.158)) @ turn(-s*20,"Z")):
        case((0,-.049,0),1.03,.175,1.73,graph,.067,.038)
        service_lid((0,.042,0),U,.916,1.614,roll,eye=True)
        for j in SIDES:
            for z in (-.67,.67):
                bolt((.403*j,.057,z),U,.036)
        handles((-.327,.056,.512),(.327,.056,.512),(0,.091,0),.031)
        # Slotted cover on the fresh air scoop.
        case((0,.042,-.304),.688,.048,.521,joint)
        for j in range(5):
            plate(octagon(.617,.041,.015),.114,(0,.081,-.509+.105*j),
                  turn=(19,0,0),round=.013,stuff=roll)
    for z in (-5.211,-3.547):
        hose([(s*4.37,3.17,z),(s*4.888,2.971,z-.03),(s*5.37,2.611,z-.165),
              (s*5.813,2.093,z-.414)],.04,18,stuff=graph)
    with move(T((s*5.408,2.5,-4.625)) @ turn(-s*38,"Z") @ turn(s*17,"Y")):
        case((0,-.13,0),.548,.22,1.38,graph,.087,.034)
        case((0,-.012,0),.49,.056,1.31,team)
        pin((0,0,-.663),(0,0,-.291),.087,mid)
        tube(.126,.118,(0,.032,-.843),sides=40,stuff=graph)
        ball((.183,.145,.183),(0,.09,-.843),stuff=bright)
        for j in SIDES:
            for loc in (-.551,.578):
                bolt((j*.172,.015,loc),U,.034)
        with move(T((0,.02,.126)) @ turn(-90,"X")):
            sign("18",(0,0,0),.18,stencil)
    for i in range(3):
        q=V((s*(2.313+.38*i),2.398,-5.537))
        with move(T(q) @ turn(-s*14,"Y")):
            crown((0,0,0),[(-.213,.228,.552,.086),(-.121,.363,.713,.143),
                  (.562,.469,.769,.192)],graph,r=.035)
            for j in range(4):
                pin((-.108,-.148+.093*j,-.222),(.108,-.148+.093*j,-.222),.025,mid,16)
    for z in (-4.772,-3.251):
        pin((s*2.711,1.64,z),(s*5.666,1.118,z-.578),.104,graph)
        pin((s*5.612,1.128,z-.56),(s*5.612,1.601,z-.56),.138,cast,36)
        for x in (3.658,4.893):
            t=(x-2.711)/2.955
            with move(T((s*x,1.64-.522*t,z-.578*t)) @ turn(-s*10,"Z")):
                tube(.141,.182,along="X",sides=40,hole=.097,round=.014,stuff=mid)
                case((0,.142,0),.148,.413,.224,roll)
                bolt((0,-.139,0),D,.03)
    with move(T((s*4.225,1.621,-4.103)) @ turn(-s*15,"Z")):
        service_lid((0,0,0),D,1.103,1.645,mid)


def hanger(s):
    # The pivot axis continues into the pressure bulkhead.
    with move(T((s*3.22,2.94,HUB.z))):
        crown((0,0,0),[(-.278,1.698,1.533,.433),(.082,1.553,1.513,.417),
              (.174,1.213,1.283,.356)],cast,along="X",r=.056)
        for j in SIDES:
            pin((s*.277,-.417,j*.27),(s*.277,.477,j*.27),.136,graph,32)
            bolt((s*.169,.479,j*.504),(s,0,0),.052)
        for i in range(4):
            x=s*(.23+i*.066)
            tube(.658,.034,(x,0,0),along="X",sides=54,hole=.53,round=.012,stuff=mid)
        for j in SIDES:
            hose([(-s*.291,.681,j*.442),(s*.039,.797,j*.364),(s*.317,.756,j*.309),
                  (s*.516,.512,j*.183)],.059,20,stuff=joint)
            pin((s*.413,.641,j*.235),(s*.526,.508,j*.182),.089,ochre,8)


def chin():
    for s in SIDES:
        with move(T((s*.367,3.156,-6.097)) @ turn(24,"X")):
            tube(.101,.054,along="Z",sides=44,stuff=mid)
            tube(.081,.062,along="Z",sides=40,stuff=visor)
            pin((0,-.051,-.041),(.037,.041,-.041),.009,stencil,16)
        pin((s*.367,3.156,-6.079),(s*.367,2.906,-6.238),.038,graph,22)
        handles((s*.752,1.985,-6.666),(s*1.078,1.985,-6.637),(0,-.072,-.139),.027)
        for y in (1.815,2.093):
            bolt((s*1.562,y,-6.732),F,.031)
    for x in (-.765,-.322,.322,.765):
        bolt((x,1.609,-6.995),F,.025)
    # Narrow paired sight ribs above the pilot.
    for s in SIDES:
        pin((s*.106,3.697,-6.468),(s*.106,2.704,-6.734),.024,graph,16)
        for j in range(3):
            case((s*.751,3.109+j*.146,-6.539+.047*j),.137,.05,.152,roll)


def optic():
    for i in range(12):
        a=i*tau/12
        x,z=cos(a),sin(a)
        pin((.464*x,.979,-4.89+.464*z),(.324*x,.824,-4.89+.324*z),.046,mid,16)
        bolt((.627*x,.945,-4.919+.627*z),D,.041)
    for r,y in ((.404,.781),(.267,.72),(.609,.941)):
        tube(r,.066,(0,y,-4.89),hole=r-.043,sides=68,round=.012,stuff=ochre)



def threshold():
    # Crash rails take the load of a ramp-first landing. Keep the
    # walking face flat, with drain strips outside the queue markings.
    case((0,-.189,1.35),2.473,.079,2.124,graph,.024,.016)
    case((0,-.23,1.324),2.391,.088,2.133,roll,.033,.021)
    for s in SIDES:
        case((s*1.509,-.176,1.353),.231,.084,2.291,ochre)
        case((s*1.316,-.212,1.261),.163,.155,2.061,mid,.047,.021)
        for z in (.502,1.12,2.066):
            case((s*1.315,-.28,z),.208,.057,.152,cast,.018,.011)
            bolt((s*1.316,-.31,z),D,.033)
        for z in (.25,1.499,2.453):
            bolt((s*1.538,.081,z),U,.026)
        pin((s*.996,-.254,.512),(s*.996,-.254,2.249),.036,graph,20)
        for j in range(5):
            case((s*1.33,.022,.349+j*.323),.124,.018,.161,mid)
        for j in range(3):
            bolt((s*(1.176-j*.321),-.276,2.262),D,.028)
        tube(.137,.262,(s*1.534,0,0),along="X",sides=52,round=.014,stuff=roll)
        hub((s*1.638,0,0),(s,0,0),.121,machine)
    case((0,-.281,2.013),1.591,.027,.214,stripe)
    with move(T((0,-.275,1.349)) @ turn(90,"X")):
        sign("18",(0,0,0),.458,graph)
    for i in range(6):
        case((0,.021,.277+i*.293),2.331,.012,.034,graph,.004,.003)
    for x in (-.575,.575):
        handles((x-.23,-.253,.591),(x+.23,-.253,.591),(0,-.157,0),.037)


def rear_wall():
    case((0,.792,3.848),3.352,.202,.316,ochre,.053,.018)
    for s in SIDES:
        # Hinges sit on a through-pin. The knuckles on the gate are
        # interleaved with these two fixed castings.
        pin((s*.03,DECK,GATE),(s*1.937,DECK,GATE),.071,machine)
        case((s*1.884,1.312,4.082),.397,.522,.52,cast,.116,.039)
        tube(.172,.34,(s*1.878,DECK,GATE),along="X",sides=48,round=.021,stuff=mid)
        hub((s*2.073,DECK,GATE),(s,0,0),.142,ochre)
        with move(T((s*2.222,2.717,4.071))):
            case((0,0,0),.862,2.239,.108,graph,.133,.026)
            case((0,.102,.059),.747,1.923,.093,roll,.084,.019)
            service_lid((0,.287,.102),B,.545,.817,cast,eye=True)
            for j in range(4):
                pin((-.2,-.587+.073*j,.107),(.2,-.587+.073*j,.107),.026,mid,20)
            pin((-.21,.894,.092),(.21,.894,.092),.066,mid,32)
            pin((-.147,.894,.137),(.147,.894,.137),.044,bright,28)
            handles((s*.265,.011,.085),(s*.265,.736,.085),(0,0,.103),.031)
            for j in SIDES:
                bolt((j*.302,-.762,.106),B,.031)
        # Access panels between the wing saddle and swivel mount.
        with move(T((s*3.052,2.49,-.91))):
            case((0,0,0),.192,1.897,1.755,graph,.086,.027)
            case((s*.081,0,0),.128,1.784,1.638,roll,.058,.023)
            service_lid((s*.145,.18,-.102),(s,0,0),1.045,.957,roll,eye=True)
            for j in range(4):
                pin((s*.148,-.655+j*.084,-.575),(s*.148,-.655+j*.084,.536),.025,mid,24)


def belt(j):
    # Paired keepers, buckle tang and the transverse webbing stitching.
    x=j*.226
    for y in (.781,.899,1.302):
        case((x,y,.549),.094,.018,.018,joint,.005,.004)
    for k in SIDES:
        pin((x+k*.047,.808,.537),(x+k*.047,.88,.537),.009,machine,14)
        for y in (.738,.951,1.262):
            pin((x+k*.031,y,.554),(x+k*.031,y+.019,.554),.002,ochre,8)
    case((x,.812,.535),.041,.043,.012,graph,.006,.002)
    case((x,.839,.522),.022,.036,.016,steel,.004,.002)
    for z in (.312,.478):
        bolt((j*.324,.087,z),(j,0,0),.022)
    hose([(j*.329,.167,.425),(j*.376,.272,.476),
          (j*.446,.341,.478),(j*.414,.591,.468)],.021,14,stuff=joint)


def ankle(b,s):
    with move(T(b)):
        for j in SIDES:
            case((j*.179,.045,0),.101,.252,.389,graph,.041,.016)
            pin((j*.186,.107,.159),(j*.148,.167,.007),.045,mid,20)
        pin((s*.138,0,0),(s*.26,0,0),.104,machine)
        for z in (-.324,.324):
            for x in (-.208,.208):
                bolt((x,.055,z),U,.026)
        case((0,-.135,0),.721,.08,.839,joint,.033,.013)


def locks(s):
    # Over-centre fasteners for each half of the swivel cowling.
    for j in SIDES:
        for z in (-.642,.114):
            with move(T((s*.624,j*1.243,z)) @ turn(-j*s*21,"Z")):
                case((0,0,0),.239,.133,.302,mid,.041,.026)
                case((0,j*.053,0),.181,.058,.257,cast,.016,.01)
                pin((-.086,j*.084,-.077),(.086,j*.084,-.077),.029,machine,24)
                case((0,j*.089,.017),.084,.039,.175,ochre,.018,.008)
                bolt((0,j*.108,.069),(0,j,0),.017)
        with move(T((0,j*1.314,-.172))):
            case((0,0,0),.634,.114,.94,graph,.044,.026)
            case((0,j*.038,0),.586,.069,.888,team,.029,.014)
            for x in (-.23,.23):
                for z in (-.36,.36):
                    bolt((x,j*.072,z),(0,j,0),.028)
            for i in range(4):
                pin((-.14,j*.072,-.289+.088*i),(.14,j*.072,-.289+.088*i),.02,mid,16)
    with axis((s*1.436,0,0),(s,0,0)):
        for r in (.243,.346,.44):
            tube(r,.041,(0,.039,0),hole=r-.028,sides=64,round=.006,stuff=machine)



def locker():
    # The cockpit bulkhead doubles as a first response cabinet.
    case((0,3.659,-4.566),1.209,.321,.284,graph,.061,.028)
    for s in SIDES:
        handles((s*.152,1.939,-4.57),(s*.152,2.551,-4.57),(0,0,.151),.035)
        for y in (1.871,2.376,3.334):
            tube(.057,.229,(s*1.123,y,-4.569),sides=24,stuff=mid)
            tube(.061,.053,(s*1.123,y,-4.569),sides=24,stuff=ochre)
        for z in (-2.57,-.44,1.69):
            # Recessed utility points between seat backs.
            case((s*2.472,2.51,z),.067,.659,.181,graph,.027,.014)
            for y in (2.296,2.695):
                hub((s*2.431,y,z),(-s,0,0),.078,ochre)
            pin((s*2.507,2.761,z),(s*2.507,3.428,z),.038,mid,20)
            hose([(s*2.506,3.24,z),(s*2.465,3.392,z),
                  (s*2.414,3.517,z+.063),(s*2.402,3.801,z+.085)],.025,14,stuff=joint)
    case((0,1.419,-4.631),1.724,.206,.21,stripe)
    for y in (1.794,2.234):
        case((-.664,y,-4.51),.664,.392,.128,graph,.058,.025)
        case((-.664,y,-4.434),.577,.311,.099,ochre,.053,.018)
        pin((-.816,y,-4.39),(-.534,y,-4.39),.041,mid)
    with move(T((.632,2.014,-4.54))):
        service_lid((0,0,0),B,.641,.829,graph,eye=True)
    for i in range(4):
        case((.424+i*.139,3.222,-4.529),.081,.032,.044,led)


def brow():
    # Folded duct cap carries paired demister intakes, shading the
    # glazing posts and breaking the long reflection on the cab crown.
    crown((0,0,0),[(-5.669,1.146,.237,.099,0,4.181),
          (-5.27,1.576,.326,.109,0,4.332),(-4.32,1.886,.417,.136,0,4.411),
          (-3.651,1.704,.301,.104,0,4.649)],graph,r=.043)
    for s in SIDES:
        with move(T((s*.536,4.571,-4.694)) @ turn(-14,"X")):
            case((0,-.055,0),.417,.183,1.559,mid,.073,.024)
            case((0,.028,0),.293,.068,1.29,joint,.031,.017)
            for j in range(6):
                plate(octagon(.269,.047,.016),.157,(0,.081,-.514+j*.178),
                      turn=(26,0,0),round=.016,stuff=roll)
            for z in (-.699,.699):
                bolt((0,.037,z),U,.03)
        # Cooling collars and fasteners on the auxiliary compressor.
        with move(T((s*1.856,4.34,-1.332)) @ turn(-4,"X")):
            for side in (-1,0,1):
                with move(turn(41*side,"Z")):
                    case((0,.718,-.92),.137,.112,.212,graph,.036,.015)
                    case((0,.779,-.92),.086,.042,.143,ochre,.015,.008)
                    bolt((0,.746,-1.011),U,.021)
        for x in (1.339,1.834):
            with move(T((s*x,4.959,5.091))):
                for z in (-.474,.416):
                    case((0,0,z),.087,.092,.176,mid,.018,.012)
                    bolt((0,.039,z),U,.022)
        # Emergency grab on the leading cheek, close to the pilot.
        pin((s*1.562,2.781,-5.821),(s*1.841,3.454,-5.023),.074,graph)
        hose([(s*1.571,2.767,-5.809),(s*1.491,2.91,-5.933),
              (s*1.52,3.087,-5.78),(s*1.679,3.433,-5.337),
              (s*1.812,3.473,-5.143),(s*1.863,3.38,-5.035)],.032,22,stuff=ochre)

def window():
    # Narrow centre mullion and two faceted sheets. The outside is
    # projected into x/y so the wash marks follow the wiper travel.
    for side in SIDES:
        with skin("windshield"):
            def pane_mesh(mesh):
                def quad(points):
                    vertices=[mesh.verts.new((x*side,y,z)) for x,y,z in points]
                    mesh.faces.new(vertices if side<0 else vertices[::-1])
                quad([(.024,2.674,-6.762),(.806,2.674,-6.687),
                      (.526,3.745,-6.483),(.023,3.745,-6.534)])
                quad([(.806,2.674,-6.687),(1.173,2.695,-5.959),
                      (1.056,3.823,-5.689),(.526,3.745,-6.483)])
            art._new(art._mesh(pane_mesh),pane,None)
        pin((side*.792,2.652,-6.687),(side*.531,3.7,-6.477),.024,joint,20)
