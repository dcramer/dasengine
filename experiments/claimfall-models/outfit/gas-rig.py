"""Vent 19. A three-leaf stack door, twin separators and an unlicensed flare."""
from _pit import *

STACK=2.523
FLARE=(3.063,3.024,-4.719)
REST={"base":("",I),"pilot":("base",T(FLARE)),"plume":("base",T((0,9.61,STACK)))}
for j in range(3):
    REST[f"leaf{j}"]=("base",T((0,.44+1.102*j,-4.032+.239*j)))
CLIPS=dict(idle=90,open=60,close=60)
fire=enamel("flare","ff630b",.6,0,3.9)
gas=enamel("vapor","74e4d7",.41,0,1.36)


def motion(name,t):
    door=t if name=="open" else 1-t if name=="close" else 0
    w=tau*t
    q={"base":I,"pilot":about(FLARE,turn(8*sin(6*w)+4*sin(13*w),"Z") @ turn(11*sin(8*w),"X")),
       "plume":about((0,9.61,STACK),turn(360*t,"Y"))}
    for j in range(3):
        q[f"leaf{j}"]=T((0,(3-j)*1.102*ramp(door,.053,.946),0))
    return q


def stack():
    with section("spine"),face(0,0,STACK):
        low(0,.417,.256,5.966,.834,6.44,vent,1.08,.07)
        crown(O,[(.71,5.941,6.318,1.065),(4.14,5.583,6.112,.817),
                 (5.04,4.883,5.196,1.069)],cast,"Y",.082)
        lathe([(0,4.756),(2.472,4.756),(2.456,5.111),(2.076,5.66),(2.076,7.569),
               (1.816,7.902),(1.816,8.678),(1.89,9.013),(2.381,9.904),
               (2.381,10.113),(2.057,10.113),(1.616,9.313),(0,9.313)],
               sides=112,round=.062,steps=4,stuff=mill)
        for h,r,b,m in [(5.216,2.474,.261,vent),(7.421,2.25,.44,team),
                        (8.248,2.087,.528,graph),(10.121,2.483,.247,cast)]:
            tube(r,b,(0,h,0),hole=r-.461,sides=112,round=.05,stuff=m)
        tube(1.722,.096,(0,9.474,0),hole=.906,sides=96,stuff=gas)
        tube(.96,.171,(0,9.479,0),sides=96,round=.056,stuff=carbon)
        bank((0,9.574,0),U,.78,10)
        tube(.611,.059,(0,9.612,0),hole=.49,sides=96,stuff=gas)
        with bone("plume"):
            for a in range(10):
                with face(0,0,0,a*36):
                    jet(9.443,1.557-.565*sin(4.1*a)**2,.139,.977,gas,a)
    with section("service"):
        pipe([(0,6.536,.716),(0,6.536,-2.29),(0,4.848,-2.29)],.58,1.196,56,vent)


def bottles(s):
    x=s*4.064
    with section("feet"):
        low(s*3.822,.342,.423,4.202,.684,11.143,vent,.888,.06)
        crown((s*3.863,0,.5),[(.578,4.009,10.821,.778),(1.039,3.95,10.782,.756),
            (1.329,3.566,10.249,.693)],mill,"Y",.065)
        low(x,2.104,2.74,3.105,1.892,5.314,cast,.681,.09)
    with section("towers"):
        pipe_stack(x,2.817,2.682,1.412,5.453,mill)
        pipe_stack(x,1.297,-2.269,1.459,3.94,mill)
        for z,h,r in ((2.682,3.416,1.553),(-2.269,2.394,1.54)):
            tube(r,1.273,(x,h,z),hole=r-.21,round=.048,steps=4,sides=88,stuff=team)
        low(x,7.879,2.681,3.154,1.011,3.783,team,.559,.111)
        low(x,8.44,2.681,3.289,.337,3.842,mill,.518,.066)
        pipe([(x,6.841,1.626),(x,6.841,-2.269),(x,5.234,-2.269)],
             .415,1.055,48,mid)


