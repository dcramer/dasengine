"""Serviceable arm and leg plates, cleated overshoes and hip belt."""
from _metal import *


def foundation():
    with group("belt"):
        with bone("spine"):
            for j in range(3):
                y = 1.055+.055*j
                shell((0,y,.058-.03*j),(0,y+.058,.026-.03*j),[
                      (0,.226,.189,-67,67),(.35,.238,.203,-74,74),(1,.223,.196,-78,78)],
                      square=2.6,thick=.021,stuff=deep if j!=1 else mid)
                for s in SIDES:
                    bolt((s*.11,y+.03,-.132-.03*j),(s*.27,-.2,-1),.008)
            for s in SIDES:
                ribs((s*.156,1.038,.146),(s*.188,1.253,.068),.055,10)
                pin((s*.099,1.029,.213),(s*.088,1.255,.222),.032,steel)
                ribs((s*.098,1.064,.213),(s*.095,1.144,.216),.043,6)
                pin((s*.099,1.017,.213),(s*.098,1.084,.213),.047,mid)
                pin((s*.094,1.139,.217),(s*.088,1.214,.22),.047,mid)
        shell((0,.782,.035),(0,1.071,.036),[(0,.091,.123,-36,36),
              (.54,.134,.166,-55,55),(.83,.169,.182,-68,68),(1,.161,.176,-68,68)],
              thick=.039,lip=.003,ridge=.016,square=2.65,stuff=deep)
        loft([(.987,.243,.19,.071),(1.012,.259,.192,.067),(1.066,.244,.173,.072)],
             weave,3.3)
        hub((0,1.023,-.153),(0,0,-1),.046,ochre)
        for s in SIDES:
            hub((s*.239,.985,.088),(s,-.15,0),.079,dark)
            hose([(s*.172,1.027,-.074),(s*.211,.971,-.07),
                  (s*.247,.966,-.013),(s*.246,.978,.057)],.012,stuff=steel)
        shell((0,.852,.077),(0,1.031,.072),[(0,.204,.185,-69,69),
              (.47,.248,.215,-77,77),(1,.247,.21,-67,67)],front=(0,0,1),
              thick=.024,square=3.5,stuff=deep)
        shell((0,.905,.076),(0,1.016,.072),[(0,.222,.231,-46,46),
              (.67,.254,.225,-72,72),(1,.249,.221,-65,65)],front=(0,0,1),
              thick=.019,square=3.55,stuff=mid)
        # Tow shackle pinned through two cheeks.
        for s in SIDES:
            pin((s*.057,.966,.27),(s*.057,.966,.337),.027,dark)
            bolt((s*.164,.952,.288),(s*.36,0,1),.011)
        pin((-.094,.966,.328),(.094,.966,.328),.017,steel)
        link=hose([(-.057,.954,.331),(-.053,.902,.348),(0,.868,.354),
                   (.053,.902,.348),(.057,.954,.331)],.014,40,stuff=ochre,smooth=16)
        link["skin"]="press-tow"
        while link.data.uv_layers:
            link.data.uv_layers.remove(link.data.uv_layers[0])
        for s in SIDES:
            tube(.026,.027,(s*.057,.966,.328),along="X",sides=48,
                 hole=.017,round=.002,stuff=ochre)
            pin((s*.071,.966,.328),(s*.085,.966,.328),.023,copper)
            bolt((s*.094,.966,.328),(s,0,0),.011)


def femur(s):
    ribs((0,.075,0),(0,.177,0),.118,6)
    register(shell((0,.121,0),(0,.414,0),[(0,.119,.14,-51,51),(.22,.128,.158,-77,77),
          (.81,.15,.16,-84,84),(1,.131,.143,-57,57)],ridge=.008,thick=.018,
          square=2.65,lip=.003,stuff=deep),34,"thigh"+str(s))
    for i in range(2):
        y = .188+i*.139
        shell((0,y,0),(0,y+.043,0),[(0,.146,.158,-117,117),(.51,.149,.16,-121,121),
              (1,.146,.158,-117,117)],front=(0,0,1),square=2.6,
              thick=.026,across=34,along=6,stuff=weave)
        bolt((s*.139,y+.022,-.067),(s,0,-.4),.01)
    for z in (-.021,.03):
        pin((s*.101,.069,z),(s*.149,.365,z),.018,steel)
        pin((s*.122,.175,z),(s*.154,.38,z),.023,mid)
    hub((s*.148,.351,.004),(s,0,0),.048,ochre)


