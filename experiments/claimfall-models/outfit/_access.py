"""External service access, cable store and replaceable skins for Hall 17."""
from _hall import *


def trim(x,y,z,w,h,d,mat,c=.033):
    plate(octagon(w,h,min(c,.32*w,.32*h)),d,(x,y,z),round=.008,steps=1,stuff=mat)


def guard(x,y,z,length,count):
    for i in range(count+1):
        at=z+i*length/count
        pin((x,y-.094,at),(x,y+1.057,at),.033,cast,16)
        trim(x,y+.055,at,.115,.227,.124,ochre)
    for h in (.499,1.055):
        pin((x,y+h,z-.029),(x,y+h,z+length+.029),.038,ochre if h>1 else mid,16)


def scaffold():
    # One full-height ladder, a landing and a narrower walk above the left duct.
    x=3.935
    for a in SIDES:
        xx=x+.326*a
        pin((xx,1.075,8.857),(xx,8.685,8.857),.041,ochre,20)
        for i in range(5):
            y=1.327+i*1.424
            pin((xx,y,8.333),(xx,y,8.857),.058,mid,16)
        hose([(xx,8.641,8.857),(xx,8.76,8.8),(xx,8.76,8.274),(xx,7.655,8.081)],.04,16,stuff=ochre)
    for i in range(22):
        y=1.354+i*.296
        pin((x-.334,y,8.853),(x+.334,y,8.853),.035,mid,16)
    for z in (7.907,6.181,4.361):
        trim(x,7.018,z,.861,1.402,.232,cast)
    for i in range(9):
        z=7.783-i*1.485
        low(x,7.661,z,1.245,.173,1.472,deck,.058,.016)
        for j in SIDES:
            trim(x+.593*j,7.744,z,.086,.158,1.485,mid)
        for j in range(3):
            trim(x,7.749,z-.466+.155*j,1.034,.028,.055,vent)
    for j in SIDES:
        guard(x+.554*j,7.74,3.65,4.665,4)
        guard(x+.554*j,7.74,-4.695,6.124,5)
    for z in (-4.393,-1.19,2.094):
        trim(x,7.242,z,.643,1.019,.324,graph)
    low(x,7.782,-4.001,.963,.122,1.046,vent)
    low(x,7.857,-4.001,.849,.055,.928,mid)
    handles((x-.2,7.881,-4.322),(x+.2,7.881,-4.322),(0,.099,0),.028,ochre)
    # An insulated pair slung under the keel, hung off each transverse beam.
    for s in SIDES:
        for i in range(2):
            a=s*(1.31+.37*i)
            hose([(s*3.52,.518,-5.571),(a,.291,-5.438),(a,.237,-4.737),
                  (a,.237,5.566),(a,.313,6.097),(s*3.732,.54,6.572)],.123,24,stuff=mid if i else copper)
        for z in (-4.471,-1.471,2.057,5.346):
            trim(s*1.492,.209,z,.817,.158,.241,graph)
            for j in SIDES:
                trim(s*1.492+.386*j,.333,z,.077,.523,.222,ochre)


def windows(x,y,z,n,pitch=.451):
    w=n*pitch+.105
    trim(x,y,z,w,.498,.143,joint)
    for i in range(n):
        u=x+(i-(n-1)/2)*pitch
        trim(u,y,z-.075,pitch-.082,.293,.063,led if i%6!=1 else visor)
        trim(u,y+.149,z-.117,pitch-.047,.043,.047,mill)
        trim(u,y-.179,z-.121,pitch-.023,.067,.074,cast)
    for a in SIDES:
        trim(x,y+.24*a,z-.051,w+.057,.064,.201,graph)


def tag(x,y,z,number):
    trim(x,y,z,.483,.266,.036,ochre)
    trim(x-.151,y,z-.021,.121,.224,.022,stripe)
    legend(number,x+.057,y,z-.021,.126,joint)


