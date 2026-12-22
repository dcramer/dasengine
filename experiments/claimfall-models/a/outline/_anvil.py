"""The quarry crawler. One set of parts, two end stops."""
from _crawler import *


def pod(s,end,planted):
    # Two-axis joint, beyond the end of the jacking foot.
    hinge = V((s*1.031,.743,end*.923))
    solid((s*.873,.853,end*.923),(.55,.458,.518),dark,.082)
    pin(hinge-V((0,.341,0)),hinge+V((0,.352,0)),.202,mid)
    angle = radians(33*s*end if planted else 0)
    # The pivot slides along its socket before the pod turns to leave
    # room for the boot and the stabiliser rams at full spread.
    shift = V((s*.086,0,end*.362)) if planted else V((0,0,0))
    solid(hinge+shift,(.472,.456,.626),dark,.071)
    with move(Matrix.Translation(hinge+shift) @ Matrix.Rotation(angle,4,"Y") @ Matrix.Translation(-hinge)):
        tracks(s,end)
        plate([(-.826,.673),(-.565,.331),(.565,.331),(.826,.673),
               (.609,1.092),(-.609,1.092)],.145,(s*1.717,0,end*Z),along="X",
              round=.061,steps=4,stuff=dark)
        pin((s*1.308,.679,end*Z),(s*1.785,.679,end*Z),.258,dark)
        solid((s*.851,1.006,end*2.212),(.154,.625,2.32),dark,.06)
        with move(Matrix.Translation((s*1.229,0,end*Z)) @ Matrix.Rotation(pi if end<0 else 0,4,"Y")):
            plate([(-1.515,1.227),(1.638,1.227),(1.638,1.372),(.677,1.815),
                   (-1.135,1.815),(-1.515,1.558)],1.109,along="X",
                  round=.087,steps=4,stuff=mid)
            plate([(-.98,1.64),(.72,1.62),(1.17,1.591),(.549,1.901),
                   (-.85,1.901)],.804,along="X",round=.052,steps=3,stuff=pale)


def chassis():
    plate([(-3.636,.91),(-3.13,.495),(2.89,.495),(3.562,.81),(3.562,1.465),
           (2.934,1.711),(-2.619,1.711),(-3.636,1.209)],1.84,
          along="X",round=.104,steps=4,stuff=dark)
    # The nose and counterweight appear between the splayed trucks.
    plate([(-3.896,1.061),(-3.251,.637),(-2.88,.81),(-2.49,1.753),
           (-2.907,1.753),(-3.896,1.363)],1.175,along="X",round=.084,steps=4,stuff=mid)
    for s in SIDES:
        plate([(2.173,1.66),(2.561,.689),(3.561,.753),(3.791,1.374),
               (3.285,1.776),(2.37,1.776)],.69,(s*.445,0,0),
              along="X",round=.083,steps=4,stuff=mid)
    tube(1.256,.306,(0,1.767,.298),sides=56,round=.048,stuff=joint)
    # The two cheeks flank a clear central tunnel.
    for s in SIDES:
        with move(Matrix.Translation((s*1.042,0,0))):
            plate([(-1.813,2.207),(-1.061,1.898),(1.772,1.898),(2.261,2.31),
                   (2.261,2.641),(1.481,2.951),(-.995,2.951),(-1.813,2.617)],
                  1.012,along="X",round=.111,steps=5,stuff=mid)
            plate([(-1.192,2.375),(-.796,2.085),(.783,2.085),(1.594,2.47),
                   (1.27,2.778),(-.59,2.778)],.327,(s*.481,0,0),along="X",
                  round=.086,steps=4,stuff=pale)
    solid((0,2.406,1.548),(1.52,.96,1.364),dark,.156)
    solid((0,2.872,1.443),(2.05,.256,1.128),mid,.095)
    solid((0,1.94,-.144),(1.54,.182,2.955),dark,.071)


def barrel(start,end,r,bore,mat):
    tube(r,end-start,(0,0,-(end+start)/2),along="Z",hole=bore,sides=48,round=.023,stuff=mat)


def battery(planted):
    # A cross shaft at the turret nose. The long tube slides forward through
    # its bearing before elevation, leaving its breech clear of the deck.
    pivot = Matrix.Translation((0,2.49,-1.716))
    with move(pivot):
        pin((-1.366,0,0),(1.366,0,0),.279,joint)
        for s in SIDES:
            pin((s*1.232,0,0),(s*1.461,0,0),.352,dark)
    with move(pivot @ Matrix.Rotation(radians(51 if planted else 0),4,"X")):
        # Split blasting tube. The half-shells slide as a cassette
        # between the cheeks and open up a central channel at full lift.
        solid((0,0,-.073),(1.249,1.02,.634),mid,.123)
        for s in SIDES:
            spread = .431 if planted else .258
            for j,(w,h,mat) in enumerate([(.466,.809,dark),(.404,.695,mid),(.365,.571,pale)]):
                start = (-.19+1.96*j) if planted else (-1.979+.039*j)
                with move(Matrix.Translation((s*spread,0,-start))):
                    plate([(0,-.34*h),(-.115,-.5*h),(-2.26,-.5*h),
                           (-2.26,.145*h),(-2.015,.5*h),(0,.5*h)],w,
                          along="X",round=.042,steps=3,stuff=mat)
            z = -1.99 if planted else -.297
            solid((s*spread,0,z),(.506,.863,.401),mid,.062)
        solid((0,-.28,-1.627 if planted else -.17),(1.11,.325,.694),dark,.053)
        # Paired side guns fold up onto the cradle and slide back in their sleeves.
        for s in SIDES:
            with move(Matrix.Translation((s*.977,0,0))):
                barrel(-.204,.678,.339,.259,dark)
                solid((0,0,-.36),(.682,.729,.973),mid,.094)
                travel = -.313 if planted else 0
                barrel(.108+travel,1.996+travel,.265,.145,mid)
                solid((0,0,-1.713-travel),(.669,.668,.711),pale,.081)
                barrel(1.835+travel,2.189+travel,.259,.145,joint)


def anvil(planted):
    drop = .313 if planted else 0
    for s in SIDES:
        for end in SIDES:
            pod(s,end,planted)
        braces(s,planted,drop)
    with move(Matrix.Translation((0,-drop,0))):
        chassis()
        battery(planted)
