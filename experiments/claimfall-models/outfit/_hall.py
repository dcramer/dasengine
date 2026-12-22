"""Muster Hall 17. Coordinates are shared by the building and its walk mesh."""
from _bus import case,roll as ivory,graph,deck,cushion,visor,carbon,U,D,F,B
from _airframe import *
from _depot import sign
from _quarry import crown,channel,octagon,rim,stripe,handles,repeats
from _medlift_shop import save,derive

MASTER=Path.home()/".local/share/claimfall-models/muster-hall/muster-hall.blend"
Y=1.1
G=-5.58
LIP=V((0,Y,-6))
POST=V((2.35,Y,1.491))
mill=enamel("rolled","696e72",.47,1)
cast=enamel("cast","72777a",.48,1)
piston=enamel("machined","868882",.34,1)
vent=enamel("tempered","484e51",.51,1)
REST={"base":("",T((0,0,0))),"bridge":("base",T(LIP)),
      "spinner":("base",T(POST)),"die":("base",T((-4.55,4.91,5.79)))}
for s,k in SIDES_NAMED:
    REST["shutter."+k]=("base",T((8.563*s,1.719,.324)))
    REST["gate."+k]=("base",T((1.8*s,Y,G)))
    for j,d in SIDES_NAMED:
        code=k+d
        REST["leg."+code]=("base",T((9.04*s,3.46,5.82*j)))
        REST["pad."+code]=("leg."+code,T((9.166*s,.46,6.29*j)))
CLIPS={"open":75,"close":75,"launch":120,"dock":120,"press":84,"pass":48}


def motion(name,t):
    q={tag:Matrix.Identity(4) for tag in REST}
    door=ramp(t if name=="open" else 1-t,0,1) if name in ("open","close") else 0
    fly=(t if name=="launch" else 1-t) if name in ("launch","dock") else 0
    q["bridge"]=about(LIP,turn(109.25*ramp(fly,0,.43),"X"))
    q["base"]=T((0,2.35*ramp(fly,.29,.91),0))
    for s,k in SIDES_NAMED:
        tag="shutter."+k
        q[tag]=about(REST[tag][1].translation,turn(22.5*ramp(fly,.21,.36),"Y"))
        q["gate."+k]=T((s*3.625*door,0,0))
        for j,d in SIDES_NAMED:
            leg,pad="leg."+k+d,"pad."+k+d
            a,b=REST[leg][1].translation,REST[pad][1].translation
            q[leg]=about(a,turn(j*(33 if j<0 else 54)*ramp(fly,.43,.94),"X"))
            q[pad]=T(q[leg]@b-b)
    if name=="pass":
        q["spinner"]=about(POST,turn(120*ramp(t,.04,.98),"Y"))
    if name=="press":
        q["die"]=T((0,-.691*ramp(t,.11,.51)*(1-ramp(t,.58,.94)),0))
    return q


def animate(rig):
    actions(rig,REST,CLIPS,motion)


def slab(x,y,z,w,h,d,mat=mill,c=.07,r=.017):
    case((x,y,z),w,h,d,mat,c,r)


def low(x,y,z,w,h,d,mat=mill,c=.15,r=.023):
    plate(octagon(w,d,min(c,.42*w,.42*d)),h,(x,y,z),along="Y",round=r,steps=3,stuff=mat)


def bridge(simple):
    with bone("bridge"),group("bridge"):
        plate([(0,0),(-3,-1.10),(-2.74,-1.10),(0,-.21)],6.98,LIP,along="X",round=.009 if not simple else 0,stuff=deck)
        if simple:
            return
        with move(T(LIP) @ turn(-degrees(math.atan2(1.1,3)),"X")):
            for s in SIDES:
                slab(s*3.398,.04,-1.524,.143,.095,3.043,ochre,.024,.012)
            for i in range(11):
                slab(0,.006,-.198-i*.266,6.75,.026,.056,mid,.01,.007)


def room(simple):
    with group("frame"):
        # The lower cabin is set in from the raised power blocks. Light
        # can get all the way from either entrance into the signing bay.
        wall=slab if not simple else proxy
        wall(0,.834,1.14,13.29,.532,14.28,deck)
        wall(0,6.221,1.18,13.49,.758,14.53,vent)
        wall(0,3.518,8.054,13.39,4.98,.424,vent)
        wall(-6.43,3.512,1.444,.409,4.924,13.586,graph)
        for z,d in [(-4.052,2.39),(3.456,9.63)]:
            wall(6.43,3.512,z,.409,4.924,d,graph)
        wall(6.43,4.731,-2.103,.409,2.461,1.509,graph)
        for i in range(6):
            wall(6.777+i*.342,(6-i)*Y/12,-2.1,.343,(6-i)*Y/6,1.565,mid)
        for s in SIDES:
            # Two leaves slide into the pocket between the end walls.
            for z in (-5.161,-6.139):
                wall(s*5.306,3.515,z,3.413,4.961,.29,cast)
        wall(0,5.727,G,8.63,.935,1.299,cast)
        # Baffle behind the issue counter hides the reactor from the apron.
        wall(-1.262,3.464,2.39,10.057,4.817,.382,graph)
        wall(-1.134,1.648,.969,5.197,1.095,1.054,vent)
        wall(-1.134,2.205,.939,5.497,.146,1.202,mid)
        for s in SIDES:
            wall(2.35+s*.763,1.754,1.58,.178,1.31,.83,mid)
        if simple:
            wall(2.35,1.673,1.58,1.31,1.147,1.23,mid)
        for i in range(4):
            wall(-5.713,2.51,-4.296+1.503*i,1.148,2.82,1.465,vent)
        for x,z in [(-3.712,-2.34),(5.736,.034)]:
            wall(x,1.401,z,.761,.509,2.646,graph)
            if simple:
                wall(x,1.13,z,.672,.134,2.573,graph)
        wall(-4.55,1.61,5.79,2.59,1.02,2.569,cast)
        for s in SIDES:
            wall(-4.55+s*1.125,3.47,5.79,.44,4.82,2.105,vent)
        if simple:
            wall(0,3.475,5.838,3.413,4.75,3.427,cast)
            wall(-4.55,5.512,5.79,2.765,.736,2.463,cast)
    bridge(simple)
    for s,k in SIDES_NAMED:
        with bone("gate."+k),group("gate"):
            wall(s*1.801,3.151,G,3.6,4.087,.394,vent)
            if not simple:
                shutter(s)
    with bone("die"),group("die"):
        wall(-4.55,4.67,5.79,1.763,.799,1.857,mid)
        if simple:
            wall(-4.55,5.37,5.79,.708,.88,.708,mid)
        else:
            platen()
    if not simple:
        inside()


