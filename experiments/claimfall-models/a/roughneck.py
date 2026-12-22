"""Shift 39. A salvaged pressure suit on the warden bind pose."""
from _bench import *
import _patina
_patina.install(_patina.factory)
from das_armour import shell
from das_insects import folds

skeleton("../../../games/lowlight/client/models/warden.model")
wear_size(.50)
wax = cloth((.166,.117,.075),dirt=.6,folds=.0016)
seal = plastic((.027,.032,.032),rough=.68)
coal = paint((.069,.089,.087),wear=.52)
sun = paint((.94,.49,.035),wear=.55,primer=(.34,.091,.029))
side = paint((.035,.43,.39),wear=.49)
iron = bare((.39,.37,.32),brushed="Y")
web = cloth((.073,.071,.052),thread=.0016)
visor = glass((.026,.066,.073),metal=.45)
sides = [(1,".r"),(-1,".l")]


def drape(part, **options):
    # Reuse the simulated positions for inspection, checking and baking.
    import hashlib
    xyz=np.empty(len(part.data.vertices)*3,dtype=np.float32)
    part.data.vertices.foreach_get("co",xyz)
    key=hashlib.sha256(xyz.tobytes()+repr((options,bpy.app.version)).encode()).hexdigest()
    path=os.path.join("target","contest","a","cloth-"+key+".npy")
    os.makedirs(os.path.dirname(path),exist_ok=True)
    if os.path.isfile(path):
        part.data.vertices.foreach_set("co",np.load(path))
        part.data.update()
    else:
        fold(part,**options)
        part.data.vertices.foreach_get("co",xyz)
        np.save(path,xyz)


def miner():
    # Collapse the facial rig to head. Keep all weights and names on the warden skeleton.
    import das_people
    before = set(art._all())
    das_people.bone = lambda name: bone("head")
    das_people.hang = lambda *args: None
    face = das_people.person(tone=(.46,.239,.155),age=1.26,stubble=1.32,nose=1.09,
                             strong=.77,brows=.78,iris=(.115,.088,.05),seed=39)
    for part in set(art._all())-before:
        part["skin"] = "face"
        matters(part,12 if part == face else 5)
        # Narrow the aperture between the two lids and bring down one brow.
        if part.name.startswith("ball") and .025 < part.dimensions.x < .039 and part.dimensions.y < .027:
            y=sum(v.co.y for v in part.data.vertices)/len(part.data.vertices)
            if y>1:
                part.location.y += -.0032 if y>1.756 else .0006
        if part.name.startswith("horn"):
            part.location.y-=.004 if part.dimensions.x>.02 else .002
    press(face,[((.026,1.738,-.084),(0,-.002,-.0016),(.027,.009,.017),"both"),
                ((.026,1.687,-.085),(0,-.0035,0),(.012,.011,.018),"both")])


