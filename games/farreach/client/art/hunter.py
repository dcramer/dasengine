"""The hunter: a low, long animal with a crest of spines, that lives in packs. Bones and spots are in hunter.model."""

from das_art import *
import random

skeleton("../models/hunter.model")
wear_size(1.0)

COAT = fur((0.040, 0.038, 0.042), back=(0.085, 0.030, 0.014), belly=(0.20, 0.17, 0.13), long=0.022, patches=(0.056, 0.032, 0.024))
SHANK = fur((0.030, 0.027, 0.028), long=0.014, way="Y", seed=3)
RUFF = fur((0.060, 0.024, 0.014), long=0.040, way="Y", seed=5)
SPINE = tusk((0.36, 0.27, 0.15), stain=(0.060, 0.022, 0.010))
CLAW = tusk((0.050, 0.042, 0.036), stain=(0.015, 0.010, 0.008), rough=0.35)
TOOTH = tusk((0.62, 0.55, 0.42), stain=(0.22, 0.13, 0.05), rough=0.30)
NOSE = hide((0.018, 0.014, 0.014), under=(0.05, 0.02, 0.02), scale=0.005, wet=0.9, veins=0.0)
GUM = hide((0.085, 0.020, 0.018), under=(0.10, 0.02, 0.02), scale=0.006, wet=0.9, veins=0.3)
EYE = glass((0.55, 0.26, 0.02), rough=0.03)
PUPIL = glass((0.004, 0.003, 0.002), rough=0.03)


def both(part):
    mirror(part)
    return part


