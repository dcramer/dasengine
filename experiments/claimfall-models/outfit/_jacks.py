"""Sliding kingposts, swing cranks, booms and load plates."""
from _quarry import *


def cylinder(r,length,mat,last=False):
    """A bored rod guide with scraper lip and pressed collar."""
    if last:
        pin((0,0,0),(0,length+(.033 if length==LOWER else .021 if length==UPPER else 0),0),r,steel,44)
        return
    if length==UPPER and r>.1 or length==LOWER and r>.065:
        pin((0,-.092,0),(0,0,0),r*.82,cast)
        tube(r*1.041,.044,(0,-.018,0),hole=r*.73,sides=48,stuff=mid)
    bore=r*.818
    tube(r,length,(0,length*.5,0),hole=bore,sides=44,round=.004,stuff=mat)
    for y in (.056,length-.056):
        tube(r*1.085,.036,(0,y,0),hole=r*.99,sides=40,round=.005,stuff=mid)
    tube(r*.997,.019,(0,length-.008,0),hole=bore,sides=44,round=.002,stuff=joint)
    if r>.105:
        for y in (.073,length-.082):
            tube(r*1.04,.032,(0,y,0),hole=r*.98,sides=48,round=.004,stuff=ochre)
        pin((0,.091,r),(0,length-.078,r),r*.094,copper,20)
        for y in (.086,length-.067):
            pin((0,y,r*.85),(0,y,r*1.15),r*.148,mid,24)


def slide():
    # The vertical post slides in the sprung hull saddle as the hull lowers.
    pin((0,-.411,0),(0,.301,0),.076,steel,52)
    tube(.123,.076,(0,.261,0),sides=48,stuff=cast)
    tube(.118,.038,(0,-.411,0),sides=48,stuff=ochre)
    with move(T((-.218,-.302,0))):
        crown((0,0,0),[(-.19,.417,.104,.034),(-.11,.552,.123,.032),
                         (.071,.556,.136,.038)],mid,r=.027)
    hub((0,.31,0),(0,1,0),.112,mid)


def crank():
    tube(.124,.36,hole=.079,sides=60,round=.012,stuff=cast)
    for y in (-.177,.177):
        ring(.112,.012,(0,y,0),sides=56,stuff=dark)
    crown((0,0,0),[(.078,.154,.256,.047),(.281,.159,.274,.048,0,.018),
                   (.738,.163,.237,.031,0,.022),(.966,.161,.21,.022,.025,.011)],deep)
    # Pinned end fits the inboard structure at the centre of the truck.
    pin((.024,0,.889),(.175,-.128,1.18),.084,cast)
    tube(.098,.223,(-.018,.084,.85),sides=44,round=.009,stuff=mid)
    bolt((-.018,.2,.85),(0,1,0),.04)
    hose([(-.008,.173,.107),(.004,.176,.212),(-.022,.163,.392),
          (-.033,.149,.627),(-.032,.094,.724)],.023,18,stuff=joint)


def knee():
    tube(.149,.66,along="Z",sides=48,round=.009,stuff=dark)
    for s in SIDES:
        plate([(-.112,.01),(-.139,-.31),(-.092,-.839),(-.073,-1.007),
               (.069,-1.007),(.154,-.284),(.133,.017)],.092,(0,0,s*.151),
              round=.023,steps=4,stuff=boom,along="Z")
        plate([(-.073,-.144),(-.087,-.28),(-.029,-.81),(.034,-.81),
               (.098,-.265),(.081,-.144)],.022,(0,0,s*.198),
              round=.01,steps=3,stuff=deep)
        hub((0,0,s*.333),(0,0,s),.144,mid,5)
    for y in (-.286,-.741,-.994):
        pin((0,y,-.167),(0,y,.167),.068,mid)
    # Protected lines leading from the cap to the ankle swivel.
    for s in SIDES:
        hose([(.087,-.017,s*.17),(.164,-.091,s*.17),(.169,-.303,s*.171),
              (.107,-.613,s*.172),(.069,-.868,s*.172)],.018,20,stuff=joint)
        for y,x in [(-.303,.163),(-.611,.105)]:
            pin((x-.034,y,s*.172),(x+.017,y,s*.172),.031,steel)
        plate(octagon(.141,.179,.025),.019,(0,-.337,s*.211),
              along="Z",stuff=stripe,round=.009)
        for y in (-.578,-.683):
            bolt((0,y,s*.212),(0,0,s),.017)
    seam([(-.093,-.386,.191),(-.056,-.738,.191)],.008,(0,0,1))
    ribs((0,-.284,0),(0,-.726,0),.079,9,joint)


def sole():
    pin((0,0,-.384),(0,0,.384),.096,mid,56)
    crown((0,0,0),[(-.211,.632,.796,.081),(-.182,.665,.829,.071),
                     (-.159,.608,.779,.106),(-.134,.31,.654,.072)],cast,'Y')
    for j in SIDES:
        for i in SIDES:
            x,z=j*.227,i*.281
            plate(octagon(.183,.224,.043),.044,(x,-.198,z),along="Y",stuff=dark,round=.01)
            bolt((j*.205,-.148,i*.244),(j*.31,1,i*.27),.026)
        hub((0,0,j*.379),(0,0,j),.108,dark)
        plate([(-.119,-.163),(-.103,.022),(-.061,.084),(.061,.084),(.126,-.157)],
              .043,(0,0,j*.368),round=.018,stuff=boom)
    for x in (-.087,0,.087):
        pin((x,-.2,-.287),(x,-.2,.287),.02,steel,24)


def braces():
    for s,e,k in PODS:
        place('slide.'+k,'crosshead',slide,flip=(s,1,e))
        place('arm.'+k,'swing',crank,flip=(s,1,e))
        for j,r in enumerate((.063,.043)):
            place('push.'+k+str(j),'push'+str(j),cylinder,r,RAM,boom,j==1)
    for s,k in [(-1,'l'),(1,'r')]:
        place('kneel.'+k,'knuckle',knee,flip=(s,1,1))
        place('sole.'+k,'ground',sole)
        for j,r in enumerate((.107,.072,.049,.034)):
            place('boom.'+k+str(j),'reach'+str(j),cylinder,r,UPPER,dark,j==3)
        for j,r in enumerate((.072,.049,.033,.023,.016)):
            place('jack.'+k+str(j),'fork'+str(j),fork,r,j)


def fork(r,j):
    # A shared telescopic axis, two identical struts fore and aft.
    # The endpoints remain parallel to the local XY plane.
    for e in SIDES:
        with move(T((0,0,e*.302))):
            cylinder(r,LOWER,boom if not j else mid,j==4)
