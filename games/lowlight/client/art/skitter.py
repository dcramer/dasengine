"""The smallest of the brood: low, quick, six legs and a mouth full of blades. Bones and spots are in skitter.model."""

from das_art import *
from das_insects import *

skeleton("../models/skitter.model")
wear_size(0.6)

SKIN = hide((0.085, 0.030, 0.030), under=(0.17, 0.014, 0.014), scale=0.010, wet=0.95, veins=0.9, spots=(0.030, 0.012, 0.016))
PLATE = chitin((0.036, 0.013, 0.015), edge=(0.34, 0.12, 0.040))
LEG = chitin((0.040, 0.014, 0.014), edge=(0.32, 0.12, 0.040), rough=0.24, seed=3)
# Horn is black where it is thick, and lets some light through at its end.
CLAW = tusk((0.085, 0.040, 0.022), stain=(0.012, 0.006, 0.006), rough=0.20)
TIP = tusk((0.30, 0.17, 0.075), stain=(0.030, 0.010, 0.006), rough=0.18)
TOOTH = tusk((0.50, 0.42, 0.29), stain=(0.10, 0.012, 0.010), rough=0.12)
GUM = hide((0.22, 0.022, 0.026), under=(0.12, 0.004, 0.006), scale=0.007, wet=1.0, veins=1.0)
EYE = light((1.0, 0.50, 0.10))
SOCKET = chitin((0.02, 0.012, 0.012), edge=(0.2, 0.08, 0.05), rough=0.18)


def both(part):
    mirror(part)
    return part


def bones(points, thick, thin=None):
    """A ridge of bone along points, for melting into a skull."""
    thin = thick if thin is None else thin
    last = len(points) - 1
    return [limb(points[i], points[i + 1], thick + (thin - thick) * i / last, thick + (thin - thick) * (i + 1) / last) for i in range(last)]


