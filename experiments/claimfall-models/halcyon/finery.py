"""Carving and goldsmithing on the large fields."""
from form import *

def brow(p,t,a):
    x,y,z=p.transpose(2,0,1)
    d=abs(x)
    def stroke(u,v,w,h):
        return bell((d-u)/w)*bell((y-v)/h)
    slope=y-.27*d
    ridge=12*stroke(0,1980,12,78)+16*stroke(36,2032+.28*d,45,19)
    ridge-=21*stroke(43,2001+.31*d,26,15)
    ridge+=10*stroke(64,1973+.24*d,22,18)
    ridge+=7*stroke(42,y-.36*(y-1960),9,15)
    ridge-=7*stroke(32,1964,13,27)
    for i in range(4):
        line=8+i*9+.28*(y-1911)+5*sin(y*.06+i*.2)
        ridge+=3.1*stroke(line,1949,3.5,39)-2.4*stroke(line+3.9,1949,2.4,37)
        ridge+=2.7*stroke(0,2083+i*9-.34*d,65,2.5)
    z-=ridge*ramp(cos(a),.16,.63)

def mask():
    b='head'
    front=(.45,0,-1)
    for k,r,depth in [('onyx',13,0),('eye',8,5)]:
        sweep('gaze',b,k,[(14,2005,-242-depth,1,1),(31,2008,-233-depth,r,r*.77),
             (51,2015,-221-depth,r*.89,r*.78),(75,2025,-199-depth,1,1)],
             front,axis=X,res=(24,18))
    for i in range(3):
        line('orbital fold',b,'skin',[(15,2001-i*5,-244,1),(37,1998-i*5,-235,3.3-i*.55),
             (61,2008-i*5,-215,3),(83,2025-i*5,-179,1)],3,front=Y,res=(12,24))
    line('ramus',b,'skin',[(5,1890,-212,1),(33,1923,-223,7),(58,1963,-199,12),
                           (83,1982,-163,11),(91,2000,-109,1)],6,front=F,res=(18,30))
    sweep('temple',b,'brass',[(33,1895,-181,1,1),(69,1942,-144,17,10),(92,1980,-97,27,14),
          (104,2035,-60,44,23),(101,2091,4,29,16),(88,2127,45,1,1)],X,axis=Y,lip=4,res=(32,24))
    jewel('ear',b,(122,2037,-60),(0,1,.55),X,16,46)
    for i in range(3):
        line('sinew','neck','skin',[(35+i*13,1754,-100+i*17,2),(42+i*14,1833,-123+i*18,8),
            (57+i*10,1890,-157+i*24,9),(64+i*9,1959,-114+i*19,3)],8,res=(14,18))
        line('occipital plait',b,'nail',[(61+i*15,2095,-31,11),(69+i*15,2050,69,16-i),
             (65+i*16,1994,124,14),(50+i*17,1897,129,13),(25+i*11,1831,108,7)],9,
             front=X,res=(16,26))

def train(p,t,a):
    x,y,z=p.transpose(2,0,1)
    u=sin(a)
    z+=15*sin(u*8+t*3)+6*sin(u*16-t*2)+21*u*(1-t)
    y+=(42*u+13*cos(u*6))*(1-t)**3

def trophies(o):
    for i in range(3):
        bone('sash'+str(i),'hips' if not i else 'sash'+str(i-1),trace(o,.98-.31*i,0))
    for k in (-1,1):
        chase(o,'frame',[(t,1.16*k,3) for t in np.linspace(.01,.99,26)],res=(10,50),name='selvedge')
    for i in range(5):
        t=.84-i*.079
        a=.53*sin(i*.51)-.61
        p=trace(o,t,a,7)
        b='sash0' if i<3 else 'sash1'
        circlet('link',b,'frame',p,F,10,2.8,Y)
        d=p+[3,-22,-6]
        jewel('victory',b,d,(.13,-1,0),F,12,21,'pearl' if i<4 else 'brass')

