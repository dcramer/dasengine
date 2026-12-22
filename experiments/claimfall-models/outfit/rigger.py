"""No. 63, a loader with a rotary cutting torch and a parallel grab."""
from _pit import *
from _drill import solve,swivel
from _breaker_rig import bell

REST={"base":("",I),"hips":("base",T((0,1.03,.05))),"cab":("hips",T((0,1.25,0)))}
for s,k in SIDES_NAMED:
    REST["thigh"+k]=("hips",T((s*.343,1.035,.045)))
    REST["shin"+k]=("thigh"+k,T((s*.437,.61,.348)))
    REST["foot"+k]=("base",T((s*.49,.21,-.062)))
    REST["arm"+k]=("cab",T((s*.933,1.737,.018)))
    REST["fore"+k]=("arm"+k,T((s*1.068,1.137,-.072)))
for s,k in SIDES_NAMED:
    REST["jaw"+k]=("forer",T((1.068+s*.173,1.137,-.921)))
for tag in ("bit","arc"):
    REST[tag]=("forel",T((-1.068,1.137,-.92)))
REST["load"]=("base",T((0,1.64,.1)))
CLIPS=dict(idle=90,walk=40,run=16,build=60,dig=90,carry=40,fall=45)


def p(key):
    return REST[key][1].translation


def motion(name,t):
    fast=name=="run"
    hauling=name=="carry"
    gait=name in ("run","walk","carry")
    w=t*tau
    work=name in ("dig","build")
    f=ramp(t,.07,.84) if name=="fall" else 0
    crash=bell(t,.81,.865,1) if name=="fall" else 0
    weight=(1-cos(w))*.5 if work else 0
    cut=weight if name=="dig" else 0
    lower=.026+(.09+.048*cos(2*w-1) if gait else .013*cos(w))+.082*cut
    sway=.049*sin(w-.51) if gait else .014*sin(w)
    travel=(3.2 if fast else 1.44)*t if gait else 0
    body=T((sway,-lower-.229*f+.037*crash,.36*f))
    cab=body @ about(p("hips"),turn(80*f-9*crash-(11 if fast else 3)-7*cut+1.9*sin(w),"X")
                       @ turn((6 if gait else 2)*sin(w-.81),"Y") @ turn(2.4*sin(w),"Z"))
    q={"base":T((0,0,-travel)),"hips":body,"cab":cab}
    for s,k in SIDES_NAMED:
        a,b,c=(p(j+k) for j in ("thigh","shin","foot"))
        phase=(t+(s<0)*.5)%1
        down=3/16 if fast else .55
        v=max(0,(phase-down)/(1-down))
        lift=sin(pi*v)**1.55
        z=(3.2 if fast else 1.44)*(phase-down*.5-ramp(v,0,1))
        foot=T((0,lift*(.293 if fast else .14),z)) if gait else I
        q["foot"+k]=foot
        hip=body @ a
        knee=solve(hip,foot @ c,V((s*.15,0,1)),(a-b).length,(b-c).length)
        q["thigh"+k]=swivel(a,b,hip,knee)
        q["shin"+k]=swivel(b,c,knee,foot @ c)
        active=work and s<0
        swing=(s*14*sin(w-.6) if gait and not hauling else 2*sin(w))
        arm=cab @ about(p("arm"+k),turn(5+swing+21*weight*active+12*hauling-33*f,"X"))
        tilt=-20-19*cut*active+24*(name=="build" and active)+16*hauling+27*f
        q["arm"+k]=arm
        q["fore"+k]=arm @ about(p("fore"+k),turn(tilt-.78*swing-21*weight*active+4*sin(2*w),"X")
                                       @ turn(s*(8+12*hauling),"Y"))
    for s,k in SIDES_NAMED:
        q["jaw"+k]=q["forer"] @ T((s*(-.071 if hauling else .047*cos(w)),0,0))
    q["bit"]=q["forel"] @ about(p("bit"),turn(2160*t if work else 0,"Z"))
    q["arc"]=q["forel"] @ T((0,0,-(.431+.031*sin(7*w)) if name=="build" else 0))
    q["load"]=q["forer"] @ T(V((1.068,1.137,-1.24))-p("load")) if hauling else body
    return q


