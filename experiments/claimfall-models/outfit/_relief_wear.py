"""Damage mapped to this wearer's contact points in the original fitting frames."""
from _relief import *
import _field_repairs as shop


def pressed():
    # Damage crosses the outer shell, liner and fittings. Do not dent the
    # underlying skeleton. The wear follows the reshaped surface afterwards.
    for o in art._all():
        k=o["bone"]
        skin=o["skin"]
        if k=="shell.r":
            def wall(p):
                shop.beat(p,(.503,1.647,-.263),(.119,.107,.118),(-.003,-.007,.028))
                shop.beat(p,(.484,1.638,-.239),(.053,.044,.093),(0,.003,-.012))
                shop.beat(p,(.607,1.572,.121),(.081,.119,.087),(-.022,0,-.019))
                shop.beat(p,(.412,1.566,-.291),(.068,.033,.046),(0,.007,-.012))
            shop.form(o,I,wall)
            shop.grind(o,(.51,1.485,-.251),(1,-.92,-.56))
        if k=="chest" and skin in ("ram","bib"):
            def bib(p):
                shop.beat(p,(.193,1.382,-.331),(.092,.07,.07),(-.004,.003,.016))
                shop.beat(p,(-.211,1.521,-.336),(.083,.12,.07),(.008,0,.012))
            shop.form(o,I,bib)
        if k.startswith("foot"):
            s=-1 if k.endswith("l") else 1
            def tread(p):
                x,y,z=p.T
                heel=np.clip((z-.045)*9,0,1)
                toe=np.clip((-.112-z)*6,0,1)
                wear=np.clip(.47+s*3.9*x,0,1)
                y+=np.clip(1-y/.061,0,1)*wear*(.021*heel+(.016 if s>0 else .007)*toe)
                shop.beat(p,(.083*s,.139,-.262),(.111,.061,.074),(-.004*s,-.009,.014))
            shop.form(o,shoe(s),tread)
        if k.startswith("shin") and skin.startswith("leg"):
            # Make clearance behind the knee cap for the compressed liner.
            def clearance(p):
                x,y,z=p.T
                z+=.046*np.clip((y-.287)/.063,0,1)*np.clip((-z-.096)/.052,0,1)
            shop.form(o,leg_frame(k),clearance)
        if k.startswith("shin") and skin=="ram":
            s=-1 if k.endswith("l") else 1
            def dent(p):
                shop.beat(p,(.029*s,.44,-.218),(.09,.082,.08),(0,.001,.021 if s>0 else .011))
                shop.beat(p,(-.095*s,.154,-.156),(.071,.078,.088),(.013*s,.002,.011))
            shop.form(o,leg_frame(k),dent)


def shoe(s):
    return T((s*.292,0,.055+s*.092)) @ turn(-16*s,"Y")


def leg_frame(k):
    ankle=REST["foot"+k[-2:]][1].translation
    knee=REST[k][1].translation
    return T(ankle) @ art._facing(knee-ankle)


def torn_knee(k,plate):
    with fitting(k,"ram"),move(leg_frame(k)):
        face=shop.projection(plate,leg_frame(k))
        # Slipped onto the right knee. A cold crack runs from the top lip
        # to the inside cutout and forks below the old weld.
        for path in [[(.046,.521),(.023,.494),(.026,.485),(-.011,.456),
                      (-.008,.441),(-.042,.413),(-.039,.403),(-.072,.384),(-.076,.374)],
                     [(-.042,.413),(-.018,.396),(-.02,.38)]]:
            for a,b in zip(path,path[1:]):
                shop.rub(face,a,b,.005,1,(shop.under,dark,joint),.029)
        def band(u,v):
            x=(u-.5)*.167
            y=.452+.33*x+.038*(v-.5)
            return face(x,y,.007+.001*sin(96*x))
        surface("crack stop",38,10,band,mid,.011)
        for s in SIDES:
            seam([band(.5+s*.483,i/8)+V(F)*.005 for i in range(9)],.0052,F)
            seam([band(.5+s*(.24+i*.02),int(s>0))+V(F)*.005 for i in range(9)],.0044,F)
            pin(band(.5+s*.306,.5),face(s*.051,.452+.33*s*.051,.017),.009,shop.rubbed,16)
        for i in (0,1):
            seam([band(.393+.014*j,i)+V(F)*.005 for j in range(15)],.0037,F)