def fauld(s):
    b='hips'
    sweep('hip wing',b,'brass',[(30,1043,-138,3,2),(104,1135,-115,50,28),(192,1194,-48,65,32),
          (217,1231,53,73,35),(163,1279,96,47,24),(129,1356,74,1,1)],
          front=(1,0,.3),lip=10,res=(34,30))
    for i in range(3):
        y=1130+i*82
        sweep('kidney','spine','flute',[(21,y,147,2,1),(68,y+64,147,57,22),
            (115,y+102,99,55,20),(132,y+172,46,2,1)],(.6,0,1),bow=.37,lip=7,res=(28,16))
    line('scapular', 'chest','frame',[(19,1429,151,1),(89,1548,216,16),
        (183,1655,189,22),(245,1725,192,19),(282,1810,197,11)],12,res=(20,32))
    for i in range(3):
        line('rib','chest','seal',[(110,1445+i*58,-85,8),(177+i*21,1430+i*58,1,21),
            (158+i*34,1477+i*58,116,17),(124,1540+i*58,155,4)],12,front=X,res=(16,24))

def bridle(o):
    for k in (-1,1):
        chase(o,'frame',[(t,k*(.89+.39*cos(8*t)),w) for t,w in [
            (.04,1),(.16,9),(.31,12),(.45,8),(.63,10),(.78,6),(.97,1)]],res=(14,54))
    chase(o,'stone',[(.07,0,2),(.23,0,20),(.48,0,14),(.75,0,7),(.92,0,1)],res=(20,46))
    jewel('bud','chest',(207,1811,-256),(.05,1,.28),F,33,85)

def emitter(f,pos,d):
    normal=unit(np.cross(X,d))
    up=np.cross(d,normal)
    for i in range(5):
        p=pos-(25+26*i)*d
        circlet('coil',f,'flute' if i%2 else 'frame',p,d,64+4*i,7,X)
    for k in range(4):
        a=pi*(.25+k*.5)
        v=normal*cos(a)+up*sin(a)
        sweep('talon',f,'brass',[(*(pos+v*r+d*h),w,w*.72) for h,r,w in [
              (-171,74,3),(-84,79,34),(-19,77,25),(41,72,15),(106,53,1)]],
              v,axis=d,lip=5,res=(26,20))
    lens('well',f,'crystal',pos,(57,24,57),d,X)
    for i in range(3):
        p=pos-d*(180+27*i)+up*(97+i*5)
        lens('breath',f,'onyx',p,(35,10,14),d,up,(20,10))
        lens('breath',f,'crystal',p+up*5,(28,5,10),d,up,(16,8))

def flame(blade,pos,d):
    normal=unit(np.cross((1,0,.6),d))
    up=np.cross(d,normal)
    for k in (-1,1):
        line('edge',blade,'rim',[(*(pos+d*t+normal*k*r),w) for t,r,w in [
            (0,26,4),(89,50,5),(426,35,3),(825,15,2),(989,0,.25)]],5,front=X,res=(12,36))
        for j in range(4):
            lead=j*42
            pts=[]
            for t in range(9):
                off=(30+sin(t*.67+j)*9+sin(t*pi/8)*34)*(1-j*.048)
                p=pos+(t*(35+5*j)+lead)*d+k*normal*off+up*(sin(j*5+t*.75)*11)
                pts.append((*p,.16+(1.45 if j<2 else .68)*sin(pi*t/8)**1.3))
            line('corona',blade,'blade' if j==1 else 'rim',pts,3,X,res=(8,36))

def fingers(hand,wrist,suffix):
    # Three curling long fingers and the opposing thumb. Separate flexion distal to the main knuckle.
    along=unit(V([.09,-1,-1]))
    out=unit(np.cross(X,along))
    for i in range(3):
        p=wrist+along*(156-abs(1-i)*9)+out*((i-1)*51)
        b=bone('finger'+str(i)+suffix,hand,p)
        tip=bone('curl'+str(i)+suffix,b,p+along*65-X*15)
        palm_detail(hand,b,tip,p,along,out)
        path=[(*(p+along*t+X*x),r) for t,x,r in [
            (-59,6,13),(-14,8,26),(9,10,27),(39,6,21),(64,-8,24),(78,-35,20),
            (76,-62,18),(58,-81,17),(36,-78,13),(30,-74,1)]]
        line('finger',b,'skin',path,22,front=out,res=(24,36))
        lens('unguis',tip,'nail',p+along*55-X*94,(13,22,5),along,-X,(18,12))
        line('extensor',hand,'skin',[(*(wrist+X*29),1),(*(p-along*59+X*40),9),(*(p+X*23),2)],5,front=out,res=(12,16))
    p=wrist+along*69-out*53
    b=bone('thumb'+suffix,hand,p)
    line('thumb',b,'skin',[(*(p+along*t+X*x+out*y),r) for t,x,y,r in [
        (-31,0,5,21),(5,-24,-19,36),(47,-48,-24,29),(79,-73,1,26),(103,-79,33,22),(112,-73,53,2)]],
        25,front=X,res=(24,28))
    lens('thumbnail',b,'nail',p+along*94-X*97+out*24,(17,25,7),out,-X,(18,12))