def entrance():
    with section("gate"):
        low(0,.22,.21,4.989,.44,9.355,deck,.273)
        plate([(-6.007,0),(-4.312,0),(-4.312,.44)],3.823,along="X",round=.012,stuff=deck)
        for s in SIDES:
            slab(2.053*s,2.524,-2.21,.718,4.376,4.291,vent,.236,.055)
            slab(2.113*s,2.346,-4.265,.691,4.148,.549,team,.193,.049)
            slab(1.734*s,2.128,-4.293,.116,3.381,.173,led)
        slab(0,4.622,-1.889,4.882,1.624,3.042,team,.393,.094)
        slab(0,4.622,-4.371,4.882,1.624,.285,team,.269,.047)
        low(0,5.189,-3.761,4.791,.456,1.043,team)
        slab(0,2.136,-.364,3.595,3.472,.233,graph)
        slab(0,4.417,-4.513,4.389,1.29,.336,mill,.244,.046)
        strip(0,3.931,-4.686,3.178,.137,.088,bright)
    for j in range(3):
        with bone(f"leaf{j}"),section("gate"),face(*REST[f"leaf{j}"][1].translation):
            slab(0,.554,0,3.344,1.108,.143,graph,.096,.019)
            for s in SIDES:
                for h in (.238,.857):
                    # Replaceable shoes running on the inner wall of each guide.
                    slab(s*1.675,h,0,.039,.202,.109,piston,.014,.004)
            slab(0,.55,-.072,3.142,.948,.067,mill,.159,.012)
    with section("gear"):
        pin((3.063,.453,-4.719),FLARE,.206,mid)
        with bone("pilot"),face(*FLARE):
            jet(-.069,1.196,.184,.053,fire,0)
            for i in range(4):
                with face(0,0,0,90*i):
                    jet(-.019,.694+i*.065,.123,.124,bright if i==1 else fire,i)


def build():
    stack()
    entrance()
    for s in SIDES:
        bottles(s)
    if DETAIL:
        fittings()
    if DETAIL>1:
        refinery()


def jet(y,h,r,offset,mat,index):
    """Tapered ribbon of burning gas. Vary the curl along the draft."""
    def volume(mesh):
        rings=[]
        for i in range(41):
            u=i/40
            a=u*4.7+.28*index
            b=r*(1-u)**.63*(.981+.14*sin(a*2.1))
            x=offset+r*u*sin(a*1.64)
            z=offset*.64*sin(a)+r*u*.83*cos(a)
            if mat==gas:
                a=.6*u+.29*sin(3.8*u+.27*index)
                x=offset*(1-.65*u)*cos(a)+u*.096*sin(6*u+index)
                z=offset*(1-.65*u)*sin(a)+u*.16*cos(7*u+index)
                b*=.65+.49*sin(pi*u)
            rings.append([mesh.verts.new((x+.995*b*cos(tau*j/20+a),y+h*u,
                    z+.728*b*sin(tau*j/20+a))) for j in range(20)] if i<40 else
                         [mesh.verts.new((x,y+h,z))])
        mesh.faces.new(rings[0])
        for p,q in zip(rings,rings[1:]):
            for j in range(20):
                mesh.faces.new([p[j-1],p[j],q[j],q[j-1]] if len(q)>1 else [p[j-1],p[j],q[0]])
    art._new(art._mesh(volume),mat,None,"jet")


def fittings():
    loading()
    vent_head()
    for s in SIDES:
        plumbing(s)
        shell(s)


