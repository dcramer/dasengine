"""An ambulatory pitcher. Metres, +Y up, -Z hunting direction."""
from brood import (
    T,
    V,
    X,
    Y,
    Z,
    bone,
    cord,
    cos,
    joints,
    np,
    oval,
    patch,
    pi,
    pits,
    ramp,
    rot,
    samples,
    sin,
    spike,
    spline,
    stroke,
    tau,
    trace,
    turn,
    unit,
    welt,
)

quality=5
clips=[("idle",66,0),("slow",36,.94),("crawl",18,6.5),("shoot",42,0),("burp",39,0),("fall",47,0)]
C=V((0,1.525,-.369))
A=unit(Y*.73-Z*.68)
B=np.cross(X,A)
H=C+B*.467
D=unit(Z+Y*.224)
L=np.cross(D,X)
stations=25
start=-.975
pitch=.094
sensors=12
blades=7

def foot():
    for i in range(stations):
        bone("pad"+str(i),(0,0,start+pitch*i))
    # A broad flattened sole with a fluted, rolled skirt. Keep a single
    # surface through the travelling wave, including the narrow trailing tip.
    t=samples(138)
    u=t[:,None]
    v=samples(78)[None,:]*tau
    width=.518*np.sqrt(4*u*(1-u))*(1.335-.884*u)
    h=.345-.161*u+.03*sin(5*u)
    flank=abs(cos(v))**6
    r=1+.033*sin(83*u+sin(5*v)) *flank+.027*sin(12*u+3*v)
    x=width*r*np.sign(cos(v))*abs(cos(v))**.71+.088*sin(6*u)-.071*u**3
    y=np.maximum(0,h*(.46+.59*sin(v))-.011*cos(v*4+11*u))
    y=.068+(y-.068)*np.minimum(1,np.sqrt(23*u*(1-u)))
    z=start+pitch*(stations-1)*u+v*0
    p=np.stack((x,y,z),-1)
    patch("pedal sole","lip",p,"pad0")
    for s in [-1,1]:
        for j in range(2):
            rows=[]
            for i in np.linspace(.023,.987,35):
                c=trace(p,i,(.031+j*.057 if s>0 else .469-j*.057))
                rows.append((c,(.029-.01*j)*sin(i*pi)**.57*(.94+.17*sin(66*i))))
            cord("pad0",["cord","gut","crease"][j],rows,Y,"muscle",91,18)
        for j in range(27):
            t=.084+.031*j
            c=trace(p,t,.066 if s>0 else .434)
            a=trace(p,t+.017,.924 if s>0 else .576)
            d=trace(p,t+.03,.036 if s>0 else .464)
            cord("pad0","gut",[(c,.006),(.33*c+.67*d+s*X*.021,.019),(.58*d+.42*a+s*X*.016,.014),(a,.002)],Z,"muscle",16,10)
    base=bone("bulb",(0,.26,.06))
    oval(base,"gut",(0,.362,.049),(.435,.272,.652),"muscle",42,54)
    for s in [-1,1]:
        for i in (-1,1):
            a=V((s*.315,.363,.38*i))
            m=a+V((s*.187,.049,.133*i))
            k=bone("grip"+str(s)+str(i),a)
            p=cord(k,"armour",[(a-s*X*.089,.065),(a,.129),(m,.126),(m+s*X*.111-Y*.073,.066)],Z,"scute",33,27)
            welt(k,p,.669,.012)
            pits(k,p,.621,.2,.014)
            claw=cord(k,"tooth",[(m,.057),(m+V((s*.094,-.036,.046*i)),.096),
                (m+V((s*.172,-.131,.085*i)),.069),(m+V((s*.198,-.219,.076*i)),.037),
                (m+V((s*.134,-.317,.009*i)),0)],Z,"blade",38,25)
            welt(k,claw,.351,.009,"flange")
            welt(k,claw,.391,.008,"talon")
            for n in range(3):
                c=trace(claw,.45+.083*n,.47)
                spike(k,c,(-s*.053,-.039,.022),.019-.003*n,"horn",Y,Z)
            for n in [-1,1]:
                cord(k,"cord",[(a,.021),(.54*a+.46*m+Z*n*.121,.034),(m+Z*n*.118-Y*.012,.021),(m+s*X*.091+Z*n*.076-Y*.043,.007)],Y,"muscle",26,14)
            spike(k,m+V((s*.088,-.074,-i*.052)),(s*.059,-.183,-i*.085),.037,"talon",-X*s)