def footwear(c,e,foot,knee,hock,ankle,s):
    jewel('knee',c,knee+[0,6,-167],Y,F,53,114,'stone')
    for axis in (X,-X):
        for b,q,r in [(c,knee,75),(e,hock,67),(foot,ankle,72)]:
            a=q+axis*(r+18)
            lens('bearing',b,'onyx',a,(r,20,r),axis,Y)
            circlet('bezel',b,'frame',a+axis*14,axis,r*.83,6,Y)
            lens('cap',b,'flute',a+axis*17,(r*.71,16,r*.71),axis,Y)
            lens('pin',b,'pearl',a+axis*32,(r*.25,7,r*.25),axis,Y)
    sweep('spur',c,'brass',[(*(hock*(1-u)+knee*u+[0,y,z]),r,h) for u,y,z,r,h in [
        (.69,7,41,4,2),(.42,42,49,89,42),(.23,45,78,86,50),(0,18,99,55,32),(-.16,10,175,1,1)]],
        front=-F,axis=-Y,bow=.55,lip=12,res=(36,26))
    tarsus=sweep('sabatons',foot,'brass',[(*(ankle+[0,y,z]),w,h) for y,z,w,h in [
        (70,12,4,3),(57,-64,121,42),(26,-125,149,32),(5,-171,103,20),(-13,-223,3,2)]],
        front=Y,axis=F,bow=.39,lip=12,res=(44,24))
    for k in (-1,1):
        chase(tarsus,'frame',[(.12,k*.19,1),(.36,k*.54,7),(.57,k*.68,9),(.8,k*.37,5),(.985,k*.08,1)],offset=2,res=(14,32))
    jewel('step',foot,ankle+[0,56,-110],(0,.5,1),(0,1,-.5),27,68,'crystal')
    for i in range(3):
        p=knee*(.30+.084*i)+hock*(.70-.084*i)
        circlet('cuff',c,'seal',p,knee-hock,99+i*3,7,X)

def sleeves(b,f,elbow,wrist):
    for i in range(4):
        p=elbow+unit(V([-.42,.94,0]))*(36+i*21)
        circlet('joint',b,'seal',p,(-.42,.94,0),97+4*i,7,X)
    sweep('vambrace',f,'flute',[(489,1532,116,1,1),(499,1423,113,86,40),(500,1319,-2,108,60),
        (515,1252,-142,97,35),(572,1158,-232,19,10)],front=-X,lip=10,res=(34,26))
    jewel('pommel',f,(727,1358,-74),(-.32,1,.85),X,49,137,'stone')
    for i in range(2):
        circlet('cuff',f,'frame' if i==1 else 'onyx',wrist+unit(wrist-elbow)*(i*18+5),wrist-elbow,75-i*3,9,X)

def gorget():
    b='chest'
    sweep('collar',b,'brass',[(0,1695,-183,3,1),(0,1752,-193,144,36),(0,1815,-157,179,36),
        (0,1860,-124,128,17),(0,1873,-104,4,2)],axis=Y,bow=.65,lip=9,res=(48,24))
    for i in range(3):
        circlet('throat','neck','flute' if i==0 else 'frame',(0,1815+19*i,-40-6*i),(.0,1,-.23),118-7*i,10)
    jewel('throat',b,(0,1788,-229),(.0,1,.43),F,29,72,'crystal')

