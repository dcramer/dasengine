"""Bucket. The wardrobe department's one and only line infantry costume."""
from _hardware import *
from _bucket_motion import part,REST,CLIPS,motion


from _bucket_hat import helmet


from _bucket_props import carton,motor


def clothes(s,k):
    for b,h,r in (("arm",.358,.087),("fore",.348,.073),("leg",.487,.114),("shin",.496,.098)):
        with part(b+k,"cloth"):
            mat=pants if b in ("shin","leg") else shirt
            def point(u,v):
                a=tau*u
                rad=r*(1.033-.164*v+.053*sin(a*5+3*v))
                for j in range(5):
                    axis=.15+.189*j+.067*sin(2*a+1.71*j)+.05*sin(a-j)
                    pull=.5+.5*cos(a*2+2.72*j)
                    rad+=pull*(.012*exp(-((v-axis)/.052)**2)-.008*exp(-((v-axis-.065)/.027)**2))
                rad+=.0031*sin(45*v-3*cos(a)+5*sin(3*a))
                if b=="shin":
                    rad*=1-.27*ramp(v,.382,.54)
                return (rad*cos(a),-v*h,rad*sin(a))
            grid("sleeve",64,60,point,mat,True,cap=True)
            ball((r*2,r*2,r*2),stuff=mat)
            if b=="fore":
                tube(.085,.109,(0,-.309,0),sides=54,round=.014,stuff=mitt)
                tube(.089,.022,(0,-.262,0),sides=54,round=.009,stuff=edge)
                hose([(0,-.276,.074),(.007,-.232,.106),(-.011,-.214,.089),
                      (-.019,-.253,.072)],.0055,12,stuff=mitt)
            if b=="shin":
                def bottle(a,v):
                    angle=(a-.5)*3.48
                    rad=.112+.004*sin(v*17*pi)-.013*ramp(v,.87,1)
                    return (rad*sin(angle),-.137+.248*v+.004*sin(16*a+v),-.013-rad*cos(angle))
                grid("bottle",80,74,bottle,pop,depth=.002)
                for y in (-.082,.06):
                    tube(.132,.032,(0,y,-.006),hole=.109,sides=64,stuff=duct)
                hose([bottle(a/40,0) for a in range(41)],.0032,12,stuff=pop,smooth=2)
                with face(.002,-.01,-.136,0,0),move(turn(4*s,"Z")):
                    slab(0,0,0,.113,.081,.014,cream,.011,.002)
                    sign("POP",(0,0,-.008),.027,shell)
                for y in (-.082,.06):
                    with face(.047*s,y,-.129,-21*s):
                        gaffer(.056,.029)
                tube(.092,.22,(0,-.404,0),sides=64,round=.011,stuff=black)
                tube(.108,.224,(0,-.371,0),sides=64,round=.01,stuff=rubber if s>0 else black)
                tube(.119,.032,(0,-.259,0),sides=72,stuff=gold if s>0 else rubber)
    with part("hand"+k,"glove"):
        def glove(u,v):
            a=tau*u
            t=pi*(v-.5)*.992
            x=.086*cos(a)*cos(t)**.56
            y=.094*sin(t)
            z=.071*sin(a)*cos(t)**.58
            puff=.006*(sin(pi*(x+y)*22)**2*sin(pi*(x-y)*22)**2)**.45
            return (s*.014+x+puff*cos(a),y,.018+z+puff*sin(a))
        grid("quilt",88,64,glove,mitt,True,cap=True)
        hose([glove(0,i/28) for i in range(29)]+[glove(.5,1-i/28) for i in range(29)],
             .0034,12,stuff=edge,smooth=2)
        ball((.082,.116,.079),(-s*.056,.022,.028),stuff=mitt)
    with part("foot"+k,"boot"):
        m=rubber if s>0 else black
        low(0,-.095,-.062,.195,.032,.416,black,.069,.011)
        for j in range(11):
            low(0,-.118,-.238+.035*j,.178-.029*max(0,abs(j-5)-3),
                .028,.027,black,.009,.004)
        low(0,-.067,-.061,.202,.018,.418,m,.069,.006)
        for j in range(3):
            hose([(-.088,-.046,-.169+j*.019),(-.06,.002,-.151+j*.021),
                  (0,.018+j*.008,-.149+j*.021),(.06,.002,-.151+j*.021),
                  (.088,-.046,-.169+j*.019)],.006,12,stuff=m)
        loft([(-.096,.097,.199,-.063),(-.057,.1,.203,-.061),(-.018,.095,.189,-.061),
              (.023,.091,.131,-.012),(.096,.086,.098)],m,2.91,64,.014)


def blower():
    with part("blower","motorhouse"):
        motor()
        for r,d,m in ((.162,.176,shell),(.128,.213,black),(.096,.238,shell)):
            tube(r,d,(0,-.029,-.173),"X",sides=84,round=.016,steps=6,stuff=m)
        pin((0,-.113,.032),(0,.086,.032),.024,black)
        pipe([(0,-.09,-.047),(0,-.083,.096),(0,.122,.096),(0,.136,-.159),(0,.085,-.185)],
             .023,.054,16,black)
        low(0,-.171,-.123,.158,.091,.246,cream,.041,.019)
        tube(.079,.293,(0,.019,-.388),"Z",sides=76,round=.012,stuff=black)
        tube(.06,.566,(0,.019,-.767),"Z",hole=.055,sides=92,round=.002,stuff=cream)
        tube(.071,.058,(0,.019,-1.038),"Z",hole=.055,sides=92,stuff=duct)
        for z in (-.489,-.536,-.586,-.616):
            tube(.083+.028*(z+.49),.055,(0,.019,z),"Z",sides=80,
                 stuff=tape if z>-.59 else duct)
        pin((-.016,.026,-.414),(-.016,-.161,-.414),.022,black)
        with face(0,.092,-.408):
            slab(0,.046,0,.08,.092,.126,paper,.004,.002)
            tube(.043,.146,(0,.108,0),"Z",hole=.034,sides=50,stuff=paper)
        for s in SIDES:
            for i in range(16):
                with face(s*.12,-.029,-.173),move(turn(i*22.5,"X")):
                    slab(0,.062,0,.01,.045,.012,black,.007,.004)
    with part("starter","handle"):
        pin((0,-.05,0),(0,.05,0),.015,black)
    for j in range(5):
        with part("cord"+str(j),"line"):
            pin(O,(.051,-.0368,.0217),.003,edge,16)


def costume():
    helmet()
    carton()
    with part("hips","seat"):
        ball((.409,.294,.31),(0,.979,.024),sides=64,stuff=pants)
    for s,k in SIDES_NAMED:
        clothes(s,k)
    blower()


with hardware():
    make("bucket",REST,CLIPS,motion,costume)
