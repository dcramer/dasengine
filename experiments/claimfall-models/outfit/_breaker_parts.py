"""Split ducting over the shoulders and a percussive slide on each arm."""
from _breaker_rig import *
from _quarry import crown, rim, handles, repeats, cap

platecoat=enamel("tempered","6d7174",.47)
slate=enamel("graphite","494d50",.53)
smoke=enamel("smoke","191f20",.053)
band=enamel("strap","373635",.78)
f=(0,0,-1)
up=(0,1,0)
back=(0,0,1)


def press(name,a,b,sections,mat,front=f,power=2.4,gauge=.02,crest=.004,n=54):
    rows=[(t,w,d,-h,h) for t,w,d,h in sections]
    sheet=shell(a,b,rows,front,thick=gauge,square=power,ridge=crest,lip=.004,
                across=n,along=23,round=.005,stuff=mat)
    if name:
        register(sheet,n+4,name)
    return sheet


def frame():
    with bone("hips"),group("belt"):
        loft([(.829,.192,.144,.05),(.92,.324,.222,.035),(1.014,.32,.201,.044),
              (1.084,.227,.171,.045)],slate)
        belt()
        crown((0,.965,-.105),[(-.214,.173,.162,.032,0,-.058),
              (-.153,.272,.361,.053),(.026,.33,.32,.04)],platecoat)
    with bone("spine"),group("waist"):
        webbing()
        ribs((0,1,.02),(0,1.339,-.024),.215,8)
        press("",(0,1.024,.002),(0,1.3,-.05),
              [(0,.163,.21,38),(.22,.223,.223,61),(1,.273,.27,73)],slate)
    with bone("chest"),group("tank"):
        loft([(1.186,.211,.18),(1.245,.328,.272,-.032),(1.434,.426,.34,-.059),
              (1.608,.427,.32,-.042),(1.747,.326,.232,-.02),(1.795,.211,.186)],slate,2.9)
        press("bib",(0,1.192,-.047),(0,1.611,-.07),
              [(0,.258,.28,35),(.09,.325,.34,50),(.31,.385,.395,59),
               (.76,.431,.396,67),(1,.387,.355,62)],platecoat,power=3.15,gauge=.031,crest=.012)
        tube(.212,.089,(0,1.663,-.269),hole=.176,round=.01,sides=68,stuff=mid)
        for s in SIDES:
            with move(T((s*.271,1.486,-.333)) @ turn(-s*16,"Z") @ turn(-24,"X")):
                crown((0,0,0),[(-.182,.143,.276,.036),(-.104,.196,.407,.069),
                      (.04,.199,.373,.061),(.151,.116,.264,.034)],slate)
                crown((0,0,0),[(-.2,.112,.222,.033),(-.171,.155,.31,.04),
                      (-.126,.143,.291,.036)],platecoat)
        breast()
        crown((0,1.707,.283),[(-.21,.571,.766,.094),(.028,.778,.857,.116),
              (.215,.699,.691,.135)],slate)
        crown((0,1.869,.268),[(-.248,.166,.687,.067),(-.083,.24,.845,.068),
              (.126,.24,.845,.06),(.321,.219,.586,.059)],platecoat)
        for s in SIDES:
            with move(T((s*.265,1.854,.253)) @ turn(-s*12,"Z")):
                loft([(-.545,.115,.121),(-.42,.167,.19),(.097,.184,.21),
                      (.218,.152,.18),(.262,.109,.13)],platecoat,3.3)
                with move(T((0,.256,.032)) @ turn(-s*27,"Z") @ turn(16,"X")):
                    tube(.084,.347,hole=.058,round=.006,sides=56,stuff=mid)
                    tube(.098,.059,(0,.134,0),hole=.076,round=.006,sides=56,stuff=platecoat)
                    exhaust()
                condenser(s)
        spine()
        couplers()
        generator()
        breaker_box()
        trim_vents()


def helmet():
    with bone("head"),move(T((0,1.78,-.323))),group("optic"):
        ball((.359,.366,.412),(0,.006,.011),sides=64,stuff=joint)
        loft([(-.147,.119,.144),(-.101,.164,.186),(.014,.168,.215),
              (.077,.144,.186),(.112,.119,.117)],smoke,2.8,84)
        loft([(.039,.181,.222),(.059,.182,.224),(.132,.142,.171,.013),
              (.171,.094,.114,.017),(.182,.043,.072,.016)],platecoat,2.7,80)
        press("guard",(0,-.138,-.021),(0,-.021,-.024),
              [(0,.136,.189,52),(.4,.176,.211,74),(1,.175,.201,83)],slate,crest=.007)
        for s in SIDES:
            hub((s*.174,0,.003),(s,0,0),.089,platecoat)
        with axis((-.122,.087,-.158),f):
            tube(.043,.084,sides=56,stuff=slate)
            tube(.037,.02,(0,.045,0),hole=.027,sides=48,stuff=mid)
            ball((.056,.014,.056),(0,.051,0),stuff=bright)
        respirator()
        sight()
        face_gasket()