def stem():
    b=bone("crop",(0,.385,.061))
    stroke(b,"gut",[(0,.283,0,.311,.407),(0,.488,.053,.371,.354),
        (0,.728,.128,.236,.271),(0,1.023,.103,.253,.251),
        (0,1.263,-.059,.293,.296)],58,55,style="muscle")
    for j in range(6):
        t=j/5
        y=.438+.137*j
        c=V((.019*sin(t*5),y,.045+.083*sin(t*pi)))
        a=unit(Y+Z*(.18-.419*t))
        h=.355-.107*sin(t*2.3)
        def ring(k,lift,rs,style,c=c,a=a,h=h):
            return stroke(b,k,[(*(c+a*off),h*size,h*size*1.05) for off,size in zip(lift,rs)],26,55,style=style)
        p=ring("armour",[-.09,-.031,.039,.091],[.82,1.14,1.109,.879],"hull")
        welt(b,p,.657,.012)
        pits(b,p,.54,.22+j*.183,.011,5)
        ring("cord",[.04,.076,.105],[.85,1.027,.764],"muscle")
        for s in [-1,1]:
            d=unit(s*X*.92+Z*.41)
            spike(b,c+d*h,d*.087+Z*.091,.052*(1.1-t*.42),"talon",Y,Z)

def ray(v):return X*cos(v)-B*sin(v)

