"""The smallest of the brood: low, quick, six legs and a mouth full of blades. Bones and spots are in skitter.model."""

from das_art import *

skeleton("../models/skitter.model")
wear_size(0.6)

SKIN = hide((0.17, 0.060, 0.052), under=(0.20, 0.018, 0.016), scale=0.012, wet=0.85, spots=(0.060, 0.022, 0.024))
PLATE = chitin((0.036, 0.013, 0.015), edge=(0.34, 0.12, 0.040))
LEG = chitin((0.060, 0.021, 0.018), edge=(0.38, 0.16, 0.055), seed=3)
CLAW = tusk((0.36, 0.25, 0.13), stain=(0.030, 0.012, 0.008))
TOOTH = tusk((0.60, 0.49, 0.31), stain=(0.16, 0.014, 0.012), rough=0.15)
GUM = hide((0.22, 0.022, 0.026), under=(0.12, 0.004, 0.006), scale=0.007, wet=1.0, veins=1.0)
EYE = light((1.0, 0.50, 0.10))
SOCKET = chitin((0.02, 0.012, 0.012), edge=(0.2, 0.08, 0.05), rough=0.18)


def both(part):
    mirror(part)
    return part


def legs(names):
    for name, hip, knee, foot, tip in (("front", (0.12, 0.42, -0.18), (0.36, 0.58, -0.33), (0.44, 0.28, -0.50), (0.42, 0.0, -0.56)),
                                       ("mid", (0.13, 0.42, 0.02), (0.46, 0.60, 0.02), (0.62, 0.28, 0.03), (0.66, 0.0, 0.03)),
                                       ("back", (0.12, 0.43, 0.20), (0.38, 0.60, 0.40), (0.50, 0.28, 0.60), (0.54, 0.0, 0.68))):
        if name not in names:
            continue
        hip, knee, foot, tip = (Vector(p) for p in (hip, knee, foot, tip))
        out = Vector((knee.x, 0, knee.z)).normalized()
        with bone(name + "1.r"):
            # The thigh swells, and has a row of thorns.
            a, b = hip.lerp(knee, 0.22), hip.lerp(knee, 0.97)
            thigh = merge([limb(a, a.lerp(b, 0.55), 0.036, 0.047), limb(a.lerp(b, 0.45), b, 0.045, 0.027)], soft=0.008, voxel=0.004, stuff=LEG)
            both(rough_up(thigh, 0.0025, 0.022, seed=4))
            for i in range(4):
                at = a.lerp(b, 0.25 + i * 0.2) + Vector((0, 0.036, 0))
                both(horn([at, at + out * 0.012 + Vector((0, 0.018, 0)), at + out * 0.034 + Vector((0, 0.030, 0))], 0.009, sides=12, stuff=CLAW))
        with bone(name + "2.r"):
            both(ball(0.064, at=knee, stuff=LEG))
            both(ring(0.029, 0.007, at=knee.lerp(foot, 0.10), turn=(0, 0, 25), stuff=PLATE))
            shin = merge([limb(knee, knee.lerp(foot, 0.4), 0.027, 0.036), limb(knee.lerp(foot, 0.3), foot, 0.035, 0.021)], soft=0.006, voxel=0.0035, stuff=LEG)
            both(rough_up(shin, 0.002, 0.018, seed=6))
            both(horn([knee + Vector((0, 0.012, 0)), knee + out * 0.030 + Vector((0, 0.055, 0)), knee + out * 0.075 + Vector((0, 0.080, 0))], 0.020, rings=0.5, stuff=CLAW))
            for i in range(3):
                at = knee.lerp(foot, 0.35 + i * 0.2) + out * 0.028
                both(horn([at, at + out * 0.022 + Vector((0, -0.004, 0)), at + out * 0.036 + Vector((0, -0.022, 0))], 0.008, sides=12, stuff=CLAW))
        with bone(name + "3.r"):
            both(ball(0.050, at=foot, stuff=LEG))
            middle = foot.lerp(tip, 0.45) + out * 0.022
            both(horn([foot + Vector((0, 0.01, 0)), middle, tip], 0.024, rings=0.35, flat=0.55, stuff=CLAW))


