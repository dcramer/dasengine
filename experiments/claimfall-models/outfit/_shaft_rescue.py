"""Self-rescuer, cage, lunch pail and weighted boots of the deep crew."""
from _shaft_parts import *
sole=enamel("slurry","5c5147",.61)
feather=enamel("siskin","ffcb42",.73,0,.21)


def canary():
    with part("chest","cockpit"),face(0,1.298,.548,180):
        tube(.14,.056,sides=80,round=.009,stuff=vent)
        for r,h in ((.143,.022),(.135,.067),(.135,.276),(.072,.328)):
            tube(r,.011,(0,h,0),hole=r-.009,sides=80,round=.003,stuff=trimring)
        for j in range(14):
            with face(0,0,0,(j+.27)*360/14):
                hose([(0,.018,-.128),(0,.212,-.128),(0,.263,-.123),
                      (0,.311,-.089),(0,.341,-.021)],.0044,16,stuff=trimring,smooth=6)
        tube(.046,.029,(0,.339,0),sides=36,round=.006,stuff=mid)
        pin((0,.323,0),(0,.419,0),.012,steel)
        pin((-.133,.092,0),(.133,.092,0),.008,copper)
        for s in SIDES:
            pin((s*.018,.09,0),(s*.018,.137,.005),.0047,copper,16)
            pin((s*.018,.092,-.019),(s*.018,.091,.019),.0042,trimring,16)
        ball((.131,.102,.087),(0,.164,0),turn=(0,0,21),sides=40,stuff=feather)
        ball(.084,(.039,.21,-.002),sides=40,stuff=feather)
        for s in SIDES:
            ball(.012,(.059,.221,.034*s),sides=20,stuff=joint)
            ball((.098,.058,.023),(-.015,.16,s*.036),turn=(0,0,24),sides=36,stuff=feather)
            for j in range(3):
                pin((-.061,.131+.009*j,.034*s),(-.013,.166+.005*j,.045*s),
                    .0031,trimring,12)
        crown((.065,.211,-.007),[(0,.033,.023,.006),(.044,.006,.005,.002)],ochre,"X",.001)
        crown((-.044,.147,0),[(-.065,.042,.014,.005,0,-.031),(0,.028,.021,.005)],feather,"X",.002)


def air_supply():
    with part("chest","towers"):
        low(0,1.716,.433,.33,.067,.393,team,.037,.012)
        low(0,1.266,.464,.336,.067,.263,graph,.046,.011)
        low(0,1.439,.443,.214,.441,.059,joint,.018,.007)
        for s in SIDES:
            for y in (1.202,1.599):
                tube(.132,.037,(s*.221,y,.398),hole=.114,sides=72,round=.005,stuff=ochre)
                with face(.221*s,y,.523,180):
                    slab(0,0,0,.086,.066,.038,vent,.009,.004)
                    for j in SIDES:
                        bolt((j*.025,0,-.021),F,.01)
            pipe([(s*.13,1.15,.361),(s*.148,1.26,.606),(s*.148,1.293,.669),
                  (s*.148,1.633,.669),(s*.151,1.733,.541),(s*.162,1.774,.43)],
                  .018,.051,24,mid)
            conduit([(s*.301,1.329,.38),(s*.373,1.348,.29),
                     (s*.353,1.281,.129),(s*.266,1.251,.097)],.024)
            with face(.219*s,1.428,.519,180):
                slab(0,0,0,.107,.222,.023,graph,.017,.004)
                for i in range(4):
                    strip(0,.074-.049*i,-.013,.071,.024,.011,
                          ochre if i==0 else mid,.004)
        with face(0,1.811,.489,180):
            grille(.061,0,0,.433,.119,4)
            lamp(-.219,0,-.015,.054)
        with face(0,1.902,.32,180,90):
            slab(0,0,0,.411,.169,.027,team,.041,.006)
            legend("82",0,0,-.014,.111)
            for s in SIDES:
                bolt((s*.169,0,-.015),F,.013)
        for s in SIDES:
            tube(.135,.067,(s*.221,1.128,.397),hole=.094,sides=72,round=.009,stuff=graph)
            with face(0,0,0):
                tube(.069,.049,(s*.221,1.097,.397),sides=40,round=.009,stuff=mid)


