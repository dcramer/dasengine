"""Armoured tub, rotating yoke and telescoping quarry battery."""
from _quarry import *


def tub():
    crown((0,1.123,0),[
        (-3.89,.906,.228,.081,0,.051),(-3.39,1.226,.871,.167,0,-.043),
        (-2.784,1.337,1.105,.159),(-1.862,1.303,1.131,.151),
        (1.98,1.303,1.131,.151),(3.384,1.321,.985,.132),
        (3.716,1.108,.456,.102,0,.059)],deep,r=.048)
    crown((0,1.229,0),[(-3.913,1.062,.195,.073),(-3.547,1.28,.247,.087,0,.139),
                        (-2.918,1.349,.257,.086,0,.367),
                        (-2.219,1.274,.21,.091,0,.412)],front,r=.031)
    for s in SIDES:
        # The waist carries the fixed side of both outrigger bearings.
        pin((s*.534,1.055,0),(s*.934,1.055,0),.237,cast)
        tube(.183,.729,(s*.934,1.055,0),along='Z',sides=52,round=.019,stuff=mid)
        for e in SIDES:
            hub((s*.934,1.055,e*.359),(0,0,e),.144,mid,4)
            # Vertical rack and capped feed lines behind each swing pivot.
            plate([(s*.57,e*.598),(s*.66,e*.612),(s*.653,e*1.072),
                   (s*.651,e*1.29),(s*.437,e*1.46)],.267,(0,.48,0),
                  along='Y',round=.038,stuff=dark)
            pin((s*.591,.882,e*2.50),(s*.739,.882,e*2.5),.114,dark)
    tube(.943,.148,(0,1.642,.25),sides=128,round=.023,stuff=dark)
    tube(1.086,.057,(0,TABLE-.027,.25),hole=.791,sides=128,round=.008,stuff=mid)
    equipment()


def turret():
    # Local origin at the turntable. Hollow tunnel from the trunnions
    # right back to the loading cap. The lower face rises over the trucks.
    tube(1.141,.106,(0,.054,0),sides=128,round=.024,stuff=cast)
    tube(1.203,.052,(0,.127,0),hole=.908,sides=128,round=.009,stuff=dark)
    for s in SIDES:
        crown((s*1.034,.66,0),[(-1.249,.763,.623,.16,0,.028),
                (-1.11,.886,.911,.164,0,.017),(-.689,.924,1.012,.187),
                (.88,.94,1.019,.179),(1.567,.871,.886,.169),
                (1.954,.712,.481,.122,0,-.019)],cast,r=.058)
        with move(T((s*1.462,.659,.154))):
            crown((0,0,0),[(s*-.172,2.801,.808,.219),(s*.083,2.493,.798,.187),
                  (s*.112,2.341,.72,.185)],dark,'X',.042)
            for j in SIDES:
                crown((0,0,j*.564),[(s*.095,1.109,.687,.116),(s*.181,1.043,.653,.102),
                      (s*.211,.941,.553,.085)],team if j<0 else fleet,'X',.027)
                for y in SIDES:
                    for z in SIDES:
                        bolt((s*.212,.204*y,j*.564+.369*z),(s,0,0),.022)
                handles((s*.208,.061,j*.564-.307),(s*.208,-.078,j*.564-.307),
                        (s*.062,0,0),.014)
            pin((s*.162,-.233,0),(s*.162,.233,0),.026,steel)
            for y in SIDES:
                pin((s*.162,.042*y,0),(s*.162,.152*y,0),.042,boom)
        # Fork outboard of the moving gun sleeves. Its axle is hollow
        # through the outer cheek, away from the central sliding cassette.
        plate([(-2.206,.475),(-1.946,.263),(-1.008,.366),(-.712,.65),
               (-1.25,1.051),(-1.961,1.055),(-2.206,.883)],.142,(s*1.47,0,0),
              along='X',round=.044,steps=5,stuff=mid)
        hub((s*1.538,.69,-1.9),(s,0,0),.303,axle,8)
    crown((0,.64,1.38),[(-.682,2.203,.974,.164),(.104,2.357,1.052,.142),
                         (.734,1.887,.563,.126)],deep,r=.055)
    roof()


