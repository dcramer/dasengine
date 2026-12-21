"""What wardens carry on top of their suit, so that no two next to each other look the same. Each hangs on the bones of
warden.model, and fits over warden.py."""

from das_art import *

skeleton("../models/warden.model")
wear_size(0.5)

SAND = paint((0.33, 0.255, 0.135), rough=0.50, wear=0.62, dirt=0.60, primer=(0.10, 0.095, 0.09))
IRON = paint((0.060, 0.066, 0.070), rough=0.44, wear=0.70, dirt=0.50, primer=(0.30, 0.30, 0.30))
ORANGE = paint((0.64, 0.23, 0.030), rough=0.42, wear=0.65, dirt=0.5, primer=(0.30, 0.30, 0.28))
WOOL = cloth((0.200, 0.155, 0.090), dirt=0.45, thread=0.0042)
CANVAS = cloth((0.120, 0.115, 0.075), dirt=0.50, thread=0.0030)
STRAP = cloth((0.030, 0.033, 0.037), dirt=0.35, thread=0.0020)
DARK = plastic((0.022, 0.024, 0.027), rough=0.58)
RUBBER = plastic((0.014, 0.014, 0.016), rough=0.80, grain=0.0008)
STEEL = bare((0.40, 0.40, 0.42), rough=0.32)
BRASS = bare((0.62, 0.42, 0.18), rough=0.28, dirt=0.2)
LENS = glass((0.030, 0.012, 0.006), rough=0.05)
LIGHT = light((0.75, 0.90, 1.0))
GLOW = light((1.0, 0.42, 0.10))


def both(part):
    mirror(part)
    return part


# Goes first: slabs on both shoulders, a collar, and a belt of shells across the chest.
with asset("heavy", triangles=9000):
    for side in (1, -1):
        with bone("arm.r" if side > 0 else "arm.l"):
            for i, (out, down, wide) in enumerate(((0.272, 1.572, 0.250), (0.338, 1.512, 0.236), (0.386, 1.446, 0.214))):
                slab = box((0.022, 0.105, wide), at=(side * out, down, 0.020), turn=(0, 0, side * (58 - i * 11)), round=0.009, steps=3, stuff=SAND if i == 0 else IRON)
                bolts([(side * (out + 0.008), down + 0.012, 0.020 + z) for z in (-wide * 0.38, wide * 0.38)], (side * 0.6, 0.8, 0), on=slab, size=0.008, kind="socket")
            stripe = box((0.012, 0.030, 0.254), at=(side * 0.284, 1.580, 0.020), turn=(0, 0, side * 58), round=0.004, stuff=ORANGE)
    with bone("chest"):
        collar = lathe([(0.150, 0), (0.176, 0.006), (0.190, 0.085), (0.182, 0.094), (0.170, 0.090), (0.148, 0.012), (0.150, 0)], at=(0, 1.525, 0.012), turn=(-6, 0, 0), sides=48, stuff=SAND)
        cut(collar, box((0.200, 0.3, 0.3), at=(0, 1.58, -0.200), round=0.02), round=0.005)
        plate_front = box((0.270, 0.130, 0.026), at=(0, 1.412, -0.212), turn=(-5, 0, 0), round=0.012, steps=3, stuff=IRON)
        groove([(-0.135, 1.392, -0.227), (0.135, 1.392, -0.227)], (0, 0, -1), on=plate_front, wide=0.004, deep=0.004)
        # The shells lie on a strap from the right shoulder to the left hip.
        start, end = Vector((0.135, 1.500, -0.222)), Vector((-0.150, 1.190, -0.226))
        way = (end - start).normalized()
        tilt = math.degrees(math.atan2(-way.x, -way.y))
        box((0.052, (end - start).length, 0.010), at=(start + end) / 2 + Vector((0, 0, -0.012)), turn=(0, 0, -tilt), round=0.003, stuff=STRAP)
        for i in range(11):
            at = start.lerp(end, (i + 0.7) / 11.4) + Vector((0, 0, -0.026))
            lathe([(0, -0.030), (0.0105, -0.030), (0.0115, -0.026), (0.0105, -0.022), (0.0105, 0.014), (0, 0.014)], at=at, turn=(0, 0, 90 - tilt), sides=18, stuff=BRASS)
            lathe([(0.0108, 0.012), (0.0108, 0.028), (0.008, 0.033), (0, 0.033)], at=at, turn=(0, 0, 90 - tilt), sides=18, stuff=ORANGE)
    with bone("head"):
        for x in (1, -1):
            cheek = box((0.018, 0.120, 0.130), at=(x * 0.142, 1.700, -0.050), turn=(0, x * 8, x * 5), round=0.008, steps=3, stuff=SAND)
            bolts([(x * 0.152, 1.735, -0.050), (x * 0.150, 1.665, -0.050)], (x, 0, 0), on=cheek, size=0.007, kind="socket")
        box((0.180, 0.026, 0.080), at=(0, 1.842, -0.118), turn=(-22, 0, 0), round=0.009, steps=3, stuff=SAND)
        box((0.050, 0.030, 0.230), at=(0, 1.886, 0.020), turn=(1, 0, 0), round=0.010, steps=3, stuff=IRON)
    with bone("leg.r"):
        both(box((0.120, 0.190, 0.022), at=(0.130, 0.780, -0.143), turn=(4, 0, 1), round=0.010, steps=3, stuff=SAND))

