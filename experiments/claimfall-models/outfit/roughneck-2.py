"""Number 82. An independent air circuit and percussion drill for deep shafts."""
from _shaft_motion import *
from _shaft_tool import drill_detail,grip
from _shaft_rescue import *
from _shaft_finish import furnace

ROUND=int(os.getenv("ROUND","5"))


def bell_hat():
    with part("head","helmet"):
        lathe([(0,-.243),(.23,-.243),(.276,-.215),(.307,-.134),(.319,-.042),
               (.318,.061),(.296,.143),(.26,.201),(.202,.251),(.128,.281),(.057,.293),(0,.295)],
              sides=96,round=.025,steps=5,stuff=bronze)
        for y in (-.204,-.166):
            tube(.306,.033,(0,y,0),hole=.254,sides=96,round=.009,stuff=trimring)
        for a in (0,-73,73):
            r=.193 if not a else .124
            with face(0,.022,0,a):
                for z,d,h,m in ((-.253,.126,1.138,bronze),(-.32,.038,1.089,vent),
                                (-.339,.028,.946,trimring),(-.351,.016,.818,window if not a else small_window)):
                    tube(h*r,d,(0,0,z),"Z",sides=80,round=.006,stuff=m)
                for j in (-1,1):
                    x=j*r*.365
                    hose([(x,-r*.848,-.339),(x,-r*.659,-.38),(x,-r*.238,-.397),
                          (x,r*.659,-.38),(x,r*.848,-.339)],.0095,24,stuff=mid)
                pin((-r*.849,-r*.238,-.391),(r*.849,-r*.238,-.391),.009,mid)
    with part("chest","service"):
        tube(.348,.131,(0,1.574,-.148),hole=.228,sides=96,round=.033,stuff=cast)
        tube(.314,.114,(0,1.622,-.173),hole=.251,sides=96,round=.019,stuff=joint)


def jacket():
    with part("chest","towers"):
        loft([(1.006,.238,.183,.044),(1.191,.252,.213,.034),(1.39,.35,.258,-.033),
              (1.527,.323,.25,-.061),(1.604,.249,.194,-.081)],cushion,2.45,64,.035)
        crown((0,1.364,-.247),[(-.132,.312,.219,.059),(-.052,.573,.338,.079),
              (.098,.594,.42,.087)],team,r=.031)
        low(0,1.454,.307,.621,.756,.309,graph,.078,.038)
        low(0,1.805,.32,.672,.211,.351,team,.078,.026)
        for s in SIDES:
            pipe_stack(.221*s,1.077,.398,.124,.677,mill)
        pin((.383,1.721,.268),(.482,2.203,.121),.031,mid)
        lamp(.482,2.186,.091,.092)
        # Flat rectangular deck with tools standing on edge.
        slab(.47,1.662,.129,.373,.116,.523,team,.04,.021)
        for j in range(3):
            x=.364+.11*j
            pin((x,1.742,-.12),(x,1.742,.348),.036,ochre if j==1 else mid)
        if ROUND==1:
            with move(REEL):
                tube(.26,.287,along="Z",sides=80,stuff=team)
        if ROUND<3:
            slab(0,1.466,.538,.305,.392,.189,vent)
    with part("hips","gear"):
        ball((.55,.377,.414),(0,1.005,.047),sides=64,stuff=cushion)
        low(0,1.075,.038,.601,.12,.454,joint,.121,.027)
        if ROUND<3:
            slab(.322,.972,.107,.21,.194,.292,ochre,.041,.021)


def limbs(s,k):
    for b,length,r in (("arm",.392,.129),("fore",.414,.116),("leg",.487,.149),("shin",.496,.128)):
        with part(b+k,"sleeves"):
            if b in ("arm","leg") and ROUND>=2:
                padded(length,r,b)
            else:
                tube(r,length,(0,-length/2,0),sides=56,round=.054,steps=5,stuff=cushion)
            ball((2*r,2.07*r,2*r),sides=48,stuff=cushion if b in ("leg","arm") else joint)
            if b in ("fore","shin"):
                lathe([(r*.67,-length+.01),(r*1.07,-length+.027),(r*1.14,-length+.098),
                       (r*1.24,-.16),(r*1.119,-.114),(r*.73,-.105)],
                      sides=64,round=.019,steps=4,stuff=team if b=="fore" else mill)
                tube(r*1.118,.051,(0,-length+.046,0),sides=64,round=.011,stuff=vent)
                if b=="shin":
                    slab(0,-.03,-.114,.216,.256,.126,team,.067,.028)
    with part("foot"+k,"tread"):
        low(0,-.091,-.075,.309,.082,.497,sole,.078,.017)
        crown((0,0,-.045),[(-.294,.247,.109,.039,0,-.019),(-.187,.299,.158,.049),
              (-.03,.281,.228,.056,0,.026),(.193,.251,.179,.041)],vent,r=.022)
        low(0,-.001,-.219,.292,.137,.212,mill,.069,.036)
    if ROUND>=3:
        grip(s,k)
        footwear(s,k)
        return
    with part("hand"+k,"cockpit"):
        ball((.209,.219,.206),sides=48,stuff=joint)
        slab(s*.073,.012,.006,.089,.186,.198,mill,.032,.023)


def drill():
    with part("drill","gate"):
        crown(O,[(-.558,.159,.167,.041,0,.093),(-.427,.217,.214,.046,0,.118),
                 (.06,.201,.167,.055,0,.149),(.186,.139,.149,.032,0,.111)],ochre,r=.016)
        for k,p in GRIPS.items():
            pin(p+V((0,-.123,0)),p+V((0,.182,0)),.037,joint)
        for x in (-.067,.074):
            pipe([(x,.125,.112),(x,-.171,.165),(x,-.171,-.112),(x,.094,-.126)],.026,.049,24,mid)
        tube(.109,.284,(0,.083,-.64),"Z",sides=64,round=.017,stuff=vent)
    with part("ram","gate"):
        pin((0,.083,-.71),(0,.083,-1.107),.043,piston,48)
        tube(.074,.12,(0,.083,-.806),"Z",sides=48,round=.009,stuff=cast)
    with part("feed","gate"):
        slab(0,-.027,-.245,.141,.247,.166,vent,.038)
    with part("drum","gate"):
        tube(.149,.238,along="X",sides=80,round=.017,stuff=mill)
        for s in SIDES:
            hub((s*.118,0,0),(s,0,0),.123,vent,8)


def build():
    bell_hat()
    jacket()
    for s,k in SIDES_NAMED:
        limbs(s,k)
    drill()
    if ROUND>=2:
        reel()
        hat_rims()
        rack()
    if ROUND>=3:
        drill_detail()
        air_supply()
        canary()
        harness()
    if ROUND>=4:
        service_kit()


with furnace(BIND["head"]):
    make("roughneck-2",REST,CLIPS,motion,build)
