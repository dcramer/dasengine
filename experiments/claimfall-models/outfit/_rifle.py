"""Quarry flechette driver. The two carrying handles are 324 mm apart."""
from _metal import *


def sideplate(points,x,thick,mat,r=.004):
    # Slight crown along the action. The lips return onto the darker forging.
    part = plate(points,thick,(x,0,0),along="X",round=r,steps=4,stuff=mat)
    if abs(x)>.08 and len(points)>5:
        part["skin"] = "press-action"+str(x>0)
    # A pressed central field, with the cut rim held down against the bed.
    if part["skin"].startswith("press-"):
        art._settle(part)
        for v in part.data.vertices:
            u=(v.co.z+.17)*4.5
            w=(v.co.y-.126)*9
            v.co.x+=math.copysign(.008*max(0,1-.6*u*u-.45*w*w),x)
    return part


def rifle(powered=False):
    recoil()
    with group("breech"):
        sideplate([(-.59,.078),(-.57,.057),(-.351,.057),(-.277,.021),(-.104,.021),
                   (.088,.09),(.125,.16),(.054,.209),(-.51,.209),(-.59,.175)],
                  0,.168,dark,.014)
        # A sliding recoil buffer behind the receiver.
        pin((0,.15,.043),(0,.15,.204),.058,mid,48)
        with move(Matrix.Translation((0,.147,.172)) @ Matrix.Rotation(pi/2,4,"X")):
            loft([(-.066,.062,.063),(-.034,.071,.059),(.028,.079,.074),
                  (.052,.075,.075)],deep,3.45)
            loft([(.035,.079,.073),(.046,.082,.077),(.065,.074,.071)],joint,3.4)
        for s in SIDES:
            n = (s,0,0)
            sideplate([(-.406,.079),(-.324,.049),(-.278,.017),(-.116,.017),
                       (.065,.085),(.081,.171),(.018,.212),(-.319,.212),(-.406,.17)],
                      s*.084,.026,mid,.008)
            sideplate([(-.338,.135),(-.271,.076),(-.137,.076),(.033,.123),
                       (.036,.165),(-.011,.193),(-.303,.193)],s*.099,.012,deep)
            sideplate([(-.295,.138),(-.247,.104),(-.138,.104),(-.052,.138),(-.068,.166),
                       (-.271,.166)],s*.104,.011,joint)
            pin((s*.11,.137,-.268),(s*.11,.137,-.081),.008,copper)
            seam([(s*.098,.079,-.275),(s*.097,.079,-.145)],.0033,n)
            for z in (-.243,-.208,-.173):
                tube(.009,.008,(s*.117,.137,z),along="X",stuff=led,round=.001)
            hub((s*.111,.147,-.014),n,.034,dark,3)
            for z,y in [(-.361,.117),(-.264,.045),(-.122,.047),(.04,.104),(-.31,.183)]:
                bolt((s*.097,y,z),n,.008)
            hose([(s*.077,.109,-.474),(s*.098,.08,-.339),
                  (s*.099,.06,-.29),(s*.089,.059,-.161)],.005,12,stuff=steel)
        # Guard bridge and adjustable leaf sight.
        sideplate([(-.327,.2),(-.3,.239),(-.204,.259),(-.041,.259),
                   (.04,.205),(-.026,.205),(-.05,.229),(-.205,.229),(-.248,.2)],
                  0,.084,dark,.005)
        pin((0,.244,-.198),(0,.244,-.056),.019,mid)
        for i in range(7):
            z = -.203+i*.022
            sideplate([(z,.254),(z+.014,.254),(z+.017,.267),(z-.003,.267)],
                      0,.069,mid,.002)
    with group("barrel"):
        with axis((0,.133,0),(0,0,-1)):
            lathe([(.031,.382),(.073,.382),(.073,.56),(.055,.594),
                   (.055,1.029),(.043,1.057),(.033,1.057),(.031,.382)],
                  sides=64,round=.002,stuff=dark)
            ribs((0,.512,0),(0,.829,0),.069,16,copper)
            # Closed firing chamber down the bore and a slotted muzzle brake.
            tube(.033,.022,(0,.883,0),sides=48,stuff=joint)
            for y,r,w,mat in [(.853,.083,.052,mid),(.889,.077,.016,ochre),
                              (.909,.069,.023,dark),(.929,.084,.017,steel),
                              (1.028,.089,.042,mid),(1.051,.071,.018,dark)]:
                tube(r,w,(0,y,0),sides=64,hole=.042,round=.003,stuff=mat)
            for i in range(8):
                with move(Matrix.Rotation(i*pi/4,4,"Y")):
                    shell((0,.925,0),(0,1.035,0),[(0,.081,.082,-18,18),
                          (.5,.08,.084,-11,11),(1,.088,.088,-18,18)],
                          thick=.018,stuff=mid,across=8,along=6)
            # Shroud in two top and bottom channels. Side louvers tilt into the gap.
            for a in (0,pi):
                with move(Matrix.Rotation(a,4,"Y")):
                    register(shell((0,.362,0),(0,.875,0),[(0,.089,.082,-55,55),
                          (.125,.099,.097,-75,75),(.75,.098,.101,-74,74),
                          (1,.091,.095,-61,61)],thick=.017,square=4.7,lip=.003,
                          across=44,along=22,stuff=pale if a==0 else mid),48,"barrel"+str(a==0))
        for s in SIDES:
            for i in range(9):
                z = -.811+i*.043
                sideplate([(z,.092),(z+.021,.092),(z-.006,.174),(z-.028,.174)],
                          s*.087,.026,mid if i<7 else ochre,.003)
            for y in (.067,.195):
                for z in (-.836,-.619,-.436):
                    bolt((s*.093,y,z),(s,0,0),.008)
        for z in (-.85,-.425):
            with axis((0,.133,z),(0,0,-1)):
                shell((0,-.017,0),(0,.017,0),[(0,.105,.109,-101,101),
                      (.46,.109,.111,-108,108),(1,.106,.11,-99,99)],
                      thick=.017,square=4.4,across=36,along=5,stuff=dark)
    with group("handles"):
        for z in (0,-.324):
            with move(Matrix.Translation((0,0,z))):
                loft([(-.133,.035,.039),(-.091,.036,.041),(-.024,.034,.039),
                      (.069,.041,.047),(.104,.036,.046)],joint,3.1)
                for y in [-.127,-.103,-.07,-.037,-.004,.032]:
                    loft([(y-.004,.036,.04),(y,.038,.042),(y+.004,.036,.04)],
                         dark,3.2,sides=28,bevel=.001)
                pin((0,-.126,0),(0,-.14,0),.039,mid)
            # Thumb trigger above the first knuckle.
            pin((-.031,-.009,z-.036),(.031,-.009,z-.036),.012,ochre)
        with move(Matrix.Translation((0,-.055,-.159)) @ Matrix.Rotation(-.107,4,"X")):
            if powered:
                # Captive hydraulic cassette. Nested stages keep it on the
                # receiver even at full extension with both grips occupied.
                pin((.067,.066,0),(.088,.066,0),.022,dark)
                for i,name in enumerate(("base","slide1","slide2","magazine")):
                    with bone(name):
                        pin((.085,.078-i*.015,0),(.085,-.074-i*.015,0),.018-i*.003,steel if i else dark)
                        pin((.085,-.066-i*.015,0),(.085,-.082-i*.015,0),.021-i*.003,ochre)
                with bone("magazine"):
                    pin((.045,-.101,0),(.085,-.101,0),.013,mid)
                    loft([(-.112,.064,.061),(-.09,.063,.061)],ochre,4.1)
            with bone("magazine" if powered else art.NOW["bone"]):
                cassette()


