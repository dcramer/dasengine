"""A warden in armour over a cold-weather suit, with a lamp on the left shoulder. Bones and spots are in warden.model. The
second model is only the arms, finer, for the one who wears them."""

from das_armour import *
from das_art import *

skeleton("../models/warden.model")
wear_size(0.5)

CLOTH = cloth((0.085, 0.100, 0.112), dirt=0.45, thread=0.0026)
PLATE = paint((0.150, 0.170, 0.165), rough=0.42, wear=0.62, dirt=0.60, primer=(0.10, 0.095, 0.09))
BAND = paint((0.62, 0.22, 0.030), rough=0.42, wear=0.65, dirt=0.5, primer=(0.30, 0.30, 0.28))
DARK = plastic((0.022, 0.024, 0.027), rough=0.58)
RUBBER = plastic((0.014, 0.014, 0.016), rough=0.80, grain=0.0008)
STEEL = bare((0.40, 0.40, 0.42), rough=0.32)
STRAP = cloth((0.030, 0.033, 0.037), dirt=0.35, thread=0.0020)
VISOR = glass((0.012, 0.022, 0.030), rough=0.06)
LIGHT = light((0.75, 0.90, 1.0))
GLOW = light((0.20, 0.75, 1.0))


def both(part):
    mirror(part)
    return part


def sleeves(voxel):
    """The cloth of both arms, to be hung on them."""
    return [limb(a, b, r, s) for x in (1, -1) for a, b, r, s in (
        ((x * 0.225, 1.462, 0.02), (x * 0.4212, 1.276, 0.03), 0.082, 0.063),
        ((x * 0.4212, 1.276, 0.03), (x * 0.578, 1.105, 0.005), 0.063, 0.050))]


SEAMS = [((x * 0.563, 1.121, 0.006), 0.060) for x in (1, -1)] + [((x * 0.325, 1.366, 0.025), 0.035) for x in (1, -1)] \
    + [((x * 0.428, 1.270, 0.030), 0.030) for x in (1, -1)]