def loading():
    # A pocket behind the lintel accepts all three leaves at different depths.
    for j in range(3):
        with section("gate"),bone(f"leaf{j}"),face(*REST[f"leaf{j}"][1].translation):
            for k in range(3):
                x=(k-1)*1.012
                slab(x,.553,-.105,.993,.759,.047,vent if k!=1 else cast,.114,.012)
                for s in SIDES:
                    for a in SIDES:
                        bolt((x+s*.379,.553+a*.242,-.13),F,.025)
                if j==0:
                    strip(x,.221,-.127,.946,.218,.029,stripe)
                if j==2:
                    strip(x,.469,-.121,.914,.267,.037,graph)
                    strip(x,.482,-.138,.766,.173,.017,visor)
                    strip(x,.55,-.147,.69,.013,.008,led)
            strip(0,.067,-.073,3.318,.094,.109,mid)
    with section("gate"):
        for s in SIDES:
            for j in range(3):
                strip(s*1.716,2.674,-4.032+j*.239,.048,4.491,.107,mid)
            for z in (-4.154,-3.92,-3.681,-3.447):
                pin((s*1.715,.424,z),(s*1.715,4.93,z),.041,piston)
            slab(s*1.83,2.093,-4.42,.217,3.401,.231,cast)
            for j in range(4):
                strip(s*1.891,.941+j*.793,-4.519,.122,.619,.068,led)
            slab(s*2.209,1.171,-4.483,.397,1.755,.273,cast)
            for i in range(3):
                bolt((s*2.208,.716+.491*i,-4.623),F,.069)
            for i in range(7):
                bolt((s*1.414+i*.049*s,4.269,-4.687),F,.031)
            lamp(s*1.526,4.589,-4.725,.262)
        slab(0,4.586,-4.661,2.119,.704,.111,visor,.161)
        legend("GAS 19",0,4.584,-4.717,.267)
        for y in (4.215,4.96):
            strip(0,y,-4.674,2.73,.061,.057,steel)
        with face(0,.44,-4.312,0,-14.55):
            for i in range(7):
                strip(0,.004,-.121-.23*i,3.739,.042,.071,mid)
            for s in SIDES:
                strip(1.798*s,.035,-.854,.139,.091,1.682,ochre)
            strip(0,.028,-1.54,3.436,.044,.216,stripe)
    with section("service"):
        # Condensate manifold inside the open loading bay.
        for x in (-1.19,0,1.19):
            slab(x,2.119,-.501,1.102,3.301,.194,vent,.161)
            for j in range(4):
                pin((x-.413+j*.27,.601,-.71),(x-.413+j*.27,3.727,-.71),.104,mid)
            for y in (.753,2.09,3.431):
                strip(x,y,-.682,1.17,.162,.371,cast)
                for s in SIDES:
                    bolt((x+s*.387,y,-.871),F,.049)
        for s in SIDES:
            with face(s*1.703,2.107,-2.051,90*s):
                grille(0,.443,0,1.998,1.249,11)
                strip(0,1.284,-.033,2.139,.101,.146,led)
                handles((-.966,-.661,0),(.966,-.661,0),(0,0,-.148),.049,ochre)
    with section("gate"):
        # The safety notice by the pilot, at eye level from a loader cab.
        slab(2.2,2.743,-4.578,1.05,.657,.136,vent,.049)
        slab(2.2,2.743,-4.652,.983,.594,.022,ochre,.048,.006)
        legend("NO",2.2,2.867,-4.663,.174,joint)
        legend("SMOKING",2.2,2.641,-4.663,.119,joint)
        for a in SIDES:
            for b in SIDES:
                bolt((2.2+a*.439,2.743+b*.244,-4.664),F,.019)
        with face(*FLARE):
            lathe([(.168,-.797),(.298,-.698),(.304,-.54),(.227,-.462),(.261,-.219),
                   (.325,-.135),(.325,.079),(.221,.079),(.17,-.466),(.168,-.797)],
                  sides=64,round=.019,stuff=vent)
            tube(.277,.719,(0,-1.415,0),sides=56,round=.042,stuff=cast)
            for y in (-1.667,-1.206,-.511):
                bank((0,y,0),U,.343,8,ochre)
            for i in range(9):
                with face(0,0,0,40*i):
                    strip(0,.046,.29,.071,.226,.061,cast)
            conduit([(.026,-.213,-.239),(.03,-.407,-.427),(.12,-.895,-.376),
                     (.22,-1.326,-.306),(.519,-1.697,.127)],.051)