def cradle():
    # The pair of windows in the mantlet clear the outer barrel profiles
    # even after the screws spread the rails apart by another 116 mm.
    channel(-.251,.196,1.314,1.008,.111,.043,cast,.016)
    channel(-.284,-.201,1.344,1.014,.116,.056,steel,.012)
    for y in SIDES:
        for x in SIDES:
            plate(octagon(.246,.426,.038),.062,(x*.342,y*.423,0),along="Y",round=.009,stuff=copper)
    for s in SIDES:
        with move(T((s*1.002,0,0))):
            channel(-.642,.279,.672,.739,.144,.068,deep,.019)
            channel(-.679,-.51,.699,.765,.149,.056,cast,.012)
            tube(.271,.86,(0,0,-.223),along='Z',hole=.232,sides=64,round=.006,stuff=dark)
            pin((s*.269,0,0),(s*.501,0,0),.213,mid)
            with move(T((0,-.37,-.205))):
                plate(octagon(.46,.687,.08),.127,along="Y",stuff=mid,round=.021)
                plate(octagon(.33,.476,.065),.042,(0,-.064,-.028),
                      along="Y",stuff=stripe,round=.014)
    mantlet()


def short():
    tube(.221,1.979,(0,0,-1.043),along="Z",sides=84,hole=.137,round=.011,stuff=sleeve)
    for z,r,w,m in [(-.986,.238,.086,steel),(-1.126,.261,.12,dark),
                      (-1.199,.249,.043,ochre),(-1.847,.286,.174,mid),
                      (-2.067,.254,.278,deep)]:
        tube(r,w,(0,0,z),along="Z",sides=72,hole=.135,round=.009,stuff=m)
    channel(-1.839,-1.246,.622,.646,.135,.079,iron,.021)
    channel(-1.416,-1.259,.648,.675,.15,.039,dark,.012)
    tube(.137,.056,(0,0,-.323),along='Z',sides=60,stuff=joint)
    vents()


def rail(j):
    w,h=.456-.083*j,.777-.091*j
    c=.076-j*.022
    channel(-2.337,0,w,h,c,.03,(iron,mid,pale)[j])
    # Sleeve stops clear the next section by 10 mm at full retraction.
    if j==0:
        channel(-2.361,-2.297,w+.03,h+.038,c+.011,.034,steel)
    if j==2:
        channel(-2.395,-2.32,w+.018,h+.016,c,.024,steel)
        plate(octagon(w-.06,h-.06,c),.03,(0,0,-1.921),stuff=dark)
    guides(j,w,h)


def battery():
    place('keel','tub',tub)
    place('slew','yoke',turret)
    place('tilt','mantlet',cradle)
    for s,k in [(-1,'l'),(1,'r')]:
        place('short.'+k,'recoil',short,flip=(s,1,1))
        for j in range(3):
            place('rail.'+k+str(j),'rail'+str(j),rail,j,flip=(s,1,1))


def mantlet():
    # Rock guard around the feed windows, with a hinged dog over each shoe.
    for s in SIDES:
        cap((s*.544,.356,-.293),(0,0,-1),.049)
        for y in SIDES:
            plate(octagon(.403,.107,.031),.036,(s*.327,y*.498,-.136),
                  along='Y',round=.01,stuff=boom)
            for x in (.224,.428):
                bolt((s*x,y*.519,-.131),(0,y,0),.018)
        with move(T((s*1.002,0,0))):
            tube(.319,.065,(0,0,-.679),along="Z",hole=.232,sides=72,round=.009,stuff=mid)
            ring(.275,.013,(0,0,-.715),turn=(90,0,0),sides=64,stuff=copper)
            for i in range(8):
                a=tau*(i+.5)/8
                bolt((.298*cos(a),.298*sin(a),-.716),(0,0,-1),.014)
            # The recoil sled runs under two exposed damper rods.
            for x in (-.105,.105):
                pin((x,.369,-.584),(x,.369,.178),.038,steel)
                pin((x,.369,-.254),(x,.369,.143),.059,cast)
                pin((x,.369,-.508),(x,.369,-.415),.052,boom)


