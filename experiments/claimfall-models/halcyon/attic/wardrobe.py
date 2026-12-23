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
        p=fn(.84,.80*s)+F*8
        photo("chest",p,s)
        wire("chest","kraft",[fn(.94,.63*s),V([141*s,1586,-125]),V([135*s,1598,84]),fn(.932,.68*s,True)],16,front=X)
        for j in range(4):
            u=(.49+.03*j)*s
            t=.46+.12*sin(j*3.71)
            path=[(*(fn(t+v,u)+F*6),r) for v,r in [(0,4.3),(.026,2.5),(.132,2),(.221,4),(.29,.25)]]
            wire("chest","trim",path,2,m=27,front=F)
    # A double row of inverted carton cups either side of the keel.
    for row in range(2):
        for j in range(4):
            u=(j-1.5)*.382
            p=fn(.27+.247*row,u)+F*6
            turned("chest","pulp",p,[(-11,36),(-4,42),(3,42),(23,32),(40,28),(43,23),(44,20)],F,Y,28)
            hoop("chest","spray",p+F*40,24,2.9,F,Y,25)
    ticket()
