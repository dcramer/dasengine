"""The stray. Sculpt in metres over the master and its baked Nipper reduction."""
from pathlib import Path
import sys
from numpy import sin,cos,pi
import numpy as np
from glb import Model
from graft import V,X,Y,Z,unit,tau,rng,loft,oval,ring,cord,steps,cloth,mix,save,bones
from stray_body import remove,edit
from stray_rig import rig

def plate(b,k,p,q,w,h,axis=X,detail=18):
    loft(b,k,[(*(p+(q-p)*t),r*w,r*h) for t,r in [(0,.05),(.012,.79),(.043,1),(.215,1),(.52,1),(.79,1),(.957,1),(.988,.79),(1,.05)]],detail,24,axis,.36,.004)

def peg(b,c,d,r=.009):
    d=unit(d)
    a=unit(np.cross(d,Y if abs(d[1])<.87 else X))
    h=np.cross(d,a)
    oval(b,'iron',c,(1.25*r,1.25*r,r*.34),8,15,.63,basis=[a,h,d])
    oval(b,'rivets',c+d*.22*r,(r,r,.55*r),9,17,.71,basis=[a,h,d])
    cord(b,'black',[c-a*r*.63+d*.69*r,c+d*.763*r,c+a*r*.63+d*.69*r],.082*r,6,6)

def pick():
    b='hook.r'
    base=bones[b]
    tip=V([.565,1.183,-.814])
    d=unit(tip-base)
    x=unit(np.cross(Y,d))
    h=np.cross(d,x)
    def p(t):return base+d*t
    loft(b,'ash',[(*p(t),w,w*1.21) for t,w in [(-.081,.002),(-.054,.048),(.025,.052),(.184,.044),(.378,.038),(.604,.041),(.726,.048),(.869,.047),(.88,.008)]],56,28,x,.825,.013)
    for j in range(4):
        t=.589+.032*j
        ring(b,'hide',p(t),x*.044,h*.053,.009,34,8)
    for t in [.72,.874]:
        ring(b,'rivets',p(t),x*.048,h*.054,.006,36,7)
    # The poll and the cutting head have one tapered eye around the haft.
    center=p(.818)
    def point(v):
        return center+h*v-d*(.77*v*v+.058*v)+x*.031*v
    def blade(k,rows):
        loft(b,k,[(*point(t),a,r) for t,a,r in rows],29,28,x,.449,.011)
    blade('iron',[(-.343,.019,.02),(-.278,.026,.029),(-.144,.034,.043),(-.076,.063,.066),(0,.078,.088),(.072,.064,.062),(.145,.047,.036),(.23,.082,.021)])
    blade('edge',[(-.50,.0007,.0009),(-.467,.006,.007),(-.411,.015,.015),(-.336,.022,.024)])
    blade('edge',[(.205,.073,.028),(.24,.089,.017),(.265,.097,.006),(.268,.092,.001)])
    for side in [-1,1]:
        # Hammer-polished flats and grind marks at the toe.
        path=[point(t)+x*side*r for t,r in [(-.491,.002),(-.444,.011),(-.394,.016),(-.346,.021),(-.268,.026)]]
        cord(b,'brand',path,[.0004,.0028,.0032,.0021,.0003],24,7,d)
        for j in range(13):
            t=-.443+.0117*j
            q=point(t)+x*side*(.01+.00131*j)
            cord(b,'edge',[q+.009*d,q,q-.009*d+.004*h],[.00017,.00086,.00023],5,6,x)
    for s in [-1,1]:
        peg(b,center+x*s*.077,x*s,.017)
        cord(b,'rivets',[point(t)+x*s*a for t,a in [(-.313,.023),(-.183,.029),(-.105,.047),(-.047,.067)]],[.001,.004,.005,.001],17,8)
    # The old tendon tunnel constricts into a pair of hooked calluses.
    loft(b,'flesh',[(*p(t),a,r) for t,a,r in [(-.113,.007,.012),(-.043,.068,.079),(.022,.09,.092),(.114,.066,.077),(.204,.061,.063),(.252,.038,.046)]],36,38,x,.878,.068)
    for j in range(9):
        v=tau*(j+.172*sin(4*j))/9
        out=cos(v)*x+sin(v)*h
        end=.221+.081*sin(4*v+.6)
        cord(b,'horn' if j%3 else 'healed',[p(-.046)+out*.044,p(.036)+out*.076,p(.107)+out*.069,p(end-.038)+out*.056,p(end)+out*.036],[.021,.03,.026,.011,.0004],22,12,d,.078)
    for j in range(6):
        t=.078+.024*j
        v=np.linspace(0,tau,47)
        seam=np.array([p(t+.014*sin(4*a+j*.72)+.006*sin(11*a))+(x*cos(a)+h*sin(a))*(.089-.0053*j+.0031*cos(3*a+j)) for a in v])
        cord(b,'healed' if j%3==1 else 'horn',seam,.006+.002*sin(j),67,9,d,.124)
    for j in range(3):
        t=.163+.026*j
        ring(b,'healed',p(t),.056*x,.064*h,.011,41,10)
    # Hard remnants of the snapped horn behind the overgrowth.
    for j in range(4):
        a=p(.047)+(.062+j*.007)*h+x*(j-1.5)*.029
        cord(b,'bone',[a-.04*h,a,a+.048*d+.037*h,a+d*(.108+.029*cos(j*3))+.022*h],[.019,.024,.014,.003],16,13,x,.097)

