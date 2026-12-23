"""The missing price, hot glue, photo corners and the cut edge of the cardboard."""
from props import *

def ticket():
    p=V([272,1801,-176])
    glyphs={
        "1":[(.1,.76),(.48,1),(.48,0),(.1,0),(.94,0)],
        "9":[(.84,.61),(.52,.43),(.09,.46),(0,.82),(.44,1),(.87,.84),(.82,.35),(.32,-.04)],
        "5":[(.97,.96),(.16,.96),(.11,.6),(.65,.56),(.99,.39),(.75,.07),(.14,.03)],
        "0":[(.45,0),(.04,.16),(.04,.78),(.41,.99),(.91,.8),(.92,.21),(.45,0)]}
    for text,y,mag in [("9.50",17,.57),("1.99",-27,1)]:
        for j,c in enumerate(text):
            at=p+Y*y+X*(36-j*20)*mag
            if c==".":
                stud("shade","ink",at-X*6,2.6,2.5,1.1)
            else:
                wire("shade","ink",[at+mag*(-X*x*14+Y*y*25) for x,y in glyphs[c]],1.91*mag,m=22,front=F)
    wire("shade","scarlet",[p-X*32+Y*15,p+X*30+Y*36],2.25)
    for s in (-1,1):
        wire("shade","scarlet",[p+s*X*42+Y*55,p+s*X*42-Y*54,p-Y*54],1.3,front=F)
    for j in range(23):
        a=p+V([-31+j*2.7,-47,0])
        wire("shade","ink",[a,a+Y*(8+2*sin(j))],.48+.4*sin(j*17),m=5,n=8)

def edge(b,fn,limit):
    # Radiused torn liner, a sinusoidal sheet and a second liner under the paint.
    a,bk=limit
    for z,k in [(-5,"spray"),(5,"kraft")]:
        wire(b,k,[fn(t)+V([0,1.3*sin(t*327),z]) for t in np.linspace(a,bk,91)],1.7,m=116,n=8,front=F)
    wire(b,"kraft",[fn(t)+V([0,3,4.6*sin(t*162)]) for t in np.linspace(a,bk,246)],1.48,m=264,n=8,front=Y)

def photo(b,p,s):
    for j in range(3):
        corner=p+F*(2*j)-X*s*j*8-Y*j*6
        wire(b,"trim",[corner-X*s*84,corner-X*s*13,corner,corner-Y*12,corner-Y*88],7-j*1.59,front=F)
    for j in range(4):
        q=p+F*7-X*s*(13+j*12)-Y*(55-j*13)
        stud(b,"trim",q,5,5,4)
    stud(b,"tape",p+F*3-X*17*s-Y*16,17,14,7)
    fix(b,"zinc",p+F*11-X*17*s-Y*16,11)
    wire(b,"tape",[p-X*26*s-Y*22,p-X*12*s-Y*46,p-X*23*s-Y*75],.79)

def dress(fn):
    edge("chest",lambda u:fn(1,u),(-1,1))
    for s in [-1,1]:
        p=fn(.875,.79*s)+F*37
        photo("chest",p,s)
        wire("chest","kraft",[fn(.94,.63*s),V([141*s,1586,-125]),V([135*s,1598,84]),fn(.932,.68*s,True)],16,front=X)
        for j in range(4):
            u=(.49+.03*j)*s
            t=.46+.12*sin(j*3.71)
            path=[(*(fn(t+v,u)+F*6),r) for v,r in [(0,4.3),(.026,2.5),(.132,2),(.221,4),(.29,.25)]]
            wire("chest","trim",path,2,m=27,front=F)
    # A double row of inverted carton cups either side of the keel.
    def tray(t,u):
        q=fn(.149+t*.48,u*.83)
        return q+flat(0,0,-23-7*cos(4*pi*u)-4*cos(t*pi*4))
    cut("chest","pulp",tray,8,n=116,m=34)
    for t in [0,1]:
        wire("chest","kraft",[tray(t,u) for u in np.linspace(-1,1,37)],4,m=78)
    for row in range(2):
        for j in range(4):
            u=(j-1.5)*.474
            p=tray(.242+.5*row,u)
            def pleats(xyz,t,a):
                xyz[...,0]+=3*sin(5*a+1.4)*sin(a)+t*4
                xyz[...,1]+=5*sin(5*a+1.4)*cos(a)
                xyz[...,2]+=3*sin(9*a)*bell((t-.4)/.42)
            sweep("socket","chest","spray",[(*(p+F*h),w,w*.96) for h,w in [(-14,39),(-3,42),(9,42),(33,32),(54,27),(59,23),(58,17)]],Y,F,detail=pleats,res=(42,19))
            stud("chest","pulp",p+F*59,14,14,2)
    for j in [-1,0,1]:
        p=tray(.50,j*.488)
        turned("chest","pulp",p,[(-21,24),(6,21),(35,12),(63,7),(72,8)],F,Y,16)
    ticket()