def vents():
    # Finned heat shield and vented crown over the sliding barrel.
    for s in SIDES:
        with axis((s*.312,0,-1.617),(s,0,0)):
            plate(octagon(.295,.29,.046),.024,along='Y',stuff=joint)
            for i in range(4):
                plate(octagon(.218,.029,.009),.026,(0,.016,-.092+i*.061),
                      along='Y',turn=(0,14,0),stuff=mid)
    tube(.275,.071,(0,0,-2.177),along="Z",hole=.136,sides=80,round=.012,stuff=dark)
    tube(.219,.038,(0,0,-2.204),along="Z",hole=.135,sides=80,round=.006,stuff=sleeve)
    for i in range(8):
        with move(rot(45*i,'Z')):
            plate(octagon(.105,.129,.02),.022,(0,.255,-2.052),along='Y',stuff=dark)
            bolt((0,.243,-2.213),(0,0,-1),.015)


def guides(j,w,h):
    # All the protruding hardware lies ahead of the previous sleeve stop
    # in the collapsed position. Plain guide keys traverse the bore.
    z=-2.342-.204*j
    if j:
        channel(z-.047,-2.327,w,h,.055-j*.013,.031,mid)
    channel(z-.091,z-.024,w+.062,h+.046,.062,.047,dark)
    channel(z-.17,z-.073,w+.076,h+.06,.073,.053,boom if j==1 else cast)
    for s in SIDES:
        for i in SIDES:
            bolt((s*(w*.5-.022),i*(h*.5-.041),z-.174),(0,0,-1),.018)
        # Four-millimetre flush running keys leave room for the next tube.
        for y in (-.206,.181):
            plate(octagon(2.177,.058,.016),.006,(s*(w/2),y,-1.19),
                  along="X",stuff=steel,round=.002)
            for t in range(5):
                tube(.014,.007,(s*(w/2),y,-2.16+.087*t),along="X",sides=16,stuff=dark)
        for y in (-.104,.104):
            pin((s*(w/2+.027),y,z-.145),(s*(w/2+.027),y,z-.073),.021,steel)
        # Sliding wear strips sit just proud of the wall.
        plate(octagon(.16,2.09,.041),.007,(0,s*(h/2),-1.198),along='Y',stuff=steel)
    if j==2:
        channel(z-.35,z-.153,w+.091,h+.084,.079,.075,sleeve)
        channel(z-.407,z-.342,w+.065,h+.065,.072,.049,steel)
        muzzle(z)
        for s in SIDES:
            for k in range(5):
                plate(octagon(.022,.349,.008),.012,(s*(w/2+.046),0,z-.18-.033*k),
                      along='X',round=.003,stuff=dark)