with asset("skitter", triangles=22000):
    with bone("soft"):
        flesh = sculpt("../models/skitter.model", ["skin"], SKIN, voxel=0.0055, soft=0.012)
        rough_up(flesh, 0.005, 0.060, seed=2)

    with skin("hard"):
        # Plates over the back, each one under the one before.
        rows = [("body", 0.470, -0.135, 0.265, 0.125, 0.250, -4), ("body", 0.485, 0.005, 0.300, 0.125, 0.250, 0),
                ("rear", 0.495, 0.140, 0.310, 0.125, 0.240, 4), ("rear", 0.500, 0.270, 0.275, 0.120, 0.225, 8),
                ("rear", 0.505, 0.390, 0.215, 0.100, 0.200, 14), ("rear", 0.520, 0.495, 0.140, 0.080, 0.165, 24)]
        for i, (hangs, y, z, wide, high, long, lean) in enumerate(rows):
            with bone(hangs):
                rough_up(carapace((wide, high, long), at=(0, y, z), turn=(-lean, 0, 0), ribs=7, lip=0.16, stuff=PLATE), 0.0022, 0.030, seed=i)
                for x, tall in ((0.0, 0.085), (0.055, 0.050)):
                    if i > 4 and x:
                        continue
                    spine = horn([(x, y + high * (0.98 - x * 2.2), z + long * 0.12), (x * 1.08, y + high + tall * 0.55 - x * 0.3, z + long * 0.28),
                                  (x * 1.15, y + high + tall * 0.95 - x * 0.35, z + long * 0.62)], 0.013 - x * 0.06, rings=0.6, stuff=CLAW)
                    if x:
                        mirror(spine)
        # A tail that ends in a sting.
        with bone("rear"):
            for i in range(5):
                part = i / 5
                ball((0.085 - part * 0.045, 0.078 - part * 0.042, 0.062), at=(0, 0.535 + part * 0.105 + part * part * 0.03, 0.555 + part * 0.115), turn=(-35 - i * 8, 0, 0), stuff=PLATE)
            horn([(0, 0.650, 0.655), (0, 0.700, 0.690), (0, 0.765, 0.680), (0, 0.800, 0.635)], 0.017, rings=0.3, stuff=CLAW)

        with bone("head"):
            brow = carapace((0.215, 0.105, 0.300), at=(0, 0.430, -0.355), turn=(9, 0, 0), lip=0.10, keel=0.10, ribs=5, teeth=0.08, stuff=PLATE)
            for x, y, z, size in ((0.066, 0.492, -0.435, 0.040), (0.088, 0.470, -0.392, 0.030), (0.042, 0.500, -0.466, 0.024)):
                both(ring(size * 0.50, size * 0.16, at=(x, y, z), turn=(-60, 0, -x * 700), stuff=SOCKET))
                both(ball(size * 0.92, at=(x, y - size * 0.12, z + size * 0.10), sides=24, stuff=EYE))
            rough_up(brow, 0.002, 0.026, seed=9)
            both(horn([(0.060, 0.500, -0.300), (0.090, 0.555, -0.215), (0.120, 0.580, -0.120)], 0.026, rings=0.8, stuff=CLAW))
            both(horn([(0.090, 0.470, -0.290), (0.135, 0.490, -0.225), (0.160, 0.490, -0.150)], 0.017, rings=0.8, stuff=CLAW))
            # The two large hooks beside the mouth.
            both(horn([(0.075, 0.425, -0.385), (0.150, 0.405, -0.450), (0.190, 0.365, -0.540), (0.150, 0.335, -0.625), (0.080, 0.328, -0.665)], 0.026, rings=0.4, flat=0.7, stuff=CLAW))
            both(ball((0.060, 0.055, 0.070), at=(0.078, 0.425, -0.380), stuff=LEG))
            both(limb((0.055, 0.425, -0.300), (0.060, 0.405, -0.440), 0.034, 0.020, stuff=LEG))

    with skin("mouth"):
        with bone("head"):
            ball((0.150, 0.060, 0.250), at=(0, 0.418, -0.390), stuff=GUM)
            for i in range(7):
                a = 0.10 + i * 0.235
                x, z = 0.062 * math.sin(a), -0.385 - 0.118 * math.cos(a)
                long = 0.062 - abs(i - 1.3) * 0.006
                both(horn([(x, 0.412, z), (x * 0.98, 0.412 - long * 0.5, z - 0.008), (x * 0.86, 0.412 - long, z - 0.003)], 0.0085 - i * 0.0005, sides=12, stuff=TOOTH))
        with bone("jaw"):
            limb((0, 0.372, -0.300), (0, 0.352, -0.462), 0.043, 0.024, stuff=GUM)
            for x in (0.030,):
                both(limb((x, 0.362, -0.300), (x * 0.65, 0.336, -0.475), 0.026, 0.013, stuff=LEG))
            for i in range(6):
                part = i / 5
                x, z = 0.013 + part * 0.027, -0.478 + part * 0.115
                both(horn([(x, 0.356 + part * 0.008, z), (x * 0.95, 0.385, z - 0.006), (x * 0.82, 0.410 - part * 0.012, z)], 0.0075, sides=12, stuff=TOOTH))
            horn([(0, 0.372, -0.360), (0, 0.388, -0.420), (0, 0.380, -0.480), (0, 0.362, -0.520)], 0.020, tip=0.004, flat=0.45, stuff=GUM)

    with skin("legs"):
        legs(("front", "mid", "back"))


# The two front legs again, finer, for the one who is it.
with asset("skitter-own", triangles=9000):
    with bone("front1.r"):
        thigh = limb((0.11, 0.41, -0.17), (0.20, 0.47, -0.23), 0.046, 0.040, stuff=SKIN)
        both(rough_up(thigh, 0.004, 0.030, seed=2))
    legs(("front",))