# Keeps things running: two lamps on the helmet, a coil of cable, a tank and tools.
with asset("tech", triangles=9000):
    with bone("head"):
        ring(0.139, 0.009, at=(0, 1.795, 0.004), turn=(8, 0, 0), sides=56, stuff=STRAP)
        for x in (1, -1):
            lathe([(0.0, 0.0), (0.026, 0.002), (0.030, 0.012), (0.031, 0.048), (0.034, 0.052), (0.034, 0.060), (0.028, 0.060), (0.026, 0.050), (0.0, 0.048)], at=(x * 0.047, 1.846, -0.090), turn=(-82, 0, 0), sides=32, stuff=ORANGE)
            lathe([(0.0, 0.050), (0.0265, 0.050), (0.0265, 0.056), (0.0, 0.058)], at=(x * 0.047, 1.846, -0.090), turn=(-82, 0, 0), sides=28, stuff=LIGHT)
        box((0.060, 0.020, 0.040), at=(0, 1.846, -0.108), round=0.005, stuff=STEEL)
        hose([(0.047, 1.860, -0.080), (0.075, 1.880, 0.000), (0.080, 1.850, 0.100), (0.050, 1.760, 0.165), (0.040, 1.640, 0.180)], 0.005, sides=10, stuff=RUBBER)
    with bone("chest"):
        # The coil hangs on the left of the pack, the tank stands on the right.
        for i in range(4):
            ring(0.086 - (i % 2) * 0.008, 0.0095, at=(-0.172 - i * 0.017, 1.330, 0.190), turn=(0, 0, 90), sides=44, stuff=ORANGE if i % 2 else RUBBER)
        box((0.084, 0.030, 0.030), at=(-0.196, 1.420, 0.190), round=0.006, stuff=STRAP)
        tank = lathe([(0.0, 0.0), (0.040, 0.006), (0.052, 0.026), (0.052, 0.250), (0.040, 0.276), (0.016, 0.284), (0.016, 0.304), (0.0, 0.304)], at=(0.200, 1.185, 0.195), sides=36, stuff=ORANGE)
        for y in (1.235, 1.400):
            band(0.053, 0.020, 0.005, at=(0.200, y, 0.195), stuff=DARK)
        words("O2 N2", at=(0.200, 1.318, 0.2475), facing=(0, 0, 1), on=tank, high=0.022, color=(0.03, 0.03, 0.03))
        ring(0.022, 0.004, at=(0.200, 1.502, 0.195), sides=24, stuff=STEEL)
        # A meter on the chest.
        meter = box((0.092, 0.066, 0.030), at=(-0.088, 1.440, -0.198), turn=(-10, 14, 0), round=0.007, steps=3, stuff=DARK)
        box((0.056, 0.030, 0.006), at=(-0.091, 1.446, -0.2140), turn=(-10, 14, 0), round=0.002, stuff=GLOW)
    with bone("hips"):
        box((0.200, 0.130, 0.020), at=(0.105, 0.965, -0.182), turn=(6, -22, 0), round=0.008, steps=3, stuff=CANVAS)
        for i, (long, stuff) in enumerate(((0.110, STEEL), (0.140, ORANGE), (0.095, STEEL), (0.125, DARK))):
            tube(0.0085, long, at=(0.040 + i * 0.040, 0.995, -0.206 + i * 0.013), turn=(2, 0, (i - 1.5) * 3), sides=16, round=0.002, stuff=stuff)
        box((0.186, 0.040, 0.012), at=(0.103, 0.962, -0.204), turn=(6, -22, 0), round=0.004, stuff=STRAP)
    with bone("shin.r"):
        pad = merge([box((0.118, 0.120, 0.024), at=(0.117, 0.520, -0.120), turn=(-3, 0, 0), round=0.011, steps=3), ball((0.110, 0.110, 0.060), at=(0.117, 0.520, -0.110))], soft=0.006, voxel=0.0035, stuff=IRON)
        both(pad)
        for y in (0.490, 0.550):
            both(box((0.096, 0.014, 0.012), at=(0.117, y, -0.140), turn=(-3, 0, 0), round=0.004, stuff=ORANGE))