def can(b,p,s):
    # Rolled lid, wire handle and a partial sleeve of printed paper.
    for a in [-1,1]:
        q=p+V([a*108,123,0])
        turned(b,"zinc",q,[(-5,16),(1,17),(6,13),(8,9)],X*a,F,25)
    def paper(t,u):
        a=(u*1.48-.23)*s
        return p+flat((104+3*t)*sin(a),24+t*107,-(104+3*t)*cos(a))
    def sheet(t,u):
        return paper(t,u*s)
    cut(b,"paper",sheet,1.7,68,13)
    for t in [.057,.921]:
        wire(b,"scarlet",[sheet(t,u)+F*1 for u in np.linspace(-.94,.94,49)],3,m=71,front=Y)
    for j in range(3):
        wire(b,"ink",[sheet(.251+j*.16,u)+F*1.5 for u in np.linspace(-.54,.19-.07*j,21)],1.54,m=27,front=Y)
    for j in range(11):
        q=sheet(.228,.341+j*.033)+F*3
        wire(b,"ink",[q,q+Y*42],.85+.49*sin(j*4),m=5)
    for j in range(2):
        q=p+Y*(271-4*j)+F*(51-j*81)
        wire(b,"rubber",[q-X*87-Y*99,q-X*71-Y*28,q+Y*10,q+X*69-Y*27,q+X*91-Y*99],9,m=24,front=F)
        stud(b,"trim",q+X*67-Y*26+F*9,10,13,6)
    if s<0:return
    hoop(b,"paint",p+Y*160,111,3)
    for j in range(8):
        a=[-1.36,-.74,-.598,-.26,.128,.364,.515,.93][j]
        h=[46,94,33,129,52,27,61,22][j]
        w=[4,7,5,10,8,4,5,6][j]
        d=F*cos(a)+X*sin(a)
        tan=X*cos(a)-F*sin(a)
        sweep("wet",b,"paint",[(*(p+Y*(158-h*t)+d*r+tan*(2.6*sin(j+t*7)+4*t)),w*u,z)
            for t,r,u,z in [(0,111,2.9,4),(.09,110,2,3),(.29,106,1,3),(.74,106,.53,3),(.906,106,.71,5),(.974,106,.53,4),(1,106,.11,1)]],d,-Y,res=(19,22))
    wire(b,"paint",[p+Y*(151+4*sin(12*a))+(F*cos(a)+X*sin(a))*109 for a in np.linspace(-1.49,1.18,60)],5,m=79,front=Y)

def extras():
    # Both tails of a belted smoking jacket outside the long johns.
    for s in [-1,1]:
        b="leg"+(".r" if s>0 else ".l")
        sweep("skirt",b,"gown",[(154*s,848,-57*s-73,146,158),(142*s,918,-43*s-62,138,144),(116*s,1032,-34*s,122,156),( 90*s,1124,0,101,135)],F,
          detail=lambda v,t,a:v.__setitem__((...,2),v[...,2]+(1-t)*12*sin(a*7)),res=(58,32))
        for y in [859,874]:
            path=[V([153*s+143*sin(a),y,-57*s-73-155*cos(a)+11*sin(a*7)]) for a in np.linspace(-pi,pi,81)]
            wire(b,"cord",path,4.2,m=83,front=Y)
    # The cell blocks, label, and terminal boots face away from the thigh.
    p=V([246,1117,-54])
    block("hips","kraft",p+F*111,(57,52,2))
    for i in range(6):
        q=p+X*(i*23-57)+F*117
        wire("hips","rubber",[q-Y*86,q+Y*62],3)
        stud("hips","scarlet",p+Y*109+X*(i*21-53),9,7,11)
    for i in [-1,1]:
        q=p+X*83+Y*(66*i)
        wire("hips","zinc",[q-F*110,q+F*110],4)
    q=p+F*120
    for i in range(2):
        block("hips","scarlet",q+Y*21,(24 if i else 5,5 if i else 24,2))
    block("hips","ink",q-Y*24,(28,4,1))