def body():
    with bone("hips"),group("gear"):
        pin((-.612,1.037,.045),(.612,1.037,.045),.194,graph)
        low(0,1.147,.037,.683,.358,.627,ochre,.136,.034)
    with bone("cab"),group("towers"):
        crown(O,[(-.718,.41,.641,.101,0,1.701),(-.516,.71,.893,.156,0,1.694),
                 (.316,.823,.904,.159,0,1.676),(.68,.69,.64,.151,0,1.651)],vent,r=.035)
        with face(0,1.783,-.704,0,13):
            slab(0,0,0,.499,.608,.16,dark,.102,.033)
            slab(0,0,-.084,.422,.512,.071,shield,.086,.025)
        slab(0,2.121,-.361,.412,.271,.579,cast,.087,.033)
        for s,k in SIDES_NAMED:
            x=s*.551
            crown((x,0,0),[(1.293,.39,.82,.108,0,.04),(1.484,.559,1.182,.105,0,-.012),
              (2.001,.558,1.169,.113,0,-.013),(2.16,.47,.938,.109,0,.063),
              (2.598,.354,.707,.079,0,.14)],team,"Y",.029)
            with face(x,2.298,-.335,0,23):
                slab(0,0,0,.329,.522,.119,graph,.049,.017)
            low(x,1.499,.541,.481,.788,.411,vent,.123,.022)
        if DETAIL:
            cockpit()


def leg(s,k):
    a,b,c=(p(j+k) for j in ("thigh","shin","foot"))
    with bone("thigh"+k),group("gear"):
        pin(a,b,.155,mid)
        pin(b-V((.173,0,0)),b+V((.173,0,0)),.153,graph)
    with bone("shin"+k),group("feet"):
        crown((s*.475,0,0),[(.152,.434,.574,.095,0,-.106),(.304,.47,.629,.074,0,-.074),
            (.534,.384,.471,.072,0,.211),(.681,.315,.37,.07,0,.316)],cast,"Y",.021)
    with bone("foot"+k),group("feet"):
        low(c.x,.089,-.074,.477,.178,.632,graph,.092,.024)
        for j in SIDES:
            crown((c.x+j*.119,.089,0),[(-.659,.137,.127,.029,0,-.025),(-.371,.205,.198,.035,0,.011),
                   (-.191,.183,.189,.035,0,.023)],mill,r=.012)
    if DETAIL:
        tread(s,k,a,b,c)


def tool(s,k):
    a,b=p("arm"+k),p("fore"+k)
    with bone("arm"+k),group("gear"):
        pin(a,b,.126,vent)
        pin((s*.704,a.y,a.z),(s*1.177,a.y,a.z),.251,cast)
        crown((s*.97,0,0),[(1.501,.396,.46,.086),(1.823,.411,.591,.085),
                              (1.995,.311,.471,.074)],mill,"Y",.025)
    with bone("fore"+k),group("mount"),face(*b):
        crown(O,[(-.854,.518,.51,.092),(-.662,.498,.503,.103),
               (-.549,.419,.431,.102),(-.173,.351,.357,.071),(.146,.29,.284,.076)],vent,r=.024)
        crown(O,[(-.641,.456,.483,.093),(-.48,.461,.432,.091),(-.159,.379,.361,.081)],ochre,r=.014)
        if s>0:
            slab(0,0,-.83,.761,.329,.209,cast,.061,.019)
        else:
            tube(.246,.161,(0,0,-.848),"Z",sides=60,stuff=mid)
    if s<0:
        with bone("bit"),group("ram"),face(*p("bit")):
            lathe([(.202,0),(.184,.114),(.139,.183),(.084,.421),(.029,.622)],turn=(-90,0,0),sides=72,stuff=piston)
        with bone("arc"),group("ram"):
            pin((-1.068,b.y,-1.487),(-1.068,b.y,-1.019),.02,bright)
    else:
        for j,d in SIDES_NAMED:
            with bone("jaw"+d),group("ram"),face(*p("jaw"+d)):
                plate([(j*x,z) for x,z in [(-.003,-.013),(.139,.036),(.168,-.322),(.091,-.609),
                      (-.061,-.675),(-.047,-.56),(.027,-.448)]],.165,along="Y",round=.014,stuff=mid)
        with bone("load"),group("ore"):
            with face(*p("load")):
                crown(O,[(-.18,.151,.126,.025),(-.042,.243,.301,.049),(.156,.185,.244,.038)],copper,r=.015)
    if DETAIL:
        fittings(s,k,a,b)


