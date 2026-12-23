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
    with fitting("shell.l","ram"):
        def panel(border,height,depth,m):
            def point(u,v):
                t=v*(.779-border*2)+border
                taper=max(.094-t,0,t-.673)
                x=-.78+border+taper+u*(.492-2*(border+taper))
                return marker(x,t,height)
            surface("turnout",47,76,point,m,depth)
        panel(0,0,.016,mid)
        panel(.007,.009,.006,ochresign)
        panel(.025,.013,.004,dark)
        panel(.038,.016,.004,ochresign)
        def stripes(u,v):
            t=.044+.685*v+.008*sin(38*u)+.004*sin(123*u)
            x=-.645+.314*u+.054*sin(v*3.14)-.061*(1-v)**4+.005*sin(91*v)
            x+=.005*sin(v*348+u)*abs(2*u-1)**3
            return marker(x,t,.0196)
        surface("brush",28,183,stripes,brush,.0011)
        for i in range(11):
            def end(u,v):
                t=.147+.54*v+.058*sin(i*1.74)
                x=-.664+.054*sin(v*3.14)+.0023*i+.0015*u+.0026*sin(37*v+i)
                return marker(x,t,.0202)
            surface("bristle",1,53,end,brush,.00082)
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
        # The turnout's direction was left uncovered. White stepped
        # arrows carry the haul lane around the bend onto the crown.
        with face(-.519,1.608,-.307),move(turn(6.4,"Z")):
            text_stamp("CUT 17",(0,.039,0),.034,stencil)
            plate([(-.132,-.026),(-.041,-.082),(-.041,-.049),(.108,-.049),
                   (.108,-.003),(-.041,-.003),(-.041,.029)],.003,(0,-.013,0),
                  round=.001,stuff=stencil)
        for j in range(2):
            def flash(u,v):
                return marker(-.638+.247*u,.41+.109*j+.063*abs(2*u-1)+.043*v,.021)
            surface("fork",26,4,flash,stencil,.0016)
        for z in (-.146,.091):
            slab(-.509,1.591,z,.311,.136,.028,vent,.016,.004)
            seam([(-.634,1.624,z+.015),(-.389,1.624,z+.015)],.005,B)
            for x in (-.619,-.407):
                bolt((x,1.604,z+.017),B,.012)
        slab(-.539,1.647,.143,.267,.17,.046,vent,.031,.006)
        grille(-.537,1.648,.165,.237,.148,4,mid)
        with face(-.539,1.646,.181,180):
            grille(0,0,0,.239,.155,5,mid)


def seedling():
    jade=plant
    lime=young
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
    repairs()


with coatings(BELL):
    make("roughneck-3",REST,gait.CLIPS,movement,assemble)