def skull():
    """One piece of bone and plate: a long wedge with ridges over the eyes, arches at the cheeks and a crest that runs back."""
    with skin("hard"), bone("head"):
        middle = [ball((0.186, 0.128, 0.290), at=(0, 0.462, -0.305)), ball((0.150, 0.095, 0.240), at=(0, 0.456, -0.400))]
        middle += bones([(0, 0.462, -0.420), (0, 0.450, -0.490), (0, 0.432, -0.555)], 0.052, 0.027)
        middle += bones([(0, 0.450, -0.575), (0, 0.490, -0.490), (0, 0.516, -0.390), (0, 0.527, -0.290), (0, 0.522, -0.200)], 0.007, 0.012)
        sides = bones([(0.012, 0.466, -0.560), (0.044, 0.492, -0.480), (0.080, 0.500, -0.400), (0.092, 0.504, -0.300), (0.100, 0.508, -0.210)], 0.013, 0.017)
        sides += bones([(0.014, 0.418, -0.565), (0.046, 0.420, -0.490), (0.078, 0.430, -0.410), (0.094, 0.440, -0.320), (0.096, 0.452, -0.220)], 0.019, 0.024)
        sides += bones([(0.028, 0.503, -0.440), (0.040, 0.518, -0.340), (0.048, 0.518, -0.225)], 0.007, 0.012)
        whole = merge(middle + sides + [mirror(part) for part in sides], soft=0.0085, voxel=0.0028, stuff=PLATE)
        # Hollows for the eyes, below the brow and before the arch, and thinner temples.
        press(whole, [((0.062, 0.466, -0.468), (-0.020, -0.002, 0.012), (0.028, 0.020, 0.032), "both"),
                      ((0.086, 0.470, -0.405), (-0.018, 0.0, 0.004), (0.028, 0.020, 0.030), "both"),
                      ((0.030, 0.462, -0.512), (-0.010, -0.004, 0.006), (0.016, 0.010, 0.016), "both"),
                      ((0.096, 0.474, -0.320), (-0.016, 0.0, 0.0), (0.030, 0.022, 0.044), "both"),
                      ((0.022, 0.503, -0.420), (0.0, -0.007, 0.0), (0.016, 0.020, 0.075), "both"),
                      ((0.014, 0.446, -0.572), (-0.006, 0.0, 0.010), (0.008, 0.006, 0.014), "both")])
        rough_up(whole, 0.0022, 0.022, seed=9)
        matters(rough_up(whole, 0.0009, 0.006, seed=4), 10)
        # Horns that grow out of its ridges, longer towards the back.
        for x, y, z, long in ((0.100, 0.508, -0.225, 0.135), (0.097, 0.506, -0.285, 0.075), (0.090, 0.505, -0.340, 0.040), (0.072, 0.500, -0.415, 0.020),
                              (0.047, 0.520, -0.235, 0.085), (0.042, 0.520, -0.310, 0.038), (0.106, 0.446, -0.250, 0.075), (0.102, 0.440, -0.310, 0.040)):
            up = 0.42 if y > 0.5 else -0.05
            both(horn([(x * 0.94, y - long * 0.05, z - long * 0.12), (x + long * 0.20, y + long * up * 0.62, z + long * 0.42), (x + long * 0.30, y + long * up * 0.80, z + long)],
                      0.0045 + long * 0.115, rings=0.18, sides=18, stuff=CLAW))
        # The two large hooks beside the mouth: a hard root, and a blade with teeth on its inner side.
        line = [Vector(p) for p in ((0.088, 0.418, -0.395), (0.140, 0.398, -0.455), (0.162, 0.366, -0.545), (0.128, 0.344, -0.625), (0.070, 0.338, -0.668))]
        both(rough_up(segment((0.080, 0.424, -0.365), (0.139, 0.399, -0.452), [(0, 0.026), (0.5, 0.034), (1, 0.025)], (0.6, 0.6, 0), keel=0.3, along=24, stuff=LEG), 0.0010, 0.012, seed=6))
        both(horn(line, 0.024, rings=0.25, flat=0.62, sides=24, stuff=CLAW))
        for i in range(6):
            a = line[1].lerp(line[2], 0.35 + i * 0.22) if i < 3 else line[2].lerp(line[3], (i - 3) * 0.32 + 0.1)
            ahead = (line[2] - line[1]).normalized() if i < 3 else (line[3] - line[2]).normalized()
            inside = Vector((-1, 0, 0.35)).normalized()
            long = 0.026 - i * 0.0026
            both(horn([a + inside * 0.006, a + inside * (0.010 + long * 0.5) + ahead * long * 0.2, a + inside * (0.010 + long) + ahead * long * 0.7], 0.0062, sides=12, stuff=TIP))
        # Feelers that push food in.
        for x, y, z, reach in ((0.052, 0.402, -0.470, 0.050), (0.030, 0.404, -0.525, 0.038)):
            a, b, c = Vector((x, y, z)), Vector((x + reach * 0.45, y - reach * 0.35, z - reach * 0.55)), Vector((x + reach * 0.20, y - reach * 1.15, z - reach * 1.0))
            both(segment(a, b, [(0, 0.0065), (0.5, 0.0085), (1, 0.006)], (1, 0.4, 0), sides=20, along=14, stuff=LEG))
            both(segment(b, b.lerp(c, 0.6), [(0, 0.0052), (0.5, 0.0064), (1, 0.0044)], (1, 0.4, 0), sides=20, along=14, stuff=LEG))
            both(horn([b.lerp(c, 0.5), b.lerp(c, 0.85), c], 0.0042, sides=10, stuff=TIP))


