"""Snipped galvanised sheet, folded cloth tape and a salvaged tea strainer."""
from _hardware import *
from _bucket_motion import part


def tin(a,y,extra=0):
    r=.155-.136*y+.0018*sin(7*a+4*y)
    def ding(x,b,w,h):
        return exp(-(2*sin((a-x)*.5)/w)**2-((y-b)/h)**2)
    r-=.008*ding(-1.18,.078,.31,.021)+.012*ding(1.35,.047,.16,.046)
    r+=.004*ding(.66,.039,.18,.016)-.007*ding(3.46,-.008,.37,.071)
    r+=.004*sin(23*a+14*y)*ding(-.7,-.025,.22,.025)
    return ((r+extra)*sin(a),y,-(r+extra)*cos(a))


def edge_y(a,i):
    return i*.026+.0026*sin(13*a+3*i)+.0011*sin(21*a+1.1*i)+.003*a


def cutout(i):
    def shape(u,v):
        a=tau*u-pi
        y=edge_y(a,i)*(1-v)+v*(.154 if i>0 else -.176)
        return tin(a,y)
    grid("dented tin",192,38,shape,zinc,True,.0016)
    def binding(u,v):
        a=(u-.5)*1.63+.009*sin(29*v+6*i)
        y=edge_y(a,i)+i*(v*.017-.0025+.0016*sin(13*a+v*3))
        f=.002+.0012*sin(108*a+v*2)*sin(pi*v)**2+.004*exp(-((a-.542)/.023)**2)
        return tin(a,y,f)
    grid("turned binding",123,9,binding,tape,depth=.0013)
    hose([tin(a*.01,edge_y(a*.01,i)-i*.0023,.0005) for a in range(-81,82)],
         .0026,8,stuff=tape,smooth=1)
    grid("tape tab",16,24,lambda u,v:tin(i*(.773+.125*u)+.015*v,
         v*.093-.046+.002*cos(14*u),.0036+.0017*sin(u*8+v)),duct,depth=.0014)


def strainer():
    with face(0,-.096,-.164):
        tube(.065,.018,along="Z",hole=.054,sides=80,stuff=steel)
        tube(.064,.006,(0,0,-.01),"Z",hole=.058,sides=80,stuff=zinc)
        tube(.056,.009,(0,0,.004),"Z",sides=64,stuff=black)
        for s in SIDES:
            for i in range(-13,14):
                x=i*.004
                r=sqrt(.055**2-x*x)
                points=[]
                for j in range(33):
                    a=pi*(j/32-.5)
                    y=r*sin(a)
                    z=-.009-.82*r*cos(a)+s*.00064*cos(pi*y/.004+pi*i)
                    points.append((x,y,z) if s>0 else (y,x,z))
                hose(points,.00071,8,stuff=steel,smooth=2)
        # Spring handles doubled back into clips on the tin.
        for s in SIDES:
            hose([(s*.05,.029,0),(s*.089,.013,.018),(s*.113,.003,.042),
                  (s*.109,-.012,.037),(s*.058,-.01,0)],.0026,12,stuff=steel)
            grid("gaffer",10,8,lambda u,v:(s*(.076+.021*u),.073*v-.039,
                 .009+.024*u+.007*(v-.5)**2),tape,depth=.002)


def actor():
    with part("head","actor"):
        ball((.249,.302,.2),(0,-.016,-.016),stuff=ink,sides=64)
        tube(.097,.22,(0,-.17,.016),stuff=black)
        def facepoint(x,y):
            r=.125-1.77*x*x-1.1*y*y+.012*exp(-(x/.012)**2-((y+.021)/.03)**2)
            r-=.01*exp(-((abs(x)-.035)/.023)**2-((y-.004)/.012)**2)
            return (x,y,-r)
        grid("bridge",98,44,lambda u,v:facepoint(.195*(u-.5),.128*(v-.5)),skinmat,depth=.004)
        for s in SIDES:
            x=s*.034
            ball((.035,.026,.025),(x,0,-.111),stuff=stencil,sides=40)
            ball((.012,.013,.004),(x+.001,.001,-.123),stuff=strap)
            ball(.007,(x+.001,.001,-.123),stuff=black,sides=24)
            ball(.0017,(x+.003,.002,-.1264),stuff=cream,sides=16)
            for d in SIDES:
                def eyelid(u,v):
                    a=2*u-1
                    xx=x+.02*a
                    y=(1-a*a)*(.0048 if d>0 else -.004)+s*.001*a
                    y+=d*v*.016
                    z=facepoint(xx,y)[2]
                    arc=-.127+.008*a*a+.002*v
                    return (xx,y,arc*(1-v)+z*v)
                grid("lid",36,12,eyelid,skinmat,depth=.0018)
                hose([eyelid(j/20,0) for j in range(21)],.00072,8,stuff=strap,smooth=2)
            for j in range(31):
                a=.011+.00142*j
                y=.014+.007*sin(.09*j)+.0019*sin(15*j)
                hose([facepoint(s*a,y),facepoint(s*(a+.004),y+.003),
                      facepoint(s*(a+.008),y+.004)],.00092,8,stuff=ink,smooth=2)


def helmet():
    with part("pail","lens"):
        for i in SIDES:
            cutout(i)
            ball((.025,.033,.033),(i*.175,-.114,0),stuff=zinc)
            pin((i*.18,-.114,0),(i*.194,-.114,0),.008,steel)
        grid("cheeks",152,16,lambda u,v:tin(.794+(tau-1.588)*u,-.034+v*.069),zinc,depth=.002)
        for y,r,h in ((-.174,.18,.016),(.153,.136,.011),(-.09,.168,.009),(.108,.14,.009)):
            tube(r+.005,h,(0,y,0),hole=r-.006,sides=128,round=h*.41,steps=4,stuff=zinc)
        tube(.134,.009,(0,.15,0),sides=112,stuff=zinc)
        tube(.117,.009,(0,.155,0),hole=.109,sides=112,stuff=zinc)
        hose([(-.19*cos(i*pi/36),-.112-.101*sin(i*pi/36),-.186*sin(i*pi/36))
              for i in range(37)],.0044,16,stuff=steel,smooth=3)
        pin((-.052,-.212,-.184),(.052,-.212,-.184),.013,strap)
        for s in SIDES:
            pin((s*.048,-.212,-.184),(s*.059,-.212,-.184),.016,strap)
        strainer()
    actor()
