"""The Second Bow. The lead hand and foot are on +X. Front is -Z."""
from motifs import *
pairs=[(1,".r"),(-1,".l")]

def face():
    b="head"
    lens("lining",b,"stocking",(0,2043,2),(118,149,132),res=(44,26))
    def model(p,t,a):
        f=bell(a/.99)
        x=abs(p[...,0])
        y=p[...,1]
        p[...,2]+=f*(17*bell((x-49)/34)*bell((y-2058)/21)-26*bell(x/16)*bell((y-2031)/51)-13*bell((x-59)/31)*bell((y-2023)/25)-17*bell((y-2081-.16*x)/16))
    mask=sweep("mask",b,"bisque",[(0,1892,-98,8,10),(0,1917,-88,51,54),(0,1968,-62,83,75),(0,2020,-42,109,102),(0,2070,-31,117,103),(0,2130,-24,109,97),(0,2185,-21,62,54),(0,2200,-17,5,5)],axis=Y,detail=model,res=(108,76))
    for s,_ in pairs:
        for key,r,z in [("cast",16,0),("stocking",13,5),("flame",2.736,15)]:
            chase(mask,key,[(.48,.124*s,.15),(.513,.32*s,r*.864),(.541,.547*s,r),(.555,.78*s,r*.63),(.606,.973*s,.13)],offset=z,res=(24,44))
        chase(mask,"reed",[(.55,.06*s,.12),(.597,.29*s,4),(.614,.627*s,2.5),(.669,1.34*s,.15)],offset=1)
        chase(mask,"wire",[(.036,.28*s,.51),(.265,s*.96,1.8),(.53,1.158*s,2.4),(.821,1.104*s,.31)],offset=.6)
        band("ear",b,"cast",(s*111,2030,3),45,7,7,axis=unit(X*s+.02*F),steps=43)
        stud(b,"shell",(s*120,2024,3),19,32,18)
    for path in [[(.92,.63),(.783,.69),(.699,.438),(.606,.472),(.522,.538),(.421,.441),(.37,.599),(.231,.51),(.031,.73)],[(.421,.441),(.387,.212),(.323,.147),(.256,-.222)],[(.7,.433),(.721,.137),(.691,.051),(.738,-.315)]]:
        chase(mask,"wire",[(t,a,1.93 if i else .7) for i,(t,a) in enumerate(path)],offset=1.12,res=(14,60))
        for j in range(3):
            a=.48+j*.117
            chase(mask,"reed",[(.47+j*.008,s*a,.16),(.448,s*(a+.036),1.54),(.398+j*.022,s*(a-.067),.12)],offset=.29,res=(16,24))
    return mask

def fan():
    b="bodice"
    def point(t,a):
        r=126+t*(478+37*cos(a*2))
        return V([r*sin(a),1757+r*cos(a),158+144*t-51*sin(a)**2])
    for j in range(-6,7):
        a=j*.197
        pts=[]
        for t,w in [(0,11),(.39,34),(.75,49),(.922,58),(.977,39),(1,3)]:
            pts.append((*point(t,a),w,8+9*t))
        o=sweep("fan rib",b,"satin",pts,F,bow=.21,lip=4,res=(32,26))
        if abs(j)>2:
            def scallop(xyz,t,u):
                xyz[...,2]-=21*sin(t*pi)
            sweep("feather",b,"inlay",[(*point(t,a),w,5) for t,w in [(.322,5),(.59,32),(.823,43),(.958,15),(.991,.4)]],F,bow=.08,detail=scallop,res=(24,23))
        hem(o,"cast",1.397,w=4)
        hem(o,"wire",-.05,w=1.55)
        p=point(.812,a)+F*25
        axis=V([sin(a),cos(a),.19])
        side=V([cos(a),-sin(a),0])
        for s in [-1,1]:
            rod(b,"cast",[p-side*8*s,p+axis*64+side*s*36,p+axis*124+side*s*23,p+axis*161],5,m=24,front=F)
        stud(b,"shell",p+axis*74,12,23,13)
        stud(b,"wire",p+axis*159,6)
        if j%2==0:
            for u in [-1,1]:
                curl(b,"reed",p+axis*80+side*21*u,side*u*17,axis*33,4)
        rod(b,"cast",[point(t,a)-F*19 for t in [.16,.55,.78,1]],4,m=23)
    for t in [.173,.54]:
        rod(b,"reed",[point(t,a)+F*20 for a in np.linspace(-1.24,1.24,31)],6,m=54,front=F)

