"""Relief watch. A colliery turnout marker takes the place of a lost shell."""
from _relief import *
from _relief_wear import old_plate,pipe_gouges,sleeve,patina,shroud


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
    # The outboard corner caught against a door. The broken-down fold
    # runs through the aluminium, lettering and all coats of overpaint.
    curl=max(0,(-x-.555)-v*.87)
    z-=1.7*curl*curl
    y+=.41*curl*curl
    return (x,1.452+y+d*sin(a)+.116*(x+.54)-1.06*fold,z-d*cos(a)+.39*fold)


def abrasions(sheets):
    def point(x,y,d):
        return marker(x,y,.02058+d)
    # Back the two oblique perforations with offcuts on the unpainted side.
    # The third bore still has the old washer print but no bolt.
    holes=[(-.578,.241,.019,1.13),(-.477,.247,.014,.8),(-.384,.248,.011,1)]
    shop.punch(sheets,[(marker(x,t,.008),r,aspect) for x,t,r,aspect in holes])
    for j,(x,t,r,aspect) in enumerate(holes):
        with face(*marker(x,t,-.011)),move(turn(6.6,"Z")):
            if j<2:
                slab(0,0,.005,r*3.7,r*3.4,.012,mid,.008,.002)
                for s in SIDES:
                    seam([(-1.5*r,1.5*r*s,.011),(1.5*r,1.5*r*s,.011)],.0033,B)
            else:
                tube(.021,.004,(0,0,-.031),"Z",hole=r,sides=48,stuff=dark)
        for i,m in enumerate((shop.oxide,shop.under,shop.rubbed)):
            def rim(u,v):
                a=tau*u
                d=r-.0004+v*(.009-.0016*i)*(.89+.23*cos(4*a)+.16*sin(11*a+j)
                       +.12*sin(27*a)+.16*cos(2*a+j)+.081*sin(19*a+i))
                return point(x+d*cos(a),t+aspect*d*sin(a),.00042+i*.00061)
            surface("strike",112,2,rim,m,.00068)
    for i,(x,t,dx,dy,w) in enumerate([(-.694,.323,.109,.057,.021),
            (-.634,.224,.026,.019,.007),(-.562,.268,.067,.025,.004),
            (-.633,.091,.028,.012,.011),(-.638,.695,.073,.019,.014),
            (-.573,.317,.073,.016,.005),(-.624,.637,.144,.027,.017),(-.615,.631,.105,.021,.004),(-.423,.446,.018,.046,.005),
            (-.414,.694,.043,-.024,.013),(-.732,.176,.051,.03,.013),
            (-.679,.34,.063,.036,.005),(-.441,.107,.058,-.019,.009)]):
        shop.rub(point,(x,t),(x+dx,t+dy),w,i)


def shield():
    with fitting("shell.l","ram"):
        sheets=[]
        def panel(border,height,depth,m):
            def point(u,v):
                t=v*(.779-border*2)+border
                taper=max(.094-t,0,t-.673)
                x=-.78+border+taper+u*(.492-2*(border+taper))
                return marker(x,t,height)
            sheets.append(surface("turnout",47,76,point,m,depth))
        panel(0,0,.016,mid)
        panel(.007,.009,.006,ochresign)
        panel(.025,.013,.004,dark)
        panel(.038,.016,.004,ochresign)
        def limit(t):
            return .0031*sin(t*78)+.0022*sin(t*41)
        def stripes(u,v):
            t=.066+.631*v+.003*sin(23*u)+.001*sin(54*u)
            x=-.658+.295*u+limit(t)+.012*sin(t*8)
            x+=.0007*sin(v*85+u)*abs(2*u-1)**3
            return marker(x,t,.0199)
        sheets.append(surface("brush",28,164,stripes,brush,.00076))
        for i in range(17):
            def end(u,v):
                t=.134+.482*v+.032*sin(i*1.74)+.018*cos(i*3.52)*v
                x=-.673+.012*sin(t*8)+.0012*i+.0012*u+limit(t)+.001*sin(30*t+12*i)
                return marker(x,t,.02034)
            surface("bristle",1,88,end,brush,.00051)
        abrasions(sheets)
        for x in (-.384,-.642):
            pipe([(x,1.517,-.144),(x,1.567,-.258),(x,1.706,-.258),
                  (x,1.79,-.17),(x,1.79,.133),(x,1.545,.137)],.024,.048,16,vent)
            pin((x,1.559,.135),(x,1.559,-.241),.025,steel)
            for t in (.092,.248,.493,.716):
                if x==-.384 and t==.248:
                    continue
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
            for x in (-.611,-.412):
                pin((x,1.637,z),(x,1.772,z),.017,vent,24)
                slab(x,1.757,z,.063,.049,.071,mid,.009,.004)
                bolt((x,1.755,z+.037),B,.011)
            seam([(-.634,1.624,z+.015),(-.389,1.624,z+.015)],.005,B)
            for x in (-.619,-.407):
                bolt((x,1.604,z+.017),B,.012)
        slab(-.539,1.647,.143,.267,.17,.046,vent,.031,.006)
        for x in (-.618,-.425):
            pin((x,1.659,.111),(x,1.736,.132),.029,mid)
            seam([(x-.018,1.672,.159),(x+.021,1.672,.159)],.0035,B)
        with face(-.539,1.646,.181,180):
            grille(0,0,0,.239,.155,5,team)
            for j in range(4):
                slab(0,.041-.027*j,-.067,.16,.007,.009,mid,.002,.002)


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
        # Tin is captured against a mounting tongue by a copper saddle.
        slab(0,.034,.065,.043,.123,.014,vent,.009,.004)
        for s in SIDES:
            pin((s*.038,.053,.059),(0,.052,.071),.009,trimring)
            bolt((s*.015,.052,.075),B,.009)
        for j in range(17):
            f=j/17
            def leaf(u,v):
                a=j*2.4+(.28+.367*sin(j*7.18))*v
                r=(.09+.019*cos(7*j))*(1-f)*v
                w=(u-.5)*(.028+.023*(1-f))*(sin(pi*v)+.001)**.63
                y=.094+(.131+.061*f)*v-(1-f)*.082*v**3+.009*abs(2*u-1)+.008*(2*u-1)*sin(j+6*v)
                return (r*cos(a)-w*sin(a),y,r*sin(a)+w*cos(a))
            surface("new growth",12,26,leaf,lime if j>11 else jade,.0027)
            hose([V(leaf(.5,i/21))+V((0,.0012,0)) for i in range(20)],.00125,8,stuff=lime,smooth=2)


def assemble():
    stock()
    old_plate()
    shroud()
    patina()
    adapters()
    shield()
    pump()
    seedling()
    pipe_arm()
    pipe_gouges()
    sleeve()
    spade()
    repairs()


with coatings(BELL):
    make("roughneck-3",REST,gait.CLIPS,movement,assemble)
