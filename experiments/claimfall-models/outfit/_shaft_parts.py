"""Cut and sewn parts, flanges and winding drum for Number 82."""
from _shaft_motion import *
from _forge import loft
bronze=enamel("hammered","cb7849",.344,1)
canvas=enamel("duck","877359",.829)
window=enamel("pitglass","182633",.19,.32)
small_window=enamel("sideglass","182633",.19,.32)
trimring=enamel("redbrass","f4ad69",.29,1)
REEL=T((-.581,1.79,.171)) @ turn(12,"Y") @ turn(15,"X")


def padded(length,r,b):
    # The two bias seams meet at the bottom of each pocket. Roll excess
    # fabric toward the cuffs. Mesh ridges and puckers survive at grazing angles.
    def sew(mesh):
        rows=[]
        for j in range(101):
            t=j/100
            y=.029-t*(length+.036)
            row=[]
            for i in range(168):
                u=i/168
                a=u*tau
                bias=t*3.94+.039*sin(5*a+t*7)
                p=sin(pi*(bias+u*7))**2
                q=sin(pi*(bias-u*7))**2
                pocket=(p*q)**.33
                crease=.0047*sin(39*t+2.1*sin(a+.32))*abs(t-.54)*1.9
                width=1+.131*sin(1.25*pi*t)-.134*t
                rad=r*width+.0127*pocket-.0042*(1-p*q)**8+crease
                rad*=1-.106*ramp(t,.85,1)
                # The binding compresses the loft, so the hard rings never
                # disappear behind rising diamonds at a bent knee or elbow.
                bands=((.288,.033,.155),(.432,.046,.116)) if b=="leg" else (
                       (.276,.014,.137),(.308,.018,.128))
                for height,half,inner in bands:
                    influence=1-ramp(abs(y+height),half,half+.021)
                    rad-=max(0,rad-inner)*influence
                row.append(mesh.verts.new((rad*cos(a),y,rad*sin(a))))
            rows.append(row)
        for s,m in ((0,1),(-1,-1)):
            mesh.faces.new(rows[s][::m])
        for p,q in zip(rows,rows[1:]):
            for i in range(len(p)):
                mesh.faces.new([p[i-1],p[i],q[i],q[i-1]])
    art._new(art._mesh(sew),canvas,None,"quilting-"+b)


def reel():
    with part("chest","spine"),move(REEL):
        tube(.131,.321,along="Z",sides=80,round=.017,stuff=cast)
        for s in SIDES:
            tube(.269,.033,(0,0,s*.133),"Z",hole=.236,sides=96,round=.008,stuff=team)
            tube(.255,.009,(0,0,s*.148),"Z",hole=.249,sides=96,round=.003,stuff=steel)
            for i in range(5):
                with move(turn(i*72+16,"Z")):
                    slab(0,.178,.134*s,.071,.152,.026,team,.023,.005)
                    bolt((0,.219,.147*s),(0,0,s),.012)
        hub((0,0,-.159),F,.126,ochre,8)
        # Inner return and five continuous outer turns, terminated at the inlet.
        for r in (.153,.202):
            points=[(r*cos(tau*i/16),r*sin(tau*i/16),-.101+.205*i/72) for i in range(73)]
            hose(points,.0237,32,stuff=joint if r<.17 else ochre,smooth=4)
        pin((.124,0,-.104),(.217,0,-.104),.032,vent)
        pin((-.202,0,.11),(-.202,-.067,.11),.033,vent)
        conduit([(-.201,-.042,.112),(-.147,-.166,.194),(.063,-.201,.234),
                 (.19,-.172,.195),(.374,-.191,.116)],.029)
        tube(.12,.104,(0,0,.157),"Z",round=.012,sides=56,stuff=vent)
        slab(-.061,-.03,-.184,.204,.039,.033,mid,.013,.006)
        pin((-.148,-.026,-.181),(-.148,-.026,-.258),.024,joint)
    with part("chest","service"):
        pin((-.174,1.617,.283),(-.56,1.791,.318),.081,mid)
        pin((-.24,1.495,.085),(-.519,1.724,.179),.071,vent)