def proxy(x,y,z,w,h,d,mat):
    plate([(-w/2,-h/2),(w/2,-h/2),(w/2,h/2),(-w/2,h/2)],d,(x,y,z),round=0,stuff=mat)


def shutter(s):
    x=s*1.806
    slab(x,3.172,G-.182,3.453,3.917,.167,mill,.224,.042)
    for i in range(5):
        slab(x,1.911+.638*i,G-.271,3.051,.553,.063,cast,.103,.024)
    slab(x,1.43,G-.271,3.251,.257,.085,stripe)
    slab(s*.162,3.17,G-.214,.216,3.942,.189,mid)


def block(s):
    x=s*7.181
    with group("towers"):
        crown((x,0,0),[(-7.113,3.01,2.607,.513,0,4.18),(-6.229,4.644,3.351,.719,0,4.287),
                  (-5.951,4.659,3.555,.62,0,4.318)],cast,r=.113)
        crown((s*8.391,4.341,0),[(-6.238,2.612,3.043,.552),(-6.013,2.486,3.107,.486,s*.24,0),
              (-5.919,2.627,3.046,.472,s*.337,0),(-5.351,2.638,3.01,.456,s*.337,0),
              (-4.819,3.521,3.024,.517),(-3.662,3.337,3.081,.612),
              (-3.199,3.241,2.361,.582,0,.631),(-.97,3.241,2.361,.582,0,.631),
              (-.492,3.44,2.894,.571),(6.477,3.52,3.83,.714),(7.811,3.193,2.501,.498)],vent,r=.104)
        low(x,5.461,-6.219,3.522,.51,2.152,mid,.531,.069)
        low(x,5.387,-6.388,3.741,.297,2.07,graph,.561,.034)
        from _access import fairing,radiator
        fairing(s)
        radiator(s)
        crown((s*6.39,8.306,0),[(-7.311,1.29,1.006,.291),(-6.73,2.17,1.059,.343),
              (-2.696,2.18,.929,.318),(3.811,2.131,1.026,.31)],mill,r=.068)
        slab(x,7.513,-7.392,1.268,2.011,.389,graph,.27,.074)
        flanks(s)
        cooling(s)
        fittings(s)
        # Tall rear radiator box with a forward-canted mouth.
        crown((x,0,5.716),[(3.3,2.512,4.136,.658,s*.628,0),(4.107,3.326,5.371,.826,s*.806,0),
              (5.804,3.381,5.341,.729,s*.801,0),(6.594,4.917,5.442,.663),
              (8.966,4.873,5.464,.692),(9.471,4.419,4.818,.582)],cast,along="Y",r=.121)
        low(x,9.241,5.657,4.841,.614,5.371,graph,.867,.092)
        plate([(-1.897,0),(-1.856,.43),(.83,2.147),(1.68,2.147),(1.973,0)],
              3.721,(x,9.404,5.716),along="X",round=.089,steps=4,stuff=vent)
        with move(T((x,10.829,5.155)) @ turn(-32.6,"X")):
            slab(0,-.121,0,3.34,.263,3.279,joint)
            for i in range(5):
                with move(T((0,.171,-1.308+i*.626)) @ turn(-27,"X")):
                    slab(0,0,0,3.041,.141,.388,cast,.043,.039)
        # Free-standing fins guard the exhaust between the towers.
        plate([(-1.327,0),(-.381,4.307),(.217,4.307),(1.326,.16)],.651,
              (s*2.282,7.693,6.671),along="X",round=.097,steps=4,stuff=vent)
        low(s*2.282,7.132,6.679,1.24,1.672,3.371,cast)


def spine():
    with group("spine"):
        crown((0,0,0),[(-6.891,4.449,1.023,.351,0,5.943),(-6.005,6.83,2.251,.519,0,6.462),
            (-4.612,6.951,2.865,.62,0,6.863),(4.096,6.817,2.997,.68,0,7.092),
            (7.913,5.432,1.992,.414,0,6.892)],mill,r=.134)
        crown((0,0,0),[(-5.929,2.624,.54,.161,0,7.272),(-4.031,3.245,1.45,.245,0,8.15),
              (2.033,3.396,1.716,.375,0,8.157),(4.226,2.766,.49,.128,0,7.873)],graph,r=.092)
        lightwell()
        belly()
        slab(0,5.914,-6.91,3.723,.274,.187,graph,.127,.046)
        for s in SIDES:
            slab(s*4.073,6.851,.67,2.15,1.092,13.624,vent,.236,.07)
            slab(s*3.993,3.182,-6.263,.771,4.523,.468,graph,.179,.064)
            slab(s*3.978,3.218,-6.513,.299,3.841,.141,ochre)
        for j in range(6):
            slab(0,9.003,-2.667+j*.747,2.379,.16,.618,mill,.069,.033)


def gear(s,k,j,d):
    tag=k+d
    a=REST["leg."+tag][1].translation
    b=REST["pad."+tag][1].translation
    with bone("leg."+tag),group("gear"):
        carriage(s,a,b)
        pin(a,b,.378,graph,52)
        pin(a,a.lerp(b,.527),.553,cast,56)
        pin(b,b.lerp(a,.549),.298,piston,48)
        hub(a+V((s*.479,0,0)),(s,0,0),.738,mid,8)
    with bone("pad."+tag),group("feet"),move(T(b)):
        pad_detail()
        for r,y,h,mat in [(1.361,-.29,.34,dark),(1.55,-.121,.259,cast),
                       (1.221,.046,.184,vent),(.783,.15,.176,mill)]:
            tube(r,h,(0,y,0),sides=72,round=.046,stuff=mat)
        for n in range(4):
            with move(turn(90*n,"Y")):
                slab(0,-.17,1.495,.657,.561,.677,graph,.11,.064)