def drum(s):
    suffix="L" if s<0 else "R"
    with bone("chest"),move(T((.328*s,1.782,.009)) @ turn(-s*17,"Z")),group("duct"):
        def station(x):
            return (x*s,0,0)
        press("",station(-.013),station(.612),
              [(0,.326,.312,93),(.14,.391,.36,108),(.69,.397,.358,116),
               (1,.345,.306,108)],slate,up,2.38,.045)
        press("drum"+suffix,station(.058),station(.543),
              [(0,.393,.369,85),(.076,.416,.39,98),(.64,.429,.394,102),
               (.899,.4,.366,101),(1,.384,.351,87)],team,up,2.38,.029,.009,92)
        for x,r in ((.022,.385),(.575,.369)):
            press("",station(x-.033),station(x+.033),
                  [(0,r,r-.031,101),(.19,r+.023,r-.008,109),
                   (.8,r+.023,r-.008,109),(1,r,r-.031,101)],platecoat,up,2.38,.05)
        with axis(station(.596),(s,0,0)):
            tube(.297,.076,hole=.245,round=.012,sides=80,stuff=platecoat)
            tube(.253,.053,(0,-.025,0),round=.006,sides=80,stuff=joint)
            def blade():
                plate([(-.021,.069),(.014,.065),(.097,.234),(.078,.244)],
                      .03,(0,.015,0),along="Y",round=.004,stuff=mid)
            repeats(15,"Y",blade)
            hub((0,.034,0),up,.118,ochre,6)
            spider()
        saddles(s)
        grille(s)
        lock_seam(s)


def drill(s,k):
    with bone("arm"+k),group("piston"):
        a,b=origin("arm"+k),origin("fore"+k)
        pin(a,b,.144,slate,56)
        ball(.366,a,sides=48,stuff=joint)
        ribs(a.lerp(b,.32),a.lerp(b,.86),.165,8)
        supply(s,a,b)
        ball(.345,b,sides=48,stuff=dark)
        hub(b+V((s*.161,0,0)),(s,0,0),.137,platecoat,6)
    with move(REST["fore"+k][1]):
        with bone("fore"+k),group("hammer"):
            tube(.177,.617,(0,0,-.32),along="Z",hole=.134,sides=72,round=.016,stuff=slate)
            tube(.193,.079,(0,0,-.59),along="Z",hole=.133,sides=72,round=.007,stuff=mid)
            rim([(-.51,.35,.365,.083,0,.019),(-.433,.404,.442,.086,0,.019),
                 (-.181,.395,.412,.081,0,.019),(.023,.293,.316,.064,0,.019),
                 (.023,.272,.272,.075),(-.51,.272,.272,.075)],platecoat,r=.01)
            press("saddle"+k[-1],(s*.008,0,-.543),(s*.008,0,-.18),
                  [(0,.221,.252,51),(.128,.247,.275,78),(.62,.253,.278,82),
                   (1,.187,.232,49)],team,up,3.01,.029)
            for j in SIDES:
                pin((j*.164,-.182,-.676),(j*.164,-.182,-.045),.046,mid)
                pin((j*.164,-.182,-.531),(j*.164,-.182,-.139),.063,ochre)
            carriage(s)
            brake(s)
        with bone("hand"+k),group("chuck"):
            with axis((0,0,0),f):
                lathe([(.127,.508),(.128,.811),(.119,.874),(.118,.925),(.104,.958),(.09,.958),
                       (.087,.949),(.087,.506),(.127,.508)],sides=88,round=.004,stuff=mid)
                collet(s)


def lower(s,k):
    hip,knee,foot=(origin(n+k) for n in ("leg","shin","foot"))
    with bone("leg"+k),group("strut"):
        leg_drive(s,hip,knee)
        pin(hip,knee,.127,weave,48)
        ribs(hip,knee,.153,9)
        press("thigh"+k[-1],hip.lerp(knee,.836),hip.lerp(knee,.171),
              [(0,.143,.163,71),(.17,.173,.195,93),(.74,.181,.211,105),
               (1,.165,.173,51)],platecoat,gauge=.031)
        ball(.293,knee,sides=52,stuff=joint)
    with bone("shin"+k),group("greave"):
        a=foot.lerp(knee,.086)
        pin(a,knee,.129,slate)
        press("shin"+k[-1],a,knee,[(0,.16,.18,88),(.32,.171,.199,106),
              (.78,.185,.197,99),(1,.165,.171,64)],platecoat,power=2.87,gauge=.029)
        press("",a,knee,[(0,.14,.147,87),(.4,.173,.173,94),
              (1,.13,.143,77)],slate,back)
        crown(knee,[(-.225,.187,.132,.039),(-.173,.309,.242,.051),
              (-.086,.28,.197,.04)],slate)
        shin_lock(s,knee,foot)
        hub(knee+V((s*.143,0,0)),(s,0,0),.095,mid)
    with bone("foot"+k),move(T((foot.x,0,foot.z)) @ turn(-s*9,"Y")),group("boots"):
        loft([(.021,.166,.282,-.093),(.041,.178,.301,-.093),(.089,.173,.296,-.096)],
             joint,4.2,64)
        loft([(.064,.171,.286,-.099),(.118,.179,.294,-.094),(.177,.157,.245,-.076),
              (.241,.134,.148,-.002),(.281,.122,.127)],slate,3.3)
        press("toe"+k[-1],(0,.069,-.198),(0,.202,-.179),
              [(0,.171,.204,98),(.332,.182,.212,103),(.78,.166,.178,95),
               (1,.157,.129,82)],platecoat,power=3.72,gauge=.032)
        gaiter(s)
        toecap(s)
        sole(s)
        kick_guard(s)

