"""An entrance in six feet of curtain. Rest pose in wardrobe measurements."""
from props import *

pairs=[(1,".r"),(-1,".l")]
boss=V([0,1125,0])
H="head"
S="shade"
B="chest"
A="hips"
hat=V([0,2026,41])

def shade():
    # Inverted bell on a pair of brace wires. Open down the centre.
    k=form.density
    n,m=28,192
    a=np.linspace(0,2*pi,k*m,endpoint=False)[:,None]
    z=np.linspace(-pi,pi,k*n,endpoint=False)[None,:]
    t=(np.arcsin(sin(z))*2/pi+1)*.5
    def profile(t,a,extra=0):
        r=293-185*t+49*t**2+9*(t**2-t)+7*cos(12*a)*(1-t)+2.9*cos(72*a)+extra
        h=1903+287*t+(1-t)*17*cos(12*a)+22*cos(a)*(1-t)
        return flat(r*sin(a),h,14+46*t-r*cos(a))
    # Angle increases left to right, section climbs on the inside.
    o=grid("lampshade",S,"silk",profile(t,a,-2.7*np.tanh(13*cos(z))),n,m,True)
    for u,w in [(0,7),(.039,3),(.94,3),(1,6)]:
        wire(S,"cord",profile(u,np.linspace(0,2*pi,193),3),w,m=185,front=Y)
    for j in range(12):
        a=pi*j/6
        wire(S,"cord",[profile(t,a,3) for t in np.linspace(0,1,10)],3.4)
        wire(S,"zinc",[profile(t,a,-6) for t in np.linspace(0,1,10)],3.5)
        if j%3==0:
            wire(S,"zinc",[profile(.91,a,-6),V([0,2136,58])],4,front=Y)
    hoop(S,"zinc",V([0,2136,58]),38,5)
    for j in range(120):
        a=j*pi/60
        p=profile(0,a,3)
        d=V([sin(a),0,-cos(a)])
        length=63+7*sin(j*7.27)+12*cos(a*12)-29*cos(a)
        wire(S,"cord",[(*p,5),(*(p-Y*13+d*5),6),(*(p-Y*length+d*13+X*sin(3.71*j)*5),4.6)],m=7,n=8,front=F)
    # Paper label tied to a single stay.
    p=V([272,1801,-172])
    wire(S,"scarlet",[profile(.05,.98),p+Y*52,p+Y*70,profile(.039,1.02)],1.9,front=F)
    block(S,"paper",p,(46,64,2))
    hoop(S,"trim",p+Y*50+F*2,6,2,F,Y)

def mask():
    lens("hair",H,"ink",(0,1771,23),(127,167,139))
    def detail(p,t,a):
        p[...,2]-=17*bell(a/.38)*bell((t-.12)/.11)
        p[...,2]-=10*bell((abs(a)-.63)/.29)*bell((t-.45)/.12)
        p[...,2]+=1.9*sin(21*a+13*t)*sin(37*t-4*a)
    sweep("mask",H,"paper",[(0,1627,-74,34,51),(0,1653,-66,79,89),(0,1700,-45,99,99),(0,1758,-28,126,119),(0,1850,-21,125,110),(0,1921,9,88,92)],F,detail=detail,res=(76,49))
    sweep("nose",H,"paper",[(0,1718,-147,21,10),(0,1727,-161,26,36),(0,1742,-174,19,37),(0,1794,-136,12,15)],res=(28,18))
    wire(H,"ink",[(-32,1687,-145),(-9,1682,-155),(0,1685,-157),(11,1682,-155),(32,1687,-145)],3)
    wire(H,"petrol",[(-38,1801,-158),(0,1809,-156),(38,1801,-158)],9)
    for s,tag in pairs:
        c=V([s*62,1792,-142])
        wire(H,"rubber",[c,V([s*130,1791,-64]),V([s*131,1803,48]),V([s*78,1821,114])],12,m=28)
        for k,r,z in [("rubber",53,0),("paint",49,10),("rubber",42,18),("trim",39,22)]:
            hoop(H,k,c+F*z,r,8 if not z else 5,F,Y)
        lens("lens",H,"petrol",c+F*21,(39,39,13),res=(32,22))
        stud(H,"glass",c+F*33+X*12+Y*12,6,8,2)
        stud(H,"glass",c+F*33+X*3+Y*21,3,3,1)
        # A curled stroke of greasepaint.
        wire(H,"ink",[(s*2,1711,-158,2),(s*21,1713,-161,8),(s*49,1702,-148,5),(s*71,1719,-128,1)],front=F)
    shade()