def roof():
    # A ribbed receiving tray is left in view when the drill comes out.
    crown((0,.223,-.21),[(-1.275,1.383,.074,.022),(-.392,1.452,.092,.031),
                           (1.094,1.34,.09,.02)],dark,r=.011)
    for i in range(12):
        z=-1.324+i*.151
        plate(octagon(1.223,.096,.023),.031,(0,.279,z),along='Y',stuff=mid)
    for s in SIDES:
        pin((s*.545,.255,-1.089),(s*.545,.255,.764),.046,steel)
        # A circular 600 mm access hatch seated inside a machined well.
        with move(T((s*1.038,1.096,.405))):
            tube(.392,.141,sides=88,hole=.30,stuff=iron,round=.014)
            tube(.328,.07,(0,.042,0),sides=88,stuff=joint)
            tube(.294,.054,(0,.076,0),sides=88,stuff=deep,round=.01)
            ring(.308,.011,(0,.079,0),sides=88,stuff=joint)
            plate(octagon(.411,.304,.071),.029,(0,.106,-.021),along="Y",stuff=lid,round=.013)
            pin((-.204,.103,.24),(.204,.103,.24),.027,steel)
            for x in SIDES:
                pin((x*.067,.103,.24),(x*.164,.103,.24),.044,mid)
                bolt((x*.173,.116,-.124),(0,1,0),.022)
            handles((-.116,.107,-.067),(.116,.107,-.067),(0,.046,0))
            for i in range(10):
                a=tau*i/10
                cap((.355*cos(a),.072,.355*sin(a)),(0,1,0),.021)
        # Vision blocks and folded outer eyeguards.
        for i in range(3):
            with move(T((s*1.049+(i-1)*.206,1.106,-.605)) @ rot((1-i)*8,'Y')):
                crown((0,0,0),[(-.186,.18,.155,.022),(.011,.19,.192,.02),
                                 (.181,.177,.132,.02)],deep,r=.012)
                plate(octagon(.143,.093,.013),.027,(0,.012,-.195),stuff=port)
                plate(octagon(.179,.141,.019),.021,(0,.083,-.161),along="Y",stuff=mid)
        handles((s*1.384,1.04,.881),(s*1.377,1.04,-.169),(0,.178,0),.021)
        # Cooling ribs on the counterweight and a handrail below.
        for i in range(7):
            y=.434+i*.064
            plate(octagon(.735,.052,.019),.136,(s*.548,y,2.103),
                  turn=(22,0,0),round=.009,stuff=mid)
        handles((s*.166,.335,1.89),(s*.799,.335,1.89),(0,0,.25),.024)
    roof_fittings()


def equipment():
    # Fuel doors, ladder and tow irons.
    for s in SIDES:
        with move(T((s*.434,1.206,-3.841)) @ rot(180,'Y')):
            plate(octagon(.209,.316,.047),.157,stuff=dark,round=.026)
            tube(.117,.091,(0,0,.095),along="Z",sides=52,hole=.078,stuff=mid)
            ball((.154,.154,.083),(0,0,.115),sides=40,stuff=bright)
            for x in (-.055,0,.055):
                pin((x,-.097,.151),(x,.097,.151),.008,steel,16)
        with move(T((s*.452,.803,-3.463))):
            ring(.116,.037,(0,0,-.181),turn=(0,0,90),sides=48,stuff=boom)
            pin((0,0,-.116),(0,0,.065),.064,dark)
        handles((s*.499,1.423,-3.511),(s*.509,1.66,-2.952),(0,.109,-.029),.021)
        for z in (-3.658,-3.452,-3.254):
            bolt((s*.548,1.416+(z+3.658)*.394,z),(0,.9,-.4),.022)
        pin((s*.257,.59,3.869),(s*.257,1.61,3.869),.029,cast,32)
        pin((s*.257,.819,3.869),(s*.257,.819,3.226),.034,dark)
        handles((s*.521,1.336,3.531),(s*.521,1.618,3.097),(0,.183,.136),.024)
    for i in range(4):
        pin((-.273,.66+.264*i,3.869),(.273,.66+.264*i,3.869),.033,mid,28)
    service_lid((0,1.604,-3.282),(0,.929,-.37),.739,.468,deep,eye=True)
    stowage()