def mouth():
    with skin("mouth"):
        with bone("head"):
            # Clusters of small eyes, deep in their hollows, each in a lid.
            for x, y, z, size in ((0.0500, 0.466, -0.482, 0.0215), (0.0690, 0.470, -0.436, 0.0150), (0.0300, 0.462, -0.520, 0.0100), (0.0790, 0.470, -0.400, 0.0105), (0.0625, 0.479, -0.458, 0.0075)):
                out = Vector((0.80, 0.10, -0.58)).normalized()
                lid = ring(size * 0.50, size * 0.24, stuff=LEG, sides=28, flat=1.4)
                lid.matrix_world = Matrix.Translation(Vector((x, y, z)) + out * size * 0.10) @ (out + Vector((0, -0.35, 0))).to_track_quat("Y", "Z").to_matrix().to_4x4()
                bpy.context.view_layer.update()
                both(matters(lid, 12))
                both(matters(ball(size, at=(x, y, z), sides=28, stuff=EYE), 30))
            # The roof of the mouth, with ridges across it, and a rim of gum that swells around each tooth.
            roof = bones([(0, 0.418, -0.350), (0, 0.415, -0.450), (0, 0.412, -0.545)], 0.040, 0.015)
            for i in range(7):
                z = -0.380 - i * 0.024
                wide = 0.050 - i * 0.0055
                roof += bones([(-wide, 0.404, z + 0.010), (0, 0.394, z), (wide, 0.404, z + 0.010)], 0.0055)
            teeth = []
            for i, (long, lean) in enumerate(((0.030, 0.1), (0.056, 0.25), (0.038, 0.1), (0.050, 0.30), (0.027, 0.0), (0.041, 0.20), (0.022, 0.1), (0.030, 0.1), (0.018, 0.0))):
                part = i / 8
                at = Vector((0.010 + 0.066 * part ** 0.62, 0.408 + 0.008 * part, -0.566 + 0.172 * part))
                roof += [ball((0.018, 0.017, 0.018), at=at), mirror_of((0.018, 0.017, 0.018), at)]
                teeth.append((at, long, lean))
            rough_up(merge(roof, soft=0.003, voxel=0.0024, stuff=GUM), 0.0010, 0.010, seed=3)
            for i, (at, long, lean) in enumerate(teeth):
                out = Vector((0.55, 0, -0.35))
                both(horn([at + Vector((0, 0.004, 0)), at + Vector((0, -long * 0.50, 0)) + out * long * lean, at + Vector((0, -long, 0)) + out * long * lean * 0.5],
                          0.0036 + long * 0.055, sides=14, stuff=TOOTH))
        with bone("jaw"):
            gum = [ball((0.016, 0.014, 0.016), at=(0, 0.352, -0.545))]
            teeth = []
            for i, long in enumerate((0.034, 0.046, 0.026, 0.040, 0.022, 0.030, 0.016)):
                part = i / 6
                at = Vector((0.009 + 0.046 * part ** 0.75, 0.352 + 0.018 * part, -0.545 + 0.150 * part))
                gum += [ball((0.016, 0.015, 0.018), at=at), mirror_of((0.016, 0.015, 0.018), at)]
                teeth.append((at, long))
            gum += bones([(0, 0.358, -0.360), (0, 0.349, -0.450), (0, 0.346, -0.535)], 0.036, 0.012)
            rough_up(merge(gum, soft=0.003, voxel=0.0024, stuff=GUM), 0.0010, 0.010, seed=5)
            for at, long in teeth:
                both(horn([at - Vector((0, 0.004, 0)), at + Vector((long * 0.12, long * 0.5, -long * 0.10)), at + Vector((long * 0.02, long, -long * 0.02))], 0.0032 + long * 0.050, sides=14, stuff=TOOTH))
            tongue = [horn([(0, 0.372, -0.350), (0, 0.386, -0.420), (0, 0.380, -0.490), (0, 0.366, -0.540)], 0.021, tip=0.005, flat=0.5, stuff=GUM)]
            rough_up(tongue[0], 0.0016, 0.009, seed=8)
    with skin("hard"), bone("jaw"):
        # Two bows of bone that meet at the chin.
        bow = bones([(0.078, 0.402, -0.330), (0.070, 0.366, -0.390), (0.046, 0.346, -0.480), (0.010, 0.336, -0.560)], 0.020, 0.012)
        bow += bones([(0.078, 0.402, -0.330), (0.086, 0.372, -0.350), (0.070, 0.350, -0.400)], 0.010, 0.007)
        bow += [mirror(part) for part in bow]
        bow += bones([(0, 0.330, -0.555), (0, 0.330, -0.500), (0, 0.342, -0.400)], 0.012, 0.018)
        under = merge(bow, soft=0.004, voxel=0.0028, stuff=PLATE)
        matters(rough_up(under, 0.0016, 0.014, seed=12), 5)
        for z, long in ((-0.545, 0.022), (-0.505, 0.030), (-0.462, 0.020)):
            both(horn([(0.016, 0.332, z), (0.020, 0.326 - long * 0.5, z + long * 0.15), (0.022, 0.326 - long, z + long * 0.6)], 0.0062, sides=12, stuff=CLAW))


def mirror_of(size, at):
    return ball(size, at=(-at[0], at[1], at[2]))