def hatch(x,y,z):
    # Sealed maintenance leaf. The personnel door on the east wall stays open.
    trim(x,y,z,1.369,2.623,.189,graph,.111)
    slab(x,y,z-.092,1.171,2.4,.089,mill,.069,.019)
    trim(x,y-.374,z-.143,.983,1.062,.04,vent)
    trim(x,y-.981,z-.152,1.059,.193,.038,stripe)
    windows(x,y+.628,z-.147,2,.397)
    for j in SIDES:
        trim(x+.599,y+.84*j,z-.137,.117,.316,.107,cast)
        trim(x+.679*j,y,z-.097,.052,2.478,.055,ochre)
    trim(x,y+1.413,z-.031,1.217,.231,.38,cast)
    trim(x,y+1.374,z-.228,.898,.097,.058,bright)
    tag(x+.137,y+.131,z-.185,"17")
    handles((x-.39,y-.261,z-.151),(x-.39,y+.093,z-.151),(0,0,-.11),.025,ochre)


def store():
    hatch(-5.114,2.093,-6.369)
    for i in range(5):
        trim(-5.114,.817-i*.179,-6.675-i*.296,1.446,.151,.411,mid)
        trim(-5.114,.888-i*.179,-6.843-i*.296,1.391,.034,.058,ochre)
    for j in SIDES:
        x=-5.114+.654*j
        pin((x,.082,-7.936),(x,.847,-6.536),.086,graph,16)
        for z,y in [(-6.707,.776),(-7.827,.076)]:
            pin((x,y-.068,z),(x,y+1.021,z),.039,mid,16)
        pin((x,1.942,-6.47),(x,1.004,-7.984),.04,ochre,20)
    with move(T((5.533,2.241,-6.367))):
        trim(0,0,0,1.871,2.336,.225,vent,.15)
        trim(0,.198,-.117,1.607,1.736,.163,graph)
        tube(.482,.787,(0,.201,-.331),along="X",sides=48,stuff=joint)
        for i in range(10):
            tube(.518,.078,(-.351+i*.078,.201,-.331),hole=.423,along="X",sides=32,round=.028,stuff=dark)
        for j in SIDES:
            tube(.626,.077,(j*.437,.201,-.331),along="X",sides=48,round=.016,stuff=ochre)
            trim(j*.539,.159,-.262,.117,.333,.503,mill)
        hose([(.229,.448,-.748),(.315,.09,-.814),(.246,-.543,-.707),
              (-.254,-.744,-.406),(-.587,-.613,-.098)],.055,20,stuff=joint)
        tag(-.479,-.918,-.121,"04")
    # Height markers and lamps on the open stair entrance.
    for j in SIDES:
        trim(6.651,2.311,-2.104+j*.769,.128,2.426,.106,ochre)
    trim(6.702,3.669,-2.104,.305,.196,1.394,graph)
    trim(6.859,3.636,-2.104,.071,.094,1.111,led)
    windows(0,5.923,-7.012,8,.435)
    for x in (-1.577,1.577):
        trim(x,5.427,-6.32,2.851,.192,.311,vent)
        trim(x,5.389,-6.485,1.322,.089,.053,led)


def rear(i,x):
    if i in (0,3):
        for j in range(5 if i else 7):
            trim(x,2.137+(.328 if not i else .464)*j,8.576,1.817,.249,.326,cast)
        trim(x,4.724,8.524,1.773,.461,.193,graph)
        return
    if i==2:
        with move(T((x,2.572,8.562)) @ turn(180,"Y")):
            hatch(0,0,0)
        for j in SIDES:
            pin((x+.542*j,.928,8.843),(x+.542*j,1.41,8.521),.045,ochre,16)
        for h in (1.056,1.348):
            trim(x,h,8.759,1.171,.109,.333,mid)
        return
    for j in range(2 if i==1 else 1):
        y=2.391+1.396*j
        tube(.724,.249,(x,y,8.636),along="Z",sides=48,round=.025,stuff=joint)
        tube(.727,.123,(x,y,8.785),along="Z",hole=.636,sides=48,round=.021,stuff=mid)
        for d in range(8):
            with move(T((x,y,8.748)) @ turn(45*d,"Z") @ turn(21,"X")):
                trim(0,.357,-.124,.214,.553,.051,cast)
        tube(.207,.222,(x,y,8.762),along="Z",sides=32,round=.012,stuff=ochre)
        for r in (.24,.382,.521):
            tube(r,.039,(x,y,8.862),along="Z",hole=r-.023,sides=44,stuff=graph)
        for angle in (0,60,120):
            with move(T((x,y,8.873)) @ turn(angle,"Z")):
                trim(0,0,0,.031,1.326,.043,graph)
    if i==4:
        with move(T((x,4.173,8.598)) @ turn(180,"Y")):
            windows(0,0,0,4,.391)


