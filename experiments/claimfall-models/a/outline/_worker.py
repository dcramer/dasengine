"""Roughneck. A deep breast yoke carries the winch housings over free upper arms."""
from _grey import *
from das_armour import shell

GRIP = V((.155,1.134,-.335))
CARRY = Matrix.Translation(GRIP) @ Matrix.Rotation(radians(68),4,"Y")


def rifle():
    # Origin on the firing grip. Second hand on the forward vertical grip.
    solid((0,.154,.111),(.131,.119,.229),dark,.034)
    solid((0,.154,.205),(.155,.15,.064),joint,.022)
    plate([(-.632,.076),(-.6,.043),(-.34,.043),(-.286,.013),(-.071,.013),
           (.091,.063),(.091,.187),(.013,.222),(-.55,.222),(-.632,.182)],
          .186,along="X",round=.023,steps=4,stuff=mid)
    solid((0,.138,-.627),(.191,.188,.508),pale,.036)
    solid((0,.127,-.899),(.158,.155,.147),dark,.02)
    solid((0,.127,-.993),(.178,.178,.116),mid,.026)
    solid((0,.127,-1.051),(.143,.143,.02),joint,.01)
    for z in (0,-.324):
        solid((0,-.01,z),(.074,.206,.079),joint,.027)
    solid((0,-.05,-.157),(.118,.22,.113),dark,.025,turn=(-9,0,0))


def trunk():
    with bone("chest"):
        loft([(1.178,.18,.164),(1.29,.258,.196),(1.461,.298,.21),
              (1.572,.259,.188),(1.616,.187,.159)],dark,2.8)
        shell((0,1.196,.006),(0,1.609,.009),[
            (0,.20,.203,-34,34),(.21,.264,.232,-57,57),
            (.59,.303,.282,-63,63),(.84,.31,.272,-58,58),
            (1,.259,.236,-42,42)],square=2.66,ridge=.018,thick=.062,
            lip=0,round=.009,stuff=mid)
        # Split backpack with a recessed space directly behind the helmet.
        solid((0,1.432,.249),(.451,.591,.241),dark,.063)
        for s in SIDES:
            solid((.207*s,1.505,.286),(.186,.711,.262),mid,.065,taper=(.86,.94))
            # Domes are fixed to the chassis so they don't roll into the visor.
            with move(Matrix.Translation((s*.399,1.614,.002)) @ Matrix.Rotation(radians(-s*24),4,"Z")):
                with move(Matrix.Diagonal((1.15,1.088,1.139,1))):
                    loft([(-.151,.183,.205),(-.1,.211,.236),(.005,.22,.246),
                      (.079,.214,.239),(.153,.19,.204),(.209,.148,.163),
                      (.243,.101,.116),(.261,.048,.061),(.264,.019,.024)],pale,2.16)
                    loft([(-.184,.157,.178),(-.147,.198,.22),(-.105,.204,.223)],dark)
            with move(Matrix.Translation((s*.228,1.492,-.163)) @ Matrix.Rotation(radians(-s*22),4,"Z")):
                loft([(-.115,.061,.063),(.018,.107,.116),(.139,.089,.111),(.211,.045,.055)],dark)
            pin((s*.127,1.6,.262),(s*.155,1.884,.233),.101,dark)
        ring(.201,.048,(0,1.599,-.085),flat=.88,sides=56,stuff=joint)
        loft([(1.334,.098,.041,-.249),(1.518,.196,.066,-.272),
              (1.6,.181,.059,-.269)],mid,3.4)
    with bone("head"):
        ball((.361,.372,.409),(0,1.689,-.101),sides=56,stuff=mid)
        # The two radii separate the lens and the seal even at the temples.
        ball((.342,.305,.314),(0,1.706,-.182),sides=48,stuff=joint)
        ball((.32,.26,.293),(0,1.706,-.215),sides=48,stuff=bright)
    with bone("spine"):
        loft([(1.01,.182,.152),(1.097,.193,.15),(1.197,.187,.167),(1.27,.205,.181)],joint)
        shell((0,1.073,.01),(0,1.255,0),[(0,.206,.189,-65,65),
              (.66,.213,.2,-73,73),(1,.21,.186,-55,55)],thick=.039,square=2.5,lip=0,stuff=mid)
    loft([(.813,.119,.143),(.958,.234,.178),(1.045,.239,.181),(1.109,.204,.17)],dark,3.2)