def legs(names):
    for name, hip, knee, foot, tip in (("front", (0.12, 0.42, -0.18), (0.36, 0.58, -0.33), (0.44, 0.28, -0.50), (0.42, 0.0, -0.56)),
                                       ("mid", (0.13, 0.42, 0.02), (0.46, 0.60, 0.02), (0.62, 0.28, 0.03), (0.66, 0.0, 0.03)),
                                       ("back", (0.12, 0.43, 0.20), (0.38, 0.60, 0.40), (0.50, 0.28, 0.60), (0.54, 0.0, 0.68))):
        if name not in names:
            continue
        hip, knee, foot, tip = (Vector(p) for p in (hip, knee, foot, tip))
        out = Vector((knee.x, 0, knee.z)).normalized()
        up = Vector((0, 1, 0))
        number = {"front": 1, "mid": 2, "back": 3}[name]
        with bone(name + "1.r"):
            # The thigh comes out of soft skin, swells, and has a comb of thorns.
            a, b = hip.lerp(knee, 0.16), hip.lerp(knee, 0.93)
            both(folds(hip.lerp(knee, -0.05), hip.lerp(knee, 0.30), 0.052, 0.034, many=4, stuff=SKIN))
            both(rough_up(segment(a, b, [(0, 0.030), (0.12, 0.036), (0.34, 0.052), (0.72, 0.029), (1, 0.027)], up + out * 0.3, keel=0.34, deep=0.15, bow=0.08, stuff=LEG), 0.0014, 0.016, seed=number))
            for part in thorns(a.lerp(b, 0.05) + up * 0.040, a.lerp(b, 0.95) + up * 0.040, up, 8, 0.042, seed=number, stuff=CLAW):
                both(part)
            for part in bristles(a, b, [ -up, out.cross(up), up.cross(out)], 12, 0.050, seed=number, stuff=SOCKET):
                both(part)
        with bone(name + "2.r"):
            both(folds(knee - (knee - hip).normalized() * 0.030, knee.lerp(foot, 0.09), 0.026, 0.023, many=4, stuff=SKIN))
            # A cap over the knee that ends in a spike.
            both(rough_up(segment(hip.lerp(knee, 0.78) + up * 0.012, knee + out * 0.034 - up * 0.010, [(0, 0.020), (0.35, 0.035), (0.75, 0.034), (1, 0.024)], up + out * 0.4, keel=0.45, bow=0.16, collar=0.30, along=30, stuff=PLATE), 0.0014, 0.012, seed=number + 20))
            for lean, long in ((0.0, 1.0), (0.7, 0.55), (-0.7, 0.55)):
                side = out.cross(up) * lean
                both(horn([knee + up * 0.022 + side * 0.014, knee + out * 0.020 * long + up * (0.022 + 0.040 * long) + side * 0.026,
                           knee + out * 0.066 * long + up * (0.022 + 0.066 * long) + side * 0.030], 0.013 * (0.4 + 0.6 * long), rings=0.15, stuff=CLAW))
            a, b = knee.lerp(foot, 0.05), knee.lerp(foot, 0.95)
            both(rough_up(segment(a, b, [(0, 0.022), (0.10, 0.026), (0.26, 0.038), (0.62, 0.020), (1, 0.017)], out + up * 0.3, keel=0.42, deep=0.15, bow=0.06, stuff=LEG), 0.0012, 0.013, seed=number + 5))
            for part in thorns(a + out * 0.034, b + out * 0.026, out, 9, 0.034, seed=number + 5, lean=1.0, first=0.2, stuff=CLAW):
                both(part)
            for part in bristles(a, b, [-out, out.cross(up), up.cross(out)], 16, 0.046, seed=number + 9, stuff=SOCKET):
                both(part)
        with bone(name + "3.r"):
            both(folds(foot - (foot - knee).normalized() * 0.018, foot.lerp(tip, 0.10), 0.018, 0.018, many=3, stuff=SKIN))
            middle = foot.lerp(tip, 0.45) + out * 0.026
            # A hard sleeve, and the blade that comes out of it.
            both(segment(foot.lerp(tip, 0.02), foot.lerp(tip, 0.30) + out * 0.014, [(0, 0.019), (0.4, 0.026), (1, 0.020)], out, keel=0.4, along=24, stuff=LEG))
            both(horn([foot.lerp(tip, 0.10) + out * 0.004, middle, foot.lerp(tip, 0.78) + out * 0.014, tip], 0.024, rings=0.25, flat=0.50, stuff=CLAW))
            both(horn([foot.lerp(tip, 0.22) - out * 0.010, foot.lerp(tip, 0.34) - out * 0.034, foot.lerp(tip, 0.52) - out * 0.040], 0.010, sides=12, stuff=CLAW))