def fairing(s):
    # Follow the changing section around the shoulder. Each skin returns
    # under itself at the break. Behind it there is a black lifting shell.
    x=7.181*s
    rows=[(-7.427,2.992,2.781,.45,0,0),(-6.596,4.356,3.33,.654,0,0),
          (-3.639,4.499,3.11,.61,0,.189),(2.914,4.299,3.132,.518,0,.188),(4.03,4.045,2.711,.53,0,0)]
    def sample(z):
        for left,right in zip(rows,rows[1:]):
            if z<=right[0]:
                t=(z-left[0])/(right[0]-left[0])
                return tuple(a+(b-a)*t for a,b in zip(left,right))
    crown((x,7.221,0),[(z,w-.125,h-.123,c,dx,dy) for z,w,h,c,dx,dy in rows],graph,r=.027)
    cuts=[-7.427,-6.159,-4.516,-2.816,-1.306,.25,1.519,2.935,4.031]
    for i,(a,b) in enumerate(zip(cuts,cuts[1:])):
        lo,hi=a+.017,b-.017
        section=[sample(lo)]+[r for r in rows if lo+.08<r[0]<hi-.08]+[sample(hi)]
        if i==0:
            section[0]=(-7.468,*section[0][1:])
        crown((x,7.221,0),section,team,r=.035)
        for j in SIDES:
            q,w,h,c,_,v=section[0]
            if i not in (0,2,6):
                bolt((x+j*1.264,7.221+h*.5+v-.008,q+.125),U,.036)
    # Split the forward optic into individual light wells.
    windows(x,5.389,-7.403,6,.396)
    for j in SIDES:
        trim(x+j*.982,7.149,-7.453,.477,1.676,.14,vent,.083)
        trim(x+j*.982,7.227,-7.535,.395,1.429,.058,team)
        for d in SIDES:
            bolt((x+j*.982,7.227+.559*d,-7.565),F,.036)
    trim(x,6.331,-7.471,.566,.316,.135,graph)
    tag(x,6.33,-7.547,"17" if s>0 else "03")
    # A bent channel on the struck corner. Sections run across the bumper.
    profile=[(-1.82,.373,.24,.053,0,0),(-1.483,.416,.253,.061,0,0),
             (.575,.414,.25,.05,0,0),(.937,.366,.209,.052,0,-.057),
             (1.238,.294,.207,.044,.053,-.202),(1.513,.401,.215,.04,.023,-.093),
             (1.818,.411,.238,.055,0,-.054)]
    if s<0:
        profile=[(-1.772,.41,.252,.047),(1.778,.41,.252,.047)]
    crown((x,3.466,-7.423),profile,ochre,along="X",r=.029)
    for j in SIDES:
        trim(x+1.326*j,3.331,-7.299,.161,.451,.284,vent)
    # Bundled pipes feeding the radiator and the secondary bank of windows.
    with move(T((s*10.08,5.317,2.796)) @ turn(-90*s,"Y")):
        trim(0,0,.169,2.738,.738,.477,cast,.088)
        windows(0,0,0,5,.454)
    with move(T((s*10.126,4.717,-4.217)) @ turn(-90*s,"Y")):
        trim(0,0,.206,1.275,1.526,.535,graph)
        trim(0,0,-.082,1.101,1.369,.105,mill)
        for j in range(6):
            trim(0,-.449+j*.121,-.154,.793,.068,.107,vent)
        tag(.083,.446,-.149,"07")
    for j in range(2):
        x0=s*(10.195+j*.179)
        hose([(x0-s*.511,5.599,1.314),(x0,5.07,1.314),(x0,4.907,1.712),
              (x0,4.903,4.111),(x0,5.487,4.436),(9.49*s,6.25,4.491)],.063,18,stuff=mid)
    for z in (-2.105,-.36):
        trim(s*9.676,7.243,z,.053,2.454,.054,graph)
    for z in (-2.316,-1.005):
        bolt((s*9.683,7.949,z),(s,0,0),.047)