def harness():
    with part("hips","cockpit"):
        with face(.351,.964,.127,-90):
            low(0,.004,0,.293,.182,.19,ochre,.031,.019)
            low(0,.075,0,.312,.042,.207,vent,.031,.01)
            low(0,.091,0,.311,.031,.21,ochre,.033,.009)
            for s in SIDES:
                strip(.114*s,.043,-.102,.034,.079,.017,steel,.008)
                bolt((.114*s,.027,-.114),F,.008)
            handles((-.081,.107,0),(.081,.107,0),(0,.051,0),.01,mid)
            slab(0,-.016,-.089,.183,.073,.018,graph,.013,.003)
            legend("LUNCH",0,-.017,-.099,.028)
        for a in (-123,-83,-48,-22,0,26,58,118,145,179):
            with face(0,1.079,.038,a):
                z=-.22-.055*abs(sin(radians(a)))
                slab(0,0,z,.085,.127,.06,vent,.013,.007)
                strip(0,.014,z-.029,.076,.044,.01,mid,.007)
                cap((0,.012,z-.038),F,.012)
    with part("chest","mount"):
        for s in SIDES:
            x=s*.236
            hose([(s*.144,1.084,-.091),(x*.89,1.229,-.284),
                  (x*.91,1.404,-.32),(x,1.538,-.274),(x,1.605,.05),
                  (s*.252,1.513,.204)],.034,24,stuff=cushion)
            with face(x*.91,1.401,-.319,-s*33):
                slab(0,0,0,.081,.154,.067,mid,.018,.006)
                strip(0,.017,-.031,.057,.075,.019,joint,.008)
                strip(0,.017,-.041,.059,.039,.01,ochre,.007)
                bolt((0,-.051,-.036),F,.012)
        with face(0,1.382,-.376):
            slab(0,0,0,.207,.132,.025,graph,.029,.007)
            legend("82",0,.005,-.013,.081)
            for x in SIDES:
                cap((x*.089,.003,-.013),F,.007)
        for i in range(3):
            low(0,1.103+.039*i,-.107,.342,.036,.211,vent,.061,.006)


def footwear(s,k):
    with part("foot"+k,"tread"):
        for i in range(7):
            z=-.266+i*.061
            for j in SIDES:
                with face(j*.069,-.109,z,j*17):
                    low(0,0,0,.131,.046,.041,joint,.011,.006)
        for j in SIDES:
            with face(.141*j,-.014,-.217,-90*j):
                strip(0,0,0,.125,.079,.029,graph,.013)
                for a in SIDES:
                    bolt((.041*a,0,-.015),F,.011)
            with face(.129*j,.016,.092,-90*j):
                hub((0,0,0),F,.057,mill,6)
        low(0,-.011,.142,.267,.113,.093,cast,.036,.017)
        strip(0,-.016,.19,.201,.076,.018,stripe,.008)
        for i in range(4):
            with face(0,.066+.009*i,-.255+i*.039,0,-12):
                strip(0,0,0,.19,.034,.027,vent,.009)
        strip(0,.009,-.327,.184,.058,.019,ochre,.008)
        for a in SIDES:
            bolt((.071*a,.009,-.337),F,.009)
    with part("shin"+k,"gearbox"):
        slab(0,-.048,-.155,.192,.192,.073,team,.054,.019)
        for j in SIDES:
            hub((j*.111,-.048,-.119),(j,0,0),.052,cast,6)
            bolt((j*.062,-.067,-.194),F,.012)
        strip(0,-.002,-.191,.119,.019,.016,steel,.006)
        with face(0,-.276,-.143,0,-2):
            crown(O,[(-.043,.107,.187,.021),(.031,.176,.251,.048)],team,r=.011)
            for y in (-.08,.083):
                cap((0,y,-.046),F,.013)
        for y,r in ((-.168,.16),(-.376,.151)):
            tube(r,.047,(0,y,0),hole=r-.031,sides=64,round=.007,stuff=graph)
            with face(s*(r-.007),y,0,-90*s):
                slab(0,0,0,.088,.062,.034,cast,.013,.006)
                bolt((0,0,-.021),F,.013)
        for j in SIDES:
            pin((j*.062,-.156,.133),(j*.062,-.424,.116),.021,vent)
            tube(.028,.081,(j*.062,-.246,.132),sides=32,round=.004,stuff=piston)
    with part("fore"+k,"ram"):
        for i in range(3):
            tube(.131,.019,(0,-.329-.025*i,0),hole=.104,sides=56,round=.005,stuff=mid)
        for j in SIDES:
            with face(.134*j,-.232,0,-90*j):
                slab(0,0,0,.167,.208,.043,team,.038,.011)
                for a in SIDES:
                    bolt((0,a*.077,-.023),F,.014)
                strip(0,0,-.023,.103,.053,.014,stripe,.007)
    with part("leg"+k,"sleeves"):
        tube(.168,.058,(0,-.288,0),hole=.135,sides=72,round=.008,stuff=cushion)
        with face(.161*s,-.234,.006,-90*s):
            slab(0,0,0,.141,.202,.067,graph,.021,.011)
            slab(0,.066,-.034,.143,.096,.035,vent,.02,.009)
            cap((0,.047,-.056),F,.016)


