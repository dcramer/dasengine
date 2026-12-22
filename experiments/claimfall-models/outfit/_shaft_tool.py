"""Long-stroke air hammer, twist steel, grip mittens and removable charge drum."""
from _shaft_parts import *


def grip(s,k):
    with part("hand"+k,"cockpit"):
        ball((.107,.204,.163),(s*.064,.009,.013),sides=48,stuff=joint)
        slab(.097*s,.008,.021,.048,.15,.129,vent,.023,.014)
        slab(.122*s,.008,.018,.021,.129,.102,mill,.019,.007)
        for i in range(3):
            slab(s*.131,.039*(i-1),.016,.016,.021,.079,mid,.006,.005)
        hose([(s*.068,.066,.042),(.009*s,.095,.049),(-.048*s,.082,.024),
              (-.064*s,.058,-.014)],.032,28,stuff=joint)
        ball((.06,.055,.064),(-.063*s,.059,-.014),sides=32,stuff=vent)
        for j in SIDES:
            cap((s*.133,.057*j,.019),(s,0,0),.009)
    with part("digits"+k,"cockpit"):
        for i in range(4):
            y=.069-.045*i
            h=.023 if i!=3 else .021
            hose([(.084*s,y,.023),(.071*s,y,-.041),(.034*s,y,-.069),(-.014*s,y,-.072),
                  (-.054*s,y,-.046)],h,28,stuff=joint)
            ball((.063,h*1.96,.057),(.084*s,y,-.044),sides=32,stuff=graph)
            with face(.052*s,y,-.067,-33*s):
                slab(0,0,0,.05,h*1.8,.032,mid,.009,.007)
            slab(.003*s,y,-.081,.036,h*1.84,.029,vent,.006,.006)
            ball((.047,h*2,.058),(-.052*s,y,-.052),sides=28,stuff=cushion)


def drill_detail():
    with part("drill","ram"):
        # An offset opening left clear for the support hand.
        for s in SIDES:
            with face(.106*s,.127,-.23,-90*s):
                slab(0,0,0,.412,.139,.031,vent,.031,.007)
                slab(0,.006,-.018,.359,.111,.018,mill,.021,.005)
                for i in range(6):
                    with move(T((-.134*s+.021*i*s,0,-.026)) @ turn(-16*s,"Z")):
                        strip(0,0,0,.014,.066,.013,joint,.004)
                for a in SIDES:
                    bolt((a*.165,.017,-.027),F,.008)
                legend("P82",.077*s,.008,-.028,.039,joint)
            pipe([(s*.072,.168,.093),(s*.076,.243,.061),(s*.076,.246,-.448),
                  (s*.076,.127,-.54)],.017,.057,28,vent)
            for z in (.046,-.317,-.427):
                with face(s*.082,.164,z):
                    strip(0,0,0,.047,.142,.047,cast,.008)
                    bolt((0,.069,0),U,.013)
        for z in (-.077,-.371):
            low(0,.239,z,.142,.039,.086,graph,.013,.006)
            for s in SIDES:
                bolt((.033*s,.259,z),U,.009)
        low(0,.238,-.211,.096,.037,.209,team,.019,.006)
        for i in range(7):
            strip(0,.257,-.284+i*.023,.077,.012,.013,cast,.004)
        tube(.079,.092,(0,.116,.171),"Z",sides=48,round=.012,stuff=vent)
        hub((0,.116,.219),B,.07,mill,6)
        pin((-.056,.046,-.068),(.054,.046,-.068),.013,ochre)
        # Three-lobed yoke and recoil collar.
        for z,r,h,m in ((-.574,.129,.035,cast),(-.634,.109,.091,graph),
                        (-.72,.127,.052,ochre),(-.76,.115,.036,mid)):
            tube(r,h,(0,.083,z),"Z",hole=.081,sides=72,round=.007,stuff=m)
        with face(0,.083,0):
            for i in range(8):
                with move(turn(i*45,"Z")):
                    pin((0,.111,-.568),(0,.111,-.741),.014,piston,28)
                    bolt((0,.103,-.78),F,.012)
        handles((.114,.061,-.218),(.114,.063,-.408),(.065,-.041,0),.013,vent)
        pipe([(-.138,.067,-.484),(-.169,.072,-.474),(-.154,.062,-.29),
              (-.092,.061,-.197)],.014,.05,24,mid)
    with part("ram","ram"):
        # Two helical flutes wind into the replaceable carbide cross.
        for i in SIDES:
            hose([(.042*i*cos(tau*j/34),.083+.042*i*sin(tau*j/34),-.842-.004*j)
                  for j in range(68)],.012,20,stuff=mid,smooth=3)
        for j in range(5):
            tube(.079,.012,(0,.083,-.79-.017*j),"Z",sides=56,round=.003,stuff=graph)
        tube(.062,.067,(0,.083,-1.128),"Z",sides=64,round=.008,stuff=vent)
        with face(0,.083,-1.15):
            for i in range(4):
                with move(turn(90*i,"Z")):
                    slab(0,.036,-.013,.034,.066,.049,piston,.009,.004)
                    tube(.011,.022,(0,.051,-.039),"Z",sides=24,round=.003,stuff=steel)
    with part("feed","ram"):
        for s in SIDES:
            pin((s*.048,.134,-.245),(s*.048,-.121,-.245),.021,piston)
    with part("drum","ram"):
        for s in SIDES:
            tube(.154,.022,(s*.106,0,0),"X",hole=.139,sides=80,round=.005,stuff=ochre)
            with axis((s*.122,0,0),(s,0,0)):
                def lug():
                    slab(0,.004,.133,.031,.017,.024,mid,.006,.004)
                repeats(20,"Y",lug)
        for j in range(18):
            with move(turn(j*20,"X")):
                strip(0,.148,0,.187,.016,.029,vent,.008)
        for s in SIDES:
            pin((.04*s,.124,0),(.04*s,.213,0),.013,graph,24)