def cassette():
    loft([(-.11,.053,.052),(-.053,.057,.057),(.063,.058,.056),(.107,.052,.05)],
         mid,4.2)
    loft([(-.12,.053,.052),(-.11,.063,.06),(-.084,.062,.059)],dark,4.9)
    for s in SIDES:
        for z in (-.027,0,.027):
            pin((s*.055,-.078,z),(s*.055,.055,z),.006,dark,16)
        bolt((s*.056,-.098,0),(s,0,0))


def recoil():
    """Sliding collar, stock guide and front/rear peeps on one sight line."""
    with group("accessories"):
        for s in SIDES:
            n = (s,0,0)
            with axis((s*.055,.163,.086),(0,0,1)):
                tube(.011,.14,(0,.05,0),sides=24,stuff=steel)
                ribs((0,.003,0),(0,.064,0),.017,9,joint)
                tube(.017,.023,(0,.094,0),sides=24,stuff=copper)
            hub((s*.077,.142,.197),n,.027,mid,3)
            # Ejector switch behind the thumb, kept out of the glove path.
            pin((s*.089,.099,-.052),(s*.111,.079,-.089),.011,mid)
            pin((s*.11,.08,-.093),(s*.11,.08,-.054),.009,ochre)
            pin((s*.091,.205,-.817),(s*.091,.205,-.447),.008,steel)
            for z in (-.784,-.659,-.534):
                with axis((s*.092,.194,z),(0,0,1)):
                    tube(.015,.024,sides=24,stuff=dark)
                bolt((s*.103,.192,z),n,.006)
            for z in (-.852,-.425):
                hub((s*.104,.135,z),n,.021,dark,3)
            # A clamped feed chute. The steel lips catch the magazine flange.
            sideplate([(-.255,.029),(-.229,-.009),(-.123,-.009),
                       (-.095,.029),(-.136,.046),(-.225,.046)],s*.061,.021,dark)
            for z in (-.208,-.14):
                bolt((s*.073,.006,z),n,.007)
        # The two peeps share the same axis above the recoil bridge.
        for z,y in [(-.812,.23),(-.07,.257)]:
            with move(Matrix.Translation((0,0,z))):
                loft([(y-.012,.034,.027),(y+.008,.031,.021),(.274,.011,.014)],
                     mid,3.2,sides=36,bevel=.003)
                tube(.022,.035,(0,.288,0),along="Z",sides=48,hole=.014,round=.002,stuff=dark)
                tube(.019,.005,(0,.288,.017),along="Z",sides=48,hole=.014,round=.001,stuff=copper)
                if z<-.5:
                    pin((0,.269,0),(0,.286,0),.002,led,12)
        with axis((0,.133,-1.051),(0,0,-1)):
            tube(.048,.008,(0,.007,0),hole=.035,sides=56,round=.001,stuff=steel)
            for i in range(8):
                a = tau*i/8
                bolt((.06*sin(a),.009,.06*cos(a)),(0,1,0),.005)