def engine(s):
    x=8.563*s
    z=.324
    with group("drive"):
        thruster(x,z)
        for y,r,w,m in [(3.533,1.332,.724,mill),(2.829,1.229,1.122,mid),
                        (2.408,1.419,.411,cast),(2.003,1.212,.612,vent),
                        (1.762,1.286,.262,ochre)]:
            tube(r,w,(x,y,z),hole=r-.32,sides=72,round=.047,stuff=m)
        tube(1.086,.172,(x,1.947,z),sides=64,stuff=carbon)
        with move(T((x,1.832,z))):
            repeats(8,"Y",lambda:sector(.502,.934,8,.093,bright))
    with bone("shutter."+("r" if s>0 else "l")),group("shutter"),move(T((x,1.719,z))):
        tube(.531,.097,hole=.441,sides=72,stuff=mid)
        tube(1.023,.09,hole=.903,sides=72,stuff=mid)
        repeats(8,"Y",lambda:sector(.501,.946,12.6,.079,graph))


def inside():
    with group("cabin"):
        interior_trim()
    with group("counter"):
        first_shift()
        issue()
        station()
        slab(-1.12,1.701,.421,4.923,.711,.094,mill)
        slab(-1.12,1.35,.39,4.744,.126,.057,ochre)
        slab(-1.52,3.913,2.135,4.711,2.288,.16,mill)
        slab(-1.52,3.913,2.028,4.491,2.066,.117,joint)
        shift_board()
        for x in (-4.115,1.409):
            pin((x,Y,1.823),(x,5.957,1.823),.13,vent)
        for x in (1.59,3.11):
            slab(x,2.425,1.581,.268,.251,.926,ochre)
        for z in (-4.63,-1.683,1.579,4.919):
            for s in SIDES:
                slab(s*2.683,5.783,z,2.642,.237,.626,vent)
                slab(s*2.683,5.65,z,2.3,.052,.388,led)
    with bone("spinner"),group("turnstile"):
        spindle()
        tube(.167,1.307,(POST.x,Y+.664,POST.z),sides=44,stuff=ochre)
        for y in (1.45,1.987):
            tube(.217,.193,(POST.x,y,POST.z),sides=44,stuff=graph)
            for i in range(3):
                with move(T((POST.x,y,POST.z)) @ turn(120*i,"Y")):
                    pin((0,0,.136),(0,0,.617),.048,piston)
    with group("works"):
        furnace()
        for y,r,w,m in [(1.339,1.727,.528,vent),(1.681,1.494,.322,cast),
                (2.043,1.264,.501,ochre),(3.329,.966,2.73,led),(4.767,1.373,.531,graph),
                (5.196,1.614,.369,cast),(5.656,1.249,.593,mill)]:
            tube(r,w,(0,y,5.838),sides=68,round=.054,stuff=m)
        for i in range(9):
            with move(T((0,3.429,5.838)) @ turn(40*i,"Y")):
                slab(0,0,1.084,.311,2.546,.251,vent)
        slab(-4.55,5.523,5.79,2.765,.736,2.463,ochre)
        tube(.491,.523,(-4.55,5.357,5.79),hole=.383,sides=52,stuff=mid)


def build(simple=False):
    name="muster-hall-walk" if simple else "muster-hall"
    art.BONES.clear()
    art.ENDS.clear()
    art.BONES.extend((k,p,tuple(m.translation)) for k,(p,m) in REST.items())
    if art._export.__name__=="_export":
        from functools import partial
        art._export=partial(save,master=MASTER,rest=REST,animate=animate,proxy=simple)
    with asset(name,bend=36),bone("base"):
        room(simple)
        if simple:
            with group("mass"):
                proxy(0,7.503,.412,5.021,2.162,13.073,graph)
                proxy(3.155,1.7,1.01,.167,1.25,1.237,mid)
                proxy(4.653,2.319,7.069,1.957,2.457,.89,graph)
                for s,k in SIDES_NAMED:
                    proxy(s*7.19,7.613,.503,4.356,3.277,14.815,graph)
                    for z,d in ((-4.947,3.021),(3.247,7.937)):
                        proxy(s*8.29,4.765,z,3.24,3.734,d,vent)
                    proxy(s*8.29,5.13,-2.1,3.24,2.755,2.694,vent)
                    proxy(s*8.563,2.432,.324,2.401,1.55,2.401,vent)
                    proxy(s*7.18,9.737,5.799,4.441,3.163,4.896,mid)
                    for j,d in SIDES_NAMED:
                        tag=k+d
                        with bone("leg."+tag):
                            proxy(s*9.04,1.973,j*6.05,.995,3.131,1.033,mid)
                        with bone("pad."+tag):
                            proxy(s*9.04,.316,j*6.29,2.771,.632,2.741,mid)
        else:
            from _access import scaffold,store
            spine()
            with group('service'):
                scaffold()
                store()
            for s,k in SIDES_NAMED:
                block(s)
                engine(s)
                for j,d in SIDES_NAMED:
                    gear(s,k,j,d)


def legend(word,x,y,z,h,mat=stencil):
    with move(T((x,y,z)) @ turn(180,"Y")):
        sign(word,(0,0,0),h,mat)