def lower(s,side):
    with bone("leg"+side):
        with move(Matrix.Translation((s*.239,0,0)) @ Matrix.Rotation(radians(s*6.4),4,"Z")):
            loft([(.53,.082,.089),(.62,.093,.117),(.789,.112,.135),
                  (.909,.122,.14),(.968,.095,.118)],mid,2.55)
            ball((.219,.235,.24),(0,.565,0),stuff=joint)
    with bone("shin"+side),move(Matrix.Translation((s*.239,0,0)) @ Matrix.Rotation(radians(s*6.4),4,"Z")):
        loft([(.126,.107,.129,.02),(.218,.118,.133,.024),(.385,.149,.169,.021),
              (.481,.133,.15),(.531,.102,.112)],dark,2.9)
        shell((0,.146,.01),(0,.489,0),[(0,.122,.154,-73,73),
              (.47,.157,.187,-84,84),(.83,.161,.189,-76,76),
              (1,.136,.17,-47,47)],ridge=.014,lip=0,square=2.65,thick=.04,stuff=pale)
        loft([(.394,.061,.067,-.154),(.533,.131,.096,-.127),
              (.623,.119,.072,-.089),(.655,.066,.052,-.08)],mid,3.4)
    with bone("foot"+side),move(Matrix.Translation((s*.227,0,0)) @ Matrix.Rotation(radians(-s*11),4,"Y")):
        loft([(0,.121,.207,-.053),(.041,.135,.224,-.056),(.089,.138,.222,-.054)],joint,3.75)
        loft([(.068,.136,.217,-.054),(.143,.127,.205,-.05),
              (.204,.12,.163,-.016),(.232,.093,.107,.02)],mid,3.8)


def arms(s,side):
    """Compute an exact two-link reach. Gloves are modelled around the grips
    and inverse rotated to bind space. The proof uses these angles in das shot."""
    a = V((s*.215,1.475,.02))
    e = V((s*.4212,1.276,.03))
    w = V((s*.596,1.083,0))
    wrist = V((.254,1.057,-.286) if s>0 else (-.184,1.149,-.393))
    u = (wrist-a).normalized()
    pole = V((s,-.86,.17))
    direction = (pole-u*pole.dot(u)).normalized()
    r,t,d = (e-a).length,(w-e).length,(wrist-a).length
    along = (r*r+d*d-t*t)/(2*d)
    elbow = a+u*along+direction*sqrt(r*r-along*along)
    upper = (e-a).rotation_difference(elbow-a)
    fore = (upper@(w-e)).rotation_difference(wrist-elbow)
    turn = (fore@upper).to_matrix().to_4x4()
    for key,q in [("arm",upper),("fore",fore)]:
        text = ",".join(f"{degrees(v):.5f}" for v in q.to_euler("XYZ"))
        print("ART pose",key+side+":"+text)
    with bone("arm"+side):
        limb(a,e,.112,.094,stuff=joint)
        pin(a.lerp(e,.31),a.lerp(e,.83),.118,mid)
    with bone("fore"+side):
        ball(.203,e,stuff=joint)
        with move(Matrix.Translation(e) @ art._facing(w-e)):
            loft([(.031,.092,.089),(.065,.121,.125),(.119,.129,.14),
                  (.209,.106,.109),(.257,.089,.099)],pale,2.75)
        pin(w.lerp(e,.083),w.lerp(e,-.092),.092,dark)
    with bone("hand"+side),move(Matrix.Translation(w) @ turn.inverted() @ Matrix.Translation(-wrist)):
        center = CARRY @ V((0,0,0 if s>0 else -.324))
        limb(wrist,center,.071,.067,stuff=joint)
        with move(Matrix.Translation(center) @ CARRY.to_3x3().to_4x4()):
            solid((0,-.009,0),(.151,.15,.165),dark,.049)
            solid((s*.057,-.002,0),(.062,.133,.149),mid,.024)


def worker():
    trunk()
    for s in SIDES:
        side = ".r" if s>0 else ".l"
        lower(s,side)
        arms(s,side)
