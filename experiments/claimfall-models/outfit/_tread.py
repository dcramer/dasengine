"""Four independent pin chains. X across axle, Y out of shoe, Z along run."""
from _quarry import *


def shoe(grit=0):
    p=PITCH/2
    # The centre of the guide blade runs in the groove between the paired
    # tyres. The two webs flanking that groove take the rolling load.
    plate(octagon(.79,.182,.021),.032,(0,.054,0),along='Y',round=.005,stuff=track)
    for s in SIDES:
        plate(octagon(.18,.134,.015),.067,(s*.147,.0095,0),along='Y',round=.005,stuff=mid)
        # Interleaved hinge ears. The outboard tooth track at 0.295 is open.
        for direction,x in [(1,.359),(-1,.252)]:
            tube(.043,.042,(s*x,0,direction*p),along="X",sides=20,round=.003,steps=1,stuff=dark)
            plate([(-.044,.008),(.044,.008),(.039,.06),(-.039,.06)],
                  .042,(s*x,0,direction*p*.69),along="X",round=.004,steps=1,stuff=track)
        # Twin small cleats with a mud relief channel between them.
        plate(octagon(.358,.148,.024),.04,(s*.194,.075,0),along="Y",
              round=.006,steps=2,stuff=pad)
        tube(.039,.017,(s*.397,0,p),along='X',sides=32,round=.002,steps=1,stuff=steel)
        tube(.022,.005,(s*.406,0,p),along='X',sides=8,round=0,stuff=dark)
    tube(.023,.802,(0,0,p),along="X",sides=24,round=.002,steps=1,stuff=mid)
    plate([(-.063,.047),(.063,.047),(.047,-.036),(.026,-.117),(-.023,-.117),(-.05,-.036)],
          .062,along="X",round=.009,steps=2,stuff=cast)
    for s in SIDES:
        plate([(-.387,-.084),(-.082,-.076),(-.042,-.049),(-.379,-.057)],
              .029,(0,.079,0),along='Y',turn=(0,90+s*90,0),round=.003,stuff=track)


    if grit:
        # Pressed into the cleat channels, in the shelter of a hinge or
        # beside the horn. Do not cross the running faces of the tyres.
        rng=np.random.default_rng(grit+12)
        for j in range(6):
            x=rng.uniform(-.136,.133)
            z=rng.choice([-.078,.08])
            soil((x,.067,z),(.106,.034,.037),rng)
        for side in SIDES:
            soil((side*.378,.044,-.025),(.047,.036,.096),rng)


def soil(at,size,rng):
    obj=ball(size,at,sides=12,stuff=earth)
    phase=rng.uniform(0,tau)
    for v in obj.data.vertices:
        x,y,z=v.co
        v.co*=1+.122*sin(phase+117*x+72*z)+.065*cos(210*y-91*z)
    return obj


def sediment():
    # A bank of sediment against the rolled lip. The leading and trailing
    # edges disappear into the steel. Both thickness and spread change
    # along its length, with a few short dry breaks and crumbled ends.
    def bank(mesh):
        for start,arc in [(-.37,1.47),(1.176,.19),(1.452,.096),(2.1,.64),
                          (3.03,1.897),(5.252,.32)]:
            count=int(arc*109)+2
            previous=None
            for i in range(count+1):
                t=i/count
                a=start+arc*t
                k=(1.1+.39*sin(11*a)+.24*sin(28*a)+.095*sin(94*a))
                k*=max(.063,min(t*arc*22,(1-t)*arc*22,1))
                row=[]
                for j in range(15):
                    b=tau*j/15
                    spread=k*(.019+.002*cos(a*68+3*b)+.0017*sin(122*a-b))
                    r=.383-spread*(.71+.82*cos(b))
                    x=.328+.61*spread*sin(b)+.0021*sin(51*a+2*b)+.0019*cos(b)
                    row.append(mesh.verts.new((x,r*cos(a),r*sin(a))))
                if previous:
                    for j in range(len(row)):
                        mesh.faces.new((previous[j-1],previous[j],row[j],row[j-1]))
                else:
                    mesh.faces.new(row)
                previous=row
            mesh.faces.new(row)
    art._new(art._mesh(bank),earth,None,"bank")