def torso():
    b="bodice"
    sweep("neck",b,"stocking",[(0,1690,14,105,100),(0,1830,8,75,71),(0,1970,5,67,68)],res=(44,18))
    for y,w,k in [(1840,91,"cast"),(1858,93,"reed"),(1873,88,"bisque"),(1894,83,"wire")]:
        band("ruff",b,k,(0,y,0),w,7,10,axis=Y,steps=52)
    # The waist of the soundboard cuts sharply back inside its two bouts.
    o=sweep("belly",b,"satin",[(0,1230,0,83,68),(0,1300,0,153,106),(0,1390,-9,157,113),(0,1480,0,117,90),(0,1540,-9,128,119),(0,1640,-16,208,151),(0,1728,0,211,133),(0,1790,4,121,101),(0,1807,8,69,78)],lip=9,res=(76,66))
    for s,_ in pairs:
        hem(o,"cast",s*1.31,.08,.96,11,3)
        hem(o,"wire",s*1.148,.071,.948,3.16,1)
        hem(o,"cord",s*2.06,.03,.972,9,2)
        # Scroll sound holes have an undercut bead and a dark throat.
        hole=[(.684,.54),(.702,.697),(.663,.703),(.627,.579),(.55,.542),(.411,.766),(.36,.71),(.333,.538),(.356,.459),(.378,.538)]
        for key,w,off in [("reed",11,1),("stocking",9,5)]:
            chase(o,key,[(t,a*s,w if j not in [0,9] else .13) for j,(t,a) in enumerate(hole)],offset=off,res=(16,54))
        for t,a in [(.687,.529),(.373,.534)]:
            p=trace(o,t,s*a,4)
            stud(b,"wire",p,13,13,7)
            stud(b,"stocking",p+F*5,9,9,5)
        for i in range(2):
            x=s*(7+14*i)
            rod(b,"wire",[(x,1281,-116),(x,1391,-147),(x,1536,-178),(x,1650,-186),(x,1730,-167)],1.68,m=31)
        leaf(b,"cast",V([0,1730,-146]),V([132*s,1759,-86]),Y,22,9)
        for j in range(3):
            t=j*.03
            chase(o,"reed",[(.59,s*(.86+t),.25),(.689,s*(.78+2*t),3.45),(.769,s*(.611+3*t),2),(.803,s*(.281+4*t),.21)],offset=1)
        # A pierced bridge with scroll feet and a pear-shaped heart cutout.
        rod(b,"cast",[(52*s,1501,-131,8),(37*s,1514,-158,8),(47*s,1544,-170,6),(52*s,1563,-174,3),(23*s,1557,-174,4),(0,1560,-174,4)],8,front=F)
        rod(b,"reed",[(0,1516,-166),(19*s,1538,-171),(13*s,1545,-171),(0,1538,-171)],3,front=F)
        curl(b,"reed",V([s*31,1524,-172]),X*s*11,Y*17,3.5)
        stud(b,"wire",(s*46,1502,-135),15,5,27)
        for j in range(3):stud(b,"shell",(s*(9+7*j),1559,-178),2.28)
    rod(b,"cast",[(0,1284,-110,12,13),(0,1332,-142,25,12),(0,1413,-147,38,14)],19)
    for x in [-21,-7,7,21]:
        stud(b,"wire",(x,1390,-158),5,7,4)
    flower(b,V([0,1724,-150]),"shell",33)
    lens("hips","hips","stocking",(0,1240,4),(167,137,128),res=(48,32))
    return o

