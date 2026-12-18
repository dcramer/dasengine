"""The grazer: a long-legged animal of the meadows. Bones and spots are in grazer.model."""

from das_art import *

skeleton("../models/grazer.model")
wear_size(1.0)

COAT = fur((0.155, 0.082, 0.040), back=(0.070, 0.036, 0.020), belly=(0.42, 0.32, 0.21), long=0.030, patches=(0.110, 0.055, 0.028))
SHANK = fur((0.075, 0.042, 0.026), long=0.020, way="Y", seed=3)
MANE = fur((0.055, 0.028, 0.016), long=0.045, way="Y", seed=5)
PALE = fur((0.46, 0.36, 0.24), long=0.030, way="Y", seed=7)
HOOF = tusk((0.060, 0.048, 0.040), stain=(0.020, 0.014, 0.010), rough=0.42)
HORN = tusk((0.40, 0.31, 0.20), stain=(0.070, 0.036, 0.018))
NOSE = hide((0.030, 0.022, 0.022), under=(0.05, 0.02, 0.02), scale=0.006, wet=0.9, veins=0.0)
EYE = glass((0.010, 0.006, 0.004), rough=0.03)


def both(part):
    mirror(part)
    return part


with asset("grazer", triangles=20000):
    with bone("soft"), skin("coat"):
        body = sculpt("../models/grazer.model", ["coat", "back", "belly"], COAT, voxel=0.012, soft=0.026)
        # Shoulders, thighs and the ribs below the skin.
        rough_up(body, 0.010, 0.16, seed=2)
        rough_up(body, 0.004, 0.035, seed=5)
    with skin("head"):
        with bone("head"):
            # The skull: brow, cheeks and a long muzzle.
            head = merge([ball((0.150, 0.165, 0.225), at=(0, 1.835, -0.905)), limb((0, 1.825, -0.955), (0, 1.762, -1.150), 0.068, 0.047), ball((0.110, 0.095, 0.105), at=(0, 1.758, -1.165)),
                          both(ball((0.062, 0.100, 0.130), at=(0.048, 1.800, -0.935))), both(ball((0.060, 0.030, 0.085), at=(0.056, 1.888, -0.945)))], soft=0.010, voxel=0.0055,
                         stuff=fur((0.170, 0.095, 0.048), back=(0.080, 0.042, 0.022), belly=(0.42, 0.32, 0.21), long=0.016, seed=4))
            rough_up(head, 0.0025, 0.030, seed=1)
            for side in (-1, 1):
                cut_at = Vector((side * 0.0705, 1.858, -0.950))
                ball((0.034, 0.038, 0.046), at=cut_at, stuff=EYE)
                ring(0.0205, 0.0055, at=cut_at + Vector((side * 0.006, 0, 0)), turn=(0, 0, 90 + side * 12), sides=28, stuff=NOSE)
            snout = merge([ball((0.088, 0.066, 0.052), at=(0, 1.768, -1.206)), ball((0.066, 0.030, 0.050), at=(0, 1.727, -1.188))], soft=0.005, voxel=0.0035, stuff=NOSE)
            both(ball((0.013, 0.018, 0.012), at=(0.023, 1.776, -1.229), sides=16, stuff=EYE))
            hose([(-0.044, 1.742, -1.110), (-0.040, 1.738, -1.180), (0, 1.739, -1.213), (0.040, 1.738, -1.180), (0.044, 1.742, -1.110)], 0.0035, sides=8, stuff=NOSE)
            # Ears like spoons.
            for side in (-1, 1):
                ear = carapace((0.080, 0.030, 0.190), at=(side * 0.130, 1.945, -0.815), turn=(8, side * -68, side * 22), thick=0.006, lip=0.05, keel=0.10, ribs=0, teeth=0.0, stuff=COAT)
                horn([(side * 0.060, 1.905, -0.845), (side * 0.120, 1.940, -0.822), (side * 0.200, 1.965, -0.800)], 0.016, tip=0.004, sides=12, flat=0.5, stuff=PALE)
            # Antlers with tines.
            for main, thick in (([(0.040, 1.905, -0.885), (0.075, 2.010, -0.805), (0.115, 2.140, -0.735), (0.130, 2.310, -0.800)], 0.0215),
                                ([(0.078, 2.020, -0.800), (0.098, 2.075, -0.870), (0.118, 2.150, -0.945)], 0.0135), ([(0.112, 2.130, -0.738), (0.165, 2.200, -0.700), (0.190, 2.290, -0.715)], 0.0120),
                                ([(0.048, 1.935, -0.870), (0.058, 1.975, -0.935), (0.070, 2.045, -0.985)], 0.0115)):
                both(horn(main, thick, tip=0.002, sides=16, rings=0.5, stuff=HORN))
            both(ring(0.021, 0.008, at=(0.041, 1.908, -0.882), turn=(24, 0, -16), sides=24, stuff=HORN))
        # A mane down the neck, and a beard.
        import random
        random.seed(4)
        for i in range(230):
            part = i / 229
            with bone("nape" if part < 0.45 else "neck"):
                # Along the crest and a little to both sides of it, longer in the middle. They lie back and to one side.
                aside = random.uniform(-0.022, 0.022)
                at = Vector((aside, 1.905 - part * 0.50 - abs(aside) * 0.4, -0.800 + part * 0.345))
                long = (0.060 + 0.075 * math.sin(math.pi * min(part * 1.15 + 0.08, 1))) * random.uniform(0.75, 1.2)
                fall = Vector((aside * 1.3 + random.uniform(-0.012, 0.012), -0.25 * long, 0.75 * long))
                horn([at - Vector((0, 0.02, 0.012)), at + Vector((aside * 0.5, 0.45 * long, 0.36 * long)), at + Vector((0, 0.42 * long, 0)) + fall], 0.0075, tip=0.0012, sides=6, flat=0.7, stuff=MANE)
        with bone("nape"):
            for i in range(80):
                part = i / 79
                a = random.uniform(-0.045, 0.045)
                y, z = 1.52 + part * 0.19, -0.800 - part * 0.055
                long = (0.05 + 0.07 * math.sin(math.pi * part)) * random.uniform(0.7, 1.2)
                horn([(a, y + 0.03, z + 0.015), (a * 1.1, y - long * 0.4, z - 0.030), (a * 0.9, y - long, z - 0.022)], 0.0075, tip=0.001, sides=6, flat=0.7, stuff=PALE)
        with bone("tail"):
            # A brush: a dock of flesh with hair all around, dark above and pale below.
            limb((0, 1.275, 0.745), (0, 1.12, 0.835), 0.034, 0.022, stuff=MANE)
            for i in range(170):
                down, a = random.random() ** 0.8, random.uniform(0, math.tau)
                foot = Vector((0, 1.270 - 0.150 * down, 0.750 + 0.088 * down))
                out = Vector((math.cos(a), 0, math.sin(a)))
                long = random.uniform(0.12, 0.20)
                tip = foot + out * 0.030 + Vector((0, -long, 0.035))
                horn([foot, foot + out * 0.030 + Vector((0, -long * 0.35, 0.022)), tip], 0.0085, tip=0.001, sides=6, flat=0.7, stuff=PALE if out.z < -0.1 else MANE)
    with skin("legs"):
        for name, line in (("fore2", ((0.15, 0.52, -0.38), (0.15, 0.10, -0.40), (0.15, 0.045, -0.418))), ("hind2", ((0.16, 0.57, 0.62), (0.16, 0.10, 0.58), (0.16, 0.045, 0.562)))):
            knee, ankle, sole = (Vector(p) for p in line)
            with bone(name + ".r"):
                shin = merge([limb(knee, knee.lerp(ankle, 0.35), 0.044, 0.032), limb(knee.lerp(ankle, 0.3), ankle, 0.030, 0.027), ball((0.070, 0.070, 0.074), at=ankle + Vector((0, 0.012, 0.006))),
                              limb(knee + Vector((0, -0.05, 0.022)), ankle + Vector((0, 0.03, 0.018)), 0.013, 0.012)], soft=0.008, voxel=0.0055, stuff=SHANK)
                both(rough_up(shin, 0.002, 0.03, seed=3))
                # Two toes each.
                for x in (-0.021, 0.021):
                    hoof = lathe([(0.030, 0.0), (0.0295, 0.012), (0.024, 0.045), (0.018, 0.062), (0, 0.066)], at=sole + Vector((x, -0.043, -0.004)), turn=(-12, 0, 0), sides=20, round=0.003, stuff=HOOF)
                    both(hoof)
                    both(horn([sole + Vector((x, 0.006, -0.010)), sole + Vector((x * 1.05, -0.022, -0.034)), sole + Vector((x * 0.9, -0.038, -0.056))], 0.021, tip=0.006, sides=14, stuff=HOOF))
                for i in range(7):
                    a = math.radians(100 + i * 27)
                    at = ankle + Vector((0.026 * math.cos(a), 0.020, 0.026 * math.sin(a)))
                    both(horn([at, at + Vector((0.012 * math.cos(a), -0.030, 0.014 * math.sin(a))), at + Vector((0.012 * math.cos(a), -0.066, 0.018 * math.sin(a)))], 0.010, tip=0.001, sides=8, stuff=SHANK))