def helmet():
    with bone("neck"):
        lathe([(0,1.515),(.142,1.515),(.184,1.55),(.19,1.59),(.166,1.61),(0,1.61)],
              sides=72,round=.008,stuff=coal)
    with bone("head"):
        center = (0,1.735,0)
        miner()
        liner = ball((.263,.285,.256),(0,1.731,.004),sides=60,stuff=seal)
        cut(liner,ball((.184,.26,.238),(0,1.74,-.087),sides=56),round=.004)
        for s,_ in sides:
            hose([(s*.058,1.807,-.072),(s*.083,1.748,-.065),(s*.069,1.68,-.067),
                  (s*.042,1.64,-.075)],.016,stuff=web)

        dome = ball((.332,.33,.352),center,sides=80,stuff=sun)
        cut(dome,ball((.303,.304,.319),center,sides=64),round=.001)
        cut(dome,box((.249,.177,.29),(0,1.728,-.192),round=.058,steps=10),round=.004)
        cuff((0,1.82,0),(0,1,0),.149,.033,side)
        tube(.04,.095,(.174,1.761,-.032),along="Z",stuff=coal)
        # Rounded rectangular gasket following the compound curvature of the bowl.
        for j,(rad,depth,mat) in enumerate([(.014,0,seal),(.006,.012,iron),(.008,-.013,visor)]):
            rim=[]
            for i in range(65):
                a=i*tau/64
                x=(.123-j*.003)*math.copysign(abs(sin(a))**.55,sin(a))
                y=(.087-j*.002)*math.copysign(abs(cos(a))**.55,cos(a))-.007
                z=-.176*math.sqrt(max(.08,1-(x/.166)**2-(y/.165)**2))
                rim.append((x,y+1.735,z-depth))
            hose(rim,rad,sides=12,smooth=2,stuff=mat)
        for y,r,m in [(1.582,.187,iron),(1.56,.185,seal),(1.609,.154,seal),(1.806,.151,coal)]:
            ring(r,.007,(0,y,0),sides=68,stuff=m)
        for s,_ in sides:
            for x,r,m in [(.161,.06,seal),(.172,.048,coal),(.181,.034,iron),(.186,.026,seal)]:
                tube(r,.016,(s*x,1.696,.004),along="X",stuff=m)
        for z,r,m in [(-.079,.045,iron),(-.086,.037,seal),(-.09,.031,plastic((1,.78,.36),rough=.14))]:
            tube(r,.009,(.174,1.761,z),along="Z",stuff=m)
        for z in [-.056,-.01]:
            cuff((.174,1.761,z),(.05,.1,1),.041,.019,web,.003)
        case((0,1.704,.169),.133,.1,.036,coal)
        for i in range(4):
            case((0,1.68+i*.015,.187),.097,.008,.009,seal,.003,.002)
        # Crown stiffeners and brass lock dogs.
        for s,_ in sides:
            hose([(s*.056,1.83,-.126),(s*.062,1.879,-.026),(s*.064,1.864,.073),
                  (s*.057,1.795,.148)],.006,stuff=coal)
        for i in range(12):
            a=tau*i/12
            box((.033,.032,.013),(.185*sin(a),1.577,.185*cos(a)),turn=(0,i*30,0),stuff=iron)
        # The pack has no translucent PBR pass. Float the scratches between two inset
        # specular crescent edges and leave the optical centre clear.
        for s,_ in sides:
            shell((0,1.651,0),(0,1.806,0),[(0,.153,.164,36,41),(.4,.157,.178,33,49),
                  (.73,.157,.176,34,49),(1,.152,.163,37,43)],front=(0,0,-1),
                  thick=.002,lip=.0004,stuff=visor,across=10)
            if s<0:
                # Reflect only this cheek.
                a=art._all()[-1]
                art._settle(a)
                a.data.transform(Matrix.Diagonal((-1,1,1,1)))
                a.data.flip_normals()
            for i in range(3 if s>0 else 2):
                u=1.687+.007*i+.079*(s>0)
                horn([(s*.111,u,-.121),(s*.091,u+.004,-.147),(s*(.076-.009*i),u+.005+i*.007,-.161)],
                     .00086,tip=.00014,sides=6,stuff=iron)

        for s,_ in sides:
            hose([(s*.12,1.65,.07),(s*.196,1.574,.173),(s*.169,1.432,.26)],.017,stuff=seal)