def wheel(drive):
    # Radius is measured to the chord, not the pin circle. A free 90 mm
    # groove allows the guide horn to pass over the through axle.
    tube(.229,.569,along='X',sides=64,round=.011,stuff=dark)
    for s in SIDES:
        with axis((0,0,0),(s,0,0)):
            lathe([(.205,.054),(.407,.054),(.425,.064),(.425,.226),(.372,.248),
                   (.35,.24),(.319,.18),(.216,.18),(.205,.054)],sides=80,round=.007,stuff=cast)
            tube(WHEEL,.163,(0,.144,0),hole=.404,sides=88,round=.01,stuff=joint)
            ring(.41,.009,(0,.225,0),sides=72,stuff=steel)
    if drive:
        # Each tooth straddles a link centre. Both flanks fall back under
        # the pitch cylinder before they reach either pin.
        contour=[]
        for j in range(N):
            for phase,r in [(0,.468),(.135,.47),(.252,.484),(.345,.521),
                            (.407,.525),(.593,.525),(.655,.521),(.748,.484),(.865,.47)]:
                a=tau*(j+phase)/N
                contour.append((r*sin(a),r*cos(a)))
        plate(contour,.046,(.300,0,0),along='X',round=.004,steps=3,stuff=mid)
        tube(.395,.034,(.316,0,0),along="X",hole=.173,sides=80,round=.007,stuff=oilseal)
        tube(.435,.023,(.318,0,0),along='X',hole=.399,sides=96,round=.004,stuff=steel)
        def tooth_seat():
            tube(.047,.02,(.342,.305,0),along='X',sides=28,round=.005,stuff=dark)
            cap((.353,.305,0),(1,0,0),.026)
        repeats(N,'X',tooth_seat)
    else:
        tube(.293,.088,(.284,0,0),along="X",sides=72,round=.016,stuff=mid)
        tube(.276,.024,(.33,0,0),along='X',hole=.209,sides=64,round=.005,stuff=dark)
    # Stepped hub, recessed grease plug, bearing seal and locking bolts.
    with axis((.322,0,0),(1,0,0)):
        lathe([(0,-.043),(.209,-.043),(.221,.018),(.201,.034),(.146,.034),
               (.128,.068),(.089,.073),(0,.073)],sides=72,round=.008,stuff=cast)
        ring(.138,.009,(0,.05,0),sides=72,stuff=ochre if drive else steel)
        tube(.087,.042,(0,.064,0),sides=12,round=.006,stuff=mid)
        tube(.05,.012,(0,.085,0),sides=8,round=.003,stuff=dark)
        repeats(8,'Y',lambda: bolt((.179,.035,0),(0,1,0),.017))


    if drive:
        sediment()
    for i in range(14):
        with move(rot(i*360/14,'X')):
            if drive:
                tube(.032,.016,(.34,.26,0),along="X",sides=24,stuff=seal)
                ring(.029,.003,(.349,.26,0),turn=(0,0,90),sides=24,stuff=mid)
            elif i%2==0:
                bolt((.349,.248,0),(1,0,0),.017)
    if drive:
        ring(.386,.007,(.338,0,0),turn=(0,0,90),sides=88,stuff=cast)
    pin((.407,0,0),(.42,0,0),.033,copper)
    bolt((.42,0,0),(1,0,0),.019)


def roller():
    tube(.14,.648,along="X",sides=48,round=.012,stuff=dark)
    for s in SIDES:
        with axis((0,0,0),(s,0,0)):
            tube(.252,.156,(0,.147,0),sides=60,hole=.189,round=.011,stuff=joint)
            tube(.208,.163,(0,.143,0),sides=60,round=.014,stuff=mid)
    hub((.263,0,0),(1,0,0),.182,dark,6)