def flanks(s):
    x=7.181*s
    # Wraparound armour belts and upper service covers.
    for z in (-4.516,1.519):
        with move(T((x,7.212,z))):
            channel(-.124,.124,4.537,3.553,.624,.19,graph,.041)
        for j in SIDES:
            with move(T((x+j*1.656,8.889,z))):
                slab(0,0,0,.429,.177,.495,mid)
                bolt((0,.099,0),U,.087)
    with move(T((s*8.641,8.698,-1.507))):
        low(0,0,0,1.393,.328,5.16,vent)
        low(0,.121,0,1.291,.177,4.917,team)
        service_lid((0,.213,.759),U,.906,1.928,mill,eye=True)
        for j in range(6):
            slab(0,.219,-2.039+j*.159,.751,.096,.099,graph,.027,.021)
    with move(T((s*9.407,7.135,-1.575))):
        slab(0,0,0,.244,2.806,5.598,graph)
        crown((s*.09,0,0),[(-2.666,.24,1.651,.068,0,-.342),(-2.142,.375,2.615,.139),
                    (1.91,.346,2.641,.11),(2.676,.21,1.835,.092,0,.302)],team,r=.052)
        service_lid((s*.279,-.013,.834),(s,0,0),1.371,1.903,mill,eye=True)
        for i in range(6):
            slab(s*.277,-.536+.173*i,-1.056,.106,.107,1.144,graph)
    with move(T((s*9.568,6.926,5.925))):
        slab(0,0,0,.352,3.611,3.446,vent)
        hub((.121*s,0,0),(s,0,0),1.398,cast,10)
        tube(.902,.293,(.354*s,0,0),along="X",sides=68,hole=.745,stuff=mid)
        tube(.505,.336,(.357*s,0,0),along="X",sides=56,stuff=ochre)
    for j in range(3):
        y=8.699+j*.866
        tube(.289,.66,(s*2.283,y,6.093),along="Z",sides=44,stuff=graph)
        tube(.191,.077,(s*2.283,y,5.763),along="Z",sides=40,stuff=team)
    low(x,3.523,-6.679,3.642,.364,1.123,graph,.488,.047)
    for j in SIDES:
        slab(x+j*1.223,5.382,-7.377,.081,.476,.196,mid)
    with move(T((x,7.419,-7.576))):
        slab(0,0,0,1.019,1.57,.147,mid)
        slab(0,0,-.077,.822,1.348,.114,joint)
        for i in range(4):
            slab(0,-.435+.284*i,-.134,.691,.163,.174,vent)
    with move(T((s*9.893,4.368,1.019))):
        hose([(0,1.632,-3.416),(s*.446,.668,-3.256),(s*.529,.217,-2.616),
              (s*.535,-.146,-.44),(s*.521,.063,2.213),(0,1.285,4.431)],.201,28,stuff=joint)
        for z in (-2.454,1.843):
            pin((s*.537,.041,z),(0,.041,z),.292,ochre)


def first_shift():
    # Armoured counter with a recessed kick and an inventory terminal.
    for x in (-3.332,-2.211,-1.09,.031,1.152):
        slab(x,1.68,.366,.927,.641,.108,cast)
        slab(x,1.799,.305,.608,.074,.036,joint)
    pin((-3.712,2.194,.331),(1.446,2.194,.331),.062,ochre)
    with move(T((.613,2.294,.73)) @ turn(-16,"X")):
        slab(0,0,0,.733,.204,.504,graph)
        slab(0,.184,.136,.859,.499,.107,mid)
        slab(0,.198,.079,.752,.404,.045,visor)
        for i in range(3):
            slab(-.055,.109+.079*i,.054,.477-.063*i,.024,.012,led)
    # Lockers face the aisle. A front return at each edge carries the hinges.
    for i in range(4):
        z=-4.296+1.503*i
        with move(T((-5.133,2.507,z)) @ turn(-90,"Y")):
            channel(-.084,.114,1.439,2.797,.151,.117,cast,.023)
            slab(0,0,.028,1.278,2.61,.088,joint)
            if i%2==0:
                slab(0,0,-.134,1.294,2.557,.11,mill)
                for j in range(5):
                    slab(0,.592+.111*j,-.195,.829,.052,.05,graph)
                handles((.447,-.336,-.183),(.447,.042,-.183),(0,0,-.092),.026)
                slab(0,.274,-.196,.547,.274,.031,graph)
                legend(str(i+1),0,.274,-.213,.174)
            else:
                suit()
    for x,z in [(-3.712,-2.34),(5.736,.034)]:
        for j in SIDES:
            slab(x,1.204,z+j*1.086,.533,.219,.263,mid)
        for i in range(4):
            slab(x-.312+.204*i,1.693,z,.168,.094,2.674,mid)
        for j in SIDES:
            pin((x-.342,1.283,z+j*1.086),(x+.342,1.283,z+j*1.086),.112,cast)
    for s in SIDES:
        for i in range(4):
            z=-4.441+i*3.448
            pin((s*5.898,5.383,z),(s*5.898,5.988,z),.102,graph)
        pin((s*5.898,5.451,-5.1),(s*5.898,5.451,7.902),.169,cast)


def suit():
    from _access import issue_suit
    issue_suit()
    harness()
    # Unoccupied half-shells hanging on a drying yoke.
    pin((0,.194,0),(0,1.211,0),.111,mid)
    with move(T((0,0,-.272))):
        crown((0,0,0),[(-.216,.631,.381,.113),(.083,.756,.428,.124),
            (.551,.863,.544,.121),(.711,.587,.38,.107)],graph,along="Y",r=.051)
        ball((.491,.524,.51),(0,.844,0),sides=36,stuff=cast)
        ball((.396,.179,.208),(0,.847,-.176),sides=32,stuff=visor)
        for j in SIDES:
            ball((.371,.401,.463),(j*.408,.46,0),sides=32,stuff=dark)
            pin((j*.418,.437,0),(j*.489,-.219,-.079),.128,mid)
            pin((.173*j,-.128,0),(.207*j,-.967,-.034),.162,vent)
            tube(.184,.396,(.207*j,-.797,-.034),sides=28,round=.04,stuff=mill)
            slab(.207*j,-1.108,-.077,.339,.218,.522,graph)
        tube(.122,.377,(0,.241,-.225),along='Z',sides=32,stuff=cast)


def shift_board():
    legend("SHIFT 17",-1.487,4.568,1.968,.322,ochre)
    for j,label in enumerate(("A","B","C")):
        y=4.073-j*.397
        legend(label,.252,y,1.968,.189)
        legend(("0600","1400","2200")[j],-.72,y,1.968,.203)
        legend(("1415","2215","0615")[j],-2.177,y,1.968,.203)
        slab(-3.218,y,1.956,.273,.101,.047,led if j==0 else graph)