def hat_rims():
    for angle,r in ((0,.193),(-73,.124),(73,.124)):
        with part("head","service"),face(0,.022,0,angle):
            tube(r*1.161,.022,(0,0,-.301),"Z",hole=r,round=.005,sides=96,stuff=trimring)
            tube(r*.862,.026,(0,0,-.354),"Z",hole=r*.802,round=.004,sides=96,stuff=joint)
            for j in range(16):
                with move(turn(j*22.5,"Z")):
                    cap((0,r*1.007,-.341),F,r*.063,trimring)
            for s in SIDES:
                pin((s*r*.809,-r*.238,-.339),(s*r*.809,-r*.238,-.395),.014,mid)
                slab(0,s*r*.856,-.361,.056,.047,.017,trimring,.008,.003)
                bolt((0,s*r*.857,-.371),F,.009)
            # Dog on the opening side, pinned hinge on the opposite one.
            for s in SIDES:
                slab(-r*1.048,.039*s,-.321,.071,.058,.068,bronze,.014,.006)
            pin((-r*1.058,-.082,-.34),(-r*1.058,.082,-.34),.014,piston)
    with part("head","helmet"):
        for y,r in ((.177,.28),(-.178,.307)):
            tube(r,.016,(0,y,0),hole=r-.022,sides=96,round=.004,stuff=trimring)
            for i in range(32):
                with face(0,y,0,360*i/32):
                    ball((.019,.019,.017),(0,0,-r),sides=16,stuff=bronze)
        for j in range(2):
            with face(0,0,0,128+j*104):
                hose([(0,-.181,-.295),(0,-.087,-.315),(0,.085,-.314),
                      (0,.191,-.268),(0,.265,-.168),(0,.288,-.082)],.011,20,stuff=trimring)
        tube(.093,.026,(0,.293,0),sides=56,round=.006,stuff=mid)
        hub((0,.309,0),U,.081,bronze,8)
    with part("chest","mount"),face(0,1.546,-.147):
        tube(.353,.069,hole=.29,sides=96,round=.012,stuff=bronze)
        def screw():
            with face(0,0,-.347):
                slab(0,0,0,.053,.095,.027,mid,.008,.004)
                bolt((0,0,-.016),F,.014)
        repeats(24,"Y",screw)


def rack():
    with part("chest","service"),face(.049,0,.058):
        for j in range(3):
            x=.315+.11*j
            pin((x,1.747,-.212),(x,1.747,-.12),.029,piston)
            pin((x,1.747,.161),(x,1.747,.336),.031,steel)
            for i in range(7):
                tube(.04,.015,(x,1.742,-.071+.022*i),"Z",sides=36,round=.004,stuff=joint)
            if j==2:
                slab(x,1.741,-.199,.097,.208,.059,mill,.017,.008)
            else:
                tube(.046,.112,(x,1.747,-.185),"Z",hole=.027,sides=8 if j else 6,round=.004,stuff=mid)
        for z in (-.102,.142):
            pipe([(.273,1.637,z),(.273,1.801,z),(.593,1.801,z),(.593,1.644,z)],
                 .017,.044,24,vent)
            strip(.428,1.81,z,.346,.027,.06,mid,.009)
            for x in (.303,.554):
                bolt((x,1.824,z),U,.01)
        strip(.428,1.658,-.19,.32,.054,.016,stripe,.008)
        with axis((.337,1.727,.209),(.099,.482,-.147)):
            tube(.058,.222,(0,.094,0),sides=48,round=.007,stuff=vent)
            for h in (.123,.209,.373,.414):
                tube(.043,.033,(0,h,0),sides=48,round=.005,stuff=ochre)
        with face(.433,2.186,.033):
            tube(.09,.121,(0,0,.061),"Z",sides=56,round=.014,stuff=ochre)
            for i in range(4):
                tube(.086,.012,(0,0,.088+.017*i),"Z",sides=56,round=.003,stuff=graph)
            for s in SIDES:
                hub((.091*s,0,.027),(s,0,0),.038,mid,4)
        conduit([(.328,1.659,.321),(.44,1.794,.386),(.463,2.019,.287),
                 (.452,2.18,.244),(.432,2.184,.147)],.014)