def truck(e):
    # Fork behind the inboard tyres. Stub axles above carry the springs.
    at=(-.343,0,0)
    crown(at,[(-SPAN-.099,.105,.282,.046),(-.58,.118,.456,.047),
              (.58,.118,.456,.047),(SPAN+.099,.105,.282,.046)],dark)
    for j in SIDES:
        pin((-.347,0,j*SPAN),(0,0,j*SPAN),.129,mid)
        pin((-.364,-.234,j*.322),(0,-.234,j*.322),.095,mid)
        # Outboard swing arm and coil-over damper take load into the
        # bridge between the bogies, inside the guide envelope.
        a=V((.297,.166,j*.158))
        b=V((.297,-.234,j*.322))
        pin(a,b,.073,cast)
        pin(a-V((.68,0,0)),a,.099,dark)
        hub(a+V((.046,0,0)),(1,0,0),.103,mid,4)
        p,q=V((.319,.26,j*.532)),V((.319,-.165,j*.31))
        pin(p,q,.035,steel)
        pin(p,p.lerp(q,.62),.057,dark)
        pin(p-V((.659,0,0)),p,.054,deep)
        with axis(p,q-p):
            hose([(.07*cos(i*pi/7),.058+.0036*i,.07*sin(i*pi/7))
                  for i in range(92)],.013,12,stuff=boom,smooth=2)
            for y in (.054,.391):
                tube(.088,.025,(0,y,0),sides=32,stuff=mid)
        # Cheeks from the inboard bridge to the mudguard.
        plate([(j*.54,.103),(j*.71,.085),(j*.807,.74),(j*.431,.76)],
              .066,(-.449,0,0),along='X',round=.024,steps=3,stuff=deep)
    with move(rot(180 if e<0 else 0,"Y")):
        fender(e)


def running():
    for s,e,k in PODS:
        place('pod.'+k,'truck'+str(e),truck,e,flip=(s,1,1))
        for tag in ('drive','idler','bogeyA','bogeyB'):
            is_end=tag in ('drive','idler')
            place(tag+'.'+k,tag,wheel if is_end else roller,*([tag=='drive'] if is_end else []),
                  flip=(s,1,1))
    # Leave the links until all the other tools have run. Each gets an
    # independent bone so a tread movement can circulate the chain later.
    for _,_,k in PODS:
        for j in range(len(SHOES)):
            index=(j*17+ord(k[0])+ord(k[1]))%11
            grit=index if index<=4 else 0
            place('link.'+k+str(j),'link'+str(grit),shoe,grit)


