"""A two-person gate crasher, Y up and -Z forward. All lengths after enlargement."""
import sys
import numpy as np
from numpy import sin,cos,pi
from tailor import (V,X,Y,Z,unit,rng,tau,steps,loft,cloth,oval,
    ring,cord,mix,bones,pivot,rot,at,move,save)

takes=[("idle",126,0),("walk",42,2.6),("run",24,8.5),("attack",24,0),("fall",76,0)]
hips={}

def fastening():
    b='saddle'
    def rail(t,s):
        return V([1.413+.048*sin(t*8),3.837+.2*(1-t)-.13*sin(t*pi)+s*(.042+.306*mix(t,.68,1)),2.13-t*3.93])
    for s in [-1,1]:
        cord(b,'ink',[rail(t,s) for t in np.linspace(0,1,21)],.077,45,9,Y)
        for j in range(34):
            c=rail((j+.29*s+.49)/34,s)
            oval(b,'zip',c+X*.067-Y*s*.037,(.044,.063,.049),5,8,.47)
    c=rail(.707,0)+X*.11
    oval(b,'zip',c,(.146,.177,.211),10,14,.54)
    ring(b,'zip',c+V([.092,-.287,.037]),.236*Y,.093*Z,.057)
    c=V([1.236,4.01,-1.734])
    pivot('hand',c)
    oval('lead','ink',c,(.157,.356,.387),14,21)
    for i in range(4):
        key=pivot('sleeve'+str(i),c)
        cord(key,'denim',[c,c+.467*Y,c+.772*Y],[.212-.013*i,.207-.013*i,.187-.008*i],15,19,X,.086)
    wrist=c+.258*Y
    oval('hand','glove',wrist,(.237,.17,.13))
    for j in range(4):
        p=wrist+X*(.117-.073*j)
        cord('hand','glove',[p,p+Y*(.34-.023*j),p+Y*(.424-.024*j)+.035*X],[.061,.052,.019],9,8,Z)
    # Reversible care label with a battered binding.
    def label(u,v):
        return np.stack(np.broadcast_arrays(-.719+1.41*v+.177*u,4.05-1.776*u-.052*v,2.926+.232*sin(2.824*u)+.049*sin(v*7.11+u*3)),-1)
    p=label(steps(32)[:,None],steps(26)[None,:])
    cloth('late','label',p,(1,1),False)
    cloth('late','sock',p[:,::-1]-Z*.033,loop=False)
    for v in [0,1]:
        cord('late','thread',[label(t,v) for t in np.linspace(0,1,12)],.031,21,6)
        cord('late','thread',[label(v,t) for t in np.linspace(0,1,12)],.031,21,6)
    for x in [-.536,.536]:
        cord('late','red',[(x,4.071,2.564),(x,4.19,2.931),(x,3.977,3.026),(x,3.981,2.57)],.038,15,7)

def button(b,c,a,h,r,k='ink'):
    d=unit(np.cross(a,h))
    oval(b,k,c,(r,r,.072),10,28,.74,basis=[a,h,d])
    ring(b,k,c+.054*d,a*.883*r,h*.883*r,.028)
    for s in [-1,1]:
        v=(a+h*s)*r*.28
        for j in [-1,1]:
            oval(b,'black',c+j*v+d*.067,(.049,.049,.021),6,10,basis=[a,h,d])
        cord(b,'thread',[c-v,c-v+d*.104,c+d*.129,c+v+d*.102,c+v],.019,12,6,a-h*s)