def collet(s):
    """Replaceable carbide shoes locate around an open bore. The piston
    has 124 mm of free barrel behind the first stop at full extension."""
    tube(.148,.026,(0,.787,0),sides=80,hole=.125,round=.004,stuff=ochre)
    tube(.165,.095,(0,.839,0),sides=80,hole=.124,round=.006,stuff=slate)
    tube(.154,.021,(0,.799,0),sides=80,hole=.126,round=.003,stuff=dark)
    tube(.126,.024,(0,.939,0),sides=80,hole=.106,round=.003,stuff=steel)
    tube(.089,.245,(0,.826,0),sides=80,hole=.081,round=.003,stuff=dark)
    def shoe():
        crown((0,0,0),[(.118,.082,.115,.014,0,.874),(.154,.086,.15,.016,0,.871),
              (.184,.064,.099,.014,0,.846)],platecoat,r=.006)
        pin((0,.867,.183),(0,.884,.183),.009,mid,16)
        bolt((0,.837,.184),back,.013)
        pin((0,.917,.146),(0,.953,.146),.019,steel,28)
        tube(.009,.008,(0,.954,.146),sides=10,round=.002,stuff=mid)
        # Dovetail and knock-out in each of the replaceable bits.
        plate([(-.026,.921),(.026,.921),(.021,.892),(-.021,.892)],.019,
              (0,0,.157),stuff=dark,round=.002)
        for j in SIDES:
            pin((j*.028,.812,.175),(j*.028,.876,.175),.005,steel,14)
        pin((-.036,.907,.146),(.036,.907,.146),.008,copper,16)
        plate([(-.012,.077),(.012,.082),(.013,.086),(-.013,.085)],.164,
              (0,.853,0),along="Y",round=.0012,stuff=mid)
    repeats(8,"Y",shoe)


def carriage(s):
    for j in SIDES:
        x=j*.164
        for z in (-.181,-.478):
            tube(.069,.051,(x,-.182,z),along="Z",sides=40,round=.005,stuff=slate)
        pin((x,-.182,-.423),(x*.74,-.144,-.423),.042,slate)
        pin((x,-.182,-.127),(x*.8,-.128,-.051),.042,slate)
        pin((x,-.182,-.663),(x,-.182,-.716),.038,steel)
        pin((x,-.182,-.705),(x,-.182,-.766),.031,dark)
        tube(.039,.019,(x,-.182,-.759),along="Z",sides=28,hole=.015,stuff=mid)
        bolt((x,-.182,-.766),f,.012)
        crown((j*.208,.032,0),[(-.61,.049,.075,.016),
              (-.49,.097,.105,.02),(-.222,.097,.122,.026),
              (-.099,.048,.073,.014)],slate,r=.009)
        pin((j*.233,.031,-.537),(j*.233,.031,-.178),.03,mid)
        for z in (-.479,-.212):
            hub((j*.247,.034,z),(j,0,0),.049,platecoat,3)
    manifold(s)
    # Return oil passes behind the saddle.
    for i in range(2):
        z=-.373+.088*i
        hose([(s*.155,-.128,z),(s*.216,-.181,z+.019),(s*.253,-.166,z+.064),
              (s*.269,-.094,-.104+i*.044),(s*.178,-.062,.041+i*.044),
              (s*.118,-.026,.071+i*.044)],.022,18,stuff=joint)
        pin((s*.149,-.131,z),(s*.205,-.173,z+.013),.033,copper,8)
    with move(T((s*.008,.292,-.37))):
        crown((0,0,0),[(-.04,.232,.164,.019),(-.013,.238,.172,.019),
              (-.004,.216,.154,.017)],slate,along='Y',r=.004)
        service_lid((0,0,0),up,.21,.145,platecoat,eye=True)
        for j in SIDES:
            pin((j*.086,.012,-.045),(j*.086,.012,.041),.006,mid,20)
    for j in SIDES:
        x=j*.114
        for z,y in ((-.483,.266),(-.245,.263)):
            pin((x,y-.051,z),(x,y,z),.021,slate,28)
            bolt((x,y,z),(j*.24,1,0),.014)


def spider():
    for radius,y,mat in ((.273,.039,mid),(.193,.034,slate),(.154,.036,steel)):
        tube(radius,.022,(0,y,0),sides=88,hole=radius-.012,round=.003,stuff=mat)
    def brace():
        plate([(-.021,.094),(.022,.094),(.031,.254),(.018,.288),(-.021,.288),(-.035,.247)],
              .034,(0,.051,0),along="Y",round=.008,steps=4,stuff=platecoat)
        bolt((0,.068,.251),up,.012)
    repeats(5,"Y",brace)


def saddles(s):
    # Three straps cross the split case onto its two end rings.
    for angle in (-68,0,68):
        with move(turn(angle,"X")):
            for x,y in ((.074,.382),(.522,.361)):
                crown((x*s,y,0),[(-.048,.066,.042,.009),(-.027,.127,.054,.012),
                      (.027,.127,.054,.012),(.048,.061,.043,.009)],slate,r=.006)
                pin(((x-.044)*s,y+.026,0),((x+.044)*s,y+.026,0),.017,steel,24)
                bolt((x*s,y+.024,.028),up,.009)
    # Raised spine divides the paint across the crown.
    press("",(s*.046,0,0),(s*.537,0,0),
          [(0,.404,.383,3),(.178,.421,.407,6),(.62,.43,.411,6),
           (1,.4,.374,4)],slate,up,2.4,.024,0,12)