def cup():
    b=bone("bell",C-A*.58)
    # The cross-section turns back into the throat. The peristome and
    # muscular lining have distinct growth directions and roughness.
    def wall(k,rows,n):
        u=samples(n)[:,None]
        v=samples(264 if k=="talon" else 169)[None,:]*tau
        height,r=spline(rows,u[:,0]).T
        r=r[:,None]*(1+.032*sin(3*v+.61)+.027*sin(13*v+u)+.009*sin(35*v+2*sin(7*v)))
        h=height[:,None]+.021*cos(5*v)+.03*sin(2*v)*u
        if k=="talon":
            r+=.0031*cos(39*v+u*.48+sin(9*v))
            h+=.003*cos(39*v+sin(9*v))
        q=C+A*h[:,:,None]+X*(cos(v)*r*1.14)[:,:,None]-B*(sin(v)*r)[:,:,None]
        patch("pitcher "+k,k,q,b)
        return q
    body=wall("side",[[-.836,.154],[-.704,.267],[-.521,.346],[-.332,.406],[-.19,.419],[-.065,.494],[0,.473]],48)
    rim=wall("talon",[[-.117,.443],[-.064,.493],[-.013,.504],[.039,.482],[.048,.439],[.019,.404],[-.076,.386]],24)
    wall("lip",[[.004,.399],[-.096,.378],[-.246,.315],[-.423,.215],[-.538,.113],[-.61,0]],42)
    for i in range(63):
        v=i/63
        q=ray(v*tau)
        rows=[]
        for u,w in [(.23,.001),(.367,.009),(.49,.014),(.64,.013),(.79,.008),(.91,.001)]:
            rows.append((trace(rim,u,v+.003*cos(5*u+i*4)),w*(.76+.23*sin(i*4.51))))
        cord(b,"cord" if i%4 else "lip",rows,np.cross(q,A),"muscle",16,10)
    for i in range(13):
        v=(i+.21)*tau/13
        d=ray(v)
        rows=[]
        for u,w in [(0,.043),(.19,.069),(.48,.048),(.74,.032),(.892,.048),(.93,.026)]:
            rows.append((trace(body,u,v/tau-.031*(1-u))+d*.016,w))
        p=cord(b,"armour",rows,np.cross(d,A),"scute",37,20,.71)
        welt(b,p,.741,.009)
        a=C+d*.378
        cord(b,"gut",[(C-A*.53+d*.132,.016),(C-A*.351+d*.233,.039),(a-A*.118-d*.026,.027),(a,.005)],np.cross(d,A),"muscle",26,16)
    for i in range(sensors):
        v=(i+.21)*tau/sensors
        d=ray(v)
        c=C+d*.479+X*.065*cos(v)-A*.04
        q=bone("cilia"+str(i),c)
        tangent=np.cross(d,A)
        f=.67+.24*sin(i*4.2)+.11*cos(i*1.9)
        p=cord(q,"cord",[(c-A*.075,.018),(c,.046),(c+f*(d*.12+A*.078),.029),
             (c+f*(d*.192+A*.18+tangent*.036),.018),(c+f*(d*.241+A*.224+tangent*.096),.011),
             (c+f*(d*.279+A*.188+tangent*.139),0)],tangent,"muscle",43,17)
        welt(q,p,.31,.007,"lip")
    oval(b,"socket",C-A*.478,(.21,.162,.171),"muscle")
    for i in range(blades):
        v=pi+(i+.49)*pi/blades
        d=ray(v)
        c=C-A*.31+d*.226
        label=bone("lance"+str(i),c)
        h=.443+.178*sin(-v)+.053*sin(i*4)
        quill(label,c,d,h)
        reserve=bone("reserve"+str(i),c-A*.372-d*.102)
        quill(reserve,c-A*.372-d*.102,d,h*.957)
    for j in range(11):
        a=(j+.49)*pi/11
        d=ray(a)
        c=C+d*.344-A*.089
        spike(b,c,A*(.114+.05*sin(3*j))-d*.065,.033,"tooth",A,np.cross(d,A))

def quill(b,c,d,h):
    axis=np.cross(A,d)
    p=cord(b,"tooth",[(c-A*.126,.013),(c,.044),(c+A*.17+d*.021,.035),(c+A*h*.59+d*.039,.033),
        (c+A*h*.86+d*.068,.021),(c+A*h+d*.067,0)],axis,"blade",41,22,.69)
    welt(b,p,.32,.009,"talon")
    for t in [.53,.69]:
        spike(b,c+A*t*h+d*.044,d*.027-A*.064,.016,"horn",d,axis)

def lid():
    b=bone("lid",H)
    # A cupped feeding plate, wider at its distal end than its hinge.
    for k,dh,w,thick in [("armour",0,1,.088),("side",.064,.941,.055)]:
        pad=stroke(b,k,[(*(H+D*t+L*(dh+.083*t*t)),r*w,thick*g) for t,r,g in [
            (-.09,.108,.61),(.061,.192,1),(.252,.37,.87),(.529,.486,.77),
            (.769,.426,.69),(.94,.287,.57),(1.061,.126,.53),(1.112,.003,0)]],57,49,style="web")
    for s in [-1,1]:
        for j in range(4):
            t=.146+.142*j+.032*s
            def vein(start,length,width,shift,t=t,s=s):
                rows=[]
                for g in np.linspace(0,1,10):
                    v=.25-s*(start+length*g)
                    u=t+.174*g+.018*sin(7*g)+shift
                    rows.append((trace(pad,u,v)-L*width*.34,width*(1-g**1.38)))
                cord(b,"cord",rows,L,"muscle",27,12)
            vein(.012,.192,.012,0)
            vein(.067,.103,.0068,.048)
        # The lid is a dinner plate. Traces of the last meal in its hollow.
        if s>0:
            for j in range(6):
                c=trace(pad,.475+j*.037,.324+.018*cos(j*3))
                oval(b,"crease",c,(.037,.008,.032),"muscle",12,12)
                spike(b,c+L*.011,X*(.079-.006*j)+D*.034,.011,"tooth",D,Y)
            cord(b,"larva",[(trace(pad,t,.321)+L*.018,.017) for t in np.linspace(.438,.667,8)],X,"grub",32,15)
        for j in range(4):
            c=H+D*(.131+j*.113)-L*.016
            spike(b,c+X*s*(.19+j*.074),D*.206+s*X*.084-L*.078,.054,"armour",L,Y)
        cord(b,"talon",[(H+X*s*x+D*t+L*h,w) for t,x,h,w in [
            (-.08,.098,0,.047),(.137,.25,.044,.052),(.45,.457,.066,.046),
            (.697,.441,.087,.04),(.947,.281,.119,.044),(1.114,.022,.158,.013)]],Y,"blade",53,18)
        oval(b,"flange",H+X*s*.122,(.119,.103,.138),"knuckle")