def torso():
    with bone("soft"):
        suit = merge([ball((.417,.273,.297),(0,.973,.012)),
                      limb((0,1.045,.015),(0,1.26,.016),.148,.157),
                      limb((-.086,1.388,.015),(.086,1.388,.015),.142),
                      limb((-.187,1.466,.02),(.187,1.466,.02),.091)],
                      soft=.029,voxel=.009,stuff=wax)
        drape(suit,grow=.135,hold=[((0,1.065,0),.2),((0,1.43,0),.19),((0,.94,0),.16)],stiff=2,steps=18)
    with bone("chest"):
        chest = shell((0,1.265,.011),(0,1.515,.016),
            [(0,.175,.17,-33,33),(.15,.187,.177,-58,58),(.54,.227,.184,-61,61),
             (.76,.218,.174,-50,50),(1,.195,.153,-31,31)],square=2.8,ridge=.006,stuff=sun,thick=.012)
        case((0,1.35,.206),.382,.536,.161,coal,.05,.017)
        case((0,1.36,.287),.31,.44,.052,seal,.047,.013)
        pack = case((0,1.409,.309),.29,.296,.038,sun,.038,.01)
        case((0,1.22,.31),.263,.099,.028,iron)
        words("O2  /  39",(0,1.515,.328),(0,0,1),pack,high=.041,color=(.04,.022,.014))
        bolts([(s*.122,y,.328) for s,_ in sides for y in (1.29,1.52)],(0,0,1),pack,.009,iron,"socket")
        for s,_ in sides:
            rod((s*.196,1.208,.213),(s*.196,1.49,.213),.035,iron)
            for y in [1.225,1.36,1.47]:
                cuff((s*.196,y,.213),(0,1,0),.035,.028,coal)
            hose([(s*.196,1.214,.21),(s*.195,1.121,.228),(s*.11,1.107,.25),
                  (s*.078,1.212,.304)],.014,stuff=seal)
        for i in range(3):
            box((.036,.04,.009),(-.054+i*.054,1.219,.325),turn=(0,0,-18),stuff=coal)
        # Off-centre impact crater in the rolled chest apron.
        art._settle(chest)
        press(chest,[((-.081,1.335,-.16),(0,.001,.006),(.031,.026,.02))])
        for s,_ in sides:
            for y in [1.303,1.343,1.465]:
                pt=V((s*.101,y,-.3))
                hit,spot,n,_=chest.ray_cast(pt,V((0,0,1)))
                if hit:
                    bolts([spot],n,chest,.007,iron,"round")
        tag=case((-.105,1.413,-.16),.095,.047,.011,seal,.005,.002,turn=(0,16,0))
        words("39",(-.1066,1.413,-.166),(-.276,0,-.96),tag,high=.029)
        for i in range(3):
            box((.012,.046,.009),(.078+i*.019,1.409,-.17+i*.006),
                turn=(0,-17,-23),stuff=coal)

        for i in range(7):
            box((.214,.012,.021),(0,1.31+i*.024,.334),turn=(24,0,0),stuff=coal)
        for s,_ in sides:
            pipe([(s*.138,1.115,.245),(s*.148,1.116,.344),(s*.148,1.577,.344),(s*.138,1.578,.243)],.013,bend=.026,stuff=iron)
            hose([(s*.125,1.472,-.11),(s*.172,1.51,-.043),(s*.164,1.547,.086),(s*.15,1.487,.189)],.026,stuff=web)
            case((s*.127,1.459,-.126),.041,.082,.018,iron,.008,turn=(0,-s*29,s*-15))
            hose([(s*.129,1.308,-.12),(s*.202,1.312,-.052),(s*.203,1.317,.072),(s*.16,1.317,.176)],.019,stuff=web)
        case((0,1.39,-.174),.105,.137,.027,coal)
        for r,z,m in [(.05,-.187,iron),(.043,-.195,seal),(.032,-.201,iron)]:
            tube(r,.014,(0,1.394,z),along="Z",stuff=m)
        for i in range(5):
            box((.049,.006,.008),(0,1.372+.011*i,-.209),stuff=seal)

    with bone("hips"),skin("face"):
        strap = band(.19,.078,.011,(0,1.062,.01),stuff=web)
        strap.scale.z=.84
        case((0,1.067,-.166),.103,.073,.028,iron,.015)
        case((0,1.067,-.182),.07,.044,.012,coal,.008)
        for i in [-1,1]:
            box((.016,.055,.013),(i*.018,1.067,-.19),stuff=iron)
        # Side cutter in an open leather loop and a coiled inspection lead.
        for i in [-1,1]:
            hose([(.216,.929,.008),(.235,1.094,.016*i),(.245,1.168,.04*i)],.013,stuff=seal)
            rod((.224,.974,.01*i),(.238,.902,.025*i),.011,iron)
        case((.24,1.03,0),.028,.073,.105,wax,.009)
        tube(.02,.024,(.235,.972,0),along="X",stuff=iron)
        for i in range(4):
            hose([(-.208,1.06,.018),(-.244,1.03,.06),(-.236,.878+i*.014,.091),
                  (-.21,.883+i*.013,.009),(-.206,1.05,-.037)],.007,stuff=seal)
        for s,_ in sides:
            hose([(s*.065,1.3,-.131),(s*.074,1.209,-.134),(s*.076,1.081,-.144)],.012,stuff=web)
        hose([(0,1.298,-.137),(0,1.207,-.145),(0,1.064,-.147)],.007,stuff=iron)

        for i in range(9):
            a=(i-4)*.665
            x,z=.198*sin(a),.01-.164*cos(a)
            box((.026,.093,.018),(x,1.062,z),turn=(0,-math.degrees(a),0),stuff=seal)
        for s,_ in sides:
            case((s*.125,1.024,-.129),.107,.155,.064,web,.018,.012,turn=(0,-s*34,0))
            case((s*.14,1.065,-.155),.115,.067,.032,wax,.016,turn=(0,-s*34,0))
            tube(.012,.012,(s*.15,1.049,-.17),along="Z",stuff=iron)
        for s,_ in sides:
            case((s*.18,1.015,.002),.089,.164,.112,web,.021,.012)