def breast():
    for s in SIDES:
        with move(T((s*.271,1.486,-.333)) @ turn(-s*16,"Z") @ turn(-24,"X")):
            service_lid((0,-.005,-.199),f,.102,.212,mid)
            for j in range(4):
                pin((-.048,.014+j*.029,-.219),(.048,.014+j*.029,-.219),.011,ochre,20)
        hose([(s*.164,1.708,-.19),(s*.209,1.743,-.268),(s*.265,1.72,-.347),
              (s*.268,1.639,-.43)],.044,24,stuff=joint)
    with move(T((0,1.372,-.468)) @ turn(-6,"X")):
        crown((0,0,0),[(-.042,.161,.161,.029),(-.019,.231,.241,.048),
              (.054,.245,.271,.043)],slate)
        hub((0,0,-.048),f,.087,ochre,6)
        tube(.094,.024,(0,0,-.042),along='Z',sides=64,hole=.087,stuff=mid)


def respirator():
    # Wrap the glass and seat both filters in an armoured jaw.
    press("",(0,.026,-.012),(0,.063,-.013),
          [(0,.163,.217,69),(.35,.179,.23,81),(1,.179,.218,76)],mid,
          power=2.7,gauge=.014,crest=.007,n=46)
    for s in SIDES:
        with move(T((s*.099,-.072,-.2)) @ turn(-s*32,"Y")):
            for z,r,h,mat in [(0,.057,.068,slate),(-.028,.051,.025,platecoat),(-.044,.041,.012,joint)]:
                tube(r,h,(0,0,z),along="Z",sides=48,stuff=mat)
            for j in range(-2,3):
                v=.042-.003*j*j
                pin((-v,j*.014,-.05),(v,j*.014,-.05),.005,mid,16)
            for j in SIDES:
                bolt((0,.046*j,-.041),f,.006)
    crown((0,-.066,-.231),[(-.029,.046,.057,.009),(-.019,.072,.094,.014),
          (.019,.085,.101,.014)],platecoat,r=.006)
    for j in range(-1,2):
        pin((-.018,-.07+j*.013,-.261),(.018,-.07+j*.013,-.261),.004,joint,14)
    for i in SIDES:
        bolt((i*.064,.075,-.215),(i*.3,.34,-1),.008)
    pin((-.127,.085,-.169),(-.127,.085,-.062),.036,mid)
    pin((-.169,.051,-.073),(-.135,.095,-.122),.013,steel)
    pin((.129,.065,-.144),(.129,.065,-.202),.024,slate)
    tube(.017,.009,(.129,.065,-.209),along="Z",sides=36,stuff=glass)


def exhaust():
    tube(.099,.043,(0,-.013,0),sides=48,stuff=slate)
    for j in range(3):
        tube(.091,.016,(0,.029+.031*j,0),sides=48,hole=.081,stuff=dark)
    tube(.088,.022,(0,.17,0),sides=60,hole=.06,stuff=dark)
    tube(.066,.124,(0,.102,0),sides=60,hole=.058,stuff=joint)


def condenser(s):
    press("cell"+("R" if s>0 else "L"),(0,-.419,0),(0,.134,0),
          [(0,.176,.196,62),(.17,.196,.219,92),(.913,.201,.237,98),
           (1,.19,.219,86)],platecoat,back,3.23,.027)
    with move(T((0,-.256,.221))):
        service_lid((0,0,0),back,.192,.177,mid,eye=True)
    for y in (-.103,.131):
        press("",(0,y-.024,0),(0,y+.024,0),
              [(0,.19,.228,97),(.25,.207,.245,101),(.75,.207,.245,101),
               (1,.19,.23,97)],slate,back,3.32,.024,n=42)
    for i in range(5):
        plate([(-.081,-.006),(.069,-.006),(.081,.006),(-.069,.006)],.026,
              (0,-.051+.03*i,.24),turn=(23,0,0),stuff=platecoat)
    crown((0,.008,.231),[(-.02,.195,.162,.023),(.01,.175,.154,.02)],joint,r=.004)


def spine():
    with move(T((0,1.86,.585))):
        service_lid((0,.096,0),back,.161,.295,mid)
        hub((0,-.176,.002),back,.094,platecoat,6)
    with move(T((0,2.116,.015))):
        for i in range(5):
            pin((-.068,-.074+.031*i,-.003),(.068,-.074+.031*i,-.003),.012,slate,20)
    for s in SIDES:
        hose([(s*.066,1.648,.569),(s*.147,1.479,.62),(s*.193,1.233,.522),
              (s*.187,1.142,.348),(s*.136,1.225,.18)],.037,18,stuff=joint)