def mantle():
    # Cut a bias hem, gather tightly under the left bight, release into long folds.
    def fold(p,t,a):
        f=sin(a)
        p[...,2]+=((29+51*t)*sin(14*f+2*t+.61*sin(4*t+f*4))+11*sin(32*f+.5*t))*(.36+t*.64)
        p[...,1]+=(f*132+39*cos(f*16))*t*t+39*f*(1-t)
    o=sweep("opera half","cape","pile",[(-180,1787,99,112,35),(-269,1610,385,207,49),(-319,1320,588,253,33),(-419,908,682,328,29),(-563,522,778,421,19)],axis=Y,front=F,detail=fold,res=(192,62))
    # The sweep runs downwards with a fixed up-axis section.
    o["inverted"]=True
    o.data.flip_normals()
    for t,w,key in [(.989,6,"reed"),(.96,3,"wire"),(.922,2,"wire")]:
        rim(o,key,t,w,n=160)
    for a in [1.51,-1.51]:hem(o,"wire",a,w=4)
    for a in np.linspace(-1.43,1.43,11):
        p=trace(o,.994,a)
        rod("cape","wire",[p,p-Y*37],2)
        stud("cape","cast",p-Y*41,11,16)
        rod("cape","cord",[(*(p-Y*48),8),(*(p-Y*72),13),(*(p-Y*114),6)],8)
    return o

def leg(s,tag):
    a="upper"+tag
    b="boot"+tag
    c="slipper"+tag
    dz=-245*s
    h=V([s*105,1233,0])
    k=V([s*191,674,dz*.69-91])
    foot=V([s*236,115,dz])
    for key,parent,p in [(a,"hips",h),(b,a,k),(c,"base",foot)]:bone(key,parent,p)
    def at(t):return (1-t)*h+t*k
    u=sweep("hose",a,"stocking",[(*at(t),w,w*1.1) for t,w in [(0,85),(.182,109),(.407,96),(.747,68),(1,59)]],res=(48,36))
    for i in range(3):hem(u,"cord",s*(.77+i*.112),.08,.984,3)
    for t in [.218,.243,.596]:rim(u,"reed",t,4.2)
    q=sweep("cuirass",a,"bisque",[(*(at(t)+F*z),w,d) for t,z,w,d in [(0,67,21,19),(.183,88,81,51),(.349,98,74,37),(.576,87,41,18),(.73,78,3,5)]],bow=.49,lip=4,res=(44,28))
    hem(q,"wire",.67*s,.03,.947,2)
    lens("knee",b,"cast",k,(74,84,74))
    leaf(b,"bisque",k+F*61-Y*84,k+F*75+Y*85,X,59,24)
    boot=sweep("buskin",b,"satin",[(*(k*(1-t)+foot*t),w,d) for t,w,d in [(0,54,63),(.229,71,91),(.478,63,76),(.769,43,46),(1,39,46)]],lip=5,res=(48,37))
    for j in [-1,1]:hem(boot,"cast",j*1.01,.08,.966,7)
    for t in [.089,.142,.884,.945]:rim(boot,"reed",t,4)
    shoe=sweep("silk toe",c,"cast",[(*(foot+V([0,y,z])),w,d) for y,z,w,d in [(4,61,26,19),(-19,23,50,62),(-41,-31,55,63),(-71,-107,62,41),(-86,-151,44,29),(-71,-212,3,6)]],Y,axis=F,lip=4,res=(48,36))
    leaf(c,"bisque",foot+Y*44,foot+F*192-Y*54,X,49,20)
    heel=foot+V([0,-115,28])
    coil(c,heel,Y,36,[(0,1.04),(5,1.07),(9,.99),(17,.907),(34,.61),(58,.977),(77,1.06)],"cast")
    for y,w in [(6,39),(21,31),(52,33)]:
        band("welt",c,"wire",heel+Y*y,w,2,2,axis=Y,steps=31)
    lens("sole",c,"cord",foot+V([0,-104,-114]),(62,11,61))
    for i in [-1,1]:
        rod(c,"reed",[heel+[i*29,11,18],heel+[i*17,41,25],heel+[i*35,88,41],heel+[i*21,133,5]],3.75)
    flower(c,heel+V([0,82,40]),"shell",22)
    # Plane the two bearing surfaces in the same finish pass.
    for obj in objects:
        if obj["bone"]!=c:continue
        data=obj.data.vertices
        coords=np.empty(3*len(data),"f")
        data.foreach_get("co",coords)
        coords[1::3]=np.maximum(0,coords[1::3])
        data.foreach_set("co",coords)
        obj.data.update()
    return shoe