def calf(s):
    # Behind the greave a twin jack takes the load to the heel.
    for x in (-.058,.058):
        # Saddles nest into the guard. The ram itself clears the lip.
        pin((x,.085,.136),(x,.085,.201),.03,mid)
        pin((x,.344,.14),(x,.344,.21),.033,mid)
        pin((x,.083,.201),(x,.329,.225),.017,steel)
        pin((x,.216,.215),(x,.347,.206),.029,dark)
        pin((x,.21,.215),(x,.23,.214),.031,ochre)
        pin((x,.204,.215),(x,.213,.215),.025,mid)
        pin((x,.084,.202),(x,.119,.205),.026,dark)
        bolt((x,.344,.236),(0,0,1),.01)
        bolt((x,.085,.226),(0,0,1),.008)
    shell((0,.111,.012),(0,.362,.009),[(0,.139,.16,-44,44),
          (.5,.165,.186,-90,90),(1,.151,.155,-70,70)],
          front=(0,0,1),thick=.02,square=3.2,stuff=mid)
    hub((s*.139,.358,.011),(s,0,0),.073,deep,5)
    hub((s*.108,.083,.027),(s,0,0),.063,mid)
    hose([(s*.139,.34,.063),(s*.178,.295,.064),
          (s*.169,.154,.084),(s*.122,.092,.052)],.014,stuff=joint)
    register(shell((0,.092,.004),(0,.358,.002),[(0,.133,.173,-63,63),
          (.26,.15,.194,-77,77),(.74,.168,.203,-67,67),
          (1,.156,.201,-37,37)],ridge=.016,lip=.0025,square=2.62,thick=.017,stuff=team),34,"shin"+str(s),(0, 0.62))
    register(shell((0,.355,-.121),(0,.526,-.1),[(0,.082,.086,-49,49),
          (.36,.132,.114,-82,82),(.8,.125,.098,-78,78),
          (1,.096,.082,-63,63)],thick=.02,square=3.12,lip=.003,ridge=.009,stuff=team),34,"shin"+str(s),(0.62, 1))
    for x in (-.082,.082):
        bolt((x,.44,-.22),(x*3,0,-1),.011)
        bolt((x,.159,-.169),(x*4,-.1,-1),.01)
    # Inset inspection port to bleed the jack. The knee can still slide
    # down over the top of the greave when the knee is flexed.
    service_lid((0,.264,-.217),(0,-.04,-1),.101,.083,ochre if s<0 else mid)
    for k in SIDES:
        trim([(V((k*x,y,z)),V((k*.42,0,-.907))) for x,y,z in [
              (.078,.147,-.173),(.084,.188,-.182),(.099,.273,-.179),
              (.098,.309,-.178),(.076,.349,-.19)]],.005)
    shell((0,.095,.004),(0,.138,.004),[(0,.141,.185,-51,51),
          (.48,.153,.201,-65,65),(1,.154,.211,-61,61)],across=40,along=7,
          thick=.021,square=2.7,lip=.0035,stuff=mid)
    ribs((0,.01,.001),(0,.111,.001),.139,5,joint)


def overshoe(s):
    # The tread is split across the ball of the foot. The outboard bars
    # reach over the welt, with drainage channels between the pairs.
    for i in range(8):
        z = -.251+i*.054
        r = [.108,.127,.134,.134,.117,.115,.126,.103][i]
        for sign in SIDES:
            block = [(sign*x,z+v) for x,v in [(.009,-.014),(.027,-.024),(r,-.011),
                     (r+.006,.011),(r-.01,.02),(.049,.013),(.016,.021)]]
            plate(block,.041,(0,.0205,0),along="Y",round=.005,steps=3,stuff=joint)
    loft([(.048,.137,.226,-.065),(.062,.144,.236,-.063),(.084,.142,.229,-.06)],
         dark,4.2)
    register(shell((0,.084,-.098),(0,.201,-.062),
          [(0,.139,.211,-106,106),(.26,.146,.207,-119,119),
           (.71,.141,.186,-109,109),(1,.115,.155,-86,86)],
          square=3.63,thick=.019,lip=.002,stuff=pale,across=44),48,"toe"+str(s),(0, 0.65))
    register(shell((0,.061,-.1),(0,.124,-.09),
          [(0,.143,.216,-104,104),(.26,.148,.219,-111,111),(1,.142,.213,-93,93)],
          square=3.7,thick=.018,lip=.002,stuff=mid),34,"toe"+str(s),(0.65, 1))
    shell((0,.082,.046),(0,.203,.052),[(0,.142,.136,-80,80),
          (.36,.141,.136,-96,96),(1,.115,.108,-74,74)],
          front=(0,0,1),square=3.4,thick=.02,stuff=deep)
    for k in SIDES:
        for z in (-.185,-.104,.079):
            bolt((k*.142,.097,z),(k,0,0),.009)
        hose([(k*.137,.116,-.089),(k*.127,.173,-.118),(k*.092,.206,-.141),
              (0,.218,-.151)],.013,stuff=joint)
    hub((0,.146,.176),(0,.25,1),.043,dark)
    # A replaceable shoe for kicking drill steel free.
    shell((0,.054,-.101),(0,.12,-.102),[(0,.13,.22,-52,52),
          (.4,.141,.222,-61,61),(1,.139,.213,-57,57)],thick=.021,
          square=3.7,across=40,along=8,lip=.0015,stuff=dark)
    for x in (-.094,-.05,0,.05,.094):
        z = -.322 if abs(x)<.07 else -.309
        pin((x,.069,z),(x,.105,z+.002),.009,mid,24)
    for k in SIDES:
        bolt((k*.119,.092,-.29),(k*.42,0,-1),.009)
        hose([(k*.129,.119,-.205),(k*.102,.147,-.269),
              (k*.087,.194,-.218),(k*.074,.212,-.15)],.008,stuff=mid)
    shell((0,.129,-.101),(0,.198,-.063),[(0,.143,.207,-26,26),
          (.49,.148,.204,-41,41),(1,.124,.166,-34,34)],
          square=3.72,thick=.013,across=36,along=14,ridge=.004,stuff=deep)
    for k in SIDES:
        with axis((k*.061,.173,-.266),(k*.29,.57,-.81)):
            tube(.013,.033,(0,-.007,0),sides=28,stuff=dark)
            bolt((0,.009,0),(0,1,0),.008)