def build():
    body()
    for s,k in SIDES_NAMED:
        leg(s,k)
        tool(s,k)
        if DETAIL>=2:
            rebuild(s,k)




shield=enamel("windscreen","223444",.092)

def cockpit():
    # The fixed intake towers carry replaceable filters and a bolted bonnet.
    for s,k in SIDES_NAMED:
        x=.551*s
        with face(x,2.298,-.335,0,23):
            grille(0,0,-.052,.337,.49,10,vent)
        low(x,2.569,.14,.371,.062,.734,vent,.078,.009)
        low(x,2.592,.14,.303,.014,.565,mill,.051,.006)
        for j in SIDES:
            bolt((x,2.598,.14+j*.204),U,.015)
        slab(x,1.751,-.596,.469,.516,.092,vent,.084,.018)
        slab(x,1.756,-.639,.419,.461,.049,team,.073,.013)
        lamp(x,1.829,-.673,.089)
        if s<0:
            grille(x,1.613,-.657,.318,.147,3)
        else:
            slab(x,1.614,-.669,.359,.139,.041,graph,.022,.005)
            legend("DAYS WITHOUT",x,1.645,-.69,.023)
            legend("ACCIDENT  0",x,1.59,-.69,.028,ochre)
        for j in SIDES:
            bolt((x+.181*j,1.918,-.661),F,.014)
            handles((x+j*.233,1.596,-.611),(x+j*.233,1.904,-.611),(0,0,-.064),.013,mill)
        with face(x,1.731,.714,180):
            grille(0,0,0,.384,.427,6)
            for j in SIDES:
                pin((j*.181,-.413,0),(j*.181,.265,0),.024,mid)
            hatch_plate(0,-.29,0,.329,.156)
        with face(x,2.212,.534,180,12):
            hatch_plate(0,0,0,.303,.38,team)
        with face(s*.809,1.77,.37,-90*s):
            service_lid((0,0,0),F,.28,.359,cast,eye=True)
        low(x,1.434,.58,.474,.115,.394,mid,.095,.017)
        tube(.167,.261,(x,1.241,.589),hole=.111,sides=64,round=.011,stuff=vent)
        bank((x,1.121,.589),D,.178)
        with face(x,1.144,.589):
            repeats(12,"Y",lambda:slab(0,0,.073,.012,.053,.086,graph,.004,.003))
        conduit([(s*.237,1.083,.103),(s*.347,1.112,.366),(s*.324,1.242,.483),
                 (s*.261,1.367,.42)],.027)
        pin((s*.288,1.406,-.61),(s*.263,1.966,-.58),.027,mid)
    with face(0,1.783,-.704,0,13):
        rim([(-.053,.505,.616,.114),(-.113,.49,.582,.106),(-.118,.405,.499,.085),
             (-.063,.389,.477,.078)],piston,.005)
        slab(0,-.019,-.124,.427,.022,.021,vent,.007,.003)
        for s in SIDES:
            for j in SIDES:
                bolt((s*.135,j*.256,-.116),F,.009)
        pin((-.136,.284,-.099),(.14,.284,-.099),.028,mill)
        for s in SIDES:
            tube(.036,.077,(s*.111,.284,-.099),"X",sides=32,stuff=ochre)
    with face(0,2.156,-.662):
        slab(0,0,0,.337,.203,.126,graph,.056,.019)
        lamp(0,0,-.081,.097)
        for j in SIDES:
            bolt((j*.126,0,-.067),F,.015)
    low(0,2.12,.077,.503,.127,.614,mill,.086,.017)
    service_lid((0,2.184,.091),U,.316,.446,graph,eye=True)
    handles((-.173,1.369,-.618),(.173,1.369,-.618),(0,-.093,-.104),.024,ochre)
    with face(0,1.693,.68,180):
        hatch_plate(0,0,0,.613,.523,mid)
        grille(0,.136,-.054,.422,.169,4)
        # Lunch tin clamped to the rear access, with a folded handle.
        slab(0,-.139,-.154,.401,.203,.178,ochre,.033,.016)
        slab(0,-.07,-.159,.412,.034,.184,graph,.011,.006)
        handles((-.09,-.045,-.152),(.09,-.045,-.152),(0,.075,0),.012,joint)
        for j in SIDES:
            slab(j*.143,-.09,-.25,.034,.108,.031,steel,.008,.004)
        legend("63",0,-.165,-.244,.075,joint)