def armour_of_arms(fine):
    with bone("arm.r"):
        # Three plates that slide over each other when the arm goes up.
        a, out = (0.205, 1.496, 0.018), (0.70, 0.72, 0.0)
        both(shell(a, (0.292, 1.4055, 0.0227), [(0, 0.070, 0.066, -60, 60), (0.16, 0.098, 0.100, -78, 78), (0.55, 0.110, 0.113, -88, 88), (1, 0.110, 0.112, -80, 80)], front=out, thick=0.007, ridge=0.004, stuff=PLATE))
        both(shell((0.275, 1.423, 0.022), (0.328, 1.368, 0.025), [(0, 0.101, 0.102, -82, 82), (0.6, 0.103, 0.105, -84, 84), (1, 0.101, 0.103, -70, 70)], front=out, thick=0.006, along=8, stuff=PLATE))
        both(shell((0.314, 1.383, 0.024), (0.366, 1.329, 0.027), [(0, 0.092, 0.093, -78, 78), (0.6, 0.094, 0.096, -78, 78), (1, 0.090, 0.092, -56, 56)], front=out, thick=0.006, along=8, stuff=DARK))
        both(shell((0.236, 1.464, 0.020), (0.274, 1.424, 0.022), [(0, 0.112, 0.118, -26, 26), (1, 0.116, 0.121, -26, 26)], front=out, thick=0.006, along=6, stuff=BAND))
        both(band(0.076, 0.026, 0.006, at=(0.372, 1.323, 0.027), turn=(0, 0, 46), stuff=STRAP))
        both(box((0.012, 0.030, 0.034), at=(0.405, 1.388, 0.025), turn=(0, 0, 46), round=0.003, stuff=STEEL))
    with bone("fore.r"):
        both(shell((0.392, 1.306, 0.030), (0.462, 1.234, 0.026), [(0, 0.040, 0.066, -44, 44), (0.3, 0.064, 0.090, -66, 66), (0.7, 0.064, 0.090, -66, 66), (1, 0.040, 0.066, -44, 44)], front=(0.25, 0.25, 1), thick=0.006, ridge=0.005, stuff=PLATE))
        both(shell((0.408, 1.290, 0.030), (0.446, 1.250, 0.028), [(0, 0.066, 0.095, -26, 26), (1, 0.066, 0.095, -26, 26)], front=(0.25, 0.25, 1), thick=0.006, along=6, stuff=DARK))
        # A shell around the lower arm, with a slot, bolts and a strap.
        fore = [(0, 0.058, 0.060, -84, 84), (0.12, 0.062, 0.065, -112, 112), (0.8, 0.071, 0.075, -118, 118), (1, 0.070, 0.073, -96, 96)]
        both(shell((0.563, 1.1205, 0.006), (0.470, 1.222, 0.021), fore, front=(0.74, 0.68, 0), thick=0.006, across=36, stuff=PLATE))
        both(shell((0.553, 1.1315, 0.008), (0.488, 1.2025, 0.018), [(0, 0.067, 0.071, -40, 40), (0.2, 0.069, 0.073, -56, 56), (1, 0.076, 0.081, -60, 60)], front=(0.74, 0.68, 0), thick=0.006, stuff=PLATE))
        both(box((0.012, 0.066, 0.026), at=(0.5780, 1.2165, 0.0), turn=(0, 0, 42.5), round=0.003, stuff=DARK))
        for i in range(3):
            both(box((0.006, 0.010, 0.018), at=(0.5980 - i * 0.0140, 1.2060 + i * 0.0150, 0.0), turn=(0, 0, 42.5), round=0.002, stuff=GLOW))
        for along in (0.028, 0.112):
            a = math.radians(42.5)
            at = Vector((0.557 - math.sin(a) * along, 1.127 + math.cos(a) * along, 0.008))
            both(band(0.0725 if along > 0.1 else 0.067, 0.020, 0.005, at=at, turn=(0, 0, 42.5), stuff=STRAP))
            both(box((0.014, 0.026, 0.030), at=at + Vector((0.050, 0.046, -0.030)), turn=(0, 40, 42.5), round=0.003, stuff=STEEL))
    with bone("hand.r"):
        glove = [ball((0.074, 0.100, 0.092), at=(0.6120, 1.066, -0.008), turn=(0, 0, 41)), limb((0.572, 1.112, 0.003), (0.603, 1.078, -0.004), 0.043, 0.040)]
        for z in (-0.036, -0.012, 0.012, 0.034):
            glove += [limb((0.628, 1.045, z - 0.006), (0.654, 1.012, z - 0.014), 0.0138, 0.0128), limb((0.654, 1.012, z - 0.014), (0.6585, 0.981, z - 0.025), 0.0128, 0.0112)]
        glove += [limb((0.600, 1.060, -0.045), (0.612, 1.028, -0.066), 0.0158, 0.0142), limb((0.612, 1.028, -0.066), (0.628, 1.004, -0.070), 0.0142, 0.0124)]
        both(merge(glove, soft=0.0026, voxel=fine, stuff=RUBBER))
        both(box((0.016, 0.052, 0.072), at=(0.6460, 1.0850, -0.006), turn=(0, 0, 41), round=0.006, steps=3, stuff=PLATE))
        for z in (-0.038, -0.014, 0.010, 0.032):
            both(box((0.012, 0.024, 0.019), at=(0.6560, 1.0400, z - 0.009), turn=(0, 0, 36), round=0.004, steps=2, stuff=DARK))
        both(ring(0.047, 0.008, at=(0.586, 1.096, 0.002), turn=(0, 0, 42.5), stuff=DARK))


with asset("arms", triangles=22000):
    with bone("soft"):
        fold(merge(sleeves(0), soft=0.008, voxel=0.0055, stuff=CLOTH), grow=0.055, stiff=3, smooth=8, hold=SEAMS)
    with skin("plates"):
        armour_of_arms(0.0028)