def head():
    b='head'
    # Narrow stop and long muzzle. The lower mandible closes inside the cheek arch.
    loft(b,'chin',[(0,.455,-.321,.061,.047),(0,.461,-.4,.138,.131),(0,.46,-.516,.166,.139),(0,.433,-.612,.113,.102),(0,.394,-.712,.091,.068),(0,.388,-.802,.079,.058),(0,.387,-.853,.057,.04),(0,.38,-.884,.005,.003)],86,57,X,.88,.029)
    loft(b,'socket',[(0,.36,-.48,.082,.026),(0,.325,-.573,.112,.071),(0,.312,-.68,.084,.059),(0,.306,-.795,.062,.042),(0,.317,-.841,.003,.007)],42,34)
    jaw='jaw.l'
    loft(jaw,'horn',[(0,.383,-.431,.048,.026),(0,.335,-.521,.112,.071),(0,.279,-.617,.094,.045),(0,.257,-.735,.071,.047),(0,.267,-.81,.065,.035),(0,.286,-.845,.003,.003)],48,37,X,.828,.064)
    oval(b,'nose',(0,.398,-.853),(.066,.041,.05),33,47,.832,.029)
    for s in [-1,1]:
        a=V([.037*s,.404,-.888])
        oval(b,'socket',a,(.023,.014,.015),15,23)
        cord(b,'chin',[a-X*.022*s,a+.019*Y-.007*Z,a+.028*s*X+.002*Y+.004*Z,a+.015*s*X-.011*Y],[.005,.009,.008,.001],22,10,Z)
        for i in range(4):
            a=V([s*.127,.373+i*.026,-.469])
            cord(b,'horn' if i<3 else 'flesh',[a+.086*Z,a+.024*s*X+.015*Y,a+.01*s*X-.101*Z,a-.026*s*X-.192*Z-.035*Y],[.024,.035,.026,.004],29,14,Y,.097)
        for upper in [True,False]:
            p=b if upper else jaw
            def row(t):
                return V([s*(.107-.055*t),(.372-.03*t+.009*sin(1.44*pi*t) if upper else .303-.018*sin(t*pi)),-.552-.277*t])
            cord(p,'gum',[row(t) for t in np.linspace(0,1,10)],np.linspace(.019,.011,10),41,18,Y,.053)
            cord(p,'chin',[row(t)+(.016*Y if upper else -.012*Y)+.007*s*X for t in np.linspace(0,1,11)],np.linspace(.019,.008,11),40,14,Y,.073)
            for i in range(12):
                if (i+s*2)%11==4:continue
                t=(i+.12+.39*upper)/12
                c=row(t)
                fang=i==(8 if upper else 10)
                length=.075 if fang else rng.uniform(.023,.052)*(1-.21*t)
                h=Y*length*(-1 if upper else 1)
                r=.016 if fang else rng.uniform(.0067,.012)
                d=.013*Z+.004*s*X
                cord(p,'bone',[c-.084*h,c+.193*h,c+.647*h+.28*d,c+h+d],[r*.77,r,r*.48,.00037],16,12,X,.036)
        eye(s)
        for j in range(3):
            start=V([.077*s,.405+.01*j,-.748+.011*j])
            cord(b,'healed',[start-.013*s*X,start,start+.015*s*X+.021*Y+.04*Z,start+.008*s*X+.049*Y+.086*Z],[.0006,.002,.003,.0006],17,8,Y)
        for j in range(5):
            t=.011*j
            c=V([s*(.063+t*.49),.442+t*.3,-.743+t*2])
            cord(b,'flesh',[c-.018*s*X-.031*Y,c-.01*s*X,c+.003*s*X+.02*Y+.056*Z],[.001,.004,.0005],13,7,Z)
        for j in range(11):
            c=V([s*(.076+.008*cos(j*1.52)),.367+.027*(j%3)/3,-.805+j*.009])
            oval(b,'nose',c,(.0033,.0039,.0037),6,8)
    for j in [-1,1]:
        for i in range(4):
            a=V([j*(.008+.013*i),.348,-.85+i*.004])
            cord(b,'bone',[a,a-.019*Y-.008*Z,a-.033*Y-.003*Z],[.009,.008,.0015],13,10,X,.073)
    for key,h,y in [('chin',b,.358),('gum',jaw,.291)]:
        cord(h,key,[(x,y,-.85+.026*(x/.056)**2) for x in np.linspace(-.06,.06,12)],.013,26,13,Y,.047)
    helmet()