def tread(s,k,a,b,c):
    n=(s,0,0)
    with bone("thigh"+k),group("gear"):
        for v,r in [(a,.201),(b,.133)]:
            hub(v+V((s*(.265 if v==a else .166),0,0)),n,r,cast,7)
        ribs(a.lerp(b,.216),a.lerp(b,.827),.168,9)
        pin(a+V((s*.168,0,0)),b+V((s*.106,0,0)),.048,piston)
    with bone("shin"+k),group("feet"):
        with face(c.x,.444,-.176,0,48):
            slab(0,0,0,.396,.619,.128,vent,.041,.021)
            slab(0,0,-.074,.343,.507,.058,team,.059,.012)
            service_lid((0,.027,-.104),F,.243,.236,mid)
            for j in SIDES:
                bolt((j*.134,-.169,-.102),F,.014)
        hub(c+V((s*.228,0,0)),n,.147,mid,6)
        conduit([(c.x+s*.15,.307,.075),(c.x+s*.227,.433,.288),
                 (c.x+s*.223,.562,.421),(c.x+s*.109,.59,.436)],.023)
        for j in SIDES:
            pin((c.x+j*.164,.281,-.351),(c.x+j*.117,.628,.173),.029,mid)
    with bone("foot"+k),group("feet"):
        for j in SIDES:
            x=c.x+.119*j
            low(x,.026,-.516,.164,.052,.294,joint,.029,.008)
            for i in range(4):
                slab(x,.148+i*.018,-.601+.047*i,.133,.026,.024,mid,.009,.006)
            bolt((x,.191,-.357),U,.021)
        low(c.x,.052,-.017,.493,.099,.549,dark,.081,.016)
        for i in range(6):
            low(c.x,.029,-.231+i*.083,.506,.056,.057,vent,.019,.009)
        low(c.x,.131,.251,.352,.134,.114,stripe,.059,.016)


def auger():
    # Helical hard-facing. A broken pair of lips feeds chips back to the collar.
    def flight(mesh):
        last=None
        for i in range(217):
            t=i/216
            a=t*6.2*pi
            r=.192-.157*t
            ring=[]
            for h,z in ((-.028,-.028),(.034,-.01),(.037,.007),(-.028,.029)):
                u=r+h*(1-.71*t)
                ring.append(mesh.verts.new((u*cos(a),u*sin(a),-.034-.561*t+z)))
            if last:
                for j in range(4):
                    mesh.faces.new((last[j-1],ring[j-1],ring[j],last[j]))
            else:
                mesh.faces.new(ring)
            last=ring
        mesh.faces.new(last)
    obj=art._new(art._mesh(flight),steel,None,"flute")
    art._round(obj,.003,3,27)
    for j in range(22):
        t=.019+.043*j
        with move(turn(t*1116,"Z") @ T((.224-.182*t,0,-.034-.561*t))):
            slab(0,0,0,.026,.038,.019,mid,.006,.004)
    tube(.044,.088,(0,0,-.594),"Z",sides=48,hole=.024,stuff=copper)