with asset("hunter", triangles=16000):
    with bone("soft"), skin("coat"):
        body = sculpt("../models/hunter.model", ["coat", "back", "belly"], COAT, voxel=0.010, soft=0.018)
        rough_up(body, 0.008, 0.12, seed=2)
        rough_up(body, 0.003, 0.030, seed=5)
    with skin("head"):
        with bone("head"):
            # A flat skull with strong cheeks and a long jaw that is a little open.
            head = merge([ball((0.152, 0.120, 0.190), at=(0, 0.915, -0.775)), limb((0, 0.918, -0.820), (0, 0.893, -0.985), 0.054, 0.036), ball((0.082, 0.056, 0.080), at=(0, 0.893, -1.000)),
                          both(ball((0.060, 0.084, 0.110), at=(0.052, 0.885, -0.790))), both(ball((0.054, 0.026, 0.090), at=(0.046, 0.958, -0.825)))], soft=0.008, voxel=0.0045,
                         stuff=fur((0.042, 0.038, 0.040), back=(0.080, 0.030, 0.014), belly=(0.20, 0.17, 0.13), long=0.012, seed=4))
            rough_up(head, 0.002, 0.024, seed=1)
            jaw = merge([limb((0, 0.856, -0.800), (0, 0.832, -0.965), 0.040, 0.022), ball((0.050, 0.030, 0.050), at=(0, 0.833, -0.968))], soft=0.006, voxel=0.004, stuff=SHANK)
            hose([(-0.034, 0.868, -0.86), (-0.030, 0.866, -0.95), (0, 0.868, -1.000), (0.030, 0.866, -0.95), (0.034, 0.868, -0.86)], 0.0065, sides=10, stuff=GUM)
            ball((0.052, 0.036, 0.034), at=(0, 0.905, -1.034), stuff=NOSE)
            both(ball((0.010, 0.012, 0.010), at=(0.014, 0.906, -1.050), sides=14, stuff=PUPIL))
            # Teeth above and below, with fangs in front.
            for i in range(7):
                z = -0.990 + i * 0.020
                long = 0.034 if i == 1 else 0.014 + 0.003 * (i % 2)
                both(horn([(0.026 + i * 0.0012, 0.872, z), (0.028 + i * 0.0012, 0.872 - long * 0.5, z - 0.002), (0.027 + i * 0.001, 0.872 - long, z + 0.004)], 0.0055 if i == 1 else 0.004, tip=0.0006, sides=10, stuff=TOOTH))
                both(horn([(0.022 + i * 0.001, 0.850, z + 0.008), (0.023 + i * 0.001, 0.860, z + 0.007), (0.023 + i * 0.001, 0.866, z + 0.010)], 0.0036, tip=0.0006, sides=8, stuff=TOOTH))
            for side in (-1, 1):
                at = Vector((side * 0.0590, 0.934, -0.842))
                ball((0.026, 0.028, 0.032), at=at, stuff=EYE)
                ball((0.007, 0.018, 0.010), at=at + Vector((side * 0.0100, 0, -0.0045)), sides=14, stuff=PUPIL)
                ring(0.0145, 0.0042, at=at + Vector((side * 0.005, 0, 0)), turn=(0, 0, 90 + side * 14), sides=24, stuff=NOSE)
                # Ears laid back.
                horn([(side * 0.052, 0.955, -0.745), (side * 0.082, 1.000, -0.705), (side * 0.098, 1.045, -0.650)], 0.026, tip=0.003, sides=14, flat=0.45, stuff=SHANK)
        random.seed(6)
        # A crest from the brow to the tail, highest over the shoulders.
        line = [("head", (0, 0.968, -0.745)), ("nape", (0, 0.945, -0.640)), ("neck", (0, 0.915, -0.520)), ("neck", (0, 0.900, -0.420)), ("chest", (0, 0.920, -0.320)), ("chest", (0, 0.895, -0.200)), ("chest", (0, 0.866, -0.080)),
                ("body", (0, 0.850, 0.040)), ("body", (0, 0.842, 0.160)), ("body", (0, 0.836, 0.280)), ("body", (0, 0.826, 0.390)), ("tail", (0, 0.800, 0.540)), ("tail", (0, 0.745, 0.660))]
        for i, (name, at) in enumerate(line):
            high = 0.055 + 0.115 * math.exp(-((i - 3.6) / 2.6) ** 2)
            with bone(name):
                foot = Vector(at) - Vector((0, 0.020, 0))
                horn([foot, foot + Vector((0, high * 0.6, high * 0.32)), foot + Vector((0, high * 0.95, high * 0.85))], 0.0145, tip=0.0012, sides=14, flat=0.6, rings=0.4, stuff=SPINE)
                for side in (-1, 1):
                    out = foot + Vector((side * 0.030, -0.006, 0.030))
                    horn([out, out + Vector((side * 0.012, high * 0.34, high * 0.24)), out + Vector((side * 0.016, high * 0.50, high * 0.55))], 0.0095, tip=0.001, sides=10, flat=0.6, stuff=SPINE)
        # A ruff around the neck.
        with bone("neck"):
            for i in range(150):
                a = math.radians(-165 + 330 * (i % 50) / 49 + random.uniform(-4, 4))
                r = random.uniform(0.98, 1.06)
                x, y = 0.112 * math.sin(a) * r, 0.820 - 0.112 * math.cos(a) * r
                z = -0.590 + 0.050 * (i // 50) + random.uniform(-0.012, 0.012)
                horn([(x * 0.9, 0.82 + (y - 0.82) * 0.9, z), (x * 1.12, 0.815 + (y - 0.82) * 1.12, z + 0.050), (x * 1.12, 0.805 + (y - 0.82) * 1.14, z + random.uniform(0.09, 0.14))], 0.0105, tip=0.001, sides=6, flat=0.45, stuff=RUFF)
        with bone("tail"):
            for i in range(60):
                a, z = math.tau * i / 13, 0.90 + 0.0055 * i
                x, y = 0.014 * math.cos(a), 0.014 * math.sin(a)
                horn([(x, 0.635 + y, z), (x * 2.4, 0.630 + y * 2.2, z + 0.07), (x * 1.4, 0.622 + y * 1.4, z + 0.15)], 0.0075, tip=0.001, sides=6, flat=0.6, stuff=RUFF)
    with skin("legs"):
        for name, line in (("fore2", ((0.135, 0.37, -0.28), (0.135, 0.075, -0.315))), ("hind2", ((0.135, 0.35, 0.48), (0.135, 0.085, 0.420)))):
            knee, ankle = (Vector(p) for p in line)
            with bone(name + ".r"):
                paw = [limb(knee, knee.lerp(ankle, 0.4), 0.040, 0.029), limb(knee.lerp(ankle, 0.35), ankle, 0.028, 0.026), ball((0.078, 0.056, 0.092), at=ankle + Vector((0, -0.040, -0.022)))]
                toes = [(-0.029, -0.052), (-0.010, -0.070), (0.010, -0.070), (0.029, -0.052)]
                paw += [ball((0.024, 0.032, 0.048), at=ankle + Vector((x, -0.054, z))) for x, z in toes]
                leg = merge(paw, soft=0.006, voxel=0.0045, stuff=SHANK)
                both(rough_up(leg, 0.0015, 0.02, seed=3))
                for x, z in toes:
                    foot = ankle + Vector((x, -0.050, z - 0.018))
                    both(horn([foot, foot + Vector((x * 0.06, 0.002, -0.020)), foot + Vector((x * 0.08, -0.018, -0.040))], 0.0065, tip=0.0008, sides=10, stuff=CLAW))