def shin_lock(s,knee,foot):
    with move(T(knee)):
        crown((0,0,0),[(-.251,.147,.072,.018),(-.218,.235,.151,.021),
              (-.17,.294,.165,.026)],platecoat,r=.011)
        for i in SIDES:
            bolt((i*.083,0,-.247),(i*.42,0,-1),.011)
        for j in range(2):
            pin((-.071,-.031+.025*j,-.25),(.071,-.031+.025*j,-.25),.008,mid)
    a,b=foot.lerp(knee,.35),foot.lerp(knee,.77)
    press("",a,b,[(0,.174,.194,38),(.22,.189,.212,58),
                   (.82,.193,.218,66),(1,.185,.207,52)],slate,power=2.94)
    for i in SIDES:
        p=V((s*.069,0,.077*i))
        pin(foot+p,knee+p,.031,mid)
    calf(s,foot,knee)
    straps(s,knee,foot)
    pin(foot+V((.108*s,0,0)),foot+V((.195*s,0,0)),.088,slate)
    hub(foot+V((.194*s,0,0)),(s,0,0),.075,platecoat)


def gaiter(s):
    crown((0,.116,0),[(.036,.302,.159,.047),(.175,.343,.169,.046),
          (.211,.287,.121,.022)],platecoat,r=.012)
    loft([(.033,.178,.309,-.091),(.064,.184,.319,-.091),(.092,.182,.315,-.091),
          (.108,.169,.307,-.091)],mid,4.31,66)
    for i in range(7):
        z=.166-.084*i
        for j in SIDES:
            with move(T((j*.078,0,z)) @ turn(-j*17,"Y")):
                plate([(-.063,-.025),(.061,-.025),(.069,.021),(-.066,.028)],
                      .044,(0,.022,0),along="Y",stuff=band,round=.006)
    press("",(0,.098,-.198),(0,.181,-.189),[(0,.182,.218,78),(.33,.19,.219,91),
              (1,.173,.163,83)],slate,power=3.65)
    for j in SIDES:
        cap((j*.126,.135,-.383),(j*.5,0,-1),.022)
    handles((-.09,.122,.206),(.09,.122,.206),(0,.011,.041),.011)


def sight():
    for s in SIDES:
        # A pair of external low-light cameras behind projecting eyebrows.
        with move(T((s*.068,.001,-.211)) @ turn(-s*9,"Y") @ turn(s*9,"Z")):
            crown((0,0,0),[(-.009,.093,.031,.009),(.006,.109,.044,.012),
                           (.019,.111,.047,.011)],joint,r=.003)
            crown((0,0,0),[(-.012,.074,.021,.007),(-.006,.085,.028,.008)],glass,r=.002)
            for j in (-1,0,1):
                x=j*.021
                tube(.008,.008,(x,0,-.011),along="Z",sides=24,stuff=copper,round=.001)
                ball((.012,.012,.004),(x,0,-.016),sides=20,stuff=led if j==0 else smoke)
        hose([(s*.028,.066,-.218),(s*.103,.066,-.196),
              (s*.163,.067,-.114),(s*.179,.03,-.035)],.006,12,stuff=joint)
        for j in SIDES:
            pin((s*.169,.006,-.108+j*.02),(s*.187,-.044,-.105+j*.02),.007,mid,14)
    with move(T((0,.04,-.24))):
        plate([(-.021,.014),(.021,.014),(.014,-.016),(-.014,-.016)],.017,
              stuff=platecoat,round=.003)
        bolt((0,0,-.009),f,.006)
    with axis((-.122,.087,-.213),f):
        for i in range(4):
            tube(.045,.006,(0,-.009-i*.011,0),sides=48,hole=.039,round=.001,stuff=mid)
        for i in SIDES:
            pin((i*.011,.007,-.03),(i*.011,.007,.03),.0021,dark,12)
        tube(.039,.009,(0,.005,0),sides=60,hole=.028,round=.002,stuff=ochre)
    # Hard hat ridge with two recessed expansion joints.
    for j in SIDES:
        hose([(j*.03,.133,-.145),(j*.041,.169,-.094),(j*.044,.181,-.012),
              (j*.043,.176,.112)],.006,14,stuff=slate)


def grille(s):
    with axis((.596*s,0,0),(s,0,0)):
        tube(.302,.039,(0,.009,0),sides=92,hole=.29,round=.004,stuff=mid)
        tube(.282,.016,(0,.039,0),sides=96,hole=.275,round=.003,stuff=steel)
        tube(.113,.011,(0,.056,0),sides=64,hole=.108,round=.002,stuff=mid)
        tube(.057,.02,(0,.065,0),sides=36,hole=.038,round=.002,stuff=platecoat)
        def clamp():
            for i in SIDES:
                bolt((i*.045,.039,.258),up,.0085)
            pin((0,.068,.131),(0,.068,.214),.009,mid,18)
            cap((0,.068,.159),up,.013,copper)
        repeats(5,"Y",clamp)
    # Lifting bridle kept low against the split case.
    for j in SIDES:
        with move(turn(j*34,"X")):
            if s*j<0:
                handles((s*.165,.424,0),(s*.408,.423,0),(0,.049,0),.014)
                for x in (.165,.408):
                    tube(.041,.049,(s*x,.407,0),sides=40,stuff=slate)
                    tube(.032,.021,(s*x,.427,0),sides=36,stuff=mid)
            else:
                service_lid((s*.28,.428,0),up,.218,.148,platecoat,eye=True)
        for x in (.093,.498):
            with move(turn(j*95,"X")):
                y=.423 if x==.093 else .408
                crown((x*s,y,0),[(-.049,.041,.046,.007),(-.024,.078,.046,.009),
                      (.028,.081,.046,.009),(.042,.069,.046,.008)],slate,r=.006)
                bolt((x*s,y+.022,0),up,.014)
                pin((x*s-.028,y+.021,-.025*j),(x*s+.028,y+.021,-.025*j),.009,steel,20)