with asset("skitter", triangles=34000):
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
                rough_up(carapace((wide, high, long), at=(0, y, z), turn=(-lean, 0, 0), ribs=5, lip=0.22, keel=0.13, teeth=0.09, stuff=PLATE), 0.0036, 0.030, seed=i)
                # Smaller plates down its flanks, which slide over each other when it bends.
                for low, (off, drop, size, roll) in enumerate(((0.43, 0.012, 0.60, 48), (0.47, 0.058, 0.46, 76))):
                    if i == 5:
                        continue
                    side = carapace((wide * size, high * 0.42, long * 0.86), at=(wide * off, y - drop + 0.012, z + 0.010 - low * 0.012), turn=(-lean, 0, -roll),
                                    thick=0.006, ribs=3, lip=0.30, teeth=0.10, stuff=PLATE)
                    both(rough_up(side, 0.0022, 0.020, seed=i + 10 * low))
                for x, tall in ((0.0, (0.060, 0.095, 0.120, 0.100, 0.075, 0.050)[i]), (0.055, 0.050)):
                    if i > 4 and x:
                        continue
                    spine = horn([(x, y + high * (0.98 - x * 2.2), z + long * 0.12), (x * 1.08, y + high + tall * 0.55 - x * 0.3, z + long * 0.28),
                                  (x * 1.15, y + high + tall * 0.95 - x * 0.35, z + long * 0.62)], 0.017 - x * 0.09, rings=0.15, stuff=CLAW)
                    if x:
                        mirror(spine)
        # A tail that ends in a sting.
        with bone("rear"):
            line = [Vector((0, 0.535 + part * 0.105 + part * part * 0.03, 0.530 + part * 0.125)) for part in (0, 0.22, 0.44, 0.66, 0.88, 1.1)]
            for i, (a, b) in enumerate(zip(line, line[1:])):
                wide = 0.046 - i * 0.0062
                rough_up(segment(a, b + (b - a) * 0.25, [(0, wide * 0.72), (0.5, wide), (1, wide * 0.86)], (0, 1, -0.6), keel=0.40, collar=0.30, along=26, stuff=PLATE),
                         0.0014, 0.012, seed=i)
                thorns(a + Vector((0, wide, 0)), b + Vector((0, wide * 0.9, 0)), (0, 1, 0.2), 2, 0.030 - i * 0.003, seed=i, stuff=CLAW)
            both(horn([(0.012, 0.655, 0.655), (0.031, 0.690, 0.690), (0.034, 0.728, 0.690)], 0.007, stuff=CLAW))
            horn([(0, 0.650, 0.655), (0, 0.700, 0.690), (0, 0.765, 0.680), (0, 0.800, 0.635)], 0.017, rings=0.15, stuff=CLAW)
    skull()
    mouth()

    with skin("legs"):
        legs(("front", "mid", "back"))


# The two front legs again, finer, for the one who is it.
with asset("skitter-own", triangles=9000):
    with bone("front1.r"):
        # It comes from behind and below the eye, so that nobody looks at the end of it.
        hip, out = Vector((0.115, 0.250, 0.060)), Vector((0.19, 0.462, -0.222))
        up = Vector((0, 1, 0))
        thigh = segment(hip, out, [(0, 0.052), (0.35, 0.060), (0.75, 0.054), (1, 0.040)], up, keel=0.3, along=30, stuff=LEG)
        both(rough_up(thigh, 0.0018, 0.014, seed=2))
        for i, part in enumerate((0.42, 0.60, 0.78)):
            both(carapace((0.112 - i * 0.010, 0.050, 0.105), at=hip.lerp(out, part) + up * 0.020, turn=(38, 160, 0), ribs=4, lip=0.22, stuff=PLATE))
        for part in thorns(hip.lerp(out, 0.40) + up * 0.055, hip.lerp(out, 0.98) + up * 0.045, up, 6, 0.036, seed=4, stuff=CLAW):
            both(part)
    legs(("front",))