def cloth():
    lens("seat",A,"gown",(0,1082,12),(183,172,157))
    sweep("dressing gown",B,"gown",[(0,1011,0,185,158),(0,1191,0,173,125),(0,1337,-6,190,127),(0,1478,-29,252,162),(0,1551,-26,242,133),(0,1590,-31,104,99)],lip=13,res=(68,41))
    turned(B,"longjohn",(0,1574,0),[(-73,83),(81,87),(121,76)])
    for s,_ in pairs:
        path=[(s*82,1624,9,41),(s*111,1600,-83,51),(s*89,1515,-163,47),(-s*5,1364,-161,24)]
        wire(B,"gown",path,n=24,m=27,front=X)
        wire(B,"cord",[V(p[:3])+F*(p[3]-2) for p in path],5,m=31,front=X)
    # A squared off cardboard vest, cut under the arms.
    def blank(t,u,back=False):
        w=171+59*sin(t*pi*.87)+12*sin(t*5*pi)-50*t**9
        return flat(w*u,1216+355*t+u**2*(36*(1-t)-57*t), (1 if back else -1)*(172+46*sin(t*pi)-60*u*u)+(-28 if not back else -52))
    for rear,k in [(False,"spray"),(True,"kraft")]:
        cut(B,k,lambda t,u:blank(t,u,rear),12,84,42)
        for u in (-1,1):
            wire(B,"kraft",[blank(t,u,rear) for t in np.linspace(0,1,25)],5,m=38)
        for t in [0,1]:
            wire(B,"kraft",[blank(t,u,rear) for u in np.linspace(-1,1,21)],5,m=46)
    from wardrobe import dress
    dress(blank)
    # Belt and two-handled cup.
    sweep("sash",A,"rubber",[(0,1131,0,189,155),(0,1155,0,197,156),(0,1204,0,192,157),(0,1216,0,187,154)],res=(48,13))
    p=V([0,1152,-199])
    turned(A,"trim",p,[(-67,31),(-55,38),(-51,21),(-36,12),(-20,12),(-14,27),(10,46),(54,49),(58,54),(65,53),(68,47)],n=38)
    block(A,"ink",p-Y*72,(56,16,41))
    for s,_ in pairs:
        wire(A,"trim",[p+s*X*44+Y*48,p+s*X*77+Y*51,p+s*X*70+Y*11,p+s*X*28-Y*14],6,m=25)
    for s,tag in pairs:
        p=V([s*173,1151,-95])
        lace(A,"cord",[p,p+V([s*55,-58,-51]),p+V([-s*72,-96,-68]),p+V([-s*14,2,-25]),p+V([s*32,-204,-71])],9)

def curtain():
    b="curtain"
    bone(b,B,(0,1575,149))
    for j in range(3):bone("pleat"+str(j),b,(0,1383-327*j,339+j*121))
    def shower(t,u):
        w=234+184*(1-t)**1.22
        a=16*u+t*.3+1.2*sin(t*5+u)
        z=181+354*(1-t)**.88+53*sin(pi*t)
        z=z+(34*cos(a)+14*cos(2.13*a)+8*sin(u*51+5*t))*(1.34-t*.58)
        z+=11*abs(sin(t*5*pi))**.44+14*abs(sin(3*pi*u))**.44
        return flat(w*u+42*sin(4*t),446+1090*t+23*cos(8*u)+37*u, z)
    cut(b,"vinyl",shower,3.2,196,72)
    for j in range(9):
        p=shower(1,(j-4)/4.4)
        hoop(B,"zinc",p+Y*15,39,5,X,F)
        hoop(B,"rubber",p-Y*22,12,4,F,Y)
    wire(B,"zinc",[shower(1,u)+Y*36 for u in np.linspace(-1,1,51)],9,m=64,front=Y)

def legs(s,tag):
    h=V([s*99,1125,0])
    f=V([s*195,283,-s*158])
    knee=V([s*153,704,-s*81-114])
    a=bone("leg"+tag,A,h)
    b=bone("shin"+tag,a,knee)
    c=bone("tin"+tag,"root",f)
    for joint,p,q,r in [(a,h,knee,103),(b,knee,f,74)]:
        pts=[(*(p+(q-p)*t),r*w,r*w*.92) for t,w in [(-.08,.77),(.09,1),(.36,.96),(.58,1.04),(.83,.81),(.92,.86),(1.09,.66)]]
        sweep("underwear",joint,"longjohn",pts,lip=7,res=(36,24))
    lens("patella",b,"longjohn",knee,(81,88,86))
    def shin(t,u):
        p=f+(knee-f)*(.14+.824*np.asarray(t)[...,None])
        return p+flat((76+19*t)*u,30*t*(1-u**2),-91+46*u**2-24*t)
    cut(b,"spray",shin,11,n=56)
    for t in [.139,.826]:
        p=f+(knee-f)*(.14+.824*np.asarray(t)[...,None])
        hoop(b,"gown",p,91 if t<.5 else 99,11)
    # Shoes screwed to the lids.
    p=V([f[0],0,f[2]-32])
    turned(c,"zinc",p,[(0,98),(5,106),(14,103),(21,102),(134,106),(146,108),(154,111),(164,111),(171,104)],n=58)
    for y,r in [(7,103),(17,103),(142,106),(158,110),(170,107)]:
        hoop(c,"zinc",p+Y*y,r,4)
    wire(c,"zinc",[p+V([106*cos(t),122-97*sin(t),-76*sin(t)]) for t in np.linspace(0,pi,27)],3.6,m=49,front=F)
    for dx in [-1,1]:stud(c,"ink",p+V([dx*105,123,0]),7,14,14)
    path=[(0,-148,23,14),(0,-132,61,26),(0,-69,73,32),(0,38,68,37),(0,111,54,30),(0,122,41,22)]
    for k,y,scl in [("rubber",199,.78),("gown",233,1.15)]:
        sweep("shoe",c,k,[(*(p+V([0,y,z])),w,d*scl) for x,z,w,d in path],Y,-F,res=(36,28))
    for j in range(3):
        wire(c,"cord",[p+V([x,256+13*cos(x/35),-64+j*25+x*.17]) for x in np.linspace(-55,55,7)],4)
    if s>0:
        hoop(c,"paint",p+Y*156,111,4)
        for j in range(8):
            a=-.82+.198*j
            d=F*cos(a)+X*sin(a)
            h=36+89*(.5+.5*cos(17*j))
            q=p+Y*(156-h)+d*106
            wire(c,"paint",[p+Y*156+d*111,p+Y*141+d*109,q],5,n=12)
            stud(c,"paint",q,7,10,6)