def bracer(s,length):
    L = length
    ribs((0,.007,0),(0,.091,0),.116,5)
    ribs((0,L-.067,0),(0,L+.009,0),.106,6)
    register(shell((0,.067,0),(0,L-.054,0),[(0,.137,.141,-70,70),
          (.22,.171,.172,-93,93),(.68,.155,.154,-82,82),
          (1,.122,.121,-63,63)],front=(0,0,1),square=2.7,
          thick=.018,lip=.003,ridge=.009,across=40,along=22,stuff=pale),44,"cuff"+str(s))
    shell((0,.097,0),(0,L-.058,0),[(0,.155,.157,-57,57),
          (.32,.165,.163,-72,72),(1,.125,.127,-61,61)],square=2.7,
          thick=.023,stuff=deep)
    for sign in SIDES:
        pin((sign*.147,.115,0),(sign*.112,L-.066,0),.016,steel)
        pin((sign*.149,.105,0),(sign*.136,L*.56,0),.023,dark)
        pin((sign*.133,.115,.013),(sign*.172,.115,.013),.044,dark)
        hub((sign*.171,.115,.013),(sign,0,0),.041,ochre,3)
    # A pressure vent follows the same curve as the outer casting. Both
    # ends are screwed down to bosses in the shell rather than floating.
    y0,y1 = .067+(L-.121)*.26,.067+(L-.121)*.77
    def cover(start,stop,lift,span,mat):
        def shape(t):
            dist = start+(stop-start)*t
            r = .181-.021*dist+.001*sin(pi*t)
            return t,r+lift,r+lift,(-span+3*abs(t-.5)),(span-3*abs(t-.5))
        a = (0,y0+(y1-y0)*start,0)
        b = (0,y0+(y1-y0)*stop,0)
        shell(a,b,[shape(t) for t in (0,.33,.67,1)],front=(0,0,1),square=2.7,
              thick=.018,across=16,along=6,round=.002,stuff=mat)
    cover(0,1,.007,28,mid)
    cover(.072,.928,.011,21,joint)
    for i in range(4):
        cover(.128+i*.201,.262+i*.201,.019,17,ochre if not i else dark)
    for k in SIDES:
        bolt((k*.075,y0+.014,.181),(k*.34,.1,1),.007)
        bolt((k*.065,y1-.014,.163),(k*.34,.1,1),.007)
    for y,r in [(.089,.143),(L-.05,.114)]:
        tube(r,.031,(0,y,0),sides=52,hole=r-.031,stuff=mid)
    # Short flared cuff held on by a split clamp, clear of the palm bellows.
    shell((0,L-.107,0),(0,L-.045,0),[(0,.145,.151,-61,61),
          (.42,.145,.15,-74,74),(1,.126,.129,-68,68)],front=(0,0,1),
          square=2.7,thick=.021,lip=.004,round=.003,stuff=dark)
    shell((0,L-.1,0),(0,L-.055,0),[(0,.151,.157,-58,58),
          (.38,.15,.156,-69,69),(1,.137,.141,-65,65)],front=(0,0,1),
          square=2.7,thick=.013,lip=.002,stuff=ochre if s>0 else mid)
    for k in SIDES:
        bolt((k*.093,L-.078,.137),(k*.52,.22,.83),.008)