def eye(s):
    b='head'
    d=unit(V([s*.71,.091,-.7]))
    a=unit(np.cross(Y,d))
    h=np.cross(d,a)
    p=V([.113*s,.489,-.598])
    basis=[a,h,d]
    oval(b,'socket',p,(.052,.033,.027),19,33,basis=basis)
    oval(b,'amber',p+.018*d,(.027,.019,.014),20,34,basis=basis)
    oval(b,'socket',p+.029*d,(.0065,.021,.005),18,26,basis=basis)
    oval(b,'glint',p+.033*d+.01*h-.009*a,(.0036,.0037,.002),9,12)
    for j in [1,-1]:
        pts=[p+a*(.063*t)+h*(j*.029*(1-t*t)-s*.024*t)+d*(.016-.015*t**2) for t in np.linspace(-1,1,11)]
        cord(b,'flesh',pts,[.004,.009,.011,.01,.012,.012,.012,.011,.012,.009,.003],30,12,d,.052)
        if j==1:
            cord(b,'horn',[q+.026*h for q in pts],[.005,.029,.028,.032,.029,.022,.023,.019,.015,.009,.003],31,17,d,.077)


def helmet():
    b='head'
    # The torn lower margin disappears under the temple, beside the old lamp shoe.
    def form(u,v):
        q=tau*v
        tear=mix(cos(q),.12,.65)*mix(sin(q),-.875,-.392)
        arc=u*(1.408-.684*tear-.045*tear*sin(q*49)+.152*sin(q)-.247*cos(q)+.039*sin(11*q)+.023*sin(23*q))
        return np.stack(np.broadcast_arrays(.182*cos(q)*sin(arc),.504+.161*cos(arc),-.48+.186*sin(q)*sin(arc)),-1)
    u,v=steps(42)[:,None],steps(96)[None,:]
    cloth(b,'ochre',form(u,v))
    angles=np.linspace(0,1,90)
    cord(b,'iron',form(1,angles),.008,135,9,Y,.026)
    for j in range(8):
        a=form(1,.88+j*.014)
        cord(b,'horn',[a-Y*.069,a+.003*X,a+.009*Y-.009*X+.013*Z],[.017,.009,.0011],13,8,Z,.074)
    # A pressed brim, rolled bead and a folded bracket with an empty recess.
    oval(b,'ochre',(0,.537,-.601),(.169,.013,.116),25,53,.766,.023)
    for s in [-1,1]:
        cord(b,'ochre',[(.05*s,.543,-.659),(.052*s,.635,-.581),(.054*s,.656,-.481),(.055*s,.639,-.39),(.053*s,.541,-.309)],[.014,.015,.017,.014,.009],34,13)
        for j in range(4):
            q=(.132+j*.124) if s==1 else (.423-j*.105)
            a=form(.978,q)
            d=unit(a-[0,.49,-.48])
            peg(b,a,d,.007)
        for j in range(6):
            c=V([.156*s,.47+j*.006,-.513+.029*j])
            cord(b,'healed' if j%3==1 else 'horn',[c-.07*Y,c+.016*s*X,c+.013*s*X+.057*Y,c-.01*s*X+Y*(.086+.03*cos(j*5))],[.012,.021,.015,.001],16,12,Z,.099)
        plate(b,'rivets',V([s*.038,.548,-.683]),V([s*.038,.633,-.665]),.01,.014)
        peg(b,V([s*.038,.567,-.697]),-Z,.006)
    plate(b,'iron',V([0,.542,-.669]),V([0,.624,-.654]),.055,.009)
    plate(b,'edge',V([-.052,.557,-.689]),V([.052,.557,-.689]),.007,.006,Y)
    for j in range(4):
        cord(b,'edge',[form(t,.631+j*.009+t*.039)+Y*.001 for t in np.linspace(.218,.61,10)],.0012,18,6,X)