def supply(s,a,b):
    # The loop goes with the upper arm. Both sockets turn on its elbow.
    path=[b+V((s*.022,.016,.114)),b+V((s*.057,.025,.232)),
          b+V((s*.067,.09,.298)),a+V((s*.147,-.13,.26)),a+V((s*.065,-.072,.124))]
    hose(path,.038,24,stuff=joint)
    pin(path[0],path[1],.051,mid,8)
    pin(path[3],path[4],.051,platecoat,8)
    for i in (.3,.64,.75):
        a1=path[3].lerp(path[4],i)
        pin(a1,a1+(path[4]-path[3])*.073,.054,ochre,24)
    for j in SIDES:
        r=V((s*.116,0,j*.089))
        pin(a+r,b+r,.039,mid)
        pin(a.lerp(b,.35)+r,a.lerp(b,.59)+r,.052,platecoat)


def manifold(s):
    with move(T((s*.232,.078,-.352))):
        service_lid((0,0,0),(s,0,0),.154,.181,mid)
    with move(T((0,.208,-.509)) @ turn(-14,"X")):
        crown((0,0,0),[(-.142,.105,.062,.022),(-.101,.168,.117,.042),
              (.049,.23,.147,.046)],platecoat,r=.012)
        for j in SIDES:
            bolt((j*.04,0,-.14),f,.01)
        for j in range(3):
            pin((-.033,.028+j*.019,-.111+j*.009),(.033,.028+j*.019,-.111+j*.009),.007,joint,20)
    for j in SIDES:
        with move(turn(j*35,"Z")):
            pin((0,.271,-.535),(0,.268,-.241),.011,mid,24)
            for z in (-.478,-.204):
                pin((-.026,.259,z),(.026,.259,z),.017,platecoat,18)


def webbing():
    for s in SIDES:
        with move(T((s*.116,1.111,-.195)) @ turn(-s*25,"Y")):
            for i in range(3):
                plate([(-.074,-.019),(-.061,.018),(.071,.018),(.076,-.019)],
                      .055,(0,.047*i,0),stuff=platecoat,round=.006)
                bolt((s*.043,.047*i,-.027),f,.007)


def belt():
    for s in SIDES:
        hub((s*.306,.965,.051),(s,0,0),.103,platecoat)
        with move(T((s*.17,.996,.192)) @ turn(s*24,"Y")):
            crown((0,0,0),[(0,.213,.14,.02),(.112,.182,.16,.021),(.137,.161,.131,.014)],band)
            service_lid((0,.01,.137),back,.133,.088,platecoat)
    service_lid((0,.911,-.322),f,.121,.13,platecoat)


def leg_drive(s,hip,knee):
    a=hip.lerp(knee,.74)
    b=hip.lerp(knee,.21)
    press("",a,b,[(0,.156,.146,69),(.41,.171,.18,93),(1,.152,.151,84)],slate,back)
    for j in SIDES:
        r=V((s*.109,.015,j*.12))
        pin(a+r,b+r,.037,mid,24)
    with move(T(hip.lerp(knee,.575)) @ turn(s*17,"Z") @ turn(-29,"X")):
        service_lid((s*.177,0,0),(s,0,0),.115,.151,platecoat)
    for i in range(2):
        x=s*(.082+.039*i)
        bolt(a+V((x,-.08,-.159)),(x*5,-.44,-1),.012)


def calf(s,foot,knee):
    a=foot.lerp(knee,.24)
    b=foot.lerp(knee,.788)
    r=V((s*.134,.037,.077))
    pin(a+r,b+r,.03,steel,32)
    pin(a+r,a.lerp(b,.67)+r,.047,ochre,40)
    for i in (.04,.59,.87):
        pin(a.lerp(b,i)+r,a.lerp(b,i+.085)+r,.047,slate,32)
    p=V((s*.162,0,-.023))
    pin(a+p,b+p,.025,mid,24)
    for i in (.03,.93):
        hub(a.lerp(b,i)+p,(s,0,0),.045,platecoat,3)
    with move(T(a.lerp(b,.48)) @ turn(-25,"X")):
        service_lid((0,0,.17),back,.178,.153,platecoat)
        service_lid((0,0,-.213),f,.132,.109,mid)
    hose([foot+V((0,.091,.11)),foot+V((-.081*s,.137,.148)),
          knee+V((-.088*s,-.058,.195)),knee+V((-.034*s,-.024,.118))],.019,18,stuff=joint)


def toecap(s):
    for j in SIDES:
        with move(T((j*.157,.094,-.215))):
            crown((0,0,0),[(-.147,.026,.042,.008),(-.094,.063,.084,.013),
                  (.066,.057,.085,.015),(.12,.037,.045,.01)],platecoat,r=.007)
            for z in (-.078,.043):
                bolt((j*.031,0,z),(j,0,0),.011)
    for i in (-1,0,1):
        x=i*.077
        with move(T((x,.085,-.394)) @ turn(-i*7,"Y")):
            crown((0,0,0),[(-.031,.052,.053,.011),(-.02,.074,.086,.014),
                  (.021,.077,.095,.013)],mid,r=.007)
            bolt((0,.005,-.031),f,.009)
    for j in SIDES:
        pin((.146*j,.127,-.339),(.146*j,.164,-.142),.014,mid,20)
    pin((-.114,.169,-.345),(.114,.169,-.345),.012,mid)


