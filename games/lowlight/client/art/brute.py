"""The largest of the brood: all shoulders and fists behind a wedge of a head. Bones and spots are in brute.model."""

from das_art import *

skeleton("../models/brute.model")

SKIN = hide((0.105, 0.052, 0.050), under=(0.15, 0.020, 0.016), scale=0.024, wet=0.55, spots=(0.045, 0.024, 0.028))
PLATE = chitin((0.024, 0.019, 0.026), edge=(0.24, 0.165, 0.110), dirt=0.6)
LEG = chitin((0.040, 0.029, 0.034), edge=(0.26, 0.17, 0.11), dirt=0.6, seed=3)
CLAW = tusk((0.36, 0.28, 0.17), stain=(0.028, 0.014, 0.008))
GUM = hide((0.20, 0.022, 0.022), under=(0.11, 0.004, 0.006), scale=0.014, wet=1.0, veins=1.0)
EYE = light((1.0, 0.22, 0.06))
FIRE = hide((0.30, 0.06, 0.02), under=(0.20, 0.02, 0.01), scale=0.016, wet=1.0, veins=1.0, glow=(0.85, 0.20, 0.03))


def both(part):
    mirror(part)
    return part


def slab(size, at, turn, seed, **more):
    """A plate that has seen fights."""
    return rough_up(carapace(size, at=at, turn=turn, thick=0.022, stuff=PLATE, **more), 0.010, 0.085, seed=seed)


def arms():
    with bone("arm.r"):
        both(slab((0.330, 0.120, 0.46), (0.780, 1.480, -0.115), (-78, 90, 0), 13, ribs=4, lip=0.18))
    with bone("fore.r"):
        elbow, fist = Vector((0.80, 1.18, -0.10)), Vector((0.78, 0.55, -0.34))
        arm = merge([limb(elbow.lerp(fist, 0.10) + Vector((0.055, 0, 0)), elbow.lerp(fist, 0.55) + Vector((0.065, 0, 0)), 0.135, 0.165),
                     limb(elbow.lerp(fist, 0.45) + Vector((0.055, 0, 0)), elbow.lerp(fist, 0.88) + Vector((0.040, 0, 0)), 0.160, 0.140)], soft=0.02, voxel=0.010, stuff=LEG)
        both(rough_up(arm, 0.014, 0.090, seed=14))
        for i in range(4):
            at = elbow.lerp(fist, 0.12 + i * 0.22) + Vector((0.165, 0, 0.02))
            both(horn([at, at + Vector((0.075, 0.050, 0.02)), at + Vector((0.110, 0.140 - i * 0.02, 0.06))], 0.044 - i * 0.004, rings=0.8, stuff=CLAW))
        both(horn([elbow + Vector((0.05, 0.02, 0.08)), elbow + Vector((0.12, 0.13, 0.17)), elbow + Vector((0.17, 0.30, 0.22))], 0.062, rings=0.9, stuff=CLAW))
    with bone("hand.r"):
        both(slab((0.380, 0.130, 0.40), (0.800, 0.470, -0.440), (52, 0, 0), 15, ribs=4, lip=0.12))
        for x, long in ((0.665, 0.92), (0.755, 1.05), (0.850, 1.05), (0.935, 0.90)):
            both(limb((x, 0.400, -0.530), (x, 0.270, -0.590), 0.056, 0.046, stuff=LEG))
            both(horn([(x, 0.290, -0.580), (x, 0.200, -0.650), (x * 1.0, 0.110, -0.640), (x, 0.275 - 0.235 * long, -0.570)], 0.048, rings=0.4, stuff=CLAW))
        both(horn([(0.620, 0.380, -0.360), (0.560, 0.280, -0.420), (0.600, 0.160, -0.470)], 0.050, rings=0.4, stuff=CLAW))