def arm(s,tag):
    a=bone("arm"+tag,B,(s*232,1519,-16))
    e=V([s*351,1244,43])
    b=bone("elbow"+tag,a,e)
    p=V([s*428,1155,-267])
    g=bone("fist"+tag,b,p)
    d=unit(V([s*.6,.62 if s>0 else .371,-.654]))
    for joint,k,start,end,r in [(a,"gown",V([s*232,1519,-16]),e,114),(b,"gown",e,p,93)]:
        v=end-start
        sleeve=sweep("sleeve",joint,k,[(*(start+t*v),r*w,r*w) for t,w in [(-.12,.7),(.04,1),(.28,.93),(.52,.87),(.81,.95),(.91,.81),(.97,.94),(1,.67)]],X,lip=11,res=(44,28))
        for t in [.68,.92]:rim(sleeve,"cord",t,6)
    lens("elbow",b,"longjohn",e,(91,87,95))
    lens("palm",g,"rubber",p,(62,68,68))
    across=unit(np.cross(d,Y))
    side=unit(np.cross(d,across))
    for i in range(4):
        q=p+d*(47-30*i)
        wire(g,"ink",[q-across*38+side*30,q-across*55-side*13,q-side*57,q+across*49-side*29,q+across*44+side*17],15,n=14,m=18,front=d)
    wire(g,"rubber",[p+across*45,p+across*38+side*43+d*41,p+side*49+d*58],21)
    turned(g,"rubber",p,[(-173,23),(-161,31),(-114,27),(97,28),(113,34),(131,32)],d,Y,28)
    for y in [-170,-130,102,121,1047,1073]:
        hoop(g,"zinc",p+y*d,28,5,d,Y)
    for y in [134,1057]:
        turned(g,"zinc",p+y*d,[(-24,29),(-18,32),(17,31),(21,30)],d,Y,36)
    for i in [-1,1]:
        q=p+d*1077+across*i*12
        wire(g,"trim",[q,q+d*17],4)
    turned(g,"glass",p,[(147,25),(154,26),(1037,26),(1043,24)],d,Y,40)
    if s<0:
        turned(g,"live",p,[(149,26),(156,28),(1036,28),(1042,26)],d,Y,44)
    else:
        # Four thin luminous leaves withdraw just under the frosted glass.
        for j in range(4):
            name=bone("gas"+str(j),g,p)
            k=form.density
            t=np.linspace(0,1,23*k+1)[:,None]
            angle=np.linspace(-pi,pi,40*k,endpoint=False)[None,:]
            u=j*pi/2+sin(angle)*.804
            out=cos(u)[...,None]*across+sin(u)[...,None]*side
            grid("phosphor",name,"live",p+(148+894*t)[...,None]*d+(28+1.1*cos(angle))[...,None]*out,40,23)

    # Moulded fibre egg flats worn as epaulettes.
    for j in range(3):
        for i in [-1,1]:
            q=V([s*(169+j*92),1572-j*21,-11+i*54])
            turned(a,"pulp",q,[(-67,34),(-14,57),(3,55),(38,41),(51,35),(54,28)],unit(Y+.25*s*X),n=27)
    block(a,"spray",V([s*261,1538,0]),(150,15,117),unit(Y+.19*s*X))
    wire(g,"rubber",[p,p-d*185],10,front=Y)
    return p-d*185

def battery():
    p=V([237,1117,31])
    block(A,"rubber",p,(79,96,112))
    block(A,"ink",p+Y*86,(85,21,117))
    for s,tag in pairs:
        q=p+V([21,128,-s*81])
        turned(A,"zinc",q,[(-21,16),(16,16)])
        hoop(A,"scarlet" if s>0 else "rubber",q+Y*7,18,8)

def make(edition):
    bone("root",None,(0,0,0))
    bone(A,"root",boss)
    bone(B,A,(0,1188,0))
    bone(H,B,(0,1610,0))
    bone(S,H,hat)
    mask()
    cloth()
    curtain()
    battery()
    for s,tag in pairs:
        legs(s,tag)
        end=arm(s,tag)
        from stunts import flex
        flex(s,tag,end)