# Goes ahead and looks: wool around the neck and over one shoulder, a glass before the eye, and a rolled mat.
with asset("scout", triangles=9000):
    with bone("neck"):
        scarf = [ring(0.128 - i * 0.004, 0.030 - i * 0.002, at=(0, 1.532 + i * 0.027, 0.004), turn=(-10 + i * 6, 0, 7 - i * 6), sides=44) for i in range(3)]
        scarf.append(ball((0.100, 0.074, 0.070), at=(-0.056, 1.535, -0.142), turn=(0, 0, 20)))
        fold(merge(scarf, soft=0.004, voxel=0.0050, stuff=WOOL), grow=0.015, stiff=6, smooth=8)
    with bone("chest"):
        # Both ends hang down in front.
        for x, long, tilt in ((-0.075, 0.250, 5), (-0.035, 0.180, -4)):
            box((0.074, long, 0.014), at=(x, 1.520 - long / 2, -0.216), turn=(-3, 6, tilt), round=0.006, steps=3, stuff=WOOL)
            for i in range(6):
                tube(0.0028, 0.034, at=(x - 0.028 + i * 0.011 + tilt * 0.0018, 1.504 - long, -0.219), turn=(0, 0, tilt), sides=6, round=0.001, stuff=WOOL)
        # The mat, under the pack.
        lathe([(0, -0.200), (0.030, -0.200), (0.058, -0.194), (0.060, -0.180), (0.060, 0.180), (0.058, 0.194), (0.030, 0.200), (0, 0.200)], at=(0, 1.142, 0.215), turn=(0, 0, 90), sides=40, stuff=CANVAS)
        for x in (-0.120, 0.120):
            band(0.0615, 0.026, 0.005, at=(x, 1.142, 0.215), turn=(0, 0, 90), stuff=STRAP)
        # A long aerial with a small flag.
        tube(0.0035, 0.62, at=(0.128, 1.800, 0.225), turn=(4, 0, -3), sides=10, round=0.001, stuff=DARK)
        tube(0.010, 0.06, at=(0.118, 1.530, 0.215), sides=16, stuff=STEEL)
        box((0.003, 0.050, 0.085), at=(0.145, 2.060, 0.288), turn=(4, 0, -3), round=0.001, stuff=ORANGE)
    with bone("arm.l"):
        cape = [ball((0.260, 0.200, 0.300), at=(-0.250, 1.480, 0.020), turn=(0, 0, -40)), ball((0.180, 0.260, 0.280), at=(-0.325, 1.400, 0.022), turn=(0, 0, -44))]
        cape = merge(cape, soft=0.020, voxel=0.0065, stuff=WOOL)
        cut(cape, box((0.5, 0.24, 0.5), at=(-0.300, 1.225, 0.020), turn=(0, 0, -44), round=0), round=0.004)
        fold(cape, grow=0.025, stiff=6, smooth=8, hold=[((-0.24, 1.53, 0.02), 0.09)])
    with bone("head"):
        # A glass that is swung in front of the right eye.
        box((0.016, 0.030, 0.060), at=(0.138, 1.768, -0.080), round=0.004, stuff=STEEL)
        lathe([(0.0, 0.0), (0.024, 0.0), (0.028, 0.006), (0.028, 0.050), (0.032, 0.056), (0.032, 0.070), (0.026, 0.070), (0.024, 0.058), (0.0, 0.056)], at=(0.056, 1.745, -0.128), turn=(-90, 0, 0), sides=32, stuff=DARK)
        lathe([(0.0, 0.058), (0.0255, 0.058), (0.0255, 0.062), (0.0, 0.066)], at=(0.056, 1.745, -0.128), turn=(-90, 0, 0), sides=28, stuff=LENS)
        box((0.080, 0.012, 0.014), at=(0.100, 1.765, -0.124), turn=(0, 24, 0), round=0.003, stuff=STEEL)