def service_kit():
    # Air yoke and a protected pressure dial near the wearer's right hand.
    with part("chest","service"):
        slab(.372,1.581,.177,.201,.159,.286,vent,.04,.015)
        pin((.297,1.55,.218),(.514,1.564,.196),.054,mill)
        hub((.507,1.564,.196),(1,0,0),.085,bronze,6)
        conduit([(.279,1.553,-.345),(.398,1.555,-.307),(.47,1.539,-.21),
                 (.514,1.526,.052),(.477,1.559,.152)],.027)
        conduit([(.512,1.546,.233),(.491,1.526,.356),(.423,1.484,.421),
                 (.362,1.478,.437),(.297,1.474,.412)],.021)
        for a in (-1,1):
            with face(a*.24,1.561,-.407,-a*39):
                tube(.051,.075,(0,0,.013),"Z",round=.007,sides=48,stuff=bronze)
                bank((0,0,-.028),F,.058,6)
                tube(.037,.014,(0,0,-.031),"Z",sides=48,stuff=joint)
                for j in range(4):
                    strip(0,-.021+j*.014,-.041,.056,.006,.009,steel,.002)
        with face(.505,1.756,-.127):
            pin((.072,0,.044),(.072,.007,-.006),.034,vent)
        for i in range(7):
            with face(.46,1.659,-.12):
                x=-.13+.048*i
                bolt((x,.031,-.018),F,.008)
        with face(.584,1.732,.122,-90):
            slab(0,0,0,.427,.102,.052,vent,.02,.008)
            strip(0,0,-.029,.296,.062,.013,graph,.007)
            legend("SHAFT 3",0,0,-.036,.031)
            for a in SIDES:
                bolt((a*.178,0,-.031),F,.012)
    with part("chest","spine"),move(REEL):
        for j in range(20):
            with move(turn(18*j,"Z")):
                cap((0,.259,-.151),F,.007)
        pin((-.148,-.026,-.226),(-.148,-.026,-.267),.02,steel)
        for j in range(4):
            tube(.025,.006,(-.148,-.026,-.203-.013*j),"Z",sides=36,stuff=vent)
    with part("head","helmet"):
        # Sectioned top guard bridging the handle stud to the bonnet seam.
        for a in (0,90,180,270):
            with face(0,0,0,a):
                hose([(0,.296,.049),(0,.288,.117),(0,.247,.217),(0,.189,.272)],
                     .009,24,stuff=bronze)
        with face(0,.071,.311,180):
            slab(0,0,0,.165,.091,.036,bronze,.019,.005)
            strip(0,0,-.019,.137,.066,.009,graph,.006)
            legend("82",0,0,-.024,.039)
    with part("hips","cockpit"),face(.454,.948,.127,-90):
        for x in (-.107,.108):
            pin((x,-.048,.016),(x,.034,.016),.009,mid)
        for a in SIDES:
            for b in SIDES:
                bolt((a*.079,b*.026,.003),F,.005)
    with part("drill","ram"):
        for s in SIDES:
            # Magazine depth marks and sprung catch.
            with face(.113*s,.119,-.234,-90*s):
                for a in SIDES:
                    pin((a*.192,-.036,-.009),(a*.192,.048,-.009),.007,piston,20)
                for i in range(9):
                    x=(i-4)*.029
                    strip(x,-.055,-.021,.014,.013 if i%2 else .02,.008,steel,.003)
        bank((0,.082,-.757),F,.123,10)
    with part("drum","ram"):
        for s in SIDES:
            with axis((.139*s,0,0),(s,0,0)):
                def snub():
                    strip(0,.002,.063,.018,.017,.022,ochre,.003)
                repeats(12,"Y",snub)
    for s,k in SIDES_NAMED:
        with part("hand"+k,"cockpit"):
            ball((.117,.141,.115),(.102*s,-.009,.079),sides=40,stuff=cushion)
            for i in range(4):
                pin((s*.114,-.051+.029*i,.034),(s*.124,-.051+.029*i,.106),.011,vent,20)
        with part("leg"+k,"sleeves"):
            for j in range(3):
                tube(.144-.003*j,.023,(0,-.405-.028*j,0),sides=64,
                     hole=.091,round=.006,stuff=joint if j!=1 else vent)
            for i in range(5):
                with face(0,-.295,0,24*i-48):
                    cap((0,0,-.166),F,.01)
            with face(s*.169,-.229,.006,-90*s):
                for a in SIDES:
                    bolt((a*.039,-.054,-.027),F,.009)
        with part("fore"+k,"ram"):
            with face(s*.102,-.019,.008,-90*s):
                tube(.091,.041,along="Z",sides=56,round=.007,stuff=graph)
                hub((0,0,-.023),F,.077,mid,6)
            for j in range(4):
                tube(.112+.006*j,.021,(0,-.046-.021*j,0),sides=56,
                     hole=.089,round=.005,stuff=joint)
            for y in (-.129,-.296):
                tube(.145,.028,(0,y,0),hole=.125,sides=64,round=.006,stuff=vent)
            with face(s*.152,-.231,0,-90*s):
                for a in SIDES:
                    pin((a*.051,.053,0),(a*.051,-.053,0),.008,steel,20)
        with part("arm"+k,"sleeves"):
            tube(.14,.023,(0,-.308,0),sides=64,hole=.12,round=.006,stuff=cushion)
            tube(.147,.017,(0,-.276,0),sides=64,hole=.118,round=.005,stuff=mid)
            with face(.145*s,-.181,0,-90*s):
                slab(0,0,0,.129,.127,.031,vent,.039,.008)
                slab(0,0,-.019,.103,.101,.017,team,.027,.004)
                for a in SIDES:
                    cap((0,.039*a,-.029),F,.007)
        with part("shin"+k,"gearbox"):
            for y,r in ((-.178,.164),(-.373,.152)):
                for j in range(8):
                    with face(0,y,0,45*j+22.5):
                        cap((0,0,-r+.004),F,.011)
            with face(.14*s,-.25,0,-90*s):
                slab(0,-.016,0,.141,.159,.041,vent,.028,.009)
                for i in range(4):
                    strip(0,.024-.027*i,-.021,.093,.014,.012,mid,.005)
            for a in SIDES:
                pin((a*.086,-.117,-.163),(a*.086,.024,-.163),.009,graph,24)
            with face(0,-.274,-.185):
                strip(0,0,0,.082,.068,.009,vent,.008)
                legend(k.upper(),0,0,-.005,.039)
        with part("foot"+k,"tread"):
            for j in SIDES:
                with face(.143*j,-.056,-.029,-90*j):
                    slab(0,0,0,.216,.06,.024,vent,.009,.004)
                    for a in SIDES:
                        bolt((a*.077,0,-.012),F,.01)
            for j in range(4):
                strip((j-1.5)*.029,.004,-.338,.016,.034,.009,graph,.004)
            for j in range(5):
                low(0,-.112,.143-j*.088,.232,.035,.046,joint,.011,.004)