def couplers():
    for s in SIDES:
        with move(T((s*.066,1.648,.569)) @ turn(-30,"X")):
            tube(.066,.08,(0,.021,0),sides=8,stuff=slate)
            for i in range(3):
                tube(.049,.013,(0,-.024-i*.022,0),sides=40,stuff=mid)
        with move(T((s*.294,1.804,.504)) @ turn(-s*12,"Z")):
            pin((s*.104,-.11,0),(s*.104,.136,0),.014,mid,24)
            for y in (-.111,.112):
                pin((s*.104,y,0),(s*.104,y,-.068),.024,slate,20)
    handles((-.067,2.225,.275),(.067,2.225,.275),(0,.044,0),.012)
    for s in SIDES:
        pin((s*.069,2.177,.275),(s*.069,2.265,.275),.021,dark,20)


def lock_seam(s):
    # A second wrap comes up under the painted pressing, then returns
    # around the front lip. Two bronze lock pins locate each end.
    for j in SIDES:
        with move(turn(j*108,"X")):
            hose([(s*.04,.391,0),(s*.129,.42,0),(s*.33,.435,0),
                  (s*.49,.414,0),(s*.576,.37,0)],.011,18,stuff=mid)
            for x,y in ((.122,.413),(.465,.411)):
                pin((s*(x-.037),y,0),(s*(x+.037),y,0),.023,slate,24)
                pin((s*(x-.042),y,0),(s*(x+.042),y,0),.012,copper,20)
        with move(turn(j*64,"X")):
            for x in (.062,.521):
                pin((s*x,.41,-.025),(s*x,.41,.025),.017,slate,24)
                bolt((s*x,.426,0),up,.011)
    # A crimp in each shroud near the hot end.
    for x in (.102,.117):
        press("",(s*x,0,0),(s*(x+.011),0,0),
              [(0,.414,.385,76),(.35,.42,.394,85),(1,.416,.392,78)],
              slate if x<.11 else mid,up,2.38,.012,.005,52)


def brake(s):
    with axis((0,0,0),f):
        tube(.183,.036,(0,.606,0),hole=.131,sides=96,round=.003,stuff=platecoat)
        tube(.155,.022,(0,.636,0),hole=.13,sides=84,round=.003,stuff=mid)
        tube(.138,.011,(0,.65,0),hole=.13,sides=84,round=.001,stuff=copper)
        def lug():
            bolt((0,.63,.169),up,.01)
        repeats(12,"Y",lug)
    for j in SIDES:
        x=j*.164
        pin((x,-.182,-.186),(x,-.182,-.506),.065,ochre)
        for z in (-.53,-.594):
            tube(.055,.022,(x,-.182,z),along="Z",sides=36,hole=.039,stuff=mid)
        pin((x,-.239,-.438),(x,-.239,-.218),.011,mid,18)
        bolt((x,-.244,-.269),(0,-1,0),.011)
    with move(T((s*.232,.12,-.36)) @ turn(s*68,"Z")):
        pin((-.049,0,-.116),(-.049,0,.113),.016,mid,22)
    for j in SIDES:
        with move(turn(44*j,"Z")):
            for z in (-.473,-.246):
                pin((-.047,.247,z),(.049,.247,z),.019,platecoat,20)
                bolt((0,.266,z),up,.011)


def straps(s,knee,foot):
    a,b=foot.lerp(knee,.218),foot.lerp(knee,.33)
    press("",a,b,[(0,.168,.174,83),(.33,.176,.196,91),(.69,.176,.196,91),
               (1,.17,.184,84)],mid,power=2.89)
    with move(T(knee) @ turn(s*12,"Y")):
        seam([(-.072,-.067,-.231),(.069,-.067,-.231)],.004,(0,-.66,-1))
        for j in SIDES:
            pin((.119*j,-.039,-.208),(.119*j,.047,-.208),.012,mid,20)
    with move(T(a) @ turn(-27,"X")):
        cap((0,0,-.194),f,.022)
        for j in SIDES:
            bolt((.082*j,0,-.184),(j*.4,0,-1),.009)
    pin(a+V((s*.131,.014,.074)),a+V((s*.131,.073,.074)),.043,dark)
    pin(a+V((s*.126,.014,.074)),a+V((s*.126,-.056,.106)),.031,slate)
    pin(a+V((s*.131,.034,.077)),a+V((s*.118,-.063,.105)),.022,steel,32)
    pin(a+V((s*.121,-.061,.081)),a+V((s*.121,-.061,.139)),.035,mid,32)


def sole(s):
    for j in SIDES:
        for i in range(5):
            z=.108-i*.081
            plate([(-.026,-.014),(.016,-.014),(.025,.016),(-.027,.012)],.027,
                  (j*(.175-.011*(i==0)),.044,z),along="X",turn=(12,0,0),stuff=band,round=.004)
        bolt((j*.116,.087,.211),back,.011)
    for i in range(2):
        pin((-.11,.067+.018*i,.209),(.104,.067+.018*i,.209),.005,slate,14)
    with move(T((0,.175,-.321)) @ turn(-41,"X")):
        plate([(-.104,-.013),(.103,-.013),(.084,.023),(-.079,.023)],.026,
              stuff=platecoat,round=.005)
        for j in SIDES:
            bolt((.064*j,0,-.012),f,.009)