def face():
    b=pivot('mask',(0,4.788,-1.82))
    # Pressed and painted paper over a lopsided frame.
    oval(b,'paint',(0,5.296,-2.226),(1.491,1.247,1.34),48,72,.86,.034)
    oval(b,'black',(0,4.611,-3.178),(1.138,.627,.778),24,52,.75,.032)
    oval(b,'paint',(0,4.035,-3.357),(1.112,.278,.872),24,46,.77,.044)
    oval(b,'paint',(0,5.183,-3.504),(1.166,.504,.976),39,69,.79,.037)
    for s in [-1,1]:
        c=V([.492*s,5.36,-4.327])
        oval(b,'cream',c,(.309,.221,.115),16,23,.93,.051)
        oval(b,'black',c-.075*Z,(.221,.142,.088),13,19,.82,.032)
        cord(b,'black',[c+.097*Y,c+Y*.134+.274*s*X+.092*Z,c+Y*.089+.48*s*X+.281*Z],[.049,.047,.006],12,7)
        for j in range(6):
            c=V([(1.04+.068*cos(j))*s,5.57,.0])+Z*(-3.74+.31*j)
            oval(b,'paper',c,(.075,.18,.234),7,10,.47,.094)
        for j in range(4):
            c=V([s*(.137+.276*j),4.859,-4.229+.314*(j/3)**2])
            h=[.446,.37,.52,.33][j]+.048*s
            loft(b,'bottle',[(*c,.123,.087),(*(c-.18*Y),.143,.074),(*(c-.27*Y-.011*Z),.128,.071),(*(c-h*Y+.103*Z+.071*s*X),.023,.019)],14,13,X,.61,.043)
        for j in range(3):
            c=V([s*(.285+.274*j),4.174,-4.152+.153*j*.51])
            loft(b,'cream',[(*c,.115,.091),(*(c+.133*Y),.137,.094),(*(c+Y*(.302+.041*sin(j))+.062*Z),.019,.026)],9,12)
        eye(s)
        # Mops knotted just behind each shade.
        for j in range(67):
            t=j/55
            c=V([s*(.274+1.097*sin(t*2.55)),6.194-1.634*t*t,-1.862+.45*t])+rng.normal(0,.137,3)
            f=V([.52*s,.486,-.095])
            q=rng.uniform(.72,1.42)
            pp=[c,c+f*.765,c+f+.215*Z,c+f+.42*Z-.392*Y,c+f+.47*Z-q*Y,c+f+.47*Z-q*Y+.117*s*X]+rng.normal(0,.067,(6,3))
            cord(b,'mop' if j%5<2 else 'wool',pp,[.091,.103,.096,.088,.082,.034],17,8,Z,.079)
        p=V([1.32*s,5.779,-2.022])
        loft(b,'mat',[(*p,.257,.339),(*(p+V([.548*s,.395,.124])),.341,.358),(*(p+V([.767*s,.635,.249])),.269,.24),(*(p+V([.87*s,.608,.472])),.013,.044)],21,17,Z,.71,.052)
    for j in range(7):
        c=V([.263*(j-3),6.24,-2.133])
        cord(b,'sponge',[c,c+Y*.392,c+Y*(.739-.061*abs(j-3))+.283*Z+.11*X],[.179,.167,.016],10,14)

def eye(s):
    c=V([s*.775,5.992+.071*s,-3.096])
    b=pivot('eye'+str(s),c)
    d=unit(V([.29*s,.142*s,-1]))
    a=unit(np.cross(Y,d))
    h=np.cross(d,a)
    r=.646-.066*s
    k='shade' if s<0 else 'stripe'
    loft(b,k,[(*(c+d*t),w*r,w*r) for t,w in [(-.29,.48),(-.25,.56),(.29,.913),(.485,1),(.51,.956),(.459,.864)]],19,84,a,1,.01,18 if s<0 else 8)
    tip=c+.469*d
    ring(b,'red',tip,r*a,r*h,.044,54)
    ring(b,'thread',c-.215*d,r*.583*a,r*.583*h,.052)
    oval(b,'cream',tip-.059*d,(.94*r,.94*r,.154),18,40,basis=[a,h,d])
    button(b,tip+.081*d-.051*Y+.045*s*a,a,h,r*.527)
    if s<0:
        for t in np.linspace(pi+.258,tau-.258,17):
            p=tip+(a*cos(t)+h*sin(t))*r
            cord(b,'thread',[p,p-.126*Y,p-.216*Y+.033*d],[.016,.029,.034],6,6)
            oval(b,'thread',p-.224*Y,(.052,.052,.056),5,7)

def grow():
    legs()
    coat()
    face()
    for s in [-1,1]:broom(s)