def relief(glass):
    for k in (-1,1):
        def scroll(key,path,r,ofs=1):
            chase(glass,key,[(t,k*u,w*r) for t,u,w in path],offset=ofs,res=(14,38))
        main=[(.152,.08,.12),(.223,.55,.56),(.298,.79,.85),(.42,.805,1),(.54,.73,.85),(.65,.58,.36),(.763,.5,.1)]
        scroll('flute',main,20)
        scroll('frame',main,12,10)
        scroll('frame',[(.365,.81,.16),(.496,.73,.65),(.54,.57,.5),(.536,.49,.33),(.495,.47,.24),(.48,.52,.09)],9,2)
        scroll('frame',[(.367,.08,.12),(.39,.25,.46),(.46,.34,.59),(.6,.31,.91),(.69,.23,.56),(.84,.36,.14)],12,1)

def palm_detail(hand,b,tip,p,along,out):
    # The radial pads broaden over the knuckles, with three transverse skin creases.
    lens('knuckle',b,'skin',p+12*X,(25,32,28),along,X,(20,14))
    for level in (28,51):
        origin=p+level*along+(10 if level==28 else 2)*X
        for gap in (-2,2):
            coords=[]
            for a in np.linspace(-1.33,1.33,8):
                q=origin+along*(gap+2.4*cos(2*a))+23*(cos(a)*X+sin(a)*out)
                coords.append((*q,1.6*cos(a)))
            line('flexure',b,'skin',coords,2,front=along,res=(8,13))
    for i in (-1,1):
        line('tendon',hand,'skin',[( *(p+along*t+x*X+out*i*y),r) for t,x,y,r in [
            (-108,44,5,2),(-72,52,7,6),(-44,45,9,5),(-15,33,11,2)]],
            3,front=out,res=(12,14))
    # A very short folded sheath at the quick.
    line('quick',tip,'nail',[(*(p+along*t+x*X+out*y),r) for t,x,y,r in [
        (54,-95,-11,1),(70,-92,-13,3),(75,-90,0,4),(70,-92,13,3),(54,-95,11,1)]],
        4,front=X,res=(12,15))

def orbit():
    b='head'
    # Two slopes meet over each socket. Shells of skin fold back into the temple.
    sweep('brow',b,'skin',[(3,2025,-253,2,1),(19,2027,-247,11,9),(38,2035,-237,14,12),
        (62,2045,-216,12,10),(81,2054,-184,9,8),(97,2057,-144,1,1)],F,axis=X,res=(24,26))
    for i in range(3):
        line('orbital fan',b,'skin',[(54,2000-i*4,-221,1),(71,2003-i*5,-204,3),
            (86,2018-i*7,-174,3.6-i*.5),(95,2043-i*9,-137,1)],4,Y,res=(12,20))
    for i in range(2):
        line('keel',b,'skin',[(4+i*7,1895,-223,1),(9+i*10,1922,-239,3.9),
            (17+i*11,1954,-240+i*7,4),(34+i*14,1980,-233+i*7,5),(60+i*8,1998,-215+i*9,1)],
            3,front=X,res=(12,24))
    line('supraorbital ridge',b,'frame',[(3,2034,-255,1),(30,2053,-240,6),
            (68,2083,-207,7),(91,2091,-165,6),(101,2072,-92,1)],5,Y,res=(16,28))

def panel_border(o):
    for k in (-1,1):
        path=[(t,k*a,w) for t,a,w in [
            (.005,0,2),(.08,.69,4),(.22,1.18,9),(.42,1.31,11),(.6,1.23,12),
            (.79,1.08,10),(.91,.86,7),(.987,0,2)]]
        chase(o,'frame',path,offset=2,res=(16,52),name='raised setting')
        chase(o,'frame',[(t,k*a,w) for t,a,w in [
            (.19,1.15,1),(.33,1.11,4),(.46,.95,5),(.54,.76,4),
            (.62,.64,3),(.72,.67,1)]],offset=2,res=(12,36),name='tine')

def greave_detail(c,ankle,hock,knee):
    # Behind the bent knee the calf plate stands off a dark pleated stocking.
    sweep('culet',c,'brass',[(*(hock+(knee-hock)*t+X*x),w,h) for t,x,w,h in [
        (.06,75,2,2),(.25,84,53,21),(.52,104,73,30),(.78,99,39,22),(.98,70,3,2)]],
        X,axis=knee-hock,lip=8,bow=.45,res=(32,24))
    jewel('calf',c,hock+(knee-hock)*.51+X*133,knee-hock,X,27,89,'stone')