def fender(e):
    crown((0,.787,0),[(-1.54,.747,.149,.063),(-1.143,.855,.194,.074,0,.012),
          (-.364,.884,.303,.082,0,.067),(.689,.882,.311,.093,0,.061),
          (1.182,.857,.232,.082,0,.024),(1.593,.823,.115,.051,0,-.035)],deep)
    crown((0,.903,0),[(-1.316,.695,.129,.054,0,-.006),(-.815,.749,.205,.064,0,.084),
          (.524,.788,.317,.092,0,.122),(.993,.741,.234,.073,0,.074),
          (1.473,.663,.105,.046,0,-.023)],iron,r=.029)
    crown((.018,1.006,0),[(-1.117,.557,.082,.03,0,-.007),
          (-.446,.612,.148,.044,0,.111),(.086,.633,.157,.048,0,.119)],team,r=.019)
    crown((.018,1.006,0),[(.111,.633,.157,.048,0,.119),(.589,.643,.161,.048,0,.129),
          (1.317,.529,.102,.038,0,-.034)],fleet,r=.019)


    # Service ledge and rolled outer lip. Ends turn down in front of
    # the pin chain so the two fenders read as separate forgings.
    for s in SIDES:
        hose([(s*.336,.811,-1.527),(s*.414,.849,-1.045),(s*.438,.928,-.329),
              (s*.438,.92,.498),(s*.412,.886,1.11),(s*.389,.784,1.543)],
             .023,20,stuff=mid)
        for z,y in [(-1.171,.865),(-.612,.911),(.591,.944),(1.203,.879)]:
            cap((s*.376,y,z),(s*.487,.87,0),.032)
    skirts(e)
    # Hinged tool hatch at the heel and transverse scarf at the bend.
    service_lid((.011,1.074,-.934),(0,.978,-.235),.484,.33,cast)
    with move(T((0,1.209,.52)) @ rot(4,'X')):
        plate(octagon(.668,.078,.02),.03,along='Y',stuff=dark)
        pin((-.314,.022,0),(.314,.022,0),.018,steel)
        for x in (-.214,.214):
            pin((x-.055,.022,0),(x+.055,.022,0),.029,boom)
    # Rock deflector on the outside upright, leaving the wheel hubs exposed.
    with move(T((e*.423,.629,0))):
        plate([(-.953,.104),(-.691,-.109),(.726,-.109),(.951,.121)],
              .022,along='X',round=.019,stuff=dark)
        plate([(-.794,.081),(-.614,-.067),(.614,-.067),(.783,.081)],
              .012,(e*.016,0,0),along='X',round=.014,stuff=mid)
        for z in (-.608,.608):
            pin((e*.003,.031,z),(-e*.067,.153,z),.031,mid,24)
            cap((e*.023,.009,z),(e,0,0),.027)
    for z in (-.47,-.289,-.108):
        with move(T((0,1.192,z)) @ rot(-4,'X')):
            plate(octagon(.474,.106,.025),.068,along="Y",stuff=deep,round=.012)
            plate(octagon(.408,.065,.019),.018,(0,.039,0),along="Y",stuff=joint)
            pin((-.183,.048,-.012),(.183,.048,-.012),.012,steel,20)


def skirts(e):
    # Side guards stand on the lip. Keep the sprung bogies and the
    # engagement between the sprocket and the upper run in full view.
    for j in SIDES:
        # A bridge above the highest rubber lug, outside the pin ends.
        for t in (-.191,.203):
            plate(octagon(.119,.121,.024),.137,(e*.364,.747,.988*j+t),
                  along="X",round=.013,stuff=cast)
        with move(T((e*.427,.694,.988*j))):
            plate([(-.401,.11),(.304,.11),(.374,.038),(.359,-.121),(.212,-.192),
                   (-.212,-.167),(-.399,-.031)],.03,along="X",round=.012,steps=4,stuff=mid)
            plate(octagon(.633,.17,.046),.015,(e*.022,-.024,0),
                  along="X",round=.014,stuff=iron)
            for k in SIDES:
                bolt((e*.028,-.021,k*.249),(e,0,0),.023)
        # Retaining clips, with a short weld by each clamp.
        for z,y in [(-.52,1.178),(.237,1.188),(.737,1.155)]:
            with move(T((j*.308,y,z))):
                plate(octagon(.085,.143,.021),.081,along="Y",stuff=dark,round=.012)
                bolt((0,.04,0),(0,1,0),.023)
                seam([(j*.044,-.021,-.06),(j*.044,-.021,.06)],.008,(0,1,0))
    with move(T((0,.88,1.424)) @ rot(16,'X')):
        plate(octagon(.61,.119,.045),.148,along="Y",round=.023,stuff=stripe)
        pin((-.324,.07,.054),(.324,.07,.054),.021,steel,32)
    with move(T((e*.412,.662,0))):
        service_lid((e*.03,0,.313),(e,0,0),.19,.308,cast)
        handles((e*.022,0,-.391),(e*.022,0,-.106),(e*.025,0,0),.012)
        for i in range(4):
            plate(octagon(.074,.102,.018),.036,(e*.022,.01,-.017+i*.053),
                  along='X',turn=(0,20,0),stuff=deep)