def stowage():
    """A crewman's chair strapped flat across the right side of the deck.
    A replacement shoe faces pads up on the opposite rack."""
    from _tread import shoe
    for s in SIDES:
        with move(T((s*.303,1.632,2.895)) @ rot(3,'X')):
            plate(octagon(.554,1.113,.062),.1,along='Y',round=.02,stuff=dark)
            plate(octagon(.479,.998,.049),.056,(0,.052,0),along="Y",stuff=cast)
            for z in SIDES:
                pin((-.203,.087,z*.352),(.203,.087,z*.352),.028,mid)
    with move(T((-.309,1.855,2.906)) @ rot(3,'X') @ rot(90,'Y')):
        shoe()
        for x in SIDES:
            pin((x*.314,-.146,0),(x*.314,.068,0),.021,steel)
            handles((x*.307,-.136,-.158),(x*.307,-.136,.158),(0,.267,0),.015,boom)
    with move(T((.303,1.743,2.895)) @ rot(3,'X')):
        for s in SIDES:
            for i in range(2):
                x=s*(.203-.039*i)
                y=.021+.043*i
                pipe([(0,y,-.443),(x,y,-.443),(x,y,.437-i*.196),
                      (0,y,.437-i*.196)],.015,bend=.056,sides=20,stuff=mid)
                for z in (-.372,.182):
                    pin((x,y,z-.039),(x,y,z+.039),.019,joint)
            pin((s*.148,.042,.007),(s*.223,.042,.007),.025,steel)
            bolt((s*.223,.042,.007),(s,0,0),.014)
        for z,l in [(.342,.149),(-.139,.357)]:
            plate(octagon(.404,l,.036),.038,(0,.064,z),along='Y',round=.018,stuff=seal)
            plate(octagon(.373,l-.019,.028),.023,(0,.086,z),along='Y',round=.009,stuff=weave)
        for z in (-.241,.308):
            pipe([(-.244,-.041,z),(-.244,.116,z),(.244,.116,z),(.244,-.041,z)],
                 .017,bend=.041,sides=16,stuff=boom)
            plate(octagon(.081,.064,.012),.018,(-.137,.13,z),along="Y",stuff=steel)
    # Slotted ram grilles with armoured brows at the end of the hull.
    for x in SIDES:
        with move(T((x*.188,1.017,-3.818)) @ rot(33,"X")):
            plate(octagon(.327,.353,.044),.112,round=.021,stuff=dark)
            for i in range(6):
                plate(octagon(.273,.038,.01),.084,(0,.13-i*.052,-.054),
                      turn=(-17,0,0),round=.008,stuff=mid)
    for z in (-3.564,-2.932):
        with move(T((0,1.576+(z+3.285)*.372,z)) @ rot(-20,"X")):
            plate(octagon(.881,.118,.034),.054,along='Y',stuff=stripe,round=.016)
    for s in SIDES:
        with move(T((s*.568,1.011,3.507))):
            pin((0,0,-.221),(0,0,.083),.082,cast)
            hose([(0,.055,.013),(0,.091,.159),(0,0,.23),
                  (0,-.105,.176),(0,-.073,.067)],.032,20,stuff=boom)
        plate(octagon(.113,.375,.035),.088,(s*.389,1.14,3.697),stuff=mid,round=.023)
        for y in (1.033,1.158):
            tube(.043,.029,(s*.389,y,3.746),along='Z',sides=32,stuff=led)
        for y in (.868,1.46):
            pin((s*.257,y,3.869),(s*.257,y,3.316),.035,steel)
        for y in (.66,.924,1.188,1.452):
            pin((s*.052,y,3.869),(s*.211,y,3.869),.041,joint,24)