def lightwell():
    # Reinforced cheeks around the loading lights, and a slanted
    # designation plate visible over the roof from the flight line.
    with move(T((0,7.986,-5.229)) @ turn(-38,"X")):
        slab(0,0,0,2.581,.434,1.827,vent,.148,.061)
        slab(0,.224,0,2.391,.079,1.662,cast)
        with move(T((0,.267,0)) @ turn(-90,"X") @ turn(180,"Z")):
            sign("17",(0,0,0),1.04,stencil)
        for s in SIDES:
            for j in SIDES:
                bolt((s*1.046,.264,j*.694),U,.064)
    with move(T((0,6.417,-6.684))):
        slab(0,0,0,4.447,.607,.537,graph,.174,.059)
        legend("MUSTER",0,0,-.267,.39)
        for s in SIDES:
            for x in (1.796,1.935):
                bolt((x*s,0,-.267),F,.047)
            slab(s*1.073,-.477,-.321,.121,.317,.167,mid)
    for s in SIDES:
        for z in (-2.843,.38,3.647):
            with move(T((s*2.497,8.445,z))):
                slab(0,-.119,0,.854,.412,2.819,cast)
                pin((0,.09,-1.371),(0,.09,1.371),.067,graph,24)
                for d in (-1.141,1.141):
                    handles((-.258,.079,d),(.258,.079,d),(0,.126,0),.033,ochre)
        for j in range(3):
            with move(T((s*4.069,1.803+j*1.417,-6.538))):
                slab(0,0,0,.569,.274,.236,mid)
                bolt((s*.148,0,-.116),F,.051)
        pin((s*3.683,1.284,-6.228),(s*3.683,5.411,-6.228),.09,piston)
    # Return air plenum with rear inspection ports.
    for i in range(5):
        x=-4.809+i*2.405
        slab(x,3.517,8.349,2.239,4.536,.266,mill,.265,.044)
        slab(x,3.316,8.497,1.969,3.661,.159,vent,.199,.056)
        from _access import rear
        rear(i,x)
        for s in SIDES:
            bolt((x+.913*s,5.464,8.486),B,.079)
    for s in SIDES:
        pin((s*5.279,1.613,8.632),(s*5.279,5.516,8.632),.247,graph)
        for y in (1.818,4.23,5.331):
            tube(.368,.275,(s*5.279,y,8.632),sides=36,round=.04,stuff=mid)


def cooling(s):
    x=s*7.181
    with move(T((x,10.829,5.155)) @ turn(-32.6,"X")):
        for j in SIDES:
            slab(j*1.649,.142,0,.264,.371,3.397,cast,.077,.055)
            for z in (-1.237,0,1.237):
                bolt((j*1.648,.312,z),U,.062)
        for i in range(5):
            pin((-1.573,.125,-1.609+.626*i),(1.573,.125,-1.609+.626*i),.078,mid,20)
    # Cross-over pipe and removable access plate.
    with move(T((x,6.737,8.436))):
        slab(0,0,0,2.987,3.963,.287,vent,.361,.061)
        slab(0,0,.153,2.731,3.652,.131,mill,.241,.032)
        service_lid((0,.173,.211),B,1.957,2.086,mid,eye=True)
        for j in SIDES:
            for y in (-1.464,1.469):
                bolt((j*1.13,y,.221),B,.078)
    # Capped service ports and long gasket on the wing of the roof.
    with move(T((s*6.322,9.018,-2.772))):
        slab(0,-.13,0,1.124,.289,2.449,graph,.11,.04)
        service_lid((0,.013,0),U,.982,2.141,cast,eye=True)
        for j in SIDES:
            slab(.639*j,-.079,-.311,.09,.113,4.633,mid)
        for z in (-1.37,1.372):
            low(0,-.014,z,.912,.079,.154,ochre,.031,.013)
            for j in SIDES:
                bolt((j*.327,.022,z),U,.041)
    # Hinged return in the long top fairing, with a bulb seal and drain slots.
    with move(T((s*7.363,8.965,.187))):
        low(0,-.053,0,2.068,.12,1.278,graph)
        low(0,.001,0,1.937,.107,1.154,team)
        for j in SIDES:
            pin((.571*j,.046,.548),(.819*j,.046,.548),.058,cast,24)
            bolt((.791*j,.049,-.411),U,.048)
        for i in range(4):
            low(0,.047,-.34+i*.219,.976,.043,.093,vent,.033,.012)
    # Guide around the fin and a short marker facing aft.
    with move(T((s*2.282,10.437,6.937))):
        slab(0,0,.011,.773,1.534,.433,graph)
        slab(0,0,.156,.819,1.417,.272,cast)
        for j in SIDES:
            bolt((0,.523*j,.291),B,.086)
        slab(0,0,.297,.591,.207,.11,led)
    with move(T((x,4.317,-7.136))):
        slab(0,0,0,2.342,1.333,.218,vent,.16,.027)
        for j in range(6):
            slab(0,-.463+.183*j,-.127,1.944,.126,.221,mill)
        for j in SIDES:
            pin((j*1.326,-.519,.079),(j*1.326,.479,.079),.118,mid)
    for i in range(3):
        with move(T((s*10.431,4.484,1.442-i*1.513))):
            slab(-.169*s,0,0,.491,.596,.252,mid)
            bolt((s*.091,0,0),(s,0,0),.058)


def carriage(s,a,b):
    # The moving strut packs its hydraulic hose alongside the return ram.
    with axis(a,b-a):
        for y,r,w,m in ((.47,.584,.196,mid),(1.322,.614,.189,ochre),
                        (1.587,.578,.147,graph),(1.899,.424,.516,piston),
                        (2.393,.511,.243,mid),(2.713,.507,.498,graph)):
            tube(r,w,(0,y,0),sides=52,round=.026,stuff=m)
        for j in SIDES:
            pin((0,.673,j*.511),(0,2.644,j*.425),.111,mid,28)
            pin((0,1.613,j*.469),(0,2.164,j*.435),.129,piston,32)
            hose([(s*.313,.702,j*.341),(s*.429,.883,j*.556),
                  (s*.524,1.633,j*.499),(s*.471,2.202,j*.401),
                  (s*.347,2.616,j*.292)],.059,16,stuff=joint)


def pad_detail():
    def spur():
        slab(0,-.137,1.387,.523,.551,.599,mid,.103,.039)
        slab(0,.119,1.317,.454,.213,.536,cast,.066,.021)
        bolt((0,.21,1.273),U,.071)
        for j in SIDES:
            bolt((j*.354,.083,1.057),U,.063)
    repeats(4,"Y",spur)
    pin((-.631,.153,0),(.631,.153,0),.282,mid)
    for s in SIDES:
        hub((s*.623,.167,0),(s,0,0),.306,cast)