with asset("brute", triangles=30000):
    with bone("soft"):
        flesh = sculpt("../models/brute.model", ["skin"], SKIN, voxel=0.014, soft=0.035)
        rough_up(flesh, 0.020, 0.160, seed=2)

    with skin("back"):
        with bone("chest"):
            # Plates like roof tiles from the neck down.
            for i, (y, z, wide, long, lean) in enumerate(((1.930, -0.190, 0.62, 0.52, 14), (1.960, 0.040, 0.84, 0.60, -10), (1.830, 0.270, 0.86, 0.60, -34), (1.600, 0.420, 0.74, 0.54, -54))):
                slab((wide, 0.190, long), (0, y - 0.09, z), (-lean, 0, 0), i, ribs=7, lip=0.20, keel=0.14)
                for x in (0.13, 0.30):
                    if x > wide * 0.40:
                        continue
                    lean_r = math.radians(lean)
                    up, back = Vector((0, math.cos(lean_r), -math.sin(lean_r))), Vector((0, math.sin(lean_r), math.cos(lean_r)))
                    at = Vector((x, y - 0.09, z)) + up * (0.185 - x * 0.18)
                    tall = 0.30 - x * 0.30 - i * 0.02
                    both(horn([at - up * 0.03, at + up * tall * 0.6 + back * tall * 0.15, at + up * tall + back * tall * 0.55], 0.062 - x * 0.05, rings=0.9, stuff=CLAW))
            # Shoulders.
            both(slab((0.60, 0.270, 0.68), (0.560, 1.840, -0.100), (4, 0, -24), 11, ribs=6, lip=0.16, keel=0.18))
            both(slab((0.46, 0.200, 0.50), (0.700, 1.690, -0.090), (4, 0, -52), 12, ribs=5, lip=0.20, keel=0.12))
            both(horn([(0.60, 2.04, -0.14), (0.69, 2.20, -0.10), (0.76, 2.34, 0.06)], 0.068, rings=0.9, stuff=CLAW))
            both(horn([(0.76, 1.94, -0.10), (0.90, 2.02, -0.06), (1.00, 2.06, 0.06)], 0.050, rings=0.9, stuff=CLAW))
            # Where the plates of the chest do not meet, one sees what burns in it.
            for i in range(4):
                y = 1.270 + i * 0.095
                both(slab((0.30, 0.070, 0.170), (0.150, y, -0.250 - i * 0.042), (-78 + i * 3, 0, -16), 40 + i, ribs=3, lip=0.10, keel=0.0))
            limb((0, 1.24, -0.215), (0, 1.60, -0.395), 0.050, 0.060, stuff=FIRE)
        with bone("hips"):
            slab((0.62, 0.170, 0.50), (0, 1.310, 0.440), (66, 0, 0), 5, ribs=6, lip=0.22, keel=0.14)
            for i in range(6):
                part = i / 5
                ball((0.300 - part * 0.215, 0.250 - part * 0.180, 0.170), at=(0, 0.985 - part * 0.335, 0.440 + part * 0.430), turn=(38, 0, 0), stuff=PLATE)
            both(slab((0.300, 0.110, 0.34), (0.235, 1.060, 0.215), (0, 0, -66), 6, ribs=4, lip=0.16))

    with skin("head"):
        with bone("head"):
            slab((0.44, 0.200, 0.66), (0, 1.775, -0.660), (13, 0, 0), 21, ribs=5, keel=0.20, lip=0.10, teeth=0.08)
            both(slab((0.200, 0.100, 0.42), (0.185, 1.760, -0.640), (10, 0, -70), 22, ribs=3, lip=0.10))
            # Ram's horns.
            both(horn([(0.130, 1.900, -0.560), (0.300, 1.990, -0.560), (0.420, 1.960, -0.680), (0.430, 1.860, -0.860), (0.340, 1.810, -1.040), (0.250, 1.830, -1.150)], 0.092, tip=0.004, rings=1.0, stuff=CLAW))
            horn([(0, 1.830, -0.900), (0, 1.880, -0.990), (0, 1.970, -1.040)], 0.046, rings=0.8, stuff=CLAW)
            both(ring(0.036, 0.013, at=(0.138, 1.842, -0.868), turn=(-60, 0, -30), stuff=LEG))
            both(ball(0.062, at=(0.134, 1.836, -0.858), sides=24, stuff=EYE))
            ball((0.270, 0.120, 0.420), at=(0, 1.690, -0.790), stuff=GUM)
            both(limb((0.125, 1.700, -0.560), (0.118, 1.690, -0.880), 0.068, 0.042, stuff=LEG))
            for i in range(6):
                a = 0.16 + i * 0.27
                x, z = 0.128 * math.sin(a), -0.800 - 0.190 * math.cos(a)
                long = (0.130, 0.105, 0.150, 0.100, 0.090, 0.080)[i]
                both(horn([(x, 1.680, z), (x, 1.680 - long * 0.5, z - 0.014), (x * 0.90, 1.680 - long, z - 0.004)], 0.0200, sides=14, stuff=CLAW))
        with bone("jaw"):
            limb((0, 1.590, -0.500), (0, 1.560, -0.810), 0.105, 0.072, stuff=GUM)
            jaw = merge([limb((x * 0.100, 1.580, -0.480), (x * 0.060, 1.535, -0.840), 0.085, 0.056) for x in (1, -1)] + [ball((0.17, 0.10, 0.12), at=(0, 1.525, -0.850))], soft=0.016, voxel=0.009, stuff=LEG)
            rough_up(jaw, 0.006, 0.050, seed=24)
            both(horn([(0.095, 1.560, -0.835), (0.120, 1.680, -0.900), (0.105, 1.800, -0.930)], 0.038, rings=0.3, stuff=CLAW))
            for i in range(5):
                x, z = 0.022 + i * 0.022, -0.895 + (i * 0.16) ** 2 * 0.5 + i * 0.03
                both(horn([(x, 1.560, z), (x, 1.620, z - 0.010), (x * 0.9, 1.660 - i * 0.006, z)], 0.0175, sides=14, stuff=CLAW))

    with skin("limbs"):
        arms()
        with bone("leg.r"):
            both(slab((0.260, 0.110, 0.42), (0.360, 0.780, 0.045), (-66, 0, -14), 16, ribs=4, lip=0.16))
        with bone("shin.r"):
            both(ball((0.250, 0.210, 0.220), at=(0.345, 0.570, 0.035), stuff=LEG))
            both(slab((0.200, 0.080, 0.36), (0.345, 0.360, 0.075), (-112, 0, 0), 17, ribs=3, lip=0.16))
            both(horn([(0.350, 0.590, -0.060), (0.360, 0.660, -0.140), (0.365, 0.760, -0.160)], 0.050, rings=0.8, stuff=CLAW))
        with bone("foot.r"):
            for x, z in ((0.275, -0.030), (0.350, -0.055), (0.425, -0.025)):
                both(limb((0.345, 0.110, 0.160), (x, 0.075, z), 0.072, 0.056, stuff=LEG))
                both(horn([(x, 0.080, z - 0.02), (x * 1.0, 0.085, z - 0.110), (x * 1.01, 0.008, z - 0.200)], 0.050, rings=0.4, stuff=CLAW))


# The arms again, finer, for the one who is it.
with asset("brute-own", triangles=12000):
    with bone("soft"):
        flesh = merge([limb((x * a[0], *a[1:]), (x * b[0], *b[1:]), p, q) for x in (1, -1) for a, b, p, q in (
            ((0.55, 1.76, -0.12), (0.80, 1.18, -0.10), 0.22, 0.15), ((0.80, 1.18, -0.10), (0.78, 0.55, -0.34), 0.155, 0.17))]
            + [ball((0.38, 0.40, 0.40), at=(x * 0.78, 0.40, -0.38)) for x in (1, -1)], soft=0.030, voxel=0.012, stuff=SKIN)
        rough_up(flesh, 0.016, 0.120, seed=2)
    with skin("limbs"):
        arms()