def fittings(s,k,a,b):
    n=(s,0,0)
    x,y,z=b
    with bone("arm"+k),group("gear"):
        hub((s*1.17,a.y,a.z),n,.225,mid,9)
        bank((s*1.159,a.y,a.z),n,.268)
        pin((s*.901,1.276,.026),(s*.877,1.703,.072),.054,piston)
        ribs(a.lerp(b,.28),a.lerp(b,.961),.142,13)
        conduit([(s*1.076,1.767,.194),(s*1.177,1.732,.294),(s*1.241,1.391,.283),
                 (s*1.194,1.269,.082),(s*1.076,1.187,.003)],.034)
        slab(s*.963,1.757,-.261,.222,.291,.091,team,.049,.014)
        legend("63",s*.963,1.786,-.309,.065)
    with bone("fore"+k),group("mount"),face(*b):
        pin((-.218,0,0),(.218,0,0),.167,cast)
        hub((s*.214,0,0),n,.162,vent,7)
        for j in SIDES:
            pin((j*.18,.142,-.606),(j*.134,.109,-.103),.033,mid)
            pin((j*.168,-.133,-.676),(j*.132,-.119,-.048),.039,piston)
        with face(0,.21,-.412,0,8):
            service_lid(O,U,.234,.325,mid,eye=True)
        with face(s*.204,0,-.404,-90*s):
            slab(0,0,0,.393,.192,.045,vent,.039,.008)
            grille(0,0,-.028,.331,.147,4)
        for j in SIDES:
            slab(0,j*.243,-.723,.383,.065,.13,stripe,.015,.007)
            for i in SIDES:
                bolt((i*.154,j*.278,-.726),(0,j,0),.018)
        if s<0:
            bank((0,0,-.909),F,.256,12)
            with face(0,0,-.879,0,-90):
                repeats(16,"Y",lambda:slab(0,0,.223,.022,.102,.062,graph,.006,.005))
        else:
            for j in SIDES:
                pin((-.336,j*.114,-.962),(.336,j*.114,-.962),.031,piston)
                for i in SIDES:
                    slab(i*.331,j*.107,-.932,.082,.109,.148,vent,.021,.009)
    if s<0:
        with bone("bit"),group("ram"),face(*p("bit")):
            auger()
    else:
        for j,d in SIDES_NAMED:
            with bone("jaw"+d),group("ram"),face(*p("jaw"+d)):
                slab(.061*j,0,-.047,.128,.31,.151,vent,.024,.009)
                for i in SIDES:
                    hub((.061*j,.151*i,-.047),(0,i,0),.058,mid)
                for i in range(7):
                    z=-.166-i*.053
                    slab(j*(.007+.005*i),0,z,.062,.181,.031,steel,.008,.006)
                with face(j*.104,.085,-.254,0,0):
                    low(0,0,0,.074,.017,.322,stripe,.023,.004)
                for i in SIDES:
                    bolt((j*.063,.082*i,-.567),(0,i,0),.016)