def vent_head():
    with section("spine"),face(0,0,STACK):
        for r,h,d,m in [(1.806,9.564,.086,graph),(1.902,9.71,.101,vent),
                        (1.991,9.891,.068,steel),(2.172,8.198,.122,ochre),
                        (1.914,8.667,.153,piston),(2.209,5.591,.169,mid)]:
            tube(r,d,(0,h,0),hole=r-.193,sides=112,round=.023,stuff=m)
        def cleat():
            low(0,10.231,2.291,.27,.118,.349,vent,.052)
            bolt((0,10.299,2.29),U,.074)
            strip(0,8.256,2.078,.353,.515,.139,mid)
            bolt((0,8.243,2.153),B,.059)
        repeats(22,"Y",cleat)
        def rib():
            slab(0,6.331,2.102,.268,1.777,.175,cast)
            for y in (5.916,6.922):
                bolt((0,y,2.191),B,.059)
        repeats(14,"Y",rib)
    with section("service"):
        for z in (.253,-.412,-1.099):
            bank((0,6.536,z),F,.743,12)
        bank((0,5.517,-2.29),U,.822,12,ochre)
        with face(0,0,5.527,180):
            slab(0,2.731,0,3.726,2.663,.267,graph,.327)
            for s in SIDES:
                grille(s*.871,3.072,-.139,1.588,1.503,12)
                hatch_plate(s*.884,1.869,-.134,1.496,.551)
                strip(s*1.387,4.061,0,.479,.127,.106,led)
            strip(0,1.169,0,3.653,.179,.275,stripe)
            low(0,4.271,-.011,3.423,.148,.817,deck)
            with face(0,4.316,-.311,90):
                for z in (-1.594,.488):
                    guard(0,0,z,1.106,2)


def plumbing(s):
    x=s*4.064
    with section("service"),face(x,0,0):
        tube(.484,.39,(0,6.841,-.821),"Z",sides=56,round=.029,stuff=mill)
        tube(.566,.396,(0,5.436,-2.269),sides=56,round=.048,stuff=cast)
        for z in (1.313,.787,-.821):
            bank((0,6.841,z),F,.572,10,ochre if z>.9 else cast)
        bank((0,5.497,-2.269),U,.692,10,ochre)
        # A sight glass recessed into a jacket, with the two stopcocks.
        slab(0,3.586,-3.697,.472,1.615,.294,vent,.124)
        slab(0,3.568,-3.862,.291,1.286,.046,joint)
        strip(0,3.574,-3.886,.108,1.092,.027,gas)
        for a in SIDES:
            hub((0,3.568+a*.719,-3.876),F,.21,ochre,6)
            handles((.169*a,3.112,-3.822),(.169*a,4.103,-3.822),(0,0,-.167),.033,mid)
        for j in range(9):
            strip(.079,3.181+.107*j,-3.907,.096 if j%2 else .17,.017,.044,steel)
        for z,y in ((-2.269,2.381),(2.682,3.394)):
            for a in SIDES:
                tube(1.578,.138,(0,y+.613*a,z),hole=1.417,sides=88,round=.028,stuff=vent)
            with face(0,y,z):
                def strap():
                    strip(0,0,1.533,.173,1.356,.154,cast)
                    for a in SIDES:
                        bolt((0,.539*a,1.617),B,.052)
                repeats(10,"Y",strap)
        for z,h,r in ((2.682,6.809,1.434),(-2.269,4.581,1.507)):
            tube(r,.116,(0,h,z),hole=r-.169,round=.026,sides=88,stuff=mid)
        with face(0,6.497,2.682):
            def rod():
                pin((0,-2.51,1.437),(0,.941,1.437),.079,vent)
                for y in (-2.149,.498):
                    tube(.123,.264,(0,y,1.438),sides=36,round=.031,stuff=ochre)
            repeats(9,"Y",rod)
    with section("towers"),face(x,0,2.681):
        low(0,8.615,0,2.685,.111,3.315,graph,.398)
        low(0,8.695,0,2.567,.172,3.192,team,.39)
        with face(0,8.756,0,0,90):
            grille(0,0,0,1.746,2.181,13)
        for a in SIDES:
            for b in SIDES:
                bolt((a*.984,8.79,b*1.12),U,.089)
            with face(0,7.936,1.863*a,90+90*a):
                strip(0,0,0,1.854,.696,.17,graph,.106)
                strip(0,.028,-.081,1.487,.192,.044,led)
                for j in range(6):
                    strip((j-2.5)*.289,0,-.106,.051,.475,.06,mid)
            with face(1.562*a,7.948,0,-90*a):
                hatch_plate(0,0,0,1.929,.749,cast)


