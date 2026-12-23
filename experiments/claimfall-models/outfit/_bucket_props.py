"""Hero packaging, lunch, lawn care."""
from _hardware import *
from _bucket_motion import part


def sticker(width,height,lines,bar=False):
    slab(0,0,0,width,height,.002,cream,.003,.0007)
    for text,x,y,sz in lines:
        sign(text,(x,y,-.0016),sz,ink)
    if bar:
        for i in range(29):
            slab((i-14)*width*.024,-height*.299,-.0014,width*(.005+.004*((i*i+3*i)%5)),
                 .165*height,.001,ink,.00023,.00011)


def peg():
    # A sprung maple peg traps the aerial against the handle.
    for s in SIDES:
        with face(0,0,s*.0095,0,s*6):
            plate([(-.005,-.069),(.008,-.062),(.008,.055),
                   (.003,.064),(-.007,.044),(-.007,.01)],.022,along="X",round=.002,stuff=edge)
    hose([(.026*(i/80-.5),.009*cos(tau*i/10),.009*sin(tau*i/10))
          for i in range(81)],.00158,8,stuff=steel,smooth=2)
    for s in SIDES:
        pipe([(.012*s,0,0),(.014*s,.021,.015*s),(.014*s,.019,.022*s),
              (-.008*s,.019,.022*s)],.0017,.004,8,steel)


def cooler():
    with face(.01,1.248,.365):
        loft([(-.202,.175,.101),(-.187,.184,.107),(.175,.204,.122)],cream,7,88)
        low(0,.211,0,.428,.09,.267,lid,.038,.013)
        low(0,.174,0,.42,.016,.265,black,.039,.004)
        low(0,.192,0,.438,.017,.274,lid,.038,.005)
        low(0,-.189,0,.371,.025,.219,cream,.033,.006)
        for s in SIDES:
            slab(s*.137,0,.118,.034,.406,.013,strap,.006,.002)
            slab(s*.137,-.021,.129,.049,.057,.012,steel,.006,.003)
            slab(s*.137,-.025,.137,.035,.036,.007,strap,.006,.002)
            pin((s*.158,-.015,.141),(s*.115,-.015,.141),.004,steel,16)
            # Hinge knuckles and moulded handle pivot.
            pin((s*.158,.169,.131),(s*.083,.169,.131),.013,cream)
            pin((s*.19,.079,0),(s*.225,.079,0),.035,lid)
            pin((s*.22,.079,0),(s*.233,.079,0),.018,cream)
            slab(s*.215,.079,.073,.015,.033,.141,lid,.006,.005)
        slab(0,.08,.144,.437,.029,.018,lid,.009,.006)
        slab(0,.08,.146,.194,.039,.027,cream,.011,.007)
        for j in range(8):
            slab(.02*j-.07,.067,.158,.01,.009,.004,cream,.003,.001)
        with face(0,-.067,.119,180,-2),move(turn(-6,"Z")):
            sticker(.182,.103,[("ICE ONLY",0,.026,.016),("NO FILM",0,.003,.012)],True)
        with face(.097,.169,.138,180),move(turn(-11,"Z")):
            gaffer(.055,.122)
        # A kinked triangular coat hanger, with its twisted neck on top.
        hose([(-.097,.087,.151),(-.109,.276,.142),(-.197,.314,.132),
              (-.204,.342,.139),(-.006,.438,.129),(.184,.339,.132),
              (.186,.312,.132),(-.108,.304,.139)],.0041,12,stuff=steel,smooth=3)
        hose([(-.035,.424,.129),(-.004,.471,.13),(.035,.505,.131),
              (.016,.537,.131),(-.017,.529,.131),(-.023,.508,.132)],.0042,12,stuff=steel)
        with face(-.093,.137,.148,0,0),move(turn(10,"Z")):
            peg()