def neckband():
    b='neck'
    def neck(t,u=0,extra=0):
        q=tau*t
        return np.stack(np.broadcast_arrays((.188+extra)*cos(q),.438+(.157+extra)*sin(q)+.253*u,-.439-.044*sin(q)+u),-1)
    u=(steps(24)[:,None]-.5)*.092
    v=steps(83)[None,:]
    cloth(b,'hide',neck(v,u))
    cloth(b,'side',neck(v,u*.398,.0025))
    for s in [-1,1]:
        cord(b,'hide',neck(np.linspace(0,1,68),s*.045),.0063,94,9,Z)
        for j in range(48):
            c=np.linspace(j/48,(j+.62)/48,3)
            cord(b,'brand',neck(c,s*.034,.0017),.0015,4,6,Z)
    for j in range(6):
        t=.91-.022*j
        c=neck(t,0,.003)
        d=unit(V([cos(t*tau),sin(t*tau),0]))
        a=unit(np.cross(d,Z))
        oval(b,'black',c,(.006,.008,.003),7,12,basis=[a,Z,d])
        ring(b,'rivets',c+d*.001,.006*a,.008*Z,.001,16,5)
    p=neck(.964,0,.013)
    for s in [-1,1]:
        cord(b,'rivets',[p+.033*s*Y-.047*Z,p+.033*s*Y+.045*Z,p-.031*s*Y+.045*Z],.006,17,9,X)
    c=neck(.838,-.021,.012)
    ring(b,'rivets',c,.027*Y,.019*X,.004,30,8)
    a=c-Y*.056
    d=unit(X-Z)
    h=unit(X+Z)
    oval(b,'rivets',a,(.039,.047,.0047),17,36,.816,basis=[h,Y,d])
    ring(b,'edge',a+d*.004,.037*h,.044*Y,.0026)
    for j in range(8):
        x=(j-3.5)*.006
        cord(b,'iron',[a+h*(x+rng.uniform(-.003,.003))+Y*y+d*.0048 for y in [-.009,.001,rng.uniform(.002,.012)]],.0013,6,6,d)
    # Slack at the unused end of the band.
    cord(b,'rivets',[p-.04*Z,p+.018*Z,p+.024*Y],.003,9,6,X)