def arm(s,tag):
    b="sleeve"+tag
    f="wrist"+tag
    g="hand"+tag
    sword="steel"+tag
    lead=s>0
    p=V([222*s,1713,0])
    e=V([399,1425,-14]) if lead else V([-408,1468,119])
    q=V([488,1244,-309]) if lead else V([-289,1331,381])
    v=unit(V([.644,-.526,-.81]) if lead else V([-.96,.31,-.376]))
    across=unit(np.cross(v,Y))
    for name,parent,point in [(b,"bodice",p),(f,b,e),(g,f,q),(sword,g,q)]:bone(name,parent,point)
    lens("round",b,"inlay",p,(116,111,118))
    for j in range(-2,3):
        a=j*.48
        v=X*s*cos(a)+F*sin(a)
        rod(b,"reed",[p+Y*111,p+v*77+Y*85,p+v*116+Y*21],4.1)
        stud(b,"wire",p+v*81+Y*82,7)
    sleeve=sweep("puff",b,"inlay",[(*(p+t*(e-p)),w,w*.94) for t,w in [(-.09,65),(.11,118),(.34,113),(.64,69),(1,54)]],res=(52,28))
    for a in np.linspace(-pi,pi,9)[:-1]:
        chase(sleeve,"satin",[(.029,a,16),(.321,a+.153,9),(.711,a+.47,4),(.95,a+.39,.9)],res=(12,26))
    for t in [.071,.703,.792,.889]:rim(sleeve,"cast",t,6)
    lens("elbow",f,"oxide",e,(59,63,61))
    br=sweep("glove",f,"bisque",[(*(e+t*(q-e)),w,w*.9) for t,w in [(0,54),(.24,77),(.53,61),(.84,43),(1,36)]],res=(52,31))
    for a in [1.15,-1.15]:hem(br,"cast",a,.062,.952,6)
    for t in [.11,.74,.81,.853]:rim(br,"reed",t,3.3)
    lens("palm",g,"cord",q,(57,63,63))
    for j in range(4):
        centre=q+v*(31-j*21)
        rod(g,"stocking",[(*(centre+across*45-Y*18),15),(*(centre+across*38+Y*37),14),(*(centre+Y*55),11),(*(centre-across*36+Y*34),9)],12)
        stud(g,"reed",centre+Y*51,8)
    rod(g,"cord",[q-across*32,q+v*51-across*21,q+v*52+Y*36],18)
    coil(sword,q,v,23,[(-151,.22),(-134,1.41),(-113,1.08),(-77,.84),(79,.898),(89,1.59),(131,.89)],"cast",Y)
    guard=q+v*91
    band("bowl",sword,"cast",guard,87,9,11,axis=v,steps=51)
    for j in range(8):
        a=pi*j/4
        right=unit(np.cross(X,v))
        r=cos(a)*unit(np.cross(v,right))+sin(a)*right
        rod(sword,"reed",[guard+r*91,guard+r*66+v*47,guard+r*23+v*71],6)
    length=1310 if lead else 608
    for key,w,d in [("ember",40,8),("flame",31,13)]:
        sweep("foil",sword,key,[(*(guard+v*t),w*r,d*r) for t,r in [(27,.38),(99,1),(length*.54,.74),(length*.934,.34),(length,.028)]],across,axis=v,res=(32,34))

def make(edition):
    for key,parent,p in [("base",None,(0,0,0)),("hips","base",(0,1233,0)),("bodice","hips",(0,1370,0)),("head","bodice",(0,1890,-18)),("cape","bodice",(-211,1771,102)),("train1","cape",(-300,1420,226)),("train2","train1",(-377,1050,344)),("train3","train2",(-495,682,437))]:bone(key,parent,p)
    mask=face()
    fan()
    sound=torso()
    cape=mantle()
    for s,tag in pairs:
        leg(s,tag)
        arm(s,tag)
    if edition>=3:lace(mask,sound,cape)

