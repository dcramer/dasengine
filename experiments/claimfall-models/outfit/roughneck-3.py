"""Relief watch. A colliery turnout marker takes the place of a lost shell."""
from _relief import *


def marker(x,v,d=0):
    # Length along the neutral axis of the brake bend.
    if v<.264:
        y,z=v,-.285
        a=0
    elif v<.42108:
        a=(v-.264)*10
        y,z=.264+.10*sin(a),-.185-.10*cos(a)
    else:
        a=pi/2
        y,z=.364,-.185+v-.42108
    fold=max(0,-x-.676)
    return (x,1.452+y+d*sin(a)+.116*(x+.54)-1.06*fold,z-d*cos(a)+.39*fold)


def shield():
    with fitting("shell.l","mount"):
        def panel(border,height,depth,m):
            def point(u,v):
                t=v*(.779-border*2)+border
                taper=max(.094-t,0,t-.673)
                x=-.78+border+taper+u*(.492-2*(border+taper))
                return marker(x,t,height)
            surface("turnout",47,76,point,m,depth)
        panel(0,0,.016,mid)
        panel(.007,.009,.006,ochre)
        panel(.025,.013,.004,dark)
        panel(.038,.016,.004,team)
        for x in (-.384,-.642):
            pipe([(x,1.517,-.144),(x,1.567,-.258),(x,1.706,-.258),
                  (x,1.79,-.17),(x,1.79,.133),(x,1.545,.137)],.024,.048,16,vent)
            pin((x,1.559,.135),(x,1.559,-.241),.025,steel)
            for t in (.092,.248,.493,.716):
                p=V(marker(x,t,.019))
                n=V(marker(x,t,.019))-V(marker(x,t,-.03))
                pin(p,p-n*1.8,.025,vent,24)
                bolt(p,n,.016)
        for z in (.086,-.153):
            pin((-.374,1.556,z),(-.658,1.556,z),.042,vent)
            hub((-.652,1.559,z),(-1,0,0),.063,ochre,5)
        with face(-.51,1.624,-.306),move(turn(6,"Z")):
            text_stamp("R 17",O,.057,stencil)


def seedling():
    jade=enamel("agave","61944c",.52)
    lime=enamel("bud","b3cd5b",.48)
    dirt=enamel("peat","342319",.97)
    with fitting("chest"),face(.129,1.637,.215):
        tube(.064,.137,(0,.053,0),hole=.059,sides=64,stuff=steel)
        tube(.06,.118,(0,.051,0),sides=64,stuff=dirt)
        for y in (.002,.029,.085,.121):
            ring(.064,.0037,(0,y,0),sides=64,stuff=mid)
        tube(.068,.034,(0,.047,0),hole=.06,sides=56,stuff=ochre)
        for j in range(17):
            f=j/17
            def leaf(u,v):
                a=j*2.4+.45*v
                r=.083*(1-f)*v
                w=(u-.5)*(.028+.023*(1-f))*(sin(pi*v)+.001)**.63
                y=.094+(.131+.061*f)*v-(1-f)*.082*v**3+.005*abs(2*u-1)
                return (r*cos(a)-w*sin(a),y,r*sin(a)+w*cos(a))
            surface("new growth",8,19,leaf,lime if j>11 else jade,.0027)


def assemble():
    stock()
    adapters()
    shield()
    pump()
    seedling()
    pipe_arm()
    spade()


with furnace(BELL):
    make("roughneck-3",REST,gait.CLIPS,movement,assemble)