def face_gasket():
    for j in SIDES:
        with move(T((.099*j,-.072,-.2)) @ turn(-j*32,"Y")):
            for i in range(3):
                tube(.06,.005,(0,0,-.015+i*.011),along="Z",
                     sides=48,hole=.055,round=.001,stuff=mid)
            for i in SIDES:
                bolt((.047*i,0,-.04),f,.005)
        hose([(.177*j,.073,-.068),(.191*j,.018,-.123),(.174*j,-.019,-.167),
              (.151*j,-.04,-.175)],.009,16,stuff=mid)
        with move(T((j*.108,.103,-.162)) @ turn(-j*39,"Y") @ turn(28,"X")):
            cap((0,0,0),f,.014)
    with move(T((.129,.065,-.208))):
        tube(.024,.011,along="Z",hole=.013,sides=44,round=.002,stuff=steel)
        tube(.014,.009,(0,0,-.004),along="Z",sides=44,stuff=smoke)
        ball((.009,.009,.006),(0,0,-.008),sides=16,stuff=copper)
    press("",(0,.083,.015),(0,.166,.018),
          [(0,.177,.211,14),(.41,.16,.198,21),(1,.108,.125,21)],
          slate,power=2.64,gauge=.015,n=24)


def generator():
    # Split rock guard on the flywheel casing.
    for s in SIDES:
        with move(T((s*.095,2.138,.153))):
            pin((0,0,-.071),(0,0,.129),.019,mid,24)
            pin((0,-.061,0),(0,.041,0),.019,mid,24)
        hose([(s*.104,2.163,.226),(s*.144,2.177,.196),
              (s*.193,2.166,.162),(s*.242,2.108,.146)],.017,18,stuff=joint)
        with move(T((s*.274,1.472,-.33)) @ turn(-s*16,"Z") @ turn(-24,"X")):
            for j in SIDES:
                pin((.067*j,-.124,-.179),(.067*j,.114,-.179),.009,mid,20)
                bolt((.052*j,-.12,-.194),f,.009)
    with move(T((0,1.292,-.382)) @ turn(-23,"X")):
        pin((-.141,0,-.076),(.143,0,-.076),.021,mid,24)


def breaker_box():
    # Step cut into the upper spine, a protected row of rockers below.
    with move(T((0,2.286,.274))):
        service_lid((0,0,0),up,.147,.225,mid)
    for s in SIDES:
        for z in (.177,.365):
            bolt((s*.085,2.292,z),up,.011)
    with move(T((0,1.31,-.465)) @ turn(-19,"X")):
        for j in range(-2,3):
            pin((j*.032,-.024,0),(j*.032,.009,-.008),.011,slate,18)
    for s in SIDES:
        with move(T((s*.181,1.632,-.304)) @ turn(-s*27,"Y")):
            tube(.061,.079,along="Z",sides=42,stuff=dark)
            for j in range(4):
                tube(.067,.009,(0,0,-.052+j*.016),along="Z",sides=40,
                     hole=.043,round=.002,stuff=mid)


def kick_guard(s):
    # Bed the upper plate behind a rolled bumper and protect the hinge
    # with a double return. The tread gets less light than the toe.
    with move(T((0,.136,-.38)) @ turn(-32,"X")):
        plate([(-.132,-.032),(.132,-.032),(.136,.017),(.112,.044),
              (-.112,.044),(-.136,.017)],.031,stuff=slate,round=.009,steps=4)
        pin((-.117,.034,-.013),(.117,.034,-.013),.009,mid,24)
        for j in SIDES:
            bolt((j*.099,-.003,-.015),f,.009)
            for i in range(3):
                x=j*.065-i*.016
                pin((x,-.012,-.015),(x+.017,.009,-.015),.004,mid,14)
    for j in SIDES:
        with move(T((j*.106,.113,.201))):
            crown((0,0,0),[(-.022,.067,.097,.013),(.009,.058,.084,.011),
                  (.023,.047,.068,.012)],slate,r=.005)
            pin((-.025,.021,.022),(.025,.021,.022),.01,mid,24)
            bolt((0,-.012,.023),back,.009)
    for i in range(3):
        x=.031*(i-1)
        pin((x,.176,.194),(x+.012,.19,.187),.005,mid,16)


def trim_vents():
    for j in SIDES:
        with move(T((j*.271,1.486,-.333)) @ turn(-j*16,"Z") @ turn(-24,"X")):
            for i in range(3):
                pin((-.034,-.047-.019*i,-.214),(.034,-.047-.019*i,-.214),.006,mid,18)
            bolt((0,-.122,-.199),f,.01)
            for sign in SIDES:
                pin((sign*.062,-.084,-.193),(sign*.062,.097,-.193),.007,dark,20)
        with move(T((j*.178,1.772,-.01))):
            hose([(j*.072,.049,0),(j*.072,.073,.102),(j*.041,.043,.191),
                  (j*.014,.021,.245)],.023,22,stuff=joint)
