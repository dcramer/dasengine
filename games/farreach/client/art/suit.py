"""The space suit that everyone wears outside. Bones and spots are in suit.model. Players and the crew give it a colour."""

from das_art import *

skeleton("../models/suit.model")
wear_size(0.55)

# Only the hard shell takes the colour of whoever wears it.
CLOTH = keeps(cloth((0.62, 0.62, 0.60), dirt=0.5, thread=0.0030))
SHELL = paint((0.66, 0.67, 0.67), rough=0.40, wear=0.40, dirt=0.45, primer=(0.30, 0.28, 0.26))
DARK = keeps(plastic((0.030, 0.032, 0.036), rough=0.62))
RUBBER = keeps(plastic((0.018, 0.018, 0.020), rough=0.80, grain=0.0008))
STEEL = bare((0.46, 0.46, 0.48), rough=0.30)
STRAP = keeps(cloth((0.045, 0.047, 0.052), dirt=0.3, thread=0.0022))
VISOR = keeps(glass((0.62, 0.33, 0.06), rough=0.07, metal=1.0))
LIGHT = keeps(light((0.55, 0.85, 1.0)))


def both(part):
    mirror(part)
    return part


for name, triangles, helmet in (("suit", 38000, True), ("suit-open", 30000, False)):
    with asset(name, triangles=triangles):
        with bone("soft"):
            # The body under the cloth, then the cloth itself.
            forms = [ball((0.37, 0.27, 0.29), at=(0, 0.985, 0.01)), limb((0, 1.03, 0.01), (0, 1.27, 0.02), 0.150, 0.165),
                     limb((-0.08, 1.38, 0.02), (0.08, 1.38, 0.02), 0.165), limb((0, 1.45, 0.02), (0, 1.55, 0.01), 0.115, 0.095)]
            for x in (1, -1):
                forms += [limb((x * 0.07, 1.445, 0.02), (x * 0.215, 1.460, 0.02), 0.100, 0.088),
                          limb((x * 0.225, 1.460, 0.02), (x * 0.4312, 1.266, 0.03), 0.084, 0.066),
                          limb((x * 0.4312, 1.266, 0.03), (x * 0.580, 1.103, 0.005), 0.066, 0.052),
                          limb((x * 0.105, 0.95, 0.005), (x * 0.12, 0.53, -0.008), 0.106, 0.080),
                          limb((x * 0.12, 0.53, -0.008), (x * 0.125, 0.17, 0.028), 0.080, 0.066)]
            suit = merge(forms, soft=0.012, voxel=0.0085, stuff=CLOTH)
            hold = [((0, 1.09, 0.01), 0.175), ((0, 1.55, 0.01), 0.13), ((0, 1.36, -0.12), 0.10), ((0, 1.36, 0.14), 0.14)]
            for x in (1, -1):
                hold += [((x * 0.563, 1.121, 0.006), 0.065), ((x * 0.125, 0.22, 0.03), 0.085), ((x * 0.335, 1.359, 0.025), 0.035),
                         ((x * 0.436, 1.262, 0.030), 0.030), ((x * 0.12, 0.53, -0.07), 0.055)]
            fold(suit, grow=0.10, hold=hold)

        with skin("top"), bone("chest"):
            # A stiff yoke, the box with the life support, and straps.
            pack = box((0.42, 0.55, 0.19), at=(0, 1.335, 0.258), round=0.060, steps=5, stuff=SHELL)
            cut(pack, box((0.26, 0.30, 0.03), at=(0, 1.37, 0.352), round=0.012))
            box((0.235, 0.275, 0.018), at=(0, 1.37, 0.345), round=0.006, stuff=DARK)
            for i in range(8):
                box((0.19, 0.010, 0.012), at=(0, 1.275 + i * 0.0265, 0.356), round=0.003, stuff=DARK)
            for y in (1.525, 1.185):
                groove([(-0.21, y, 0.353), (0.21, y, 0.353)], (0, 0, 1), on=pack, wide=0.003, deep=0.003)
            bolts([(x, y, 0.353) for x in (-0.165, 0.165) for y in (1.555, 1.155)], (0, 0, 1), on=pack, size=0.0075, kind="socket")
            words("LIFE SUPPORT", at=(0, 1.205, 0.353), facing=(0, 0, 1), on=pack, high=0.017, color=(0.05, 0.05, 0.055))
            for x in (1, -1):
                lathe([(0.0, 0.0), (0.030, 0.006), (0.040, 0.024), (0.040, 0.300), (0.030, 0.318), (0.0, 0.324)], at=(x * 0.225, 1.17, 0.262), sides=28, stuff=SHELL)
                for y in (1.225, 1.425):
                    ring(0.0405, 0.0055, at=(x * 0.225, y, 0.262), stuff=STEEL)
                tube(0.013, 0.05, at=(x * 0.225, 1.508, 0.262), round=0.003, sides=20, stuff=STEEL)
                hose([(x * 0.225, 1.53, 0.262), (x * 0.215, 1.585, 0.215), (x * 0.175, 1.585, 0.12), (x * 0.135, 1.560, 0.06)], 0.013, sides=16, stuff=RUBBER)
                tube(0.028, 0.034, at=(x * 0.10, 1.058, 0.235), round=0.006, sides=24, stuff=STEEL)
            box((0.05, 0.02, 0.014), at=(0.13, 1.585, 0.345), round=0.004, stuff=LIGHT)
            # In front: a panel with a screen, knobs and hoses.
            front = box((0.255, 0.165, 0.080), at=(0, 1.330, -0.178), round=0.020, steps=4, stuff=SHELL)
            cut(front, box((0.135, 0.060, 0.02), at=(-0.038, 1.355, -0.218), round=0.006))
            box((0.123, 0.048, 0.008), at=(-0.038, 1.355, -0.2125), round=0.002, stuff=glass())
            for i in range(3):
                box((0.030 - i * 0.006, 0.0045, 0.003), at=(-0.075 + i * 0.002, 1.368 - i * 0.012, -0.2172), round=0.0008, steps=1, stuff=LIGHT)
            for i, y in enumerate((1.372, 1.338)):
                knob = lathe([(0.0165, 0), (0.0165, 0.010), (0.0135, 0.016), (0, 0.016)], at=(0.075, y, -0.217), turn=(-90, 0, 0), sides=24, stuff=DARK)
                box((0.004, 0.022, 0.006), at=(0.075, y, -0.2335), turn=(0, 0, 35 - i * 60), round=0.001, stuff=STEEL)
            for i in range(5):
                box((0.020, 0.013, 0.008), at=(-0.084 + i * 0.030, 1.292, -0.2185), round=0.003, stuff=(DARK, DARK, paint((0.7, 0.12, 0.05)), DARK, DARK)[i])
            bolts([(x, y, -0.218) for x in (-0.112, 0.112) for y in (1.265, 1.395)], (0, 0, -1), on=front, size=0.005, kind="socket")
            for x in (1, -1):
                hose([(x * 0.105, 1.270, -0.195), (x * 0.150, 1.215, -0.205), (x * 0.200, 1.215, -0.090), (x * 0.205, 1.250, 0.060), (x * 0.180, 1.270, 0.175)], 0.0135, sides=16, stuff=RUBBER)
                tube(0.018, 0.022, at=(x * 0.105, 1.275, -0.196), turn=(25, 0, -x * 25), round=0.004, sides=24, stuff=STEEL)
                # Straps over the shoulders.
                for i, (a, b) in enumerate([((0.100, 1.400, -0.170), (0.112, 1.500, -0.125)), ((0.112, 1.500, -0.125), (0.120, 1.575, 0.010)), ((0.120, 1.575, 0.010), (0.122, 1.560, 0.130))]):
                    a, b = Vector((x * a[0], *a[1:])), Vector((x * b[0], *b[1:]))
                    strap = box((0.046, (b - a).length + 0.018, 0.010), round=0.003, stuff=STRAP)
                    way = (b - a).normalized()
                    right = Vector((1, 0, 0))
                    out = right.cross(way).normalized()
                    strap.matrix_world = Matrix.Translation((a + b) / 2) @ Matrix((way.cross(out), way, out)).transposed().to_4x4()
                box((0.058, 0.034, 0.018), at=(x * 0.106, 1.450, -0.157), turn=(-24, 0, 0), round=0.005, stuff=STEEL)

        with skin("top"), bone("neck"):
            lathe([(0.150, 0.0), (0.158, 0.008), (0.158, 0.030), (0.146, 0.044), (0.120, 0.044), (0.120, 0.0), (0.150, 0.0)], at=(0, 1.545, 0.005), turn=(-5, 0, 0), sides=48, stuff=STEEL)
            for i in range(10):
                a = i * math.tau / 10
                box((0.030, 0.018, 0.012), at=(0.158 * math.sin(a), 1.565 + 0.012 * math.cos(a), 0.005 + 0.158 * math.cos(a)), turn=(0, math.degrees(a), 0), round=0.003, stuff=DARK)

        if helmet:
            with skin("head"), bone("head"):
                globe = ball((0.335, 0.335, 0.355), at=(0, 1.737, 0.008), sides=56, stuff=SHELL)
                # The opening is an oval that goes around to the sides.
                tool = ball((0.305, 0.205, 0.30), at=(0, 1.733, -0.150), sides=40)
                cut(globe, tool, round=0.005, steps=3)
                ball((0.316, 0.300, 0.330), at=(0, 1.735, 0.002), sides=56, stuff=VISOR)
                for x in (1, -1):
                    cup = lathe([(0.055, 0), (0.055, 0.018), (0.045, 0.030), (0, 0.030)], at=(x * 0.150, 1.735, 0.030), turn=(0, 0, -x * 90), sides=36, stuff=SHELL)
                    lathe([(0.030, 0), (0.030, 0.006), (0.024, 0.010), (0, 0.010)], at=(x * 0.179, 1.735, 0.030), turn=(0, 0, -x * 90), sides=28, stuff=DARK)
                    lamp = box((0.052, 0.042, 0.090), at=(x * 0.115, 1.853, -0.050), turn=(-8, 0, -x * 34), round=0.012, steps=3, stuff=DARK)
                    lathe([(0.0, 0.0), (0.0165, 0.0), (0.0165, 0.006), (0, 0.009)], at=(x * 0.114, 1.8475, -0.0945), turn=(-98, 0, 0), sides=24, stuff=LIGHT)
                groove([(-0.09, 1.70, 0.170), (0.09, 1.70, 0.170)], (0, 0, 1), on=globe, wide=0.002, deep=0.002)
                hose([(0.10, 1.63, 0.125), (0.0, 1.61, 0.180), (-0.10, 1.63, 0.125)], 0.010, sides=14, stuff=RUBBER)
        else:
            with skin("top"), bone("neck"):
                # Something soft around the neck, inside of the ring.
                for i in range(4):
                    ring(0.112 - i * 0.011, 0.013, at=(0, 1.578 + i * 0.008, 0.012), turn=(-5 + i * 2, 0, 0), stuff=STRAP)

        with skin("limbs"):
            with bone("hips"):
                belt = lathe([(0.176, 0), (0.183, 0.006), (0.183, 0.044), (0.176, 0.050), (0.150, 0.050), (0.150, 0), (0.176, 0)], at=(0, 1.055, 0.012), sides=48, stuff=STRAP)
                box((0.070, 0.056, 0.020), at=(0, 1.080, -0.176), round=0.006, stuff=STEEL)
                for x in (1, -1):
                    pouch = box((0.085, 0.105, 0.052), at=(x * 0.135, 1.030, -0.135), turn=(0, -x * 42, 0), round=0.012, steps=3, stuff=STRAP)
                    box((0.089, 0.040, 0.057), at=(x * 0.135, 1.068, -0.135), turn=(0, -x * 42, 0), round=0.010, steps=3, stuff=STRAP)
            with bone("arm.r"):
                pad = ball((0.235, 0.225, 0.235), at=(0.262, 1.478, 0.02), turn=(0, 0, 40), sides=40, stuff=SHELL)
                cut(pad, box((0.4, 0.3, 0.4), at=(0.262 - 0.125, 1.478 - 0.105, 0.02), turn=(0, 0, 50), round=0), round=0.005)
                both(pad)
                both(band(0.080, 0.030, 0.007, at=(0.345, 1.350, 0.025), turn=(0, 0, 46), stuff=STRAP))
            with bone("fore.r"):
                both(ball((0.120, 0.150, 0.105), at=(0.448, 1.262, 0.075), turn=(0, 0, 43), sides=28, stuff=SHELL))
                both(lathe([(0.060, 0), (0.064, 0.005), (0.064, 0.030), (0.058, 0.036), (0.045, 0.036), (0.045, 0), (0.060, 0)], at=(0.548, 1.137, 0.008), turn=(0, 0, -137.5), sides=36, stuff=STEEL))
                box((0.055, 0.095, 0.020), at=(0.532, 1.215, -0.030), turn=(0, 40, 42), round=0.006, stuff=DARK)
            with bone("hand.r"):
                glove = [ball((0.080, 0.105, 0.095), at=(0.6120, 1.066, -0.008), turn=(0, 0, 41)), limb((0.575, 1.108, 0.003), (0.605, 1.076, -0.004), 0.045, 0.042)]
                for z in (-0.036, -0.012, 0.012, 0.034):
                    glove += [limb((0.628, 1.045, z - 0.006), (0.656, 1.010, z - 0.014), 0.0150, 0.0140), limb((0.656, 1.010, z - 0.014), (0.660, 0.978, z - 0.026), 0.0138, 0.0120)]
                glove += [limb((0.600, 1.060, -0.045), (0.612, 1.028, -0.066), 0.0165, 0.0150), limb((0.612, 1.028, -0.066), (0.628, 1.004, -0.070), 0.0148, 0.0130)]
                both(merge(glove, soft=0.003, voxel=0.0036, stuff=RUBBER))
                both(box((0.056, 0.050, 0.070), at=(0.640, 1.078, -0.006), turn=(0, 0, 41), round=0.014, steps=3, stuff=DARK))
            with bone("leg.r"):
                both(box((0.030, 0.165, 0.115), at=(0.222, 0.800, 0.0), turn=(0, 0, 2), round=0.012, steps=3, stuff=STRAP))
                both(box((0.036, 0.062, 0.121), at=(0.223, 0.856, 0.0), turn=(0, 0, 2), round=0.010, steps=3, stuff=STRAP))
                both(band(0.108, 0.040, 0.006, at=(0.113, 0.780, 0.0), stuff=STRAP))
            with bone("shin.r"):
                knee = ball((0.150, 0.185, 0.130), at=(0.122, 0.530, -0.050), sides=32, stuff=SHELL)
                cut(knee, box((0.3, 0.3, 0.12), at=(0.122, 0.530, 0.020), round=0), round=0.004)
                both(knee)
                boot = merge([limb((0.125, 0.235, 0.032), (0.125, 0.110, 0.036), 0.080, 0.080), limb((0.125, 0.180, 0.030), (0.125, 0.200, 0.030), 0.084)], soft=0.008, voxel=0.007, stuff=SHELL)
                both(boot)
                both(band(0.080, 0.028, 0.012, at=(0.125, 0.262, 0.031), stuff=DARK))
                for y in (0.215, 0.160):
                    both(band(0.0825, 0.024, 0.006, at=(0.125, y, 0.033), stuff=STRAP))
                    both(box((0.034, 0.026, 0.012), at=(0.125, y, -0.055), round=0.004, stuff=STEEL))
            with bone("foot.r"):
                toe = merge([limb((0.125, 0.085, 0.060), (0.132, 0.068, -0.110), 0.074, 0.060), ball((0.150, 0.120, 0.150), at=(0.125, 0.085, 0.055))], soft=0.010, voxel=0.007, stuff=SHELL)
                cut(toe, box((0.3, 0.08, 0.5), at=(0.13, 0.0, -0.03), round=0), round=0.002, steps=1)
                both(toe)
                sole = plate([(0.062, 0.128), (0.188, 0.128), (0.206, 0.040), (0.206, -0.100), (0.184, -0.166), (0.132, -0.186), (0.080, -0.166), (0.056, -0.100), (0.046, 0.040)], 0.046, at=(0, 0.024, 0), along="Y", round=0.009, steps=3, stuff=RUBBER)
                for i in range(6):
                    cut(sole, box((0.3, 0.014, 0.014), at=(0.13, 0.002, 0.095 - i * 0.048), round=0), round=0.002, steps=1)
                both(sole)