def shell(s):
    with section("feet"):
        for i in range(6):
            with face(5.811*s,.524,-3.319+i*1.525,-90*s):
                slab(0,0,0,1.447,.749,.184,cast,.143,.038)
                strip(0,.041,-.076,1.064,.362,.124,vent)
                for a in SIDES:
                    bolt((.411*a,.041,-.142),F,.064)
        for j in SIDES:
            with face(3.904*s,.621,.381+5.441*j,90+90*j):
                slab(0,0,0,2.131,.833,.213,cast,.134,.032)
                for a in SIDES:
                    bolt((a*.816,.019,-.112),F,.077)
                strip(0,.018,-.108,1.329,.422,.058,stripe)
    with section("gear"):
        with face(5.568*s,2.006,2.732,-90*s):
            slab(0,0,0,3.973,1.856,.286,vent,.236,.058)
            for a in SIDES:
                hatch_plate(a*.915,.026,-.154,1.746,1.508,team)
            strip(0,-.657,-.192,2.914,.117,.104,ochre)
        with face(s*4.063,1.986,5.382,180):
            grille(0,.197,0,1.928,1.429,11)
            for a in SIDES:
                pin((a*.861,-.572,-.136),(a*.861,.952,-.136),.082,mid)
        with face(s*4.061,1.507,-4.373):
            pipe([(0,1.298,.841),(0,1.298,0),(0,0,0),(s*.897,0,0),
                  (s*.897,-.476,0)],.197,.497,36,mid)
            tube(.262,.443,(0,.679,0),sides=56,round=.029,stuff=mill)
            bank((0,.679,0),U,.33,8,ochre)
            tube(.35,.203,(s*.888,-.192,0),sides=48,round=.031,stuff=cast)
        if s==1:
            with face(0,0,5.933,180):
                ladder(0,.779,0,12)


def isolator(x,y,z):
    # Square socket and tapered spokes of the shut-off handwheel.
    with face(x,y,z):
        hub((0,0,.039),F,.261,cast,8)
        pin((0,0,.081),(0,0,-.282),.057,piston)
        tube(.333,.072,(0,0,-.262),"Z",hole=.272,sides=72,round=.028,steps=5,stuff=ochre)
        for a in range(5):
            with move(turn(a*72,"Z")):
                pin((0,.036,-.238),(0,.301,-.262),.026,ochre,24)
                pin((0,.289,-.263),(0,.289,-.318),.034,ochre,24)
        tube(.093,.11,(0,0,-.253),"Z",sides=48,round=.019,stuff=mill)
        tube(.063,.07,(0,0,-.319),"Z",sides=4,stuff=steel)