def roof_fittings():
    # A shallow chain bin between the cupolas, with a retaining bar on
    # either side. Odd links stand on edge, even ones lie on the tray.
    with move(T((0,1.107,1.268))):
        plate(octagon(1.651,.396,.063),.085,along='Y',round=.024,stuff=mid)
        plate(octagon(1.536,.312,.045),.014,(0,.043,0),along='Y',stuff=joint)
        for k in SIDES:
            for i in range(17):
                with move(T(((i-8)*.0815,.093,k*.079)) @ rot((i%2)*90+k*4,"X")):
                    hose([(.055*cos(tau*j/16),0,.031*sin(tau*j/16))
                          for j in range(17)],.011,12,stuff=track,smooth=2)
            pipe([(k*.489,.027,-.181),(k*.489,.149,-.181),(k*.489,.149,.181),
                  (k*.489,.027,.181)],.016,.04,stuff=boom)
            pin((k*.651,.042,k*.079),(k*.651,.147,k*.079),.018,steel)
            bolt((k*.651,.142,k*.079),(0,1,0),.028)
        seam([(-.71,.039,-.155),(.71,.039,-.155)],.011,(0,1,0))
    for s in SIDES:
        with move(T((s*1.038,1.096,.405))):
            for i in range(10):
                with move(rot(36*i,'Y')):
                    ring(.021,.003,(.355,.072,0),sides=32,stuff=steel)
            for z in SIDES:
                seam([(-.164,.107,z*.151-.02),(.164,.107,z*.151-.02)],.006,(0,1,0))
            for x in SIDES:
                pin((x*.107,.124,-.067),(x*.107,.142,-.067),.022,boom,24)
                plate(octagon(.074,.083,.016),.031,(x*.114,.121,-.067),along="Y",stuff=mid)
        with move(T((s*1.521,.69,-1.90))):
            ring(.272,.013,(s*.051,0,0),turn=(0,0,90),sides=72,stuff=boom)
            for j in SIDES:
                with move(rot(j*45,'X')):
                    pin((s*.069,.26,0),(s*.069,.32,0),.032,mid)
            hose([(s*.071,-.047,.261),(s*.082,-.096,.389),(s*.064,-.229,.499),
                  (-s*.082,-.274,.608),(-s*.131,-.171,.751)],.027,20,stuff=joint)
            pin((s*.073,-.045,.246),(s*.073,-.064,.302),.042,copper,20)
        plate(octagon(.128,.599,.045),.061,(s*1.278,1.096,-1.007),
              along='Y',round=.013,stuff=stripe)
        # The armoured return of the flank doors faces the overhead view.
        with move(T((s*1.466,1.021,.043)) @ rot(-s*24,"Z")):
            plate(octagon(.363,2.162,.107),.112,along="Y",round=.035,steps=4,stuff=mid)
            for j in SIDES:
                plate(octagon(.304,1.02,.079),.051,(0,.065,j*.525),
                      along="Y",round=.021,steps=4,stuff=shoulder)
                for i in SIDES:
                    bolt((s*.08,.092,j*.525+i*.371),(0,1,0),.019)
        # Engine service ducts aft of the access hatches.
        for j in range(5):
            with move(T((s*1.275,1.097-j*.019,1.097+.107*j))):
                plate(octagon(.248,.114,.022),.108,along='Y',stuff=dark)
                plate(octagon(.221,.09,.014),.071,(0,.057,.011),along='Y',
                      turn=(19,0,0),round=.011,stuff=mid)
        # Quarry clevises welded into the shoulders of the cast turret.
        for z in (-1.039,.871):
            tube(.085,.052,(s*.975,1.086,z),along="X",sides=48,
                 hole=.043,round=.009,stuff=boom)


def muzzle(z):
    # A heavy flared shoe protects the exposed ends of the guides. Both
    # of its windows go through into the bore. All of it remains ahead
    # of the rearmost telescoping stop at full travel.
    rim([(z-.507,.437,.735,.078),(z-.421,.509,.844,.094),
         (z-.246,.512,.844,.098),(z-.153,.408,.694,.09),
         (z-.153,.318,.608,.06),(z-.339,.318,.608,.06),
         (z-.339,.234,.531,.058),(z-.507,.234,.531,.058)],iron,.012)
    channel(z-.542,z-.495,.388,.671,.053,.074,sleeve,.009)
    for side in SIDES:
        with move(T((side*.25,0,z-.336))):
            plate(octagon(.228,.581,.048),.051,along='X',stuff=dark,round=.013)
            for i in range(4):
                with move(T((0,-.172+i*.109,0)) @ rot(-24,'X')):
                    plate(octagon(.174,.052,.012),.028,(side*.021,0,0),along='X',
                          stuff=mid,round=.007)
            for y in SIDES:
                bolt((side*.02,.243*y,0),(side,0,0),.022)
        plate(octagon(.287,.155,.03),.032,(0,side*.421,z-.333),along='Y',
              stuff=stripe,round=.009)
        # Wear liner just inside the opening.
        plate(octagon(.084,.337,.021),.012,(side*.118,0,z-.429),along='X',stuff=steel)
