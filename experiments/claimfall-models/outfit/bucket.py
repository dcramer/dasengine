"""Bucket. The wardrobe department's one and only line infantry costume."""
from _hardware import *
from _bucket_motion import part,REST,CLIPS,motion


def tin(a,y):
    r=.155-.136*y+.002*sin(7*a+4*y)
    return (r*sin(a),y,-r*cos(a))


def helmet():
    with part("pail","lens"):
        # Tin snips leave unequal lips.
        for b,t in ((-.177,-.028),(.029,.157)):
            grid("tin",144,18,lambda u,v:tin(tau*u,b+(t-b)*v),zinc,True,.002)
        grid("cheeks",120,8,lambda u,v:tin(.805+(tau-1.61)*u,-.029+v*.059),zinc,depth=.002)
        for i in (-1,1):
            hose([tin(a*.05,i*.029) for a in range(-16,17)],.006,12,stuff=tape,smooth=2)
            pin(tin(.802*i,-.03),tin(.802*i,.03),.006,tape)
            ball((.025,.033,.033),(i*.175,-.114,0),stuff=zinc)
        for y,r,h in ((-.174,.18,.016),(.153,.136,.011),(-.09,.168,.009),(.108,.14,.009)):
            tube(r+.005,h,(0,y,0),hole=r-.006,sides=128,round=h*.41,steps=4,stuff=zinc)
        tube(.134,.009,(0,.15,0),sides=112,stuff=zinc)
        tube(.117,.009,(0,.155,0),hole=.109,sides=112,stuff=zinc)
        hose([(-.185*cos(i*pi/36),-.114-.113*sin(i*pi/36),-.146*sin(i*pi/36))
              for i in range(37)],.0044,16,stuff=steel,smooth=3)
        pin((-.052,-.226,-.145),(.052,-.226,-.145),.013,strap)
        tube(.069,.018,(0,-.096,-.166),"Z",hole=.056,sides=80,stuff=steel)
        ball((.12,.12,.112),(0,-.096,-.166),stuff=black,sides=48)
    with part("head","actor"):
        ball((.271,.318,.247),(0,-.016,-.018),stuff=ink,sides=64)
        for s in SIDES:
            x=s*.036
            ball((.044,.018,.015),(x,0,-.135),stuff=cream)
            ball((.017,.018,.009),(x+.003,0,-.141),stuff=black)
            pin((x-.024,.012+.007*s,-.134),(x+.024,.012-.007*s,-.13),.007,strap)
        tube(.097,.22,(0,-.17,.016),stuff=black)


def carton():
    with part("chest","carton"):
        for s in SIDES:
            slab(0,1.285,s*.168,.551,.47,.008,paper,.006,.001)
            slab(s*.271,1.169,0,.009,.24,.333,paper,.006,.001)
            with face(0,1.515,.171*s,0,-s*98):
                slab(0,-.101,0,.534,.207,.008,poster,.004,.001)
            with face(s*.267,1.517,0),move(turn(s*54,"Z")):
                slab(0,-.071,0,.008,.14,.327,paper,.004,.001)
            slab(0,1.11,s*.174,.534,.086,.001,poster,.005,.0003)
            cushion_pad(s)
            slab(0,1.35,s*.251,.544,.047,.009,strap,.01,.002)
            slab(s*.274,1.35,0,.012,.048,.498,strap,.004,.002)
        loft([(1,.161,.102),(1.22,.197,.148),(1.469,.25,.143),(1.56,.191,.114)],shirt)
        with face(.01,1.248,.351):
            loft([(-.202,.175,.101),(-.187,.184,.107),(.175,.204,.122)],cream,7,88)
            low(0,.211,0,.428,.09,.267,lid,.038,.013)
            low(0,.174,0,.42,.016,.265,black,.039,.004)
            for s in SIDES:
                slab(s*.137,0,.115,.034,.406,.013,strap,.006,.002)
            hose([(-.091,.212,.121),(-.155,.47,.075),(-.134,.513,.087),(.133,.506,.086),
                  (.137,.484,.073),(-.004,.362,.081),(.014,.298,.08),(.051,.311,.08)],
                 .004,12,stuff=steel)