def carton():
    with part("chest","carton"):
        for s in SIDES:
            slab(0,1.285,s*.168,.551,.47,.008,paper,.006,.001)
            slab(s*.271,1.169,0,.009,.24,.333,paper,.006,.001)
            with face(0,1.535,.171*s,0,s*89):
                slab(0,-.061,0,.534,.123,.008,paper,.004,.001)
                slab(0,-.06,s*.004,.506,.108,.002,poster,.004,.0003)
            with face(s*.214,1.531,0),move(turn(s*38,"Z")):
                slab(0,-.071,0,.008,.14,.327,paper,.004,.001)
            slab(0,1.11,s*.174,.534,.086,.001,poster,.005,.0003)
            cushion_pad(s)
            slab(0,1.35,s*.263,.544,.047,.009,strap,.01,.002)
            slab(s*.274,1.35,0,.012,.048,.533,strap,.004,.002)
        loft([(1,.161,.102),(1.22,.197,.148),(1.469,.25,.143),(1.511,.158,.103)],shirt)
        # Fold the upper flap over the upholstery. Tape holds it to the belt.
        slab(0,1.533,-.223,.508,.007,.117,paper,.003,.001)
        with face(0,1.533,-.28,0,-3):
            cardboard(.507,.214)
            with face(-.098,-.099,-.008),move(turn(5,"Z")):
                sticker(.205,.123,[("HERO",0,.024,.035),("1 OF 1",0,-.008,.012)],True)
            for s in SIDES:
                with face(s*.201,-.193,-.007),move(turn(s*12,"Z")):
                    gaffer(.042,.099)
            for x in (.068,.137):
                slab(x,-.082,-.006,.009,.071,.003,ink,.001,.0005)
                plate([(-.022,0),(.022,0),(0,.03)],.002,(x,-.048,-.006),stuff=ink,round=.0007)
            slab(.103,-.118,-.006,.124,.009,.002,ink,.001,.0006)
        for s in SIDES:
            with face(s*.277,1.169,.012,-s*90):
                with move(turn(s*12,"Z")):
                    gaffer(.232,.076)
                sign("LARGE",(0,-.073,-.002),.023,ink)
        cooler()


def motor():
    for s in SIDES:
        with face(.122*s,-.029,-.173,-90*s):
            for r,hole,z,d,m in ((.097,.089,0,.009,shell),(.043,.038,-.003,.01,black),
                                 (.035,0,-.003,.011,black),(.024,0,-.009,.006,gold)):
                tube(r,d,(0,0,z),"Z",hole=hole,round=.002,sides=56,stuff=m)
            for i in range(4):
                with move(turn(90*i+13,"Z")):
                    tube(.0065,.012,(0,.092,-.006),"Z",sides=18,stuff=steel)
                    slab(0,.092,-.012,.009,.002,.001,black,.0004,.0002)
            for i in range(16):
                with move(turn(22.5*i,"Z")):
                    slab(.008,.064,-.002,.005,.052,.009,shell,.002,.001)
            for y in (-.016,0,.016):
                pin((-.014,y,-.012),(.014,y,-.012),.0024,black,12)
        with face(.092*s,-.029,-.173,-s*90):
            for i in range(7):
                with move(turn(16*i+30,"Z")):
                    slab(0,.143,0,.027,.009,.014,shell,.004,.002)
                    tube(.005,.008,(0,.143,-.008),"Z",sides=20,stuff=steel)
        with face(s*.091,-.168,-.072,-s*90):
            slab(0,0,0,.091,.061,.029,cream,.017,.004)
            for j in range(4):
                slab(.017,-.015+j*.011,-.016,.03 if j%2 else .019,.003,.003,ink,.0005,.0002)
    with face(.042,-.127,-.018,0,44):
        tube(.038,.038,sides=46,stuff=black)
        for i in range(16):
            with move(turn(22.5*i,"Y")):
                pin((0,-.013,.038),(0,.013,.038),.0038,black,12)
    hose([(.073,-.175,-.058),(.11,-.182,-.113),(.118,-.149,-.189),
          (.104,-.101,-.22),(.074,-.09,-.227)],.0055,12,stuff=gold)
    for j in range(5):
        tube(.075,.021,(0,.019,-.66-.022*j),"Z",hole=.056,sides=72,
             round=.003,stuff=tape if j<3 else duct)
    with face(0,.019,-.803,0,-3):
        tube(.065,.029,along="Z",hole=.055,sides=72,stuff=tape)
    with face(0,.019,-1.021):
        tube(.067,.018,along="Z",hole=.056,sides=72,stuff=cream)
    for i in range(2):
        tube(.067,.012,(0,.019,-1.05+i*.018),"Z",hole=.054,sides=72,stuff=tape)
    with face(.084,.019,-.566,-90):
        with move(turn(14,"Z")):
            gaffer(.204,.042)
    with face(.056,.146,-.415,-90):
        gaffer(.083,.138,tape)
    for j in (0,.014,.093):
        tube(.047,.009,(0,.20,-.467+j),"Z",hole=.034,sides=56,stuff=duct)
    for i in range(18):
        with move(T((0,.2,-.408)) @ turn(i*20,"Z")):
            pin((0,.038,-.072),(0,.038,.072),.002,edge,12)
