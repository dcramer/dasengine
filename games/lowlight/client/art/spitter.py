"""The brood's artillery: four thick legs under a swollen sack of acid. Bones and spots are in spitter.model."""

from das_art import *
from das_insects import *

skeleton("../models/spitter.model")
wear_size(0.8)

SKIN = hide((0.125, 0.092, 0.050), under=(0.13, 0.055, 0.020), scale=0.017, wet=0.6, spots=(0.045, 0.035, 0.022))
SACK = hide((0.13, 0.15, 0.040), under=(0.11, 0.040, 0.018), scale=0.022, wet=1.0, veins=1.0, glow=(0.11, 0.20, 0.012))
PLATE = chitin((0.030, 0.032, 0.018), edge=(0.30, 0.24, 0.085))
LEG = chitin((0.052, 0.048, 0.026), edge=(0.32, 0.25, 0.10), seed=3)
CLAW = tusk((0.36, 0.29, 0.15), stain=(0.030, 0.020, 0.008))
GUM = hide((0.20, 0.24, 0.035), under=(0.09, 0.10, 0.01), scale=0.009, wet=1.0, veins=1.0, glow=(0.42, 0.62, 0.05))
EYE = light((0.70, 1.0, 0.22))
SOCKET = chitin((0.012, 0.014, 0.008), edge=(0.15, 0.13, 0.05), rough=0.18)


def both(part):
    mirror(part)
    return part


def legs(names):
    for name, hip, knee, foot, sole in (("front", (0.20, 0.58, -0.25), (0.48, 0.66, -0.36), (0.52, 0.26, -0.46), (0.51, 0.045, -0.50)),
                                        ("back", (0.20, 0.58, 0.30), (0.52, 0.70, 0.46), (0.58, 0.26, 0.62), (0.57, 0.045, 0.60))):
        if name not in names:
            continue
        hip, knee, foot, sole = (Vector(p) for p in (hip, knee, foot, sole))
        out = Vector((knee.x, 0, knee.z)).normalized()
        up = Vector((0, 1, 0))
        number = 1 if name == "front" else 2
        with bone(name + "1.r"):
            a, b = hip.lerp(knee, 0.18), hip.lerp(knee, 0.92)
            both(folds(hip.lerp(knee, -0.05), hip.lerp(knee, 0.34), 0.100, 0.066, many=5, stuff=SKIN))
            both(rough_up(segment(a, b, [(0, 0.058), (0.12, 0.066), (0.45, 0.094), (0.82, 0.062), (1, 0.058)], up + out * 0.3, keel=0.26, bow=0.04, stuff=LEG), 0.0030, 0.030, seed=number))
            for part in thorns(a.lerp(b, 0.05) + up * 0.075, b + up * 0.066, up, 6, 0.062, seed=number, stuff=CLAW):
                both(part)
            for part in bristles(a, b, [-up, out.cross(up), up.cross(out)], 14, 0.085, thick=0.0018, seed=number, stuff=SOCKET):
                both(part)
        with bone(name + "2.r"):
            both(folds(knee - (knee - hip).normalized() * 0.055, knee.lerp(foot, 0.12), 0.050, 0.044, many=4, stuff=SKIN))
            cap = carapace((0.150, 0.085, 0.200), at=knee + out * 0.012 + Vector((0, 0.010, 0)), turn=(20, math.degrees(math.atan2(-out.x, -out.z)) + 180, 0), ribs=5, lip=0.25, stuff=PLATE)
            both(cap)
            a, b = knee.lerp(foot, 0.06), knee.lerp(foot, 0.95)
            both(rough_up(segment(a, b, [(0, 0.044), (0.10, 0.050), (0.36, 0.080), (0.78, 0.050), (1, 0.044)], out + up * 0.3, keel=0.30, bow=0.03, stuff=LEG), 0.0026, 0.026, seed=number + 5))
            both(horn([knee + Vector((0, 0.03, 0)), knee + out * 0.045 + Vector((0, 0.10, 0)), knee + out * 0.110 + Vector((0, 0.150, 0))], 0.034, rings=0.6, stuff=CLAW))
            for part in thorns(a + out * 0.064, b + out * 0.054, out, 7, 0.052, seed=number + 5, lean=1.0, first=0.2, stuff=CLAW):
                both(part)
            for part in bristles(a, b, [-out, out.cross(up), up.cross(out)], 18, 0.080, thick=0.0018, seed=number + 9, stuff=SOCKET):
                both(part)
        with bone(name + "3.r"):
            both(folds(foot - (foot - knee).normalized() * 0.035, foot.lerp(sole, 0.25), 0.040, 0.040, many=3, stuff=SKIN))
            both(segment(foot.lerp(sole, 0.06), foot.lerp(sole, 0.80), [(0, 0.038), (0.35, 0.056), (1, 0.052)], out, keel=0.3, collar=0.35, along=26, stuff=LEG))
            pad = ball((0.150, 0.080, 0.150), at=sole, stuff=LEG)
            both(rough_up(pad, 0.004, 0.030, seed=7))
            for turn in (-62, 0, 62, 180):
                way = Vector((math.sin(math.radians(turn)), 0, -math.cos(math.radians(turn))))
                long = 0.60 if turn == 180 else 1.0
                at = sole + way * 0.050
                both(horn([at + Vector((0, 0.012, 0)), at + way * 0.060 * long + Vector((0, 0.010, 0)), at + way * 0.115 * long + Vector((0, -0.040, 0))], 0.030 * long, rings=0.4, stuff=CLAW))