def clothes(s,k):
    for b,h,r in (("arm",.358,.087),("fore",.348,.073),("leg",.487,.114),("shin",.496,.098)):
        with part(b+k,"cloth"):
            mat=pants if b in ("shin","leg") else shirt
            def point(u,v):
                a=tau*u
                rad=r*(1.09-.21*v)+.009*sin(24*v+2*sin(2*a+v*4))+.004*sin(53*v-3*cos(a))
                return (rad*cos(a),-v*h,rad*sin(a))
            grid("sleeve",64,60,point,mat,True,cap=True)
            ball((r*2,r*2,r*2),stuff=mat)
            if b=="shin":
                grid("bottle",64,30,lambda a,v:(.117*sin((a-.5)*2.87),
                    -.133+.241*v,-.016-.117*cos((a-.5)*2.87)),pop,depth=.004)
                for y in (-.088,.056):
                    tube(.12,.022,(0,y,0),hole=.112,sides=64,stuff=duct)
                tube(.108,.224,(0,-.371,0),sides=64,round=.01,stuff=rubber if s>0 else black)
                tube(.119,.032,(0,-.259,0),sides=72,stuff=gold if s>0 else rubber)
    with part("hand"+k,"glove"):
        ball((.162,.196,.132),(s*.014,0,.018),stuff=mitt,sides=48)
        ball((.082,.116,.079),(-s*.056,.022,.028),stuff=mitt)
    with part("foot"+k,"boot"):
        m=rubber if s>0 else black
        low(0,-.11,-.062,.192,.044,.416,black,.074,.014)
        loft([(-.096,.097,.199,-.063),(-.057,.1,.203,-.061),(-.018,.095,.189,-.061),
              (.023,.091,.131,-.012),(.096,.086,.098)],m,2.91,64,.014)


def blower():
    with part("blower","motorhouse"):
        for r,d,m in ((.162,.176,shell),(.128,.213,black),(.096,.238,shell)):
            tube(r,d,(0,-.029,-.173),"X",sides=84,round=.016,steps=6,stuff=m)
        pin((0,-.113,.032),(0,.086,.032),.024,black)
        pipe([(0,-.09,-.047),(0,-.083,.096),(0,.122,.096),(0,.136,-.159),(0,.085,-.185)],
             .023,.054,16,black)
        low(0,-.171,-.123,.158,.091,.246,cream,.041,.019)
        tube(.079,.293,(0,.019,-.388),"Z",sides=76,round=.012,stuff=black)
        tube(.06,.566,(0,.019,-.767),"Z",hole=.055,sides=92,round=.002,stuff=cream)
        tube(.071,.058,(0,.019,-1.038),"Z",hole=.055,sides=92,stuff=duct)
        for z in (-.489,-.536,-.586,-.616):
            tube(.083+.028*(z+.49),.055,(0,.019,z),"Z",sides=80,
                 stuff=tape if z>-.59 else duct)
        pin((-.016,.026,-.414),(-.016,-.161,-.414),.022,black)
        with face(0,.092,-.408):
            slab(0,.046,0,.08,.092,.126,paper,.004,.002)
            tube(.043,.146,(0,.108,0),"Z",hole=.034,sides=50,stuff=paper)
        for s in SIDES:
            for i in range(8):
                with face(s*.109,-.029,-.173),move(turn(i*45,"X")):
                    slab(0,.077,0,.01,.062,.019,black,.007,.004)
    with part("starter","handle"):
        pin((0,-.05,0),(0,.05,0),.015,black)
    with part("cord","line"):
        pin(O,(.251,-.181,.107),.003,strap)


def costume():
    helmet()
    carton()
    with part("hips","seat"):
        ball((.409,.294,.31),(0,.979,.024),sides=64,stuff=pants)
    for s,k in SIDES_NAMED:
        clothes(s,k)
    blower()


with hardware():
    make("bucket",REST,CLIPS,motion,costume)