def grow():
    foot()
    stem()
    cup()
    lid()

def weights(label,p,j,w):
    if label!="pad0":return
    pos=np.clip((p[:,2]-start)/pitch,0,stations-1)
    low=np.minimum(stations-2,pos.astype(int))
    j[:,0]=list(joints).index("pad0")+low
    j[:,1]=j[:,0]+1
    w[:,1]=pos-low
    w[:,0]=1-w[:,1]

def pose(clip,f,n,speed):
    u=tau*f
    moving=speed>0
    shoot=clip=="shoot"
    belch=(.5-.5*cos(u))**4 if clip=="burp" else 0
    fall=ramp(f,.052,.84) if clip=="fall" else 0
    brace=ramp(f,0,.19)*ramp(f,1,.79) if shoot else 0
    kick=ramp(f,.21,.36)*ramp(f,.733,.49) if shoot else 0
    m={}
    for i in range(stations):
        period=6 if clip=="crawl" else 18
        phase=(n*f-i*period/stations)%period
        stance=period*.40
        step=phase-stance*.5
        y=0.
        if phase>stance:
            h=(phase-stance)/(period-stance)
            step=stance*.5*cos(pi*h)
            y=(.123 if clip=="crawl" else .064)*sin(pi*h)
        m["pad"+str(i)]=T((0,y if moving else 0,speed*step/30))
    base=T((.024*sin(u),.019*cos(u*2)-.073*brace,0))@turn("bulb",rot(.04*sin(u),0,.045*cos(u)))
    m["bulb"]=base
    for s in [-1,1]:
        for i in [-1,1]:
            key="grip"+str(s)+str(i)
            m[key]=T((0,-.095*brace+.039*int(moving),0))@turn(key,rot(.053*sin(u+i*s)*(1-brace),0,-s*.11*fall))
    stalk=turn("crop",rot(.07*sin(u)+.15*belch-.136*kick,0,.07*cos(u)+1.43*fall),base)
    m["crop"]=stalk
    head=turn("bell",rot(.053*sin(u)-.83*kick+.21*belch,.069*cos(u)),stalk)
    m["bell"]=head
    clap=ramp(f,.58,.72)*ramp(f,.94,.74) if shoot else 0
    m["lid"]=turn("lid",rot(.09*cos(2*u)+.42*belch+2.41*clap+1.13*fall),head)
    for i in range(sensors):
        key="cilia"+str(i)
        m[key]=turn(key,rot(.252*sin(u*2+i),.241*cos(u+i),.162*sin(u+i)),head)
    for i in range(blades):
        delay=.306+.024*i
        travel=max(0,f-delay)*23 if shoot else 0
        feed=ramp(f,delay+.062,.80) if shoot else 0
        m["lance"+str(i)]=head@T(A*travel)
        m["reserve"+str(i)]=head@T(A*feed*.372+ray(pi+(i+.49)*pi/blades)*feed*.102)
    return m