def thruster(x,z):
    with move(T((x,2.174,z))):
        def blade():
            plate([(-.213,1.131),(.206,1.131),(.145,1.303),(-.133,1.303)],
                  .664,(0,-.186,0),along="Y",round=.033,stuff=graph)
            bolt((0,-.509,1.21),D,.047)
        repeats(15,"Y",blade)
        tube(.478,.418,(0,-.378,0),sides=52,round=.032,stuff=graph)
        hub((0,-.531,0),D,.394,cast)


def issue():
    # A carbine laid out for collection, the number book and tethered stylus.
    with move(T((-1.738,2.527,.736)) @ turn(90,"Y")):
        from _rifle import rifle
        rifle()
    for x in (-2.516,-1.628):
        slab(x,2.439,.732,.102,.344,.144,graph)
        for j in SIDES:
            slab(x,2.498,.732+.131*j,.117,.443,.076,ochre)
    with move(T((-.527,2.296,.672)) @ turn(8,"Y")):
        slab(0,0,0,.626,.049,.449,graph)
        slab(0,.031,0,.589,.018,.421,enamel("ledger","cfc6ac",.83))
        for i in range(7):
            slab(0,.041,-.123+.047*i,.501,.002,.002,joint,.001,0)
        for i in range(4):
            with move(T((-.198,.042,.132-.047*i)) @ turn(90,"X") @ turn(180,"Y")):
                sign(("174","252","301","447")[i],(0,0,0),.021,joint)
            hose([(-.136,.042,.132-.047*i),(-.09,.042,.14-.047*i),
                 (-.101,.042,.124-.047*i),(-.036,.042,.137-.047*i),
                 (-.021,.042,.129-.047*i),(.006+.021*i,.042,.134-.047*i)],.0016,8,stuff=graph)
        pin((.017,.06,-.179),(.225,.06,-.036),.013,ochre,16)
        pin((.008,.06,-.186),(.057,.06,-.151),.015,mid,18)
        pin((.001,.06,-.191),(.018,.06,-.18),.005,steel,12)
        for j in SIDES:
            slab(j*.215,.051,.188,.076,.026,.055,mid,.006,.004)
        hose([(.22,.06,-.032),(.294,.088,-.014),(.372,.063,.097),(.359,-.003,.254)],.005,10,stuff=joint)
    for j in range(5):
        x=-3.332+1.121*j
        handles((x-.22,1.671,.306),(x+.22,1.671,.306),(0,0,-.084),.019)
        for s in SIDES:
            bolt((x+s*.337,1.479,.307),F,.023)
        legend(str(j+1),x,1.935,.306,.084)
    # Open bypass. Its short barrier is folded back flush to the post.
    slab(3.161,1.7,1.01,.122,1.153,1.177,ochre)
    for y in (1.429,2.091):
        tube(.104,.178,(3.14,y,1.519),sides=28,stuff=mid)
    slab(5.945,1.719,1.617,.248,1.223,.273,ochre)
    slab(4.582,1.124,1.631,2.619,.042,.228,stripe)
    # A second service approach from the side hatch.
    for j in SIDES:
        pin((6.282,Y,-2.104+j*.789),(6.282,3.582,-2.104+j*.789),.071,ochre)
    slab(6.196,3.696,-2.106,.12,.264,1.559,vent)
    slab(6.12,3.692,-2.104,.068,.076,1.238,led)


def spindle():
    with move(T(POST)):
        tube(.29,.076,(0,.074,0),sides=52,round=.017,stuff=mid)
        tube(.212,.126,(0,1.289,0),sides=52,round=.027,stuff=mid)
        hub((0,1.349,0),U,.164,mill)
        for i in range(3):
            with move(turn(120*i,"Y")):
                for y in (.35,.887):
                    tube(.084,.148,(0,y,.237),along="Z",sides=32,round=.009,stuff=cast)
                    tube(.054,.153,(0,y,.529),along="Z",sides=24,round=.006,stuff=ochre)
                    bolt((0,y+.082,.273),U,.021)
                pin((0,.35,.596),(0,.887,.596),.039,graph)


def furnace():
    at=V((0,0,5.838))
    with move(T(at)):
        for y in (2.164,2.531,4.146,4.688):
            tube(1.339,.114,(0,y,0),hole=.903,sides=74,round=.019,stuff=cast)
        for i in range(8):
            y=2.701+.177*i
            tube(1.027,.073,(0,y,0),hole=.917,sides=68,round=.009,stuff=mid)
        def fin():
            slab(0,3.312,1.171,.261,1.612,.221,graph)
            pin((0,2.631,1.289),(0,4.008,1.289),.073,piston,32)
            for y in (2.557,4.132):
                bolt((0,y,1.307),B,.056)
            slab(0,1.875,1.327,.539,.82,.439,cast)
            slab(0,1.873,1.554,.436,.691,.117,vent)
            bolt((0,1.881,1.623),B,.077)
        repeats(9,"Y",fin)
        for s in SIDES:
            hose([(s*.763,4.962,0),(s*1.856,4.964,.327),(s*2.012,4.247,.794),
                  (s*2.09,2.384,1.201),(s*1.6,1.642,1.108),(s*.909,1.458,.986)],.183,28,stuff=ochre)
    with move(T((-4.55,5.603,4.577))):
        slab(0,0,0,2.436,.611,.107,graph)
        legend("PRESS",0,0,-.054,.269)
    for s in SIDES:
        pin((-4.55+.987*s,2.01,4.687),(-4.55+.987*s,5.51,4.687),.121,piston)
        for y in (2.24,4.99):
            tube(.183,.337,(-4.55+.987*s,y,4.687),sides=40,stuff=ochre)
    slab(-4.55,2.148,5.707,1.758,.143,1.726,graph)
    # A split breast casting clamped onto the male half of the die.
    with move(T((-4.55,2.217,5.742))):
        low(0,.079,0,1.417,.174,1.144,piston)
        low(0,.159,0,1.278,.155,.964,graph)
        crown((0,0,0),[(.178,.811,.532,.171),(.433,.928,.61,.139),
              (.789,1.057,.712,.195),(.972,.93,.657,.186),(1.085,.668,.502,.15)],mill,along="Y",r=.046)
        for j in SIDES:
            crown((0,0,0),[(.34,.324,.221,.066,j*.221,-.241),
                       (.68,.501,.313,.113,j*.269,-.288),(.784,.529,.332,.116,j*.273,-.266),
                       (1.048,.287,.241,.087,j*.226,-.156)],team,along="Y",r=.048)
            with move(T((j*.503,.791,.03))):
                tube(.216,.175,along="X",sides=40,round=.021,stuff=graph)
                tube(.171,.211,hole=.129,along="X",sides=40,round=.017,stuff=piston)
            low(.571*j,.177,-.409,.117,.127,.318,ochre,.028,.019)
            bolt((.571*j,.24,-.487),U,.033)
        for y in (.27,.371):
            low(0,y,-.253,.731,.077,.182,cast)
        hub((0,.624,-.444),F,.166,cast)
        tube(.307,.109,(0,1.069,0),sides=48,round=.018,stuff=joint)
        tube(.338,.137,(0,1.144,0),hole=.26,sides=48,round=.012,stuff=piston)
        tube(.231,.12,(0,1.162,0),sides=48,round=.014,stuff=cast)