def limbs(s,suffix):
    a,b,c = V((s*.185,1.49,.02)),V((s*.4212,1.276,.03)),V((s*.596,1.083,0))
    hip,knee,ankle = V((s*.105,.966,.006)),V((s*.115,.53,-.01)),V((s*.12,.16,.028))
    with skin("sleeves"):
        with bone("soft"):
            upper = merge([limb(a,b,.092,.071),limb(b,c,.069,.05)],soft=.012,voxel=.006,stuff=wax)
            drape(upper,grow=.148,hold=[(a,.098),(b,.067),(c,.075)],steps=20,stiff=2.2)
            folds(b.lerp(a,.25),b.lerp(c,.2),.073,.071,high=.14,many=5,stuff=seal)
        with bone("arm"+suffix):
            cuff(a.lerp(b,.57),b-a,.083,.034,web)
            if s>0:
                shell(a.lerp(b,.12),a.lerp(b,.52),[(0,.095,.095,-57,57),(.32,.1,.102,-86,86),
                      (1,.092,.09,-71,71)],front=(.48,.5,-1),stuff=side)

        with bone("fore"+suffix):
            shell(c.lerp(b,.12),c.lerp(b,.77),[(0,.065,.063,-72,72),(.2,.071,.072,-95,95),
                 (.8,.082,.081,-92,92),(1,.079,.077,-61,61)],front=(s*.68,.68,-.43),ridge=.005,stuff=sun)
            cuff(c,b-c,.06,.052,coal)
            for t,r in [(.22,.072),(.64,.083)]:
                p=c.lerp(b,t)
                cuff(p,b-c,r,.021,web)
                box((.035,.029,.013),p+V((0,0,-r)),(0,0,s*42),stuff=iron)
            cuff(c,b-c,.063,.012,iron)
        with bone("hand"+suffix):
            palm=[limb(c,(s*.63,1.044,-.014),.042,.049)]
            for i in range(4):
                z=-.048+i*.024
                u=V((s*(.625+i*.004),1.043,z))
                v=V((s*(.653+i*.004),1.001+i*.002,z-.007))
                w=V((s*(.646+i*.004),.962+abs(i-1)*.009,z-.027))
                palm.extend([limb(u,v,.015,.013),limb(v,w,.013,.011)])
                limb(u+V((s*.02,.01,0)),v+V((s*.012,.007,0)),.010,.008,stuff=coal)
            palm.extend([limb((s*.603,1.06,-.034),(s*.59,1.022,-.079),.021,.017),
                         limb((s*.59,1.022,-.079),(s*.606,.993,-.084),.017,.014)])
            matters(merge(palm,soft=.0033,voxel=.0027,stuff=seal),3)
            case((s*.645,1.076,-.015),.019,.053,.078,web,.007,turn=(0,0,s*42))
    with skin("denim"):
        with bone("soft"):
            leg = merge([limb(hip,knee,.113,.089),limb(knee,ankle,.086,.071)],soft=.015,voxel=.0075,stuff=wax)
            drape(leg,grow=.151,hold=[(hip,.128),(knee,.086),(ankle,.096)],steps=22,stiff=2.5)
            folds(knee.lerp(hip,.15),knee.lerp(ankle,.16),.09,.089,many=6,high=.136,stuff=seal)
            y=.761+s*.056
            patch=lay([(s*x,y+v) for x,v in [(.069,-.063),(.149,-.07),(.174,.044),(.06,.064)]],
                      leg,stuff=web if s<0 else cloth((.32,.22,.119)))
            for x0,x1,v0,v1 in [(.074,.067,-.053,.055),(.142,.166,-.061,.037),
                                 (.074,.142,-.053,-.061),(.067,.166,.055,.037)]:
                for i in range(11):
                    row=[]
                    for t in (i/11,(i+.65)/11):
                        origin=V((s*(x0+(x1-x0)*t),y+v0+(v1-v0)*t,-.3))
                        hit,pt,n,_=patch.ray_cast(origin,V((0,0,1)))
                        if hit:
                            row.append(pt+n*.0003)
                    if len(row)==2:
                        limb(*row,.001,sides=6,stuff=iron,on=patch)
        with bone("leg"+suffix):
            cuff(hip.lerp(knee,.69),knee-hip,.105,.03,web)
            case((s*.211,.728,.014),.051,.171,.117,web,.021,.012)
            case((s*.225,.77,.016),.046,.072,.134,wax,.02,.009)
            tube(.012,.014,(s*.249,.762,.017),along="X",stuff=iron)

    with skin("boots"):
        with bone("shin"+suffix):
            for t,r in [(.28,.088),(.73,.097)]:
                p=ankle.lerp(knee,t)
                cuff(p,knee-ankle,r,.036,web)
                case(p+V((s*r,0,.026)),.019,.048,.05,iron,.007)
            shell((s*.115,.462,-.01),(s*.115,.565,-.01),[(0,.095,.116,-31,31),(.5,.108,.123,-59,59),
                  (1,.101,.116,-41,41)],thick=.009,stuff=coal)
            shin=shell(ankle.lerp(knee,.10),knee.lerp(hip,.12),[(0,.077,.086,-54,54),(.1,.085,.092,-85,85),
                 (.64,.1,.109,-78,78),(.84,.103,.115,-66,66),(1,.096,.112,-37,37)],square=2.4,ridge=.008,stuff=sun)
            art._settle(shin)
            for y in [.224,.316,.427]:
                for side_x in [-1,1]:
                    hit,pt,n,_=shin.ray_cast((s*.12+side_x*.054,y,-.19),(0,0,1))
                    if hit:
                        bolts([pt],n,shin,.008,iron,"socket")
            for offset in [-1,1]:
                hose([(s*.12+offset*.028,.235,-.07),(s*.12+offset*.033,.343,-.095),
                      (s*.12+offset*.039,.454,-.11)],.004,stuff=coal)
            for y in [.27,.43]:
                tube(.014,.018,(s*.219,y,.035),along="X",stuff=seal)

        with bone("foot"+suffix):
            sole = plate([(-.074,.114),(.073,.114),(.089,.075),(.068,-.02),(.094,-.129),(.079,-.19),
                         (.04,-.212),(-.052,-.208),(-.088,-.177),(-.092,-.102),(-.07,-.02),(-.085,.073)],
                         .052,(s*.125,.029,0),along="Y",round=.009,stuff=seal)
            merge([limb((s*.12,.175,.027),(s*.122,.104,.033),.079,.078),
                   ball((.169,.146,.238),(s*.125,.088,-.075)),
                   ball((.172,.112,.147),(s*.125,.087,-.123))],voxel=.005,soft=.014,stuff=coal)
            cuff((s*.12,.187,.026),(0,1,0),.081,.036,seal)
            for i in range(3):
                hose([(s*.19,.077,-.045+i*.023),(s*.168,.149,-.064+i*.021),
                      (s*.124,.164,-.068+i*.023),(s*.062,.12,-.05+i*.021)],.008,stuff=web)
            case((s*.12,.103,.107),.124,.085,.031,seal,.017)
            for i in range(3):
                case((s*.12,.083+i*.019,.125),.088,.01,.013,iron,.004)

            for i in range(7):
                box((.154,.023,.024),(s*.125,.013,.092-.045*i),turn=(0,s*(i%2-.5)*9,0),stuff=seal)
            shell((s*.125,.074,-.195),(s*.125,.074,-.102),[(0,.078,.046,-106,106),
                  (.47,.088,.065,-101,101),(1,.087,.072,-94,94)],front=(0,1,0),square=2.6,stuff=iron)



with asset("roughneck",triangles=150000):
    with skin("hood"):
        helmet()
    with skin("bib"):
        torso()
    for s,suffix in sides:
        limbs(s,suffix)
    consolidate()