def old_plate():
    pressed()
    parts={o["bone"]:o for o in art._all() if o["skin"]=="ram"}
    torn_knee("shin.r",parts["shin.r"])
    areas={
        "shell.r":[(.338,1.563,.128,-.07,.016),(.421,1.644,.128,-.05,.032),
                   (.423,1.649,.086,-.035,.004),(.45,1.62,.052,-.022,.005),
                   (.362,1.685,.096,-.041,.007),(.391,1.734,.119,-.046,.018),(.477,1.552,.082,-.023,.022)],
        "chest":[(.235,1.49,-.068,-.114,.018),(-.22,1.47,.112,-.107,.013),
                 (.091,1.319,-.138,-.041,.018),(.189,1.377,-.073,-.041,.006)]}
    for k,marks in areas.items():
        with fitting(k,"ram"):
            point=shop.projection(parts[k])
            for j,(x,y,dx,dy,r) in enumerate(marks):
                shop.rub(point,(x,y),(x+dx,y+dy),r,j)
    # The carrying eye drags the crown against the shaft wall.
    crown=T((0,1.8,0)) @ turn(90,"X")
    with fitting("shell.r","ram"),move(crown):
        top=shop.projection(parts["shell.r"],crown)
        for x,z,r in ((.378,-.159,.024),(.493,-.11,.024),(.495,.023,.017),(.481,.037,.006)):
            shop.rub(top,(x,z),(x+.039,z+.126),r,x*11)
    for s,k in gait.SIDED:
        frame=leg_frame("shin"+k)
        with fitting("shin"+k,"ram"),move(frame):
            point=shop.projection(parts["shin"+k],frame)
            for j,(x,y,dx,dy,r) in enumerate([(-.113,.429 if s<0 else .402,.167,.009*s,.028 if s<0 else .013),
                    (-.082,.438,.052,.009,.004),(.061,.462,.051,.016,.013),(-.029,.499,.081,.008,.009 if s<0 else .003),
                    (-.087,.167,.159,-.028,.019),(-.117,.196,.061,-.028,.007),
                    (.074,.333,.034,-.08,.014)]):
                shop.rub(point,(x*s,y),(s*(x+dx),y+dy),r,s*2+j)
        toe=next(o for o in art._all() if o["bone"]=="foot"+k and o["skin"].startswith("press-toe"))
        with fitting("foot"+k,"ram"),move(shoe(s)):
            toe_point=shop.projection(toe,shoe(s))
            for i,(x,y,l) in enumerate([(-.114,.123,.12),(-.063,.149,.087),(.041,.114,.053)]):
                shop.rub(toe_point,(x*s,y),(s*(x+l),y+.008),(.009-i*.002)*(1 if s>0 else .48),i,(shop.scuff,shop.rubbed))
            if s>0:
                # Two runs follow the drainage channels between tread bars.
                for z in (-.224,-.17):
                    for j in (-1,1):
                        y=.206 if z<-.2 else .223
                        def loop(a):
                            return (.152*math.copysign(abs(sin(a))**.51,sin(a)),
                                .019+(y-.019)*(.5+.5*math.copysign(abs(cos(a))**.76,cos(a))),
                                z+j*.004+.004*sin(3*a+j))
                        hose([loop(i*tau/52) for i in range(53)],.0047,12,stuff=shop.rubbed,smooth=2)
                shop.twist([(.14,.138,-.227),(.153,.115,-.204),(.152,.11,-.166),
                            (.147,.104,-.129)],.008,.023,shop.rubbed,2)


