"""The flyer: a light animal with skin between long fingers, a crest, and a leaf at the end of its tail. Bones are in
flyer.model."""

from das_art import *

skeleton("../models/flyer.model")
wear_size(0.5)

COAT = fur((0.075, 0.085, 0.075), back=(0.030, 0.045, 0.050), belly=(0.36, 0.31, 0.21), long=0.016, patches=(0.050, 0.060, 0.058))
ARM = hide((0.050, 0.045, 0.040), under=(0.20, 0.07, 0.04), scale=0.007, wet=0.35, veins=0.3)
SKIN = hide((0.095, 0.030, 0.018), under=(0.26, 0.075, 0.030), scale=0.016, wet=0.35, spots=(0.050, 0.030, 0.028), veins=1.0)
BEAK = tusk((0.42, 0.27, 0.085), stain=(0.10, 0.030, 0.012), rough=0.35)
CREST = tusk((0.34, 0.080, 0.026), stain=(0.060, 0.020, 0.012), rough=0.4)
CLAW = tusk((0.050, 0.042, 0.036), stain=(0.015, 0.010, 0.008), rough=0.35)
EYE = glass((0.62, 0.36, 0.03), rough=0.03)
PUPIL = glass((0.004, 0.003, 0.002), rough=0.03)


def both(part):
    mirror(part)
    return part


def sail(corners, hangs, at):
    """Skin between fingers: straight along its bones, and hollow where it is free. `hangs` says how hollow each side is."""
    outline = []
    for i, a in enumerate(corners):
        a, b = Vector(a), Vector(corners[(i + 1) % len(corners)])
        side = Vector((b.y - a.y, a.x - b.x)).normalized()
        steps = 8 if hangs[i] else 1
        outline += [tuple(a.lerp(b, k / steps) + side * hangs[i] * math.sin(math.pi * k / steps)) for k in range(steps)]
    return both(plate(outline, 0.0050, at=(0, at, 0), along="Y", round=0.002, steps=1, stuff=SKIN))


with asset("flyer", triangles=3600):
    with skin("body"):
        with bone("body"):
            body = merge([ball((0.150, 0.150, 0.300), at=(0, 0.305, -0.055)), limb((0, 0.300, 0.02), (0, 0.303, 0.20), 0.062, 0.030), ball((0.118, 0.110, 0.170), at=(0, 0.275, -0.110)),
                          both(ball((0.075, 0.070, 0.130), at=(0.058, 0.335, -0.060)))], soft=0.014, voxel=0.006, stuff=COAT)
            rough_up(body, 0.004, 0.05, seed=2)
            for i in range(6):
                foot = Vector((0, 0.374 - 0.006 * i, -0.10 + 0.045 * i))
                horn([foot - Vector((0, 0.012, 0)), foot + Vector((0, 0.020, 0.018)), foot + Vector((0, 0.028, 0.044))], 0.009, tip=0.001, sides=8, flat=0.5, stuff=CREST)
            # Legs with three toes.
            both(merge([limb((0.045, 0.260, 0.070), (0.056, 0.135, 0.045), 0.028, 0.014), limb((0.056, 0.135, 0.045), (0.055, 0.030, 0.015), 0.012, 0.010)], soft=0.004, voxel=0.004, stuff=ARM))
            for x, z in ((-0.028, -0.055), (0.0, -0.070), (0.028, -0.055), (0.0, 0.045)):
                both(horn([(0.055, 0.026, 0.012), (0.055 + x * 0.6, 0.016, 0.012 + z * 0.6), (0.055 + x, 0.004, 0.012 + z)], 0.0090, tip=0.0015, sides=8, stuff=CLAW))
        with bone("head"):
            head = merge([limb((0, 0.325, -0.165), (0, 0.375, -0.270), 0.060, 0.042), limb((0, 0.375, -0.270), (0, 0.418, -0.375), 0.042, 0.034), ball((0.076, 0.074, 0.120), at=(0, 0.426, -0.400))],
                         soft=0.010, voxel=0.005, stuff=COAT)
            rough_up(head, 0.002, 0.03, seed=3)
            horn([(0, 0.424, -0.430), (0, 0.418, -0.540), (0, 0.392, -0.655)], 0.027, tip=0.002, sides=16, flat=0.8, stuff=BEAK)
            horn([(0, 0.404, -0.430), (0, 0.392, -0.530), (0, 0.380, -0.610)], 0.018, tip=0.002, sides=14, flat=0.7, stuff=BEAK)
            crest = [(0.020, 0.0), (0.110, 0.055), (0.235, 0.150), (0.200, 0.060), (0.120, -0.010), (0.030, -0.040)]
            plate([(-0.420 + z, 0.450 + y) for z, y in crest], 0.010, along="X", round=0.004, stuff=CREST)
            for side in (-1, 1):
                at = Vector((side * 0.033, 0.436, -0.418))
                ball((0.016, 0.019, 0.021), at=at, stuff=EYE)
                ball((0.006, 0.010, 0.009), at=at + Vector((side * 0.006, 0, -0.002)), sides=12, stuff=PUPIL)
                ring(0.0100, 0.0030, at=at + Vector((side * 0.002, 0, 0)), turn=(0, 0, 90), sides=18, stuff=ARM)
        with bone("tail"):
            hose([(0, 0.302, 0.180), (0, 0.303, 0.300), (0, 0.308, 0.450), (0, 0.312, 0.620)], 0.014, sides=10, stuff=ARM)
            leaf = [(0, 0.560), (0.052, 0.640), (0.066, 0.700), (0.030, 0.770), (0, 0.800), (-0.030, 0.770), (-0.066, 0.700), (-0.052, 0.640)]
            plate(leaf, 0.006, at=(0, 0.312, 0), along="Y", round=0.002, steps=1, stuff=CREST)
    with skin("wings"):
        shoulder, wrist = Vector((0.050, 0.345, -0.055)), Vector((0.480, 0.350, -0.130))
        with bone("wing.r"):
            both(merge([limb(shoulder, (0.260, 0.352, -0.050), 0.034, 0.021), limb((0.260, 0.352, -0.050), wrist, 0.021, 0.018)], soft=0.006, voxel=0.005, stuff=ARM))
            # The front edge, and the large sail to the side of the body.
            sail([(0.055, -0.070), (0.260, -0.055), (0.480, -0.130), (0.500, 0.150), (0.290, 0.130), (0.050, 0.170)], (0, 0, 0, -0.030, -0.030, 0), 0.346)
        with bone("tip.r"):
            sail([(0.478, -0.130), (0.820, -0.085), (1.130, 0.050), (0.800, 0.125), (0.498, 0.150)], (0, 0, -0.030, -0.030, 0), 0.347)
            for line, thick in (([wrist, (0.820, 0.353, -0.085), (1.140, 0.352, 0.052)], 0.0135), ([wrist, (0.660, 0.351, -0.010), (0.800, 0.348, 0.128)], 0.0085), ([wrist, (0.495, 0.350, 0.010), (0.500, 0.347, 0.153)], 0.0085)):
                both(horn([tuple(p) for p in line], thick, tip=0.002, sides=8, stuff=ARM))
            for turn in (-0.02, 0.012):
                both(horn([wrist, wrist + Vector((turn, 0.004, -0.030)), wrist + Vector((turn * 1.6, -0.014, -0.052))], 0.0075, tip=0.001, sides=8, stuff=CLAW))