with asset("spitter", triangles=24000):
    with bone("soft"):
        rough_up(sculpt("../models/spitter.model", ["skin"], SKIN, voxel=0.0085, soft=0.020), 0.010, 0.085, seed=2)

    with skin("sack"), bone("sack"):
        # Bladders, large and small, that press against each other.
        blobs = [ball((0.42, 0.40, 0.56), at=(0, 0.795, 0.170))]
        for x, y, z, size in ((0.150, 0.800, 0.010, 0.25), (0.165, 0.830, 0.215, 0.24), (0.120, 0.790, 0.400, 0.21), (0.085, 0.965, 0.075, 0.20),
                              (0.075, 0.985, 0.255, 0.19), (0.060, 0.900, 0.440, 0.17), (0.215, 0.755, 0.115, 0.15), (0.205, 0.745, 0.310, 0.13)):
            for side in (1, -1):
                blobs.append(ball(size * (1 + 0.10 * side * math.sin(x * 90)), at=(x * side, y - 0.055, z + side * 0.012)))
        rough_up(merge(blobs, soft=0.010, voxel=0.007, stuff=SACK), 0.006, 0.050, seed=8)
        # Vents that let the pressure out.
        for x, y, z, turn in ((0.090, 1.055, 0.150, -14), (0.080, 1.030, 0.330, -16)):
            both(lathe([(0.036, -0.02), (0.030, 0.012), (0.024, 0.030), (0.027, 0.038), (0.018, 0.040), (0.012, 0.020), (0.0, 0.010)], at=(x, y - 0.065, z), turn=(0, 0, turn), sides=20, stuff=LEG))

    with skin("hard"):
        with bone("body"):
            # Plates down both sides, which hold the sack.
            for i in range(5):
                part = i / 4
                plate = carapace((0.230, 0.085, 0.240), at=(0.215 + 0.045 * math.sin(part * 3.1), 0.640 - part * 0.020, -0.250 + part * 0.640),
                                 turn=(-3, 0, -58), ribs=4, lip=0.20, stuff=PLATE)
                both(rough_up(plate, 0.003, 0.035, seed=i))
                if i < 4:
                    x, y, z = 0.300 + 0.045 * math.sin(part * 3.1), 0.700, -0.200 + part * 0.640
                    both(horn([(x - 0.02, y - 0.02, z), (x + 0.035, y + 0.055, z + 0.03), (x + 0.050, y + 0.125, z + 0.085)], 0.024, rings=0.7, stuff=CLAW))
            for i in range(3):
                rough_up(carapace((0.330 - i * 0.05, 0.110, 0.200), at=(0, 0.640 + i * 0.030, -0.420 + i * 0.105), turn=(18, 0, 0), ribs=5, lip=0.12, stuff=PLATE), 0.003, 0.035, seed=20 + i)
            for i in range(5):
                ball((0.190 - i * 0.030, 0.150 - i * 0.022, 0.110), at=(0, 0.555 - i * 0.026, 0.480 + i * 0.070), turn=(20, 0, 0), stuff=PLATE)
            horn([(0, 0.440, 0.770), (0, 0.405, 0.850), (0, 0.415, 0.930)], 0.030, rings=0.6, stuff=CLAW)

        with bone("head"):
            rough_up(carapace((0.310, 0.150, 0.400), at=(0, 0.630, -0.555), turn=(10, 0, 0), ribs=5, keel=0.12, lip=0.14, teeth=0.09, stuff=PLATE), 0.003, 0.035, seed=31)
            for x, y, z, size in ((0.108, 0.712, -0.640, 0.048), (0.132, 0.692, -0.570, 0.036), (0.072, 0.722, -0.690, 0.028)):
                both(ring(size * 0.52, size * 0.17, at=(x, y, z), turn=(-50, 0, -40), stuff=SOCKET))
                both(ball(size * 0.92, at=(x - size * 0.10, y - size * 0.10, z + size * 0.08), sides=24, stuff=EYE))
            both(horn([(0.120, 0.720, -0.490), (0.180, 0.780, -0.410), (0.215, 0.800, -0.300)], 0.032, rings=0.8, stuff=CLAW))
            both(limb((0.115, 0.625, -0.480), (0.100, 0.590, -0.680), 0.050, 0.026, stuff=LEG))

    with skin("mouth"):
        with bone("head"):
            # A funnel with a ring of teeth.
            lathe([(0.030, 0.0), (0.050, 0.060), (0.078, 0.170), (0.088, 0.190), (0.082, 0.196), (0.064, 0.165), (0.034, 0.070), (0.0, 0.050)],
                  at=(0, 0.605, -0.610), turn=(-96, 0, 0), sides=40, stuff=GUM)
            for i in range(14):
                a = math.tau * (i + 0.5) / 14
                x, y = math.cos(a), math.sin(a)
                if y < -0.35:
                    continue
                at = Vector((x * 0.082, 0.612 + y * 0.080, -0.790))
                horn([at, at + Vector((x * 0.004, y * 0.004, -0.028)), at + Vector((-x * 0.022, -y * 0.022, -0.055))], 0.0105, sides=12, stuff=CLAW)
        with bone("jaw"):
            both(limb((0.050, 0.520, -0.500), (0.022, 0.485, -0.735), 0.045, 0.022, stuff=LEG))
            limb((0, 0.520, -0.500), (0, 0.500, -0.730), 0.050, 0.026, stuff=GUM)
            for i in range(4):
                x, z = 0.018 + i * 0.014, -0.750 + i * 0.045
                both(horn([(x, 0.500, z), (x, 0.535, z - 0.010), (x * 0.8, 0.570, z - 0.004)], 0.0110, sides=12, stuff=CLAW))

    with skin("legs"):
        legs(("front", "back"))


# The two front legs again, finer, for the one who is it.
with asset("spitter-own", triangles=9000):
    with bone("front1.r"):
        # It comes from behind and below the eye, so that nobody looks at the end of it.
        a, b, up = Vector((0.20, 0.36, 0.04)), Vector((0.33, 0.62, -0.30)), Vector((0, 1, 0))
        both(rough_up(limb(a, b, 0.096, 0.078, stuff=SKIN), 0.006, 0.050, seed=2))
        for i, part in enumerate((0.45, 0.66, 0.86)):
            both(carapace((0.180 - i * 0.014, 0.075, 0.150), at=a.lerp(b, part) + up * 0.040, turn=(34, 160, 0), ribs=5, lip=0.2, stuff=PLATE))
    with bone("front3.r"):
        both(rough_up(limb((0.52, 0.27, -0.457), (0.51, 0.07, -0.498), 0.050, 0.045, stuff=SKIN), 0.004, 0.040, seed=3))
    legs(("front",))