def issue_suit():
    # The drying rack carries the shoulder skirts above the sleeves.
    with move(T((0,0,-.272))):
        for j in SIDES:
            with move(T((j*.446,.529,.015)) @ turn(-j*21,"Z")):
                rows=[(-.217,.384,.607,.113),(-.15,.416,.648,.124),
                      (.061,.413,.61,.146),(.169,.324,.462,.12),(.212,.193,.323,.089)]
                crown((0,0,0),rows,team,along="Y",r=.044)
                low(0,-.197,0,.406,.077,.631,graph,.116,.021)
                low(0,-.158,0,.411,.028,.634,steel,.119,.009)
                trim(0,.018,-.305,.163,.226,.054,dark)
                trim(0,.018,-.334,.112,.176,.035,ochre)
                bolt((0,-.049,-.354),F,.018)
            crown((j*.167,0,-.235),[(-.009,.273,.146,.046),(.119,.355,.284,.072),
                  (.319,.364,.304,.071),(.487,.247,.234,.066)],team,along="Y",r=.037)
            low(j*.198,-.853,-.047,.346,.122,.37,graph,.073)
            trim(j*.207,-.624,-.318,.224,.192,.074,team)
            trim(j*.213,-1.087,-.333,.33,.134,.105,cast)
            with move(T((.453*j,-.107,-.041)) @ turn(j*6,"Z")):
                tube(.154,.308,sides=32,round=.027,stuff=mill)
                tube(.167,.053,(0,.105,0),sides=32,round=.011,stuff=ochre)
        tube(.278,.137,(0,.626,0),hole=.191,sides=44,round=.019,stuff=graph)
        tube(.285,.052,(0,.697,0),hole=.191,sides=44,round=.021,stuff=dark)
        ball((.477,.337,.24),(0,.837,-.139),sides=32,stuff=joint)
        ball((.412,.249,.219),(0,.851,-.188),sides=36,stuff=visor)
        low(0,.978,-.174,.444,.065,.301,mill,.084,.018)
        tube(.076,.204,(.197,.926,-.23),along="Z",sides=28,round=.016,stuff=ochre)
        tube(.062,.048,(.197,.926,-.342),along="Z",sides=28,round=.006,stuff=joint)
        tube(.046,.024,(.197,.926,-.364),along="Z",sides=28,round=.006,stuff=steel)
        hub((-.036,.246,-.406),F,.153,ochre,6)
        for i in range(5):
            trim(-.036,.19+i*.029,-.441,.13,.014,.026,mid)
        hose([(.279,.419,-.294),(.36,.263,-.324),(.291,.074,-.348),(.092,.074,-.287)],.028,16,stuff=joint)
        for j in SIDES:
            trim(.188*j,.424,-.358,.087,.031,.039,led)


def radiator(s):
    # Folded back service skin, stepped cover above a hot air plenum.
    with move(T((s*7.18,10.34,7.497)) @ turn(180,"Y")):
        trim(0,.016,.022,3.176,1.263,.382,graph,.142)
        trim(0,.019,-.211,2.915,.961,.149,cast,.087)
        for i in range(4):
            trim(-.503,-.275+.158*i,-.318,1.466,.093,.15,vent)
        tag(.911,.116,-.293,"27")
        for j in SIDES:
            bolt((j*1.299,-.316,-.29),F,.046)
    with move(T((s*9.602,7.233,2.485)) @ turn(-90*s,"Y")):
        trim(0,0,.106,1.911,2.011,.508,graph,.164)
        trim(0,0,-.142,1.763,1.866,.128,team,.167)
        trim(0,.211,-.212,1.455,1.16,.086,mill,.123)
        for i in range(7):
            trim(0,-.18+.129*i,-.266,1.191,.078,.163,vent)
        tag(-.252,-.594,-.227,"21")
        for j in SIDES:
            bolt((j*.678,-.692,-.217),F,.052)
    # Ribbed line beneath the sponson.
    for i in range(3):
        z=-5.12+i*.211
        with move(T((s*9.768,5.972,z))):
            trim(0,0,0,.379,.684,.112,graph)
            trim(s*.186,0,0,.058,.547,.089,ochre)
