"""Self-rescuer, cage, lunch pail and weighted boots of the deep crew."""
from _shaft_parts import *


def canary():
    with part("chest","cockpit"),face(0,1.298,.548,180):
        tube(.14,.056,sides=80,round=.009,stuff=vent)
        for r,h in ((.143,.022),(.135,.067),(.135,.242),(.072,.328)):
            tube(r,.011,(0,h,0),hole=r-.009,sides=80,round=.003,stuff=trimring)
        for j in range(18):
            with face(0,0,0,j*20):
                hose([(0,.018,-.128),(0,.212,-.128),(0,.263,-.123),
                      (0,.311,-.089),(0,.341,-.021)],.0044,16,stuff=trimring,smooth=6)
        tube(.046,.029,(0,.339,0),sides=36,round=.006,stuff=mid)
        pin((0,.323,0),(0,.419,0),.012,steel)
        pin((-.133,.092,0),(.133,.092,0),.008,copper)
        for s in SIDES:
            pin((s*.018,.09,0),(s*.018,.137,.005),.0047,copper,16)
            pin((s*.018,.092,-.019),(s*.018,.091,.019),.0042,trimring,16)
        ball((.131,.102,.087),(0,.164,0),turn=(0,0,21),sides=40,stuff=ochre)
        ball(.084,(.039,.21,-.002),sides=40,stuff=ochre)
        for s in SIDES:
            ball(.012,(.059,.221,.032*s),sides=20,stuff=joint)
            ball((.098,.058,.023),(-.015,.16,s*.036),turn=(0,0,24),sides=36,stuff=ochre)
            for j in range(3):
                pin((-.061,.131+.009*j,.034*s),(-.013,.166+.005*j,.045*s),
                    .0031,trimring,12)
        crown((.065,.211,0),[(0,.033,.023,.006),(.036,.006,.005,.002)],trimring,"X",.001)
        crown((-.044,.147,0),[(-.065,.042,.014,.005,0,-.031),(0,.028,.021,.005)],ochre,"X",.002)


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