def pose(take,i,n,speed):
    u=i/n
    v=tau*u
    f=take=='fall'
    rest=take=='idle'
    sweep=take=='attack'
    run=take=='run'
    sit=mix(u,.105,.421)*mix(u,.774,.604) if rest else 0
    pull=mix(u,.526,.624)*mix(u,.829,.651) if rest else 0
    down=mix(u,.117,.446) if f else 0
    delay=mix(u,.557,.919) if f else 0
    wind=mix(u,0,.283)*mix(u,.68,.284) if sweep else 0
    hit=mix(u,.29,.562)*mix(u,1,.733) if sweep else 0
    m={}
    for j,b in enumerate(['lead','late']):
        phase=v-j*.347*tau
        bend=[down,delay][j]
        bob=(.108 if run else .053)*sin(phase*2) if speed else .041*sin(phase)
        drop=bend*1.64+.89*sit*j
        y=bob-drop+.19*pull*(1-j)-.168*hit
        z=.28*j*sit-.311*pull-.271*hit+.083*wind-.57*bend
        m[b]=at(b,rot(.16*pull-.35*bend+.08*sin(phase),.026*sin(phase),.037*cos(phase)),V([0,y,z]))
    a=move(bones['lead'],m['lead'])
    q=move(bones['late'],m['late'])
    angle=np.arctan2(a[1]-q[1]-.19,q[2]-a[2])
    m["saddle"]=at('saddle',rot(angle,0,.041*sin(v-1)),(a+q-bones['lead']-bones['late'])*.5)
    for tag,(hp,kp,fp,actor) in hips.items():
        lead=actor=='lead'
        hi=hp+move(bones[actor],m[actor])-bones[actor]
        stance=9 if run else 23
        phase=(i-(0 if lead else (8 if run else 14))-(n//2 if tag.endswith('-1') else 0))%n
        land=phase<=stance
        d=(phase-stance)/(n-stance)
        step=(phase-stance*.5 if land else .5*stance*cos(pi*d))*speed/30
        lift=(0 if land or not speed else (.732 if run else .434)*sin(pi*d)**1.38)
        ankle=fp+V([0,lift,step])
        mid=(hi+ankle)/2
        length=max(1.452 if lead else 1.366,np.linalg.norm(hi-ankle)*.5+.001)
        knee=mid+unit(np.cross(X,hi-ankle))*(-np.sqrt(max(.002,length**2-np.sum((hi-mid)**2))))
        for label,orig,dest,d,e in [('leg',hp,hi,kp-hp,knee-hi),('calf',kp,knee,fp-kp,ankle-knee)]:
            pitch=np.arctan2(e[2],e[1])-np.arctan2(d[2],d[1])
            m[label+tag]=at(label+tag,rot(pitch),dest-orig)
        m['shoe'+tag]=at('shoe'+tag,rot(-.38*lift),ankle-fp)
    reach=mix(u,.146,.351)*mix(u,.553,.391) if rest else 0
    m['mask']=at('mask',rot(.081*cos(v*2)-.24*hit-.68*down,.109*sin(v),.061*sin(v)+.12*reach),parent=m['lead'])
    opening=move(bones['hand'],m['lead'])
    lamp=move(V([1.562,5.817,-3.476]),m['mask'])
    goal=lamp-opening
    end=opening+V([-.341,.049,0])*(1-reach)+goal*reach
    mid=opening+.51*(end-opening)+V([.611,.037,.213])*reach
    points=[opening+(end-opening)*t+4*t*(1-t)*(mid-opening-.5*(end-opening)) for t in np.linspace(0,1,5)]
    for j in range(4):
        start=points[j]-.35*X*(1-reach)
        d=unit(points[j+1]-points[j])
        angle=np.arctan2(d[2],d[1])
        m['sleeve'+str(j)]=at('sleeve'+str(j),rot(angle,0,-np.arcsin(d[0])),start-bones['hand'])
    m['hand']=at('hand',rot(-.59,0,.184),end-bones['hand']-.414*Y+.136*Z)
    for s in [-1,1]:
        m['eye'+str(s)]=at('eye'+str(s),rot(.03*cos(v*2),0,.634*reach*int(s>0)),parent=m['mask'])
        b='brush'+str(s)
        m[b]=at(b,rot(.109+.06*cos(v)-.13*hit+.248*wind,s*(.297*wind-.84*hit),.109*s),V([0,-1.27*down,-.36*hit]))
    return m




def legs():
    for i,(z,height) in enumerate([(-1.48,3.08),(1.75,2.89)]):
        actor=pivot(['lead','late'][i],(0,height,z))
        for s in [-1,1]:
            tag=str(i)+str(s)
            x=s*(.615+.046*i)
            hip=V([x,height,z])
            foot=V([x,.44,z+s*(.22-.1*i)])
            knee=V([x,(height+.44)*.5,z-.51])
            hips[tag]=hip,knee,foot,actor
            a=pivot('leg'+tag,hip)
            b=pivot('calf'+tag,knee)
            c=pivot('shoe'+tag,foot)
            fabric=['denim','trouser'][i]
            def pants(name,p,q,sz):
                def line(t,r):
                    return (*(p+(q-p)*t),r*sz,r*sz*.98)
                loft(name,fabric,[line(t,r) for t,r in [(-.19,.03),(-.11,.39),(.07,.49),(.27,.5),(.54,.454),(.81,.45),(.97,.464),(1.1,.40),(1.19,.025)]],38,36,crush=.074)
                for side in [-1,1]:
                    cord(name,fabric,[p+(q-p)*t+side*X*.45*sz for t in [.08,.28,.49,.76,.97]],.032,13,6)
            pants(a,hip,knee,1)
            slip=i==1 and s==1
            end=foot+(knee-foot)*(.52 if slip else .29)
            pants(b,knee,end,.94)
            d=unit(end-knee)
            ring(b,fabric,end-.06*d,.417*X,.429*np.cross(d,X),.085,35,9)
            cord(b,'sock',[foot-.13*d,foot, end,knee], [.225,.245,.295,.312],19,22)
            for j in range(3):
                ring(b,'red' if j==1 else 'sock',foot-d*((.159 if slip else .275)+.07*j),.246*X,.248*np.cross(d,X),.061 if slip else .039)
            sneaker(c,foot,s,i)

def sneaker(c,p,s,i):
    k=[['red','ribbon'],['shade','denim']][i][int(s>0)]
    r=rot(0,-s*(.14+.072*i),0)
    def pt(x,y,z):return p+r@V([x,y-.44,z])
    def shoe(key,section,n=25):
        loft(c,key,[(*pt(0,y,z),w,h) for z,y,w,h in section],n,32,r@X,.62,.016)
    for u,key in [(.075,'ink'),(.154,'cream')]:
        shoe(key,[(-1.045,u+.06,.01,.023),(-1,u+.026,.25,.057),(-.77,u,.409,.075),(-.41,u,.44,.075),(.03,u,.378,.075),(.32,u,.39,.075),(.47,u,.278,.073),(.50,u+.012,.02,.01)])
    shoe(k,[(-.99,.209,.021,.01),(-.94,.24,.29,.092),(-.72,.285,.403,.112),(-.47,.337,.413,.156),(-.19,.413,.38,.231),(.11,.44,.363,.29),(.39,.429,.354,.274),(.45,.36,.013,.02)],30)
    shoe('cream',[(-1.025,.24,.005,.02),(-.97,.281,.27,.1),(-.81,.28,.394,.12),(-.686,.29,.424,.145)],13)
    ring(c,k,pt(0,.651,.05),.327*(r@X),.302*(r@Z),.077)
    for a in range(4):
        for j in [-1,1]:
            u=a*.113
            y=.416+a*.063
            tip=pt(j*.219,y,-.64+u)
            oval(c,'zip',tip,(.069,.042,.07),7,10)
            cord(c,'mop',[tip,pt(.02,y+.094,-.589+u),pt(-j*.236,y+.066,-.529+u)],.031,9,7)
    for j in [-1,1]:
        cord(c,'mop',[pt(0,.709,-.174),pt(.28*j,.825,-.26),pt(.39*j,.766,-.158),pt(.028*j,.695,-.18),pt(j*.39,.49,-.255),pt(j*.479,.326,-.21)],.029,23,7,Y)
        for h in range(10):
            u=-.8+h*.107
            oval(c,'ink',pt(.382*j,.064,u),(.056,.059,.047),5,7,.67)

def coat():
    pivot("saddle",(0,3.86,.12))
    for b,z,height,width,k in [('lead',-1.47,5.27,1.36,'brocade'),('late',1.77,4.67,1.28,'mat')]:
        profile=[(2.403,.39), (2.425,1.13),(2.521,1.32),(2.72,1.34),(3.13,1.312),(3.79,width*.945),(4.16,width*.842),(height-.18,.728),(height,.23),(height,.012)]
        loft(b,k,[(0,h,z,w,w*.91) for h,w in profile],53,78,crush=.037)
        ring(b,'thread',V([0,2.496,z]),1.286*X,1.179*Z,.067,60,9)
        for s in [-1,1]:
            for j in range(17):
                t=(j+.2)*pi/17
                c=V([s*1.33*sin(t),2.58,z+1.23*cos(t)])
                d=V([s*cos(t),0,-sin(t)])
                a=V([s*sin(t),0,cos(t)])
                cord(b,"mop",[c-.063*d-.108*Y-.091*a,c+.066*a,c+.063*d+.115*Y-.121*a],.023,7,6)
    b='saddle'
    loft(b,'brocade',[(0,3.715,-1.66,.27,.4),(0,3.76,-1,1.16,.91),(0,3.64,.11,1.148,.89),(0,3.65,1.434,1.153,.86),(0,3.624,2.12,.41,.32)],48,66,crush=.036)
    def cover(t,v):
        z=-1.962+t*4.46
        a=v*2.55+.287
        r=1+.044*cos(19*t+4*a)+.02*sin(41*t+5*a)
        y=3.91+1.132*r*sin(a)+.416*(1-t)**5-.207*sin(pi*t)+.07*cos(7*a+12*t)
        return np.stack(np.broadcast_arrays(1.421*r*cos(a),y,z),-1)
    t,v=steps(77)[:,None],steps(54)[None,:]
    cloth(b,'side',cover(t,v),loop=False)
    for j in [0,1]:
        q=np.linspace(0,1,21)
        cord(b,'thread',cover(q,j),.058,63,8,Y)
        cord(b,'wool',cover(j,q),.074,44,9,Z)
    for side in [0,1]:
        for u in np.linspace(.014,.988,36):
            a=cover(u-.012,side)
            d=cover(u+.008,side*.931+.033)
            cord(b,'mop',[a-Y*.094,a+.039*Y,d+.04*Y,d-.055*Y],.021,9,6,Z)
    for i in range(7):
        t=.03+i*.143
        c=cover(t,.5)-Y*.078
        a=(-.26+.085*i)*X
        h=[.76,.91,.85,.55,1.03,.93,.68][i]
        loft(b,'sponge',[(*c,.173,.345),(*(c+.32*h*Y),.15,.319),(*(c+.713*h*Y+a+.16*Z),.117,.189),(*(c+h*Y+1.31*a+.355*Z),.052,.041),(*(c+h*Y+1.42*a+.39*Z),.004,.004)],15,15,X,.47,.075)
    for s in [-1,1]:
        pts=[V([s*x,y,z]) for x,y,z in [(1,3.57,1.7),(1.294,3.59,1.042),(1.354,3.19,.486),(1.36,3.35,-.19),(1.344,3.35,-.81)]]
        cord(b,'trouser',pts,[.275,.339,.322,.305,.235],32,24,X,.087)
        mitten(b,pts[-1],s)
    fastening()

def mitten(b,c,s):
    oval(b,'glove',c,(.281,.353,.397),16,21,.77,.037)
    oval(b,'glove',c+V([.157*s,.249,-.131]),(.151,.201,.218),10,14)
    ring(b,'red',c+Z*.231,.253*X,.315*Y,.048)

def broom(s):
    handle=V([2.18*s,2.92,-3.02])
    b=pivot('brush'+str(s),handle)
    boot=V([2.473*s,1.134,-4.852])
    shaft=unit(handle-boot)
    cord(b,"wood",[boot,handle,handle+shaft*1.301],.107,14,22,X)
    for i in [0,.46,3.805]:
        cord(b,'ribbon',[boot+shaft*i,boot+shaft*(i+.22)],.133,6,16,X)
    pts=[V([s*1.121,4.171,-1.784]),V([s*1.733,3.886,-2.103]),V([s*1.754,3.19,-2.473]),handle]
    cord('lead','brocade',pts,[.491,.432,.371,.348],24,27,X,.067)
    mitten(b,handle,s)
    r=rot(0,.196*s,s*.047)
    def pt(x,y,z):return boot+r@V([x,y,z])
    def plank(key,y,h,w):
        loft(b,key,[(*pt(x,y,0),w*f,h*f) for x,f in [(-1.475,.04),(-1.46,.87),(-1.373,1),(0,1),(1.373,1),(1.466,.87),(1.475,.04)]],30,24,r@Z,.32,.011)
    plank('wood',0,.147,.29)
    plank('red',-.123,.046,.296)
    for x in [-1.304,-.225,.225,1.304]:
        oval(b,'zip',pt(x,.153,0),(.084,.04,.081),8,10)
    for x in [-.552,.552]:
        cord(b,'zip',[pt(x,.12,0),pt(.57*x,.313,.121),boot+.727*shaft],.043,10,8,Z)
    for i in range(32):
        x=(i-15.5)*.087
        for j in [-1,0,1]:
            z=j*.159
            q=rng.uniform(-.055,.055)
            cord(b,"brush" if (i//5+j)%3 else 'mat',[pt(x,-.102,z),pt(x*1.024,-.406,z*1.225),pt(x*1.108+q,-.826+q,z*1.65-.049)], [.074,.078,.099],6,8,X,.073)
            if j!=0:
                for l in [-1,1]:
                    cord(b,"brush" if (i//5+j)%3 else "mat",[pt(x,-.19,z*1.35),pt(x*1.05+.026*l,-.53,z*1.84),pt(x*1.115+q+.037*l,-.855+q+.028*l,z*2.07-.04)], [.022,.022,.014],5,5,X,.063)


if __name__=='__main__':
    grow()
    save(takes,pose,int(sys.argv[1]))