def rebuild(s,k):
    x=.551*s
    n=(s,0,0)
    with bone("cab"),group("towers"):
        # Wind deflector, roof guard and the seams around the battery doors.
        with face(x,2.298,-.335,0,23):
            channel(-.119,-.012,.383,.523,.039,.022,mill,.004)
            for j in SIDES:
                for i in (-1,0,1):
                    bolt((j*.18,.201*i,-.12),F,.007)
        with face(x,2.598,.134):
            for j in SIDES:
                pin((.138*j,-.01,-.214),(.138*j,-.01,.214),.012,mid,24)
            for i in range(7):
                low(0,-.001,(i-3)*.042,.207,.007,.019,vent,.006,.002)
        for j in SIDES:
            with face(x+s*.194*j,2.326,.129,-90*s*j,-7):
                hatch_plate(0,0,.008,.425,.329,team)
        with face(x,1.713,.753,180):
            for j in SIDES:
                for i in range(4):
                    bolt((j*.183,.17-.098*i,-.028),F,.012)
                conduit([(j*.129,-.367,.029),(j*.127,-.419,-.039),
                          (j*.078,-.524,-.035),(j*.077,-.572,.116)],.017)
        bank((x,1.201,.59),D,.189,12,cast)
        with face(x,1.156,.59):
            repeats(18,"Y",lambda:pin((0,-.031,.156),(0,.173,.168),.011,mid,20))
        seam([(x-.146,1.503,-.647),(x+.146,1.503,-.647)],.003,F)
        for j in SIDES:
            with face(x+j*.177,1.476,-.565):
                slab(0,0,0,.065,.124,.117,mid,.011,.007)
                bolt((0,0,-.058),F,.018)
        with face(x,1.695,-.669):
            for i in SIDES:
                bolt((.149*i,.114,-.006),F,.012)
    with bone("hips"),group("gear"):
        ribs((s*.109,1.138,-.239),(s*.287,1.138,-.239),.072,9,vent)
        for j in SIDES:
            bolt((s*.201,1.139+.088*j,-.277),F,.019)
    with bone("arm"+k),group("gear"):
        with face(s*1.189,1.738,.018,-90*s):
            bank(O,F,.176,10,cast)
            for j in SIDES:
                pin((-.121,.106*j,-.027),(.121,.106*j,-.027),.011,vent,28)
        a,b=p("arm"+k),p("fore"+k)
        for j in SIDES:
            off=V((j*.102,0,-.114))
            pin(a+off,b+off,.044,graph,48)
            ribs(a.lerp(b,.407)+off,a.lerp(b,.849)+off,.049,12,mid)
        with face(x+.415*s,1.677,-.291):
            for j in SIDES:
                bolt((.071*j,.009,-.01),F,.012)
    with bone("fore"+k),group("ram"),face(*p("fore"+k)):
        bank((s*.209,0,0),n,.179,12)
        for j in SIDES:
            for i in SIDES:
                ribs((.153*j,.133*i,-.54),(.139*j,.119*i,-.217),.043,16,vent)
                pin((.146*j,.133*i,-.511),(.145*j,.126*i,-.462),.052,ochre)
        with face(0,0,-.621):
            channel(-.021,.017,.493,.483,.083,.048,mid,.006)
            for j in SIDES:
                for i in SIDES:
                    bolt((.151*j,.218*i,-.024),F,.014)
        seam([(-.14,.266,-.683),(.14,.266,-.683)],.003,U)
        for j in SIDES:
            for i in (-1,0,1):
                bolt((.253*j,.126*i,-.752),(j,0,0),.015)
        if s<0:
            for z in (-.784,-.863):
                tube(.254,.028,(0,0,z),"Z",hole=.227,sides=92,round=.004,stuff=copper)
        else:
            for i in SIDES:
                ribs((-.18,i*.119,-.961),(.18,i*.119,-.961),.035,21)
    with bone("foot"+k),group("feet"):
        x=p("foot"+k).x
        for j in SIDES:
            xx=x+.122*j
            pin((xx-.09,.164,-.379),(xx+.09,.164,-.379),.049,vent)
            for i in SIDES:
                hub((xx+i*.084,.164,-.379),(i,0,0),.041,mill)
            for i in range(6):
                low(xx,.015,-.639+i*.043,.181,.028,.023,mid,.009,.004)
    with bone("shin"+k),group("feet"):
        a,b=p("shin"+k),p("foot"+k)
        bank(b+V((s*.23,0,0)),n,.157,10)
        for j in SIDES:
            offset=V((j*.117,0,.124))
            pin(a+offset,b+offset,.052,piston)
            ribs(a+offset,a.lerp(b,.62)+offset,.068,12,dark)
        with face(x,.444,-.21,0,48):
            for j in SIDES:
                for i in (-1,0,1):
                    bolt((j*.144,.176*i,-.071),F,.011)
    with bone("jaw"+k),group("ram"),face(*p("jaw"+k)):
        for i in range(5):
            bolt((s*.093,.093,-.126-i*.067),U,.011)
        for i in SIDES:
            ribs((s*.109,i*.054,-.129),(s*.128,i*.054,-.351),.025,8,vent)


make("rigger",REST,CLIPS,motion,build)