with asset("warden", triangles=64000):
    with bone("soft"):
        forms = [ball((0.350, 0.260, 0.270), at=(0, 0.985, 0.01)), limb((0, 1.03, 0.01), (0, 1.27, 0.02), 0.138, 0.148),
                 limb((-0.085, 1.39, 0.02), (0.085, 1.39, 0.02), 0.144), limb((0, 1.45, 0.02), (0, 1.60, 0.01), 0.095, 0.075)] + sleeves(0)
        for x in (1, -1):
            forms += [limb((x * 0.07, 1.447, 0.02), (x * 0.215, 1.462, 0.02), 0.090, 0.082),
                      limb((x * 0.104, 0.95, 0.005), (x * 0.115, 0.53, -0.004), 0.112, 0.086), limb((x * 0.115, 0.53, -0.004), (x * 0.119, 0.36, 0.022), 0.084, 0.082), limb((x * 0.119, 0.36, 0.022), (x * 0.120, 0.17, 0.028), 0.082, 0.064)]
        hold = SEAMS + [((0, 1.07, 0.01), 0.17), ((0, 1.58, 0.01), 0.10), ((0, 1.36, -0.12), 0.12), ((0, 1.36, 0.14), 0.14)]
        for x in (1, -1):
            hold += [((x * 0.12, 0.22, 0.03), 0.08), ((x * 0.117, 0.53, -0.06), 0.055), ((x * 0.115, 0.70, 0.0), 0.04)]
        fold(merge(forms, soft=0.012, voxel=0.0085, stuff=CLOTH), grow=0.13, stiff=1.6, smooth=5, hold=hold)

    with skin("trunk"):
        with bone("chest"):
            # Breast plate in three parts, which overlap.
            low, top = (0, 1.292, 0.012), (0, 1.512, 0.014)
            breast = [(0, 0.176, 0.158, -50, 50), (0.10, 0.190, 0.168, -64, 64), (0.45, 0.206, 0.178, -70, 70), (0.80, 0.202, 0.166, -56, 56), (1, 0.188, 0.142, -34, 34)]
            shell(low, top, breast, thick=0.008, square=2.5, across=44, along=20, stuff=PLATE)
            # Two raised halves with a gap between them.
            for x in (1, -1):
                half = [(0, 0.200, 0.184, 6, 40), (0.2, 0.208, 0.188, 5, 52), (0.7, 0.212, 0.182, 5, 54), (1, 0.206, 0.166, 7, 36)]
                half = half if x > 0 else [(p, w, f, -last, -first) for p, w, f, first, last in half]
                plate_ = shell((0, 1.372, 0.013), (0, 1.492, 0.014), half, thick=0.009, square=2.5, across=26, stuff=PLATE)
                groove([(x * 0.060, 1.398, -0.18), (x * 0.150, 1.410, -0.13)], (x * 0.4, 0, -1), on=plate_, wide=0.004, deep=0.004)
                bolts([(x * 0.036, y, -0.180) for y in (1.392, 1.470)], (0, 0, -1), on=plate_, size=0.007, kind="socket")
            box((0.020, 0.110, 0.014), at=(0, 1.430, -0.170), turn=(-5, 0, 0), round=0.004, stuff=DARK)
            # The belly bends, so it has strips.
            for i, y in enumerate((1.246, 1.204, 1.162)):
                shell((0, y, 0.014), (0, y + 0.058, 0.014), [(0, 0.163 - i * 0.003, 0.163 - i * 0.003, -50, 50), (0.4, 0.168 - i * 0.003, 0.169 - i * 0.003, -64, 64), (1, 0.163 - i * 0.003, 0.163 - i * 0.003, -60, 60)], thick=0.007, square=2.3, along=6, stuff=PLATE if i == 0 else DARK)
            shell((0, 1.285, 0.018), (0, 1.505, 0.018), [(0, 0.170, 0.150, -58, 58), (0.5, 0.204, 0.166, -66, 66), (1, 0.184, 0.140, -44, 44)], front=(0, 0, 1), thick=0.008, square=2.5, stuff=PLATE)
            # The plate before the throat.
            shell((0, 1.488, 0.012), (0, 1.578, 0.004), [(0, 0.150, 0.150, -56, 56), (0.5, 0.128, 0.132, -76, 76), (1, 0.122, 0.124, -70, 70)], thick=0.007, along=8, stuff=PLATE)
            for x in (1, -1):
                for y in (1.255,):
                    pouch = box((0.074, 0.094, 0.044), at=(x * 0.082, y - 0.010, -0.164), turn=(-3, -x * 12, 0), round=0.010, steps=3, stuff=STRAP)
                    box((0.078, 0.036, 0.049), at=(x * 0.082, y + 0.022, -0.165), turn=(-3, -x * 12, 0), round=0.008, steps=3, stuff=STRAP)
                    box((0.016, 0.020, 0.010), at=(x * 0.084, y + 0.004, -0.192), turn=(0, -x * 12, 0), round=0.003, stuff=STEEL)
                for a, b in (((0.105, 1.500, -0.140), (0.115, 1.565, -0.020)), ((0.115, 1.565, -0.020), (0.115, 1.540, 0.120))):
                    a, b = Vector((x * a[0], *a[1:])), Vector((x * b[0], *b[1:]))
                    strap = box((0.050, (b - a).length + 0.016, 0.012), round=0.003, stuff=STRAP)
                    way = (b - a).normalized()
                    out = Vector((1, 0, 0)).cross(way).normalized()
                    strap.matrix_world = Matrix.Translation((a + b) / 2) @ Matrix((way.cross(out), way, out)).transposed().to_4x4()
            badge = box((0.080, 0.032, 0.014), at=(0.100, 1.448, -0.176), turn=(-6, -24, 0), round=0.004, stuff=BAND)
            words("W 07", at=(0.1030, 1.4485, -0.1835), facing=(0.44, 0.10, -1), on=badge, high=0.020, color=(0.02, 0.02, 0.02))
            # The pack: cells, two bottles, a grille and an aerial.
            pack = box((0.290, 0.360, 0.110), at=(0, 1.365, 0.195), round=0.030, steps=4, stuff=PLATE)
            cut(pack, box((0.150, 0.130, 0.03), at=(0, 1.430, 0.252), round=0.008), round=0.003)
            box((0.140, 0.120, 0.016), at=(0, 1.430, 0.243), round=0.004, stuff=DARK)
            for i in range(6):
                box((0.120, 0.008, 0.010), at=(0, 1.383 + i * 0.019, 0.252), turn=(25, 0, 0), round=0.002, stuff=DARK)
            groove([(-0.145, 1.310, 0.250), (0.145, 1.310, 0.250)], (0, 0, 1), on=pack, wide=0.003, deep=0.003)
            words("COLD UNIT", at=(0, 1.280, 0.250), facing=(0, 0, 1), on=pack, high=0.018, color=(0.03, 0.03, 0.03))
            bolts([(x, y, 0.250) for x in (-0.120, 0.120) for y in (1.215, 1.335, 1.515)], (0, 0, 1), on=pack, size=0.007, kind="socket")
            for x in (1, -1):
                lathe([(0.0, 0.0), (0.024, 0.005), (0.031, 0.020), (0.031, 0.250), (0.022, 0.270), (0.010, 0.275), (0.010, 0.292), (0.0, 0.292)], at=(x * 0.070, 1.170, 0.262), sides=28, stuff=BAND if x > 0 else STEEL)
                for y in (1.215, 1.385):
                    band(0.0315, 0.014, 0.004, at=(x * 0.070, y, 0.262), stuff=DARK)
                hose([(x * 0.070, 1.455, 0.262), (x * 0.090, 1.520, 0.262), (x * 0.115, 1.555, 0.190), (x * 0.090, 1.590, 0.110), (x * 0.060, 1.620, 0.085)], 0.0095, sides=14, stuff=RUBBER)
            tube(0.003, 0.26, at=(-0.125, 1.640, 0.215), sides=10, round=0.001, stuff=DARK)
            tube(0.009, 0.05, at=(-0.125, 1.545, 0.215), sides=16, stuff=STEEL)
            # The lamp.
            lamp = box((0.068, 0.058, 0.096), at=(-0.190, 1.592, -0.018), round=0.012, steps=3, stuff=DARK)
            for i in range(4):
                box((0.074, 0.006, 0.050), at=(-0.190, 1.576 + i * 0.011, 0.005), round=0.002, stuff=DARK)
            lathe([(0.021, 0), (0.029, 0.004), (0.031, 0.022), (0.026, 0.024), (0.023, 0.010), (0.021, 0.0)], at=(-0.190, 1.592, -0.062), turn=(-90, 0, 0), sides=32, stuff=STEEL)
            lathe([(0.0, 0.0), (0.0235, 0.0), (0.0235, 0.006), (0.0, 0.010)], at=(-0.190, 1.592, -0.066), turn=(-90, 0, 0), sides=28, stuff=LIGHT)
            box((0.030, 0.050, 0.040), at=(-0.180, 1.555, 0.0), round=0.006, stuff=STEEL)
        with bone("hips"):
            lathe([(0.166, 0), (0.173, 0.006), (0.173, 0.046), (0.166, 0.052), (0.140, 0.052), (0.140, 0), (0.166, 0)], at=(0, 1.040, 0.012), sides=48, stuff=STRAP)
            box((0.060, 0.056, 0.020), at=(0, 1.066, -0.166), round=0.005, stuff=STEEL)
            box((0.130, 0.110, 0.030), at=(0, 0.968, -0.138), turn=(6, 0, 0), round=0.012, steps=3, stuff=PLATE)
            for x in (1, -1):
                # Skirts over the hips.
                for i, more in enumerate((0.0, 0.007)):
                    shell((x * 0.088, 1.030 - i * 0.052, 0.004), (x * 0.112, 0.960 - i * 0.052, 0.002), [(0, 0.122 + more, 0.128 + more, -40, 40), (0.6, 0.126 + more, 0.133 + more, -46, 46), (1, 0.124 + more, 0.132 + more, -34, 34)], front=(x * 0.55, 0, -1), thick=0.007, along=8, stuff=PLATE)
                both_side = box((0.056, 0.130, 0.120), at=(x * 0.186, 0.985, 0.010), turn=(0, 0, x * 5), round=0.014, steps=3, stuff=STRAP)
                box((0.062, 0.044, 0.126), at=(x * 0.187, 1.028, 0.010), turn=(0, 0, x * 5), round=0.010, steps=3, stuff=STRAP)
                box((0.095, 0.090, 0.050), at=(x * 0.085, 1.010, 0.165), turn=(0, x * 14, 0), round=0.012, steps=3, stuff=STRAP)

    with skin("head"):
        with bone("neck"):
            lathe([(0.100, 0.0), (0.116, 0.010), (0.118, 0.040), (0.102, 0.056), (0.080, 0.056), (0.080, 0.0), (0.100, 0.0)], at=(0, 1.530, 0.005), turn=(-8, 0, 0), sides=44, stuff=DARK)
        with bone("head"):
            # A helmet with a brow, cheeks and a mask with two filters.
            helmet = ball((0.262, 0.274, 0.302), at=(0, 1.745, 0.012), sides=64, stuff=PLATE)
            cut(helmet, box((0.226, 0.078, 0.17), at=(0, 1.742, -0.140), round=0.026, steps=4), round=0.003)
            groove([(0, 1.885, -0.040), (0, 1.880, 0.060), (0, 1.830, 0.130)], (0, 1, 0.3), on=helmet, wide=0.003, deep=0.003)
            ball((0.232, 0.145, 0.240), at=(0, 1.740, -0.012), sides=48, stuff=VISOR)
            box((0.034, 0.022, 0.200), at=(0, 1.8745, 0.015), turn=(1, 0, 0), round=0.007, steps=3, stuff=BAND)
            # Brow, cheeks and neck are plates of their own.
            brow = [(0, 0.142, 0.176, -66, 66), (0.35, 0.143, 0.182, -78, 78), (1, 0.128, 0.150, -58, 58)]
            shell((0, 1.776, 0.006), (0, 1.838, 0.012), brow, thick=0.009, square=2.3, across=40, along=8, ridge=0.004, stuff=PLATE)
            for x in (1, -1):
                cheek = [(0, 0.112, 0.128, 34, 74), (0.4, 0.128, 0.144, 32, 98), (1, 0.139, 0.158, 40, 108)]
                cheek = cheek if x > 0 else [(p, w, f, -last, -first) for p, w, f, first, last in cheek]
                shell((0, 1.618, 0.004), (0, 1.716, 0.008), cheek, thick=0.008, square=2.2, stuff=PLATE)
            shell((0, 1.612, 0.004), (0, 1.700, 0.010), [(0, 0.128, 0.140, -58, 58), (0.5, 0.134, 0.152, -70, 70), (1, 0.137, 0.156, -74, 74)], front=(0, 0, 1), thick=0.008, square=2.2, stuff=PLATE)
            for y in (0.0, 0.030):
                shell((0, 1.845 + y * 0.5, 0.060 + y), (0, 1.858 + y * 0.5, 0.062 + y), [(0, 0.060, 0.03, -80, 80), (1, 0.052, 0.022, -80, 80)], front=(0, 0, 1), thick=0.006, along=4, across=16, stuff=DARK)
            mask = merge([box((0.110, 0.080, 0.070), at=(0, 1.655, -0.105), turn=(12, 0, 0), round=0.024, steps=4), ball((0.080, 0.070, 0.070), at=(0, 1.652, -0.125))], soft=0.006, voxel=0.0035, stuff=DARK)
            for x in (1, -1):
                lathe([(0.027, 0), (0.030, 0.004), (0.030, 0.030), (0.026, 0.035), (0.0, 0.035)], at=(x * 0.048, 1.640, -0.115), turn=(-78, 0, -x * 42), sides=32, stuff=STEEL)
                for i in range(3):
                    ring(0.0302, 0.0016, at=Vector((x * 0.048, 1.640, -0.115)) + turned((0, 0.009 + i * 0.008, 0), (-78, 0, -x * 42)), turn=(-78, 0, -x * 42), sides=32, stuff=DARK)
                lathe([(0.044, 0), (0.046, 0.004), (0.046, 0.016), (0.036, 0.024), (0, 0.024)], at=(x * 0.122, 1.730, 0.030), turn=(0, 0, -x * 90), sides=36, stuff=DARK)
                lathe([(0.022, 0), (0.022, 0.006), (0.018, 0.009), (0, 0.009)], at=(x * 0.145, 1.730, 0.030), turn=(0, 0, -x * 90), sides=24, stuff=STEEL)
                box((0.010, 0.030, 0.070), at=(x * 0.130, 1.792, -0.030), turn=(0, 0, x * 16), round=0.004, stuff=DARK)
            box((0.012, 0.012, 0.028), at=(0.112, 1.812, -0.088), round=0.003, stuff=DARK)
            box((0.007, 0.007, 0.006), at=(0.112, 1.812, -0.103), round=0.002, stuff=GLOW)

    with skin("limbs"):
        armour_of_arms(0.0036)
    with skin("legs"):
        with bone("leg.r"):
            thigh = [(0, 0.098, 0.100, -44, 44), (0.15, 0.108, 0.112, -66, 66), (0.7, 0.114, 0.122, -76, 76), (1, 0.116, 0.124, -54, 54)]
            lean = (0.32, 0, -1)
            whole = shell((0.114, 0.632, -0.004), (0.106, 0.880, 0.002), thigh, front=lean, thick=0.007, square=2.2, stuff=PLATE)
            both(whole)
            both(shell((0.112, 0.690, -0.003), (0.108, 0.845, 0.001), [(0, 0.116, 0.120, -22, 22), (0.2, 0.118, 0.123, -34, 34), (1, 0.122, 0.131, -38, 38)], front=lean, thick=0.007, square=2.2, stuff=PLATE))
            for y in (0.835, 0.715):
                both(band(0.115 if y > 0.8 else 0.106, 0.026, 0.006, at=(0.110, y, 0.0), stuff=STRAP))
            both(box((0.030, 0.150, 0.105), at=(0.228, 0.775, 0.014), turn=(0, 0, 3), round=0.010, steps=3, stuff=STRAP))
            both(box((0.035, 0.050, 0.110), at=(0.229, 0.828, 0.014), turn=(0, 0, 3), round=0.008, steps=3, stuff=STRAP))
        with bone("shin.r"):
            both(shell((0.117, 0.446, -0.002), (0.115, 0.588, -0.002), [(0, 0.054, 0.086, -44, 44), (0.25, 0.082, 0.106, -64, 64), (0.62, 0.083, 0.106, -68, 68), (0.86, 0.074, 0.092, -62, 62), (1, 0.058, 0.070, -52, 52)], thick=0.007, square=2.3, ridge=0.006, stuff=PLATE))
            both(shell((0.117, 0.478, -0.002), (0.116, 0.550, -0.002), [(0, 0.086, 0.112, -20, 20), (0.5, 0.088, 0.115, -34, 34), (1, 0.086, 0.110, -22, 22)], thick=0.007, square=2.3, along=8, stuff=DARK))
            for side in (-1, 1):
                both(lathe([(0.026, 0), (0.028, 0.003), (0.028, 0.012), (0.018, 0.017), (0, 0.017)], at=(0.116 + side * 0.080, 0.530, 0.004), turn=(0, 0, -side * 90), sides=28, stuff=STEEL))
            both(shell((0.120, 0.196, 0.026), (0.117, 0.470, 0.004), [(0, 0.074, 0.080, -54, 54), (0.15, 0.080, 0.088, -78, 78), (0.75, 0.090, 0.100, -84, 84), (1, 0.080, 0.084, -58, 58)], thick=0.007, square=2.2, ridge=0.007, stuff=PLATE))
            both(shell((0.120, 0.250, 0.026), (0.118, 0.430, 0.014), [(0, 0.080, 0.084, -40, 40), (0.6, 0.090, 0.098, -58, 58), (1, 0.086, 0.092, -40, 40)], front=(0, 0, 1), thick=0.006, square=2.2, stuff=DARK))
            for y in (0.415, 0.275):
                both(band(0.093 if y > 0.4 else 0.087, 0.024, 0.006, at=(0.119, y, 0.018), stuff=STRAP))
            both(merge([limb((0.120, 0.220, 0.030), (0.120, 0.110, 0.034), 0.071, 0.073)], soft=0, voxel=0.006, stuff=DARK))
            both(ring(0.072, 0.010, at=(0.120, 0.232, 0.030), stuff=STRAP))
        with bone("foot.r"):
            toe = merge([limb((0.120, 0.082, 0.055), (0.127, 0.066, -0.110), 0.066, 0.055), ball((0.135, 0.115, 0.140), at=(0.120, 0.082, 0.052))], soft=0.008, voxel=0.006, stuff=DARK)
            cut(toe, box((0.3, 0.08, 0.5), at=(0.12, -0.002, -0.03), round=0), round=0.002, steps=1)
            both(toe)
            both(ball((0.120, 0.075, 0.110), at=(0.127, 0.072, -0.118), sides=28, stuff=PLATE))
            sole = plate([(0.062, 0.120), (0.178, 0.120), (0.192, 0.030), (0.194, -0.095), (0.174, -0.165), (0.127, -0.186), (0.080, -0.165), (0.058, -0.095), (0.054, 0.030)], 0.040, at=(0, 0.021, 0), along="Y", round=0.007, steps=3, stuff=RUBBER)
            for i in range(6):
                cut(sole, box((0.3, 0.014, 0.014), at=(0.12, 0.002, 0.088 - i * 0.046), round=0), round=0.002, steps=1)
            both(sole)