def harness():
    with move(T((0,0,-.272))):
        tube(.254,.099,(0,.677,0),sides=48,round=.013,stuff=mid)
        for j in SIDES:
            # Ribbed sleeves hang from the keyed shoulder shells.
            x=.461*j
            ribs((x,.221,.02),(x,.057,0),.149,6)
            pin((x,.023,-.049),(x,-.243,-.092),.149,cast,32)
            pin((x,-.196,-.082),(x,-.263,-.101),.16,mid)
            hub((j*.416,.441,-.242),F,.111,cast)
            slab(j*.205,-.611,-.182,.242,.247,.196,mid,.067,.026)
            pin((j*.207,-.942,-.034),(j*.207,-1.08,-.034),.188,joint,24)
            slab(j*.211,-1.17,-.127,.347,.102,.499,dark)
            hose([(j*.186,.652,-.144),(j*.265,.561,-.216),(j*.274,.262,-.274),
                  (j*.212,.042,-.164)],.039,16,stuff=joint)
            slab(j*.284,.317,-.267,.079,.072,.047,ochre)
        handles((-.159,.697,-.115),(.159,.697,-.115),(0,.084,-.163),.021)
        slab(.129,.961,-.189,.092,.096,.137,ochre)
        bolt((.129,.963,-.255),F,.024)


def interior_trim():
    # Strapped conduit frames also carry the overhead luminaires.
    for z in (-4.63,-1.683,1.579,4.919):
        for s in SIDES:
            x=2.683*s
            for j in SIDES:
                pin((x+j*.791,5.594,z-.304),(x+j*.791,5.594,z+.308),.031,cast,16)
            pin((s*.041,5.747,z),(s*5.942,5.747,z),.118,graph,24)
    for s in SIDES:
        pin((s*1.003,5.643,-5.165),(s*1.003,5.643,7.923),.082,mid,28)
        pin((s*1.207,5.701,-5.165),(s*1.207,5.701,7.923),.047,ochre,20)
    # The passage round the barrier has a painted clear zone.
    for x in (3.946,5.14):
        slab(x,1.109,2.457,.075,.016,1.37,ochre,.006,.004)
    for j in range(6):
        z=-4.837+j*1.238
        for x in (-2.638,2.638):
            slab(x,1.108,z,.066,.014,.647,ochre,.005,.003)
    for i in range(4):
        z=-4.294+i*1.503
        for y in (1.534,3.62):
            tube(.074,.247,(-5.02,y,z-.601),sides=20,stuff=mid)
        slab(-5.179,4.16,z,.354,.47,1.398,mill)
        for j in range(3):
            slab(-4.968,4.034+j*.103,z,.096,.057,.963,graph)
    # Tote shelves and two air bottles beside the works.
    for i in range(2):
        x=4.13+1.072*i
        tube(.41,2.389,(x,2.36,7.081),sides=48,round=.129,steps=5,stuff=ochre)
        for y in (1.522,3.104):
            tube(.431,.141,(x,y,7.081),sides=42,round=.014,stuff=graph)
            slab(x,y,7.571,.413,.132,.651,mid)
        tube(.172,.283,(x,3.668,7.081),sides=32,stuff=cast)
        pin((x,3.764,7.068),(x,3.764,6.718),.078,mid)
        tube(.186,.057,(x,3.764,6.713),hole=.153,along="Z",sides=32,stuff=graph)
        pin((x-.165,3.764,6.713),(x+.165,3.764,6.713),.021,graph,12)
        hose([(x,3.694,7.081),(x,4.13,7.119),(x,4.392,7.774),(x,4.394,7.938)],.061,18,stuff=joint)
    for x in (-5.361,-4.585):
        slab(x,2.584,2.153,.674,2.728,.211,mill)
        service_lid((x,2.986,2.051),F,.516,.833,graph)
    slab(2.683,3.61,2.121,1.775,1.116,.178,mid)
    legend("GATE",2.683,3.844,2.031,.221)
    legend("OPEN",2.683,3.409,2.031,.273,ochre)
    for x in (1.786,3.52):
        pin((x,1.146,2.142),(x,5.722,2.142),.067,cast,24)
    for s in SIDES:
        for z in (-3.603,.025):
            with move(T((s*6.146,4.665,z))):
                slab(0,0,0,.281,1.037,2.66,graph)
                service_lid((-s*.131,0,0),(-s,0,0),1.477,.765,cast)
    # The issue hatch and panel faces are independently replaceable.
    for s in SIDES:
        x=-1.513+s*2.365
        slab(x,3.91,2.108,.141,2.617,.327,vent)
        for y in (2.799,5.009):
            bolt((x,y,1.951),F,.042)
    slab(-1.49,5.174,2.017,4.966,.154,.397,vent)
    slab(-1.49,5.072,1.914,3.547,.055,.113,led)