def lace(mask,o,cape):
    for s,tag in pairs:
        # Wet rim along the lower eyelid, diamond end to each repaired seam.
        chase(mask,"reed",[(.442,.162*s,.19),(.481,.31*s,2),(.501,.52*s,1.625),(.543,.81*s,.29)],offset=1.9,res=(12,34))
        for a,t in [(.46,.466),(.594,.489),(.72,.513)]:
            p=trace(mask,t,s*a,2)
            stud("head","wire",p,2.33,3.6,2.08)
        # Sleeve caps: five curved openings between ribs, above layered scales.
        b="sleeve"+tag
        centre=V([s*222,1713,0])
        for i in range(5):
            a=i*.551-.762
            axis=s*X*cos(a)+F*sin(a)
            span=s*X*sin(a)-F*cos(a)
            def at(u,r=128):return centre+axis*r*sin(u)+Y*r*cos(u)
            for j in [-1,1]:
                rod(b,"cast",[(*(at(t)+span*j*w),d) for t,w,d in [(.013,0,2),(.36,14,5),(.897,22,5),(1.32,19,4),(1.62,0,2)]],4,m=22)
            leaf(b,"bisque",at(.93,124),at(1.65),span,17,5)
            stud(b,"shell",at(.812),7,10,8)
        # Carved calf seams and a laced glove.
        for obj in objects.copy():
            if obj["bone"]=="boot"+tag and obj.name.startswith("buskin"):
                for v in (-1,1):
                    chase(obj,"reed",[(.196,v*.68,1),(.343,v*.46,6),(.44,v*.24,3),(.564,v*.12,.3)],res=(12,28))
                    chase(obj,"cord",[(.128,v*2.22,1),(.323,v*2.61,4.8),(.848,v*3.039,.8)])
                for i in range(5):
                    t=.33+i*.065
                    stud("boot"+tag,"reed",trace(obj,t,pi,2),5,6,4)
            if obj["bone"]=="wrist"+tag and obj.name.startswith("glove"):
                for v in (-1,1):
                    chase(obj,"cast",[(.11,v*.639,.11),(.292,v*.212,6),(.397,v*.105,4),(.714,v*.536,.41)])
                    for i in range(3):
                        t=.47+i*.066
                        stud("wrist"+tag,"wire",trace(obj,t,v*.2,2),4)
        # A turned counter, an engraved crescent, two smaller bolts.
        cuff=V([236*s,74,-245*s])
        for d in [-1,1]:
            end=cuff+X*d*47
            curl("slipper"+tag,"wire",end-F*31,X*d*9,Y*17,1.67)
            for j in range(3):
                stud("slipper"+tag,"reed",end+Y*(j*11-18)-F*27,3)
        # Smaller scattered mends to the rib.
        chase(o,"wire",[(.23,s*.68,.2),(.31,s*.82,1.12),(.379,s*.851,1.68),(.41,s*1.08,1.92),(.492,s*1.14,.12)])
        chase(o,"cast",[(.08,pi+s*.05,2),(.31,pi+s*.65,5),(.60,pi+s*.32,9),(.834,pi+s*.68,1)])
    # Split basque and the two cords on the back.
    for j in range(12):
        a=j*pi/6
        right=cos(a)*X-sin(a)*F
        v=sin(a)*X+cos(a)*F
        p=Y*1363+v*114
        q=Y*(1154+49*cos(a*2))+v*202
        leaf("hips","cast" if j%2==0 else "satin",p,q,right,53,26)
        stud("hips","wire",q+Y*42,6)
    for y,r,w,key in [(1280,158,22,"cast"),(1307,154,6,"reed"),(1325,153,4,"wire")]:
        band("girdle","hips",key,(0,y,0),r,w,w,axis=Y)
    flower("hips",V([0,1289,-181]),"shell",55)
    # Follow the reversed side of the bias-cut hem.
    for j in range(10):
        a=pi-.974+j*.216
        chase(cape,"wire",[(.947,a-.096,1.45),(.882,a-.067,3),(.84-(j%3)*.04,a,.93),(.878,a+.049,2.27),(.946,a+.089,1.38)],offset=-2,res=(10,31))
    for t in [.792,.819]:rim(cape,"reed",t,2.5,pi/2,pi*1.5,n=135)