def shell():
    b='thorax'
    # Short overlapping scapulae flatten the exposed shoulder.
    for s in [-1,1]:
        for j in range(3):
            c=V([s*(.227+.014*j),.406+.049*j,-.172-.037*j])
            loft('upper'+('.l' if s<0 else '.r'),'horn',[(*(c+V([s*x,y,z])),r,w) for x,y,z,r,w in [(-.044,.057,-.091,.006,.012),(.014,.022,-.04,.047,.073),(.036,.016,.023,.038,.061),(.042,.041,.093,.019,.039),(.047,.064,.144,.001,.001)]],24,21,X,.69,.091)
        k='lift'+('.l' if s<0 else '.r')
        c=V([s*.277,.678,-.161])
        loft(k,'horn',[(*(c+V([s*x,y,z])),r,w) for x,y,z,r,w in [(-.06,-.158,-.133,.017,.046),(.012,-.07,-.071,.064,.096),(.039,.003,-.008,.052,.093),(.067,.089,.043,.038,.052),(.072,.172,.028,.004,.003)]],32,29,X,.674,.039)
        cord(k,'side',[c-.113*Y-.055*Z,c+.014*s*X+.017*Y,c+.033*s*X+.135*Y+.056*Z],[.059,.076,.018],23,29,X,.033)
    # Salvaged dorsal plate on the exposed saddle.
    def vault(u,v):
        x=v*(.119+.012*sin(u*pi))*(1-.19*mix(u,.77,1))
        z=.057+.169*u+.021*(1-v**2)
        y=.786-.081*u-.122*v**2+.006*cos(v*14)+.009*sin(9*u)
        return np.stack(np.broadcast_arrays(x,y,z),-1)
    u,v=steps(41)[:,None],steps(52)[None,:]*2-1
    cloth(b,'repair',vault(u,-v),loop=False)
    cloth(b,'black',vault(u,v)-Y*.016,loop=False)
    for s in [-1,1]:
        z=np.linspace(0,1,23)
        cord(b,'iron',vault(z,s)-Y*.008,.014,45,10,X)
        cord(b,'rivets',vault((s+1)/2,z*2-1)-Y*.007,.009,43,10,Z)
        cord(b,'iron',vault(z,s*.19),.007,25,10,X)
        for j in range(4):
            q=(j+.45)/4
            c=vault(q,s*.753)
            peg(b,c,unit(Y+s*X),.008)
            p=vault(q,s)
            cord(b,'healed',[p+.028*s*X-.094*Y,p+.011*s*X-.033*Y,p+Y*.007,p-.024*s*X+.047*Y,p-.052*s*X+.047*Y],[.014,.024,.018,.009,.0006],19,11,Z,.087)
            cord(b,'horn',[p+.015*s*X-.064*Y+.015*Z,p+.018*s*X+.008*Z,p-.036*s*X+.047*Y+.015*Z],[.02,.014,.001],19,11,Z,.07)
        for j in range(3):
            c=V([.298*s,.496,.256+.019*j])
            cord('femur'+('.l' if s<0 else '.r'),'healed',[c-.055*s*X+.029*Y,c,c+.017*s*X-.051*Y+.027*Z,c-.044*s*X-.136*Y+.061*Z],[.001,.005,.004,.0004],18,9,Z,.084)

def body(model):
    data=model.data
    materials=data['materials']
    keep=[]
    prim=[]
    for p in data['meshes'][0]['primitives']:
        mat=materials[p['material']]
        k=mat['name']
        if k in remove:continue
        pos=model.array(p['attributes']['POSITION'])
        v=pos*[-1,1,-1]
        edit(k,v)
        pos[:]=v*[-1,1,-1]
        a=data['accessors'][p['attributes']['POSITION']]
        a.update(min=pos.min(0).tolist(),max=pos.max(0).tolist())
        p['material']=len(keep)
        keep.append(mat)
        prim.append(p)
    data['meshes'][0]['primitives']=prim
    data['materials']=keep
    for obj in data['nodes']:
        if 'mesh' in obj:obj['name']='nipper-2'

if __name__=='__main__':
    model=Model(Path('target/glut/nipper.glb'))
    body(model)
    rig(model)
    head()
    neckband()
    pick()
    shell()
    save(model,int(sys.argv[1]))