def fittings(s):
    # Field-replaceable jaw castings around the front grille.
    x=s*7.181
    for j in SIDES:
        with move(T((x+1.177*j,4.343,-7.274))):
            for y in (-.526,.526):
                slab(0,y,.089,.343,.292,.224,cast)
                bolt((0,y,-.019),F,.073)
        with move(T((x+j*.633,7.654,-7.532))):
            slab(0,0,.163,.281,1.771,.447,cast)
            for y in (-.647,0,.637):
                bolt((0,y,-.059),F,.054)
    for j in (-1,1):
        with move(T((s*9.634,7.151,-1.58+j*2.324))):
            slab(0,0,0,.224,1.328,.319,mid)
            slab(s*.129,0,0,.136,1.136,.117,led)
            for y in (-.609,.615):
                bolt((s*.121,y,0),(s,0,0),.058)
        # Quick releases on both sides of the cowling.
        with move(T((s*9.494,7.213,-5.263+j*.396))):
            slab(-s*.17,0,0,.351,1.952,.219,graph)
            for y in (-.668,.69):
                case((0,y,0),.155,.341,.264,mill)
                bolt((s*.074,y,0),(s,0,0),.046)
    with move(T((s*10.009,6.926,5.925))):
        tube(.817,.197,(-s*.101,0,0),along="X",sides=56,round=.019,stuff=graph)
        for r in (.578,.722,1.064):
            tube(r,.077,along="X",sides=68,hole=r-.058,round=.011,stuff=cast)
        hub((s*.111,0,0),(s,0,0),.467,mid,5)
    # Deep returns and weather caps on the leading edge of the two stacks.
    for j in SIDES:
        x1=x+1.957*j
        pin((x1,9.391,3.864),(x1,9.391,7.577),.103,mid,28)
        for z in (4.221,6.985):
            slab(x1,9.466,z,.421,.276,.484,cast)
            bolt((x1,9.598,z),U,.073)
    for y in (5.552,8.47):
        handles((x-.671,y,8.614),(x+.671,y,8.614),(0,0,.233),.067,ochre)
    for j in range(6):
        z=-3.81+j*.77
        bolt((s*8.232,8.912,z),U,.056)
    # Shield the lengthwise pipe. Each on a stand-off bolted to the wall.
    for z in (-1.783,.319,2.13):
        pin((s*9.55,4.648,z),(s*10.417,4.427,z),.144,mid)
        tube(.297,.217,(s*10.418,4.429,z),hole=.191,along="Z",sides=32,round=.023,stuff=cast)


def belly():
    for s in SIDES:
        for z in (-4.642,-1.116,2.362,5.814):
            with move(T((s*3.158,.559,z))):
                low(0,0,0,5.937,.188,3.275,vent,.241,.031)
                low(0,-.083,0,5.652,.096,2.969,cast,.212,.024)
                low(0,-.152,0,3.872,.148,1.963,graph,.198,.032)
                for j in SIDES:
                    bolt((2.421*j,-.136,0),D,.089)
        pin((s*5.583,.464,-5.606),(s*5.583,.464,7.968),.14,mid,32)
    # Personnel entrance step nosings and a guarded handrail.
    for i in range(6):
        slab(6.911+i*.342,1.101-i*Y/6,-2.1,.068,.019,1.449,ochre)
    for j in SIDES:
        z=-2.1+j*.805
        for i in (0,5):
            x=6.793+i*.342
            pin((x,1.019-i*Y/6,z),(x,2.051-i*Y/6,z),.058,mid,24)
        pin((6.57,2.159,z),(8.63,1.063,z),.058,ochre,24)


def sector(inner,outer,angle,height,mat):
    arc=[radians(angle*(i-4)/4) for i in range(9)]
    path=[(sin(a)*r,cos(a)*r) for r,steps in ((inner,arc),(outer,arc[::-1])) for a in steps]
    plate(path,height,along="Y",round=.011,stuff=mat)


def platen():
    # Narrow polished rod into a sleeve in the fixed head. Stops are
    # outside the working stroke and the die picks up a rolled lower jaw.
    tube(.356,.884,(-4.55,5.391,5.79),sides=52,round=.028,stuff=piston)
    low(-4.55,4.277,5.79,1.702,.211,1.787,graph)
    low(-4.55,4.181,5.79,1.482,.093,1.542,mill)
    slab(-4.55,4.676,4.833,1.592,.251,.099,stripe)
    for j in SIDES:
        for z in (-.617,.617):
            bolt((-4.55+j*.622,4.134,5.79+z),D,.049)
        bolt((-4.55+j*.674,4.931,4.861),F,.056)


def station():
    # Counter grilles, accessible release and a divider at shoulder height.
    for j in SIDES:
        x=-1.118+j*2.507
        slab(x,2.328,.936,.173,.146,1.061,graph)
        for z in (.537,1.344):
            bolt((x,2.395,z),U,.039)
    with move(T((.691,1.472,.291))):
        slab(0,0,0,.302,.193,.074,vent)
        pin((-.091,0,-.045),(.083,0,-.045),.029,led,16)
    # Access ladder on the end wall, short enough to clear the overhead.
    for j in SIDES:
        x=2.87+.354*j
        pin((x,1.242,7.573),(x,5.751,7.573),.047,mid,24)
        for y in (1.331,3.411,5.481):
            pin((x,y,7.573),(x,y,7.901),.049,cast,20)
    for i in range(13):
        pin((2.512,1.445+.328*i,7.573),(3.227,1.445+.328*i,7.573),.041,ochre,20)
    # Replaceable ribs on the back of the baffle.
    for j in range(5):
        x=-5.1+j*1.93
        slab(x,3.532,2.629,1.756,4.196,.137,vent,.158,.043)
        for d in SIDES:
            pin((x+.774*d,1.784,2.691),(x+.774*d,5.293,2.691),.064,cast,24)
    # Copper bus bars on the reactor, plus accessible charge sockets.
    for j in range(4):
        with move(T((0,2.019,5.838)) @ turn(22.5+90*j,"Y")):
            slab(0,0,1.352,.552,.584,.322,mid)
            hub((0,.022,1.506),B,.21,cast)
            slab(0,-.241,1.527,.372,.067,.045,led)
    for i in range(6):
        slab(-4.55,1.479+i*.098,4.486,1.51,.063,.126,graph)