def hose_fix(point):
    # A split beneath a wrapped boot, tightened at both sound ends.
    for i in range(12):
        t=1.51+.077*i
        with axis(point(t),point(t+.03)-point(t-.03)):
            tube(.04+.001*cos(i),.019,hole=.032,sides=42,round=.001,stuff=strap)
    for t in (1.619,2.23):
        with axis(point(t),point(t+.03)-point(t-.03)):
            tube(.044,.017,hole=.037,sides=48,round=.001,stuff=steel)
            pin((.044,0,-.016),(.044,0,.016),.008,mid,16)
            bolt((.044,0,.017),B,.006)


def sleeve():
    a,e,_,_,_=gait.ARMS[".r"]
    with fitting("arm.r","ram"),move(T(a) @ art._facing(e-a)):
        def patch(x,y,h):
            t=x/.124+5.38
            r=.126+h
            return (r*sin(t),.613*(e-a).length+y,-r*cos(t))
        shop.darn(patch,.145,.072,.011)
    for s,k in gait.SIDED:
        _,e,rest,_,_=gait.ARMS[k]
        with fitting("fore"+k,"ram"),move(T(e) @ art._facing(rest)):
            shop.fray(.128 if s<0 else .111,rest.length-.024,.031,2.8 if s>0 else 3.62,.56)


def pipe_gouges():
    _,e,rest,_,_=gait.ARMS[".l"]
    with fitting("fore.l","ram"),move(T(e) @ art._facing(rest)):
        def cast_point(x,y,d):
            a=x/.149
            r=.1495+d
            return (r*sin(a),y,-r*cos(a))
        for i,(x,y,length,r) in enumerate([(.04,.245,.172,.022),(.077,.224,.123,.006),
                   (.502,.252,.15,.018),(.48,.209,.061,.009),(.392,.206,.131,.012),
                   (.53,.292,.086,.006),(.752,.236,.158,.026),
                   (.736,.257,.108,.005),(.341,.262,.062,.008)]):
            shop.rub(cast_point,(x,y),(x+length,y-.031),r,i)
        for y in (.083,rest.length-.076):
            for j in range(6):
                with move(turn(j*60+9,"Y")):
                    tube(.009,.011,(0,y,-.161),"Z",sides=14,stuff=steel)
                    tube(.004,.005,(0,y,-.166),"Z",sides=6,stuff=dark)

def shroud():
    # Brush the same recognition band over the top cover as on the drill
    # pipe. Follow the actual shroud, including its longitudinal crown.
    frame=turn(90,"X")
    part=max((o for o in art._all() if o["skin"].startswith("press-barrel")),
             key=lambda o:max(v.co.y for v in o.data.vertices))
    point=shop.projection(part,frame)
    with fitting("carrier","ram"),move(frame):
        lines=[]
        for i in range(99):
            x=(i-49)*.00175
            h=.0018*sin(374*x)+.0009*cos(783*x)+.009*sin(33*x)
            a=-.726+.144*x+h
            b=-.513+.144*x+.49*h+.002*sin(859*x)
            lines.append(((x,a),(x,b),.0011))
        shop.strip("recognition",point,lines,brush,.0014,26)
        def top(x,z,h):
            return point(x,z,.002+h)
        for x,z,w,l in ((.073,-.71,.009,.15),(.065,-.688,.004,.081),
                        (-.057,-.65,.008,.105),(-.036,-.544,.002,.041)):
            shop.rub(top,(x,z),(x-.014,z+l),w,z*9)


def patina():
    # Pocket of carbonate where the wiping rag cannot reach under the lip.
    green=enamel("carbonate","437467",.77,.19)
    with fitting("head","ram"),move(BELL):
        for a,r in ((0,.193),(73,.124),(-73,.124)):
            with face(0,.022,0,a):
                for start,span in ((.17,1.06),(1.74,.95),(3.32,.72),(4.5,1.12)):
                    def fillet(u,v):
                        t=start+span*u
                        width=.002+(.011+.002*sin(131*t)+.002*cos(49*t))*sin(pi*u)**.61
                        rad=r*1.089+.0006*sin(77*t)+.001
                        return rad*cos(t),rad*sin(t),-.337+width*v
                    surface("oxide seam",64,3,fillet,green,.0026)