def refinery():
    with section("gate"):
        # Removable hood over the stack of door leaves.
        for s in SIDES:
            strip(2.013*s,4.471,-3.771,.64,1.256,.981,team,.086)
            low(1.611*s,5.421,-2.563,1.102,.127,3.308,team,.127)
            for j in range(4):
                strip(1.927*s,5.479,-1.282-j*.857,.154,.107,.532,mid)
                bolt((1.927*s,5.533,-1.282-j*.857),U,.048)
            handles((1.334*s,5.437,-1.031),(1.334*s,5.437,-1.711),(0,.156,0),.033,mid)
            for j in range(3):
                low(1.413*s,5.486,-2.014-.342*j,.459,.059,.107,vent,.031)
            for a in SIDES:
                bolt((s*2.25,4.71+.315*a,-4.515),F,.06)
        with face(0,5.451,-3.755,0,90):
            hatch_plate(0,0,0,1.904,.954,mill)
            legend("LIFT",0,.228,-.061,.117,joint)
        with face(-2.165,2.967,-4.543):
            slab(0,0,0,.517,1.283,.167,cast)
            grille(0,.293,-.081,.398,.491,6)
            strip(0,-.253,-.089,.326,.461,.048,graph)
            for j in range(3):
                pin((0,-.411+.161*j,-.109),(0,-.411+.161*j,-.17),.056,
                    led if j==2 else ochre,36)
            conduit([(-.091,-.577,-.011),(-.101,-.787,-.088),(-.198,-.874,-.061),
                     (-.193,-1.117,.187)],.047)
    for s in SIDES:
        with section("towers"),face(s*4.064,0,-2.269):
            with face(0,0,0,-90*s):
                slab(0,3.692,-1.443,1.093,1.361,.191,mid,.154)
                slab(0,3.664,-1.561,.959,1.131,.092,vent,.108)
                isolator(0,3.552,-1.566)
                strip(0,4.023,-1.596,.713,.204,.061,ochre)
                legend("STOP",0,4.023,-1.627,.114,joint)
                for a in SIDES:
                    conduit([(.314*a,3.31,-1.566),(.436*a,3.067,-1.633),
                             (.473*a,2.419,-1.67),(.492*a,1.567,-1.652),(.528*a,1.14,-1.473)],.063)
            with face(0,4.581,0):
                def rib():
                    pin((0,.007,1.471),(0,.379,1.269),.049,mid)
                    pin((0,.379,1.269),(0,.646,.592),.044,mid)
                    bolt((0,.307,1.317),B,.044)
                repeats(12,"Y",rib)
        with section("service"),face(4.064*s,0,2.682):
            for a in SIDES:
                with face(0,0,0,-90*a):
                    slab(0,5.579,-1.421,1.029,1.681,.176,team,.148)
                    hatch_plate(0,5.991,-1.512,.766,.504)
                    grille(0,5.314,-1.511,.727,.602,7)
                    for b in SIDES:
                        bolt((.339*b,4.891,-1.519),F,.043)
            with face(0,5.571,1.424,180):
                slab(0,0,0,1.293,1.783,.379,vent,.203)
                strip(0,.48,-.188,.938,.464,.048,team)
                legend("19",0,.472,-.213,.288)
                for a in SIDES:
                    pipe([(a*.344,.109,-.117),(a*.344,.109,-.562),
                          (a*.344,-1.294,-.562),(a*.344,-1.294,-.038)],.106,.281,24,mid)
                    bank((a*.344,-.664,-.562),U,.137,6,ochre)
            for a in SIDES:
                for j in range(5):
                    bolt((a*1.171,8.783,(j-2)*.423),U,.038)
        with section("gear"):
            # Covers on the rear outriggers and the condensate return to the well.
            x=s*4.43
            with face(x,3.044,4.651,0,90):
                hatch_plate(0,0,0,1.492,.741,deck)
            pipe([(x,3.01,4.498),(x,3.689,4.498),(2.213*s,3.689,4.498),
                  (2.213*s,3.088,4.498)],.117,.369,32,ochre)
            bank((x,3.215,4.498),U,.244,8)
            for j in range(5):
                z=-3.318+j*1.525
                strip(5.749*s,1.147,z,.127,.107,1.301,mid)
            with face(4.006*s,1.946,5.502,180):
                for j in range(3):
                    strip((j-1)*.441,.229,0,.059,1.347,.119,mill)
                for a in SIDES:
                    for b in (-.527,.968):
                        bolt((a*.864,b,-.081),F,.042)
            strip(s*2.22,1.041,5.101,.571,.55,.431,cast)
    with section("service"),face(0,0,STACK):
        def pad():
            with face(0,9.356,-2.099,0,-29):
                slab(0,0,0,.441,.789,.068,vent,.069)
                for a in SIDES:
                    bolt((0,.245*a,-.041),F,.048)
        repeats(16,"Y",pad)
        for j in range(3):
            tube(2.161,.064,(0,5.847+j*.246,0),sides=112,hole=2.06,stuff=mid)
        for a in SIDES:
            with face(0,0,0,180+a*32):
                pin((0,4.459,-2.099),(0,7.348,-2.099),.142,mid)
                for y in (5.595,6.651):
                    bank((0,y,-2.099),U,.189,6,ochre)


make("gas-rig",REST,CLIPS,motion,build)
