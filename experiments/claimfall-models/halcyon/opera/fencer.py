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
        for key,r,z in [("cast",13,3),("stocking",10,8),("ember",4.5,12)]:
            chase(mask,key,[(.482,.16*s,.8),(.524,.39*s,r),(.549,.643*s,r*.67),(.608,.936*s,.3)],offset=z,res=(18,26))
        chase(mask,"reed",[(.55,.06*s,1),(.597,.29*s,5),(.614,.627*s,3.5),(.669,1.34*s,.4)],offset=1)
        chase(mask,"wire",[(.036,.28*s,.51),(.265,s*.96,1.8),(.53,1.158*s,2.4),(.821,1.104*s,.31)],offset=.6)
        band("ear",b,"cast",(s*111,2030,3),45,7,7,axis=unit(X*s+.02*F),steps=43)
        stud(b,"shell",(s*120,2024,3),19,32,18)
    for path in [[(.92,.63),(.783,.69),(.699,.438),(.606,.472),(.522,.538),(.421,.441),(.37,.599),(.231,.51),(.123,.907)],[(.421,.441),(.387,.212),(.323,.147),(.256,-.222)],[(.7,.433),(.721,.137),(.691,.051),(.738,-.315)]]:
        chase(mask,"wire",[(t,a,1.93 if i else .7) for i,(t,a) in enumerate(path)],offset=.71,res=(12,38))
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
        hem(o,"cast",1.397,w=4)
        hem(o,"wire",-.05,w=1.55)
        p=point(.812,a)+F*25
        axis=V([sin(a),cos(a),.19])
        side=V([cos(a),-sin(a),0])
        for s in [-1,1]:
            rod(b,"cast",[p-side*8*s,p+axis*64+side*s*36,p+axis*124+side*s*23,p+axis*161],5,m=24,front=F)
        stud(b,"shell",p+axis*74,12,23,13)
        stud(b,"wire",p+axis*159,6)
    for t in [.173,.54]:
        rod(b,"reed",[point(t,a)+F*20 for a in np.linspace(-1.24,1.24,31)],6,m=54,front=F)

def torso():
    b="bodice"
    sweep("neck",b,"stocking",[(0,1690,14,105,100),(0,1830,8,75,71),(0,1970,5,67,68)],res=(44,18))
    for y,w,k in [(1840,91,"cast"),(1858,93,"reed"),(1873,88,"bisque"),(1894,83,"wire")]:
        band("ruff",b,k,(0,y,0),w,7,10,axis=Y,steps=52)
    # The waist of the soundboard cuts sharply back inside its two bouts.
    o=sweep("belly",b,"satin",[(0,1230,0,83,68),(0,1300,0,167,112),(0,1390,-9,179,129),(0,1480,0,122,101),(0,1540,-9,128,119),(0,1640,-16,208,151),(0,1728,0,211,133),(0,1790,4,121,101),(0,1807,8,69,78)],lip=9,res=(76,66))
    for s,_ in pairs:
        hem(o,"cast",s*1.31,.08,.96,11,3)
        hem(o,"wire",s*1.148,.071,.948,3.16,1)
        hem(o,"cord",s*2.06,.03,.972,9,2)
        # Scroll sound holes have an undercut bead and a dark throat.
        hole=[(.693,.467),(.661,.637),(.622,.576),(.538,.53),(.437,.745),(.366,.732),(.333,.54),(.366,.456)]
        for key,w,off in [("reed",13,1),("stocking",10,6)]:
            chase(o,key,[(t,a*s,w if j not in [0,7] else w*1.42) for j,(t,a) in enumerate(hole)],offset=off,res=(16,44))
        for i in range(2):
            chase(o,"wire",[(t,s*(.034+.067*i),1.61) for t in [.094,.23,.34,.44,.535,.62,.733,.89]],offset=11,res=(8,43))
        leaf(b,"cast",V([0,1730,-146]),V([132*s,1759,-86]),Y,22,9)
    rod(b,"reed",[(-49,1536,-139),(0,1539,-156),(49,1536,-139)],8)
    flower(b,V([0,1724,-150]),"shell",33)
    lens("hips","hips","stocking",(0,1240,4),(167,137,128),res=(48,32))
    return o

def mantle():
    # Cut a bias hem, gather tightly under the left bight, release into long folds.
    def fold(p,t,a):
        f=sin(a)
        p[...,2]+=((29+51*t)*sin(16*f+2*t+.44*sin(4*t))+11*sin(32*f+.5*t))*(.36+t*.64)
        p[...,1]+=(f*122+31*cos(f*16))*t*t+39*f*(1-t)
    o=sweep("opera half","cape","pile",[(-180,1787,99,112,35),(-269,1610,385,207,49),(-319,1320,588,253,33),(-419,908,682,328,29),(-521,568,778,383,19)],axis=Y,front=F,detail=fold,res=(192,62))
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
    lens("heel",c,"reed",foot+V([0,-83,28]),(32,32,37))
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
    lens("round",b,"cast",p,(109,107,104))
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
