"""The wardens' other tools: pistol, shotgun, launcher and torch. The right hand holds each at 0 0 0, and it points to -Z.
Bones and spots are in the .model files of the same names."""

from das_art import *

wear_size(0.32)
BODY = paint((0.085, 0.092, 0.098), rough=0.42, wear=0.45, dirt=0.35)
PALE = paint((0.42, 0.43, 0.40), rough=0.46, wear=0.55, dirt=0.45)
OLIVE = paint((0.105, 0.120, 0.075), rough=0.5, wear=0.5, dirt=0.5)
SAND = paint((0.36, 0.24, 0.085), rough=0.5, wear=0.6, dirt=0.5)
ORANGE = paint((0.70, 0.27, 0.035), rough=0.48, wear=0.6, dirt=0.5)
GRIP = plastic((0.022, 0.022, 0.024), rough=0.68, grain=0.0005)
STEEL = bare((0.40, 0.40, 0.42), rough=0.28, brushed="Z")
BLACK = bare((0.10, 0.10, 0.11), rough=0.34)
BRASS = bare((0.62, 0.42, 0.18), rough=0.25, dirt=0.2)
RED = paint((0.62, 0.070, 0.030), rough=0.42, wear=0.45, dirt=0.35)
BLUE = light((0.25, 0.75, 1.0))
AMBER = light((1.0, 0.42, 0.10))
SIDES = (-1, 1)


def handle(high, back, long, wide, ribs=9):
    """A grip for the right hand that leans back, with ribs on both sides."""
    hand = plate([(-0.016, high), (back, high), (back + 0.003, high - 0.024), (back - 0.006, high - 0.046), (back + 0.012, -long + 0.012), (back + 0.006, -long),
                  (back - 0.044, -long), (back - 0.050, -long + 0.010), (-0.004, -0.030), (-0.014, high - 0.028)], wide, along="X", round=wide * 0.30, steps=4, stuff=GRIP)
    for side in SIDES:
        for i in range(ribs):
            y = -0.016 - i * (long - 0.030) / ribs
            box((0.0022, 0.0032, back * 0.66), at=(side * wide * 0.495, y, back * 0.50 - y * 0.11), turn=(-8, 0, 0), round=0.0009, steps=1, stuff=GRIP, on=hand)
    return hand


def trigger(y, front, back, thick=0.0034):
    """A trigger and the guard around it. `y` is the underside of what it hangs on."""
    low = y - 0.040
    hose([(0, y, front), (0, y - 0.026, front), (0, low, front + 0.014), (0, low - 0.001, (front + back) / 2), (0, low + 0.002, back - 0.010), (0, y - 0.024, back)], thick, sides=12, stuff=BLACK)
    middle = back - (back - front) * 0.42
    hose([(0, y, middle), (0, y - 0.014, middle - 0.003), (0, y - 0.026, middle + 0.001), (0, y - 0.031, middle + 0.005)], 0.0030, sides=12, stuff=STEEL)


def sunk(thing, places, side, size=0.004):
    bolts(places, (side, 0, 0), on=thing, size=size, kind="socket")


skeleton("../models/pistol.model")
with asset("pistol", triangles=11000):
    with bone("gun"):
        frame = plate([(0.034, 0.057), (-0.158, 0.057), (-0.158, 0.040), (-0.150, 0.031), (-0.088, 0.031), (-0.078, 0.036), (-0.020, 0.036), (0.004, 0.030), (0.040, 0.044)],
                      0.028, along="X", round=0.0032, steps=3, stuff=BODY)
        for i in range(3):
            cut(frame, box((0.05, 0.0042, 0.0062), at=(0, 0.0315, -0.104 - i * 0.016), round=0), round=0.0028)
        for side in SIDES:
            sunk(frame, [(side * 0.014, 0.047, z) for z in (-0.010, -0.066)], side)
            groove([(side * 0.014, 0.050, -0.080), (side * 0.014, 0.050, -0.150)], (side, 0, 0), on=frame, wide=0.0012, deep=0.001)
        # Levers for the thumb.
        box((0.0045, 0.0062, 0.026), at=(-0.0155, 0.0515, -0.018), turn=(4, 0, 0), round=0.0014, stuff=BLACK)
        tube(0.0045, 0.004, at=(-0.0158, 0.044, 0.018), along="X", round=0.001, sides=20, stuff=BLACK)
        box((0.004, 0.0055, 0.018), at=(-0.0175, 0.046, 0.011), turn=(14, 0, 0), round=0.0013, stuff=BLACK)
        words("P-12", at=(-0.014, 0.044, -0.116), facing=(-1, 0, 0), on=frame, high=0.0070)
        trigger(0.036, -0.079, -0.006)
        with skin("back"):
            handle(0.040, 0.036, 0.086, 0.031)
            lathe([(0.0086, 0), (0.0102, 0.001), (0.0102, 0.022), (0.0088, 0.0235), (0.0064, 0.0235), (0.0060, 0.0080), (0, 0.0080)], at=(0, 0.074, -0.168), turn=(-90, 0, 0), sides=32, round=0.0005, stuff=STEEL)
            # A lamp under the barrel.
            box((0.0225, 0.018, 0.050), at=(0, 0.0205, -0.125), round=0.0045, steps=3, stuff=BLACK)
            lathe([(0.0088, 0), (0.0100, 0.001), (0.0100, 0.0075), (0.0082, 0.0085), (0.0070, 0.0040), (0, 0.0040)], at=(0, 0.0205, -0.148), turn=(-90, 0, 0), sides=28, round=0.0004, stuff=BODY)
            tube(0.0068, 0.0020, at=(0, 0.0205, -0.1530), along="Z", sides=24, round=0.0005, stuff=BLUE)
    with skin("slide"), bone("bolt"):
        slide = plate([(-0.0155, 0.0575), (0.0155, 0.0575), (0.0155, 0.0800), (0.0105, 0.0905), (-0.0105, 0.0905), (-0.0155, 0.0800)], 0.206, at=(0, 0, -0.070), round=0.0022, steps=3, stuff=PALE)
        cut(slide, box((0.017, 0.019, 0.044), at=(0.0135, 0.0830, -0.075), round=0.002), round=0.0012)
        cut(slide, tube(0.0112, 0.05, at=(0, 0.074, -0.172), along="Z", round=0), round=0.0008)
        for side in SIDES:
            for i in range(7):
                cut(slide, box((0.0030, 0.021, 0.0024), at=(side * 0.0160, 0.0690, 0.022 - i * 0.0052), turn=(10, 0, 0), round=0), round=0.0005, steps=1)
            for i in range(4):
                cut(slide, box((0.0030, 0.021, 0.0024), at=(side * 0.0160, 0.0690, -0.142 - i * 0.0052), turn=(10, 0, 0), round=0), round=0.0005, steps=1)
        tube(0.0086, 0.050, at=(0.0035, 0.0785, -0.075), along="Z", round=0.001, stuff=BLACK)
        # Sights with points that glow.
        rear = box((0.022, 0.0085, 0.012), at=(0, 0.0940, 0.020), round=0.0013, stuff=BLACK)
        cut(rear, box((0.0052, 0.010, 0.02), at=(0, 0.0975, 0.020), round=0), round=0.0005)
        box((0.0042, 0.0085, 0.011), at=(0, 0.0940, -0.158), round=0.0010, stuff=BLACK)
        for x, z in ((-0.0070, 0.0262), (0.0070, 0.0262), (0, -0.1522)):
            ball((0.0028, 0.0028, 0.0012), at=(x, 0.0955, z), sides=12, stuff=BLUE)
        box((0.012, 0.0062, 0.003), at=(0, 0.0720, 0.0332), round=0.0008, stuff=BLUE)
    with skin("back"), bone("clip"):
        shoe = plate([(-0.016, -0.083), (0.051, -0.083), (0.054, -0.092), (0.050, -0.096), (-0.014, -0.096), (-0.018, -0.091)], 0.034, along="X", round=0.0034, steps=3, stuff=BODY)

skeleton("../models/shotgun.model")
with asset("shotgun", triangles=15000):
    with bone("gun"):
        body = plate([(0.085, 0.030), (0.085, 0.098), (0.062, 0.110), (-0.240, 0.110), (-0.252, 0.100), (-0.252, 0.024), (-0.240, 0.014), (-0.100, 0.014), (-0.085, 0.020), (0.060, 0.020)],
                     0.058, along="X", round=0.0060, steps=3, stuff=BODY)
        cut(body, box((0.022, 0.030, 0.090), at=(0.027, 0.080, -0.100), round=0.003), round=0.002)
        box((0.006, 0.026, 0.086), at=(0.0195, 0.080, -0.100), round=0.001, stuff=STEEL)
        for side in SIDES:
            sunk(body, [(side * 0.029, y, z) for y, z in ((0.034, 0.060), (0.034, -0.226), (0.094, -0.226), (0.092, 0.052))], side, 0.0056)
            groove([(side * 0.029, 0.052, 0.080), (side * 0.029, 0.052, -0.250)], (side, 0, 0), on=body, wide=0.0014, deep=0.0012)
        tube(0.0062, 0.006, at=(-0.0300, 0.036, 0.004), along="X", round=0.001, sides=20, stuff=RED)
        # Pale covers over the dark body, cut at a slant like the rifle's.
        for side in SIDES:
            rear = plate([(0.076, 0.062), (0.076, 0.094), (0.058, 0.106), (-0.050 if side < 0 else -0.040, 0.106), (-0.074 if side < 0 else -0.040, 0.062)], 0.0080, at=(side * 0.0310, 0, 0), along="X", round=0.0020, steps=3, stuff=PALE)
            sunk(rear, [(side * 0.0350, 0.069, 0.068), (side * 0.0350, 0.099, 0.052)], side, 0.0046)
            fore = plate([(-0.092 if side < 0 else -0.156, 0.062), (-0.068 if side < 0 else -0.156, 0.106), (-0.226, 0.106), (-0.244, 0.092), (-0.244, 0.062)], 0.0080, at=(side * 0.0310, 0, 0), along="X", round=0.0020, steps=3, stuff=PALE)
            sunk(fore, [(side * 0.0350, 0.069, -0.234), (side * 0.0350, 0.099, -0.214)], side, 0.0046)
            for k in range(3):
                cut(fore, box((0.02, 0.0050, 0.028), at=(side * 0.034, 0.0760 + k * 0.0090, -0.190), round=0), round=0.0008, steps=1)
            if side < 0:
                words("BREACH 12", at=(-0.0350, 0.0880, 0.010), facing=(-1, 0, 0), on=rear, high=0.0100, color=(0.03, 0.03, 0.03))
        # Spare rounds on the left, where whoever holds it sees them.
        rail = box((0.007, 0.024, 0.132), at=(-0.0320, 0.040, -0.040), round=0.002, stuff=BLACK)
        for i in range(6):
            at = Vector((-0.0440, 0.040, 0.013 - i * 0.0212))
            tube(0.0086, 0.044, at=at + Vector((0, 0.006, 0)), sides=28, round=0.0018, stuff=RED)
            tube(0.0095, 0.013, at=at + Vector((0, 0.0320, 0)), sides=28, round=0.0012, stuff=BRASS)
            tube(0.0036, 0.0016, at=at + Vector((0, 0.0386, 0)), sides=16, stuff=STEEL)
            tube(0.0100, 0.0055, at=at + Vector((0, 0.004, 0)), hole=0.0086, sides=28, round=0.0008, stuff=GRIP)
        trigger(0.022, -0.082, -0.010, 0.0040)
        box((0.020, 0.008, 0.250), at=(0, 0.1130, -0.075), round=0.0012, stuff=BLACK)
        for i in range(14):
            box((0.0230, 0.0050, 0.0095), at=(0, 0.1185, 0.038 - i * 0.0174), round=0.0009, steps=1, stuff=BLACK)
    with skin("front"), bone("gun"):
        tube(0.0180, 0.43, at=(0, 0.090, -0.455), along="Z", hole=0.0140, sides=40, round=0.0014, stuff=STEEL)
        tube(0.0160, 0.36, at=(0, 0.0480, -0.425), along="Z", round=0.0030, sides=36, stuff=BLACK)
        lathe([(0.0165, 0), (0.0190, 0.001), (0.0190, 0.020), (0.0150, 0.026), (0, 0.027)], at=(0, 0.0480, -0.590), turn=(-90, 0, 0), sides=36, round=0.001, stuff=STEEL)
        # Shields over the barrel against the heat.
        shield = tube(0.0255, 0.235, at=(0, 0.0925, -0.385), along="Z", hole=0.0225, sides=40, round=0.0010, stuff=BLACK)
        for i in range(6):
            cut(shield, box((0.10, 0.0085, 0.024), at=(0, 0.1010, -0.296 - i * 0.0355), round=0.0036), round=0.0006, steps=1)
            cut(shield, box((0.0085, 0.05, 0.024), at=(0, 0.1250, -0.296 - i * 0.0355), round=0.0036), round=0.0006, steps=1)
        clamp = plate([(-0.024, 0.030), (0.024, 0.030), (0.024, 0.100), (0.014, 0.113), (-0.014, 0.113), (-0.024, 0.100)], 0.020, at=(0, 0, -0.575), round=0.0030, steps=3, stuff=BODY)
        for side in SIDES:
            sunk(clamp, [(side * 0.024, 0.069, -0.575)], side, 0.0060)
        brake = tube(0.0235, 0.058, at=(0, 0.090, -0.655), along="Z", hole=0.0142, sides=40, round=0.0016, stuff=BLACK)
        for i in range(2):
            for turn in (45, 135):
                cut(brake, box((0.08, 0.0090, 0.0090), at=(0, 0.090, -0.645 - i * 0.0190), turn=(0, 0, turn), round=0.002), round=0.0006, steps=1)
        box((0.0040, 0.026, 0.012), at=(0, 0.121, -0.575), round=0.0014, stuff=BLACK)
        ball((0.0034, 0.0034, 0.0020), at=(0, 0.1330, -0.5682), sides=12, stuff=AMBER)
    with skin("back"), bone("gun"):
        handle(0.028, 0.046, 0.100, 0.038, ribs=10)
        # An open stock: two tubes, a brace between them and a narrow end, so that the eye looks past it.
        root = plate([(0.080, 0.036), (0.080, 0.092), (0.096, 0.090), (0.106, 0.080), (0.106, 0.044), (0.096, 0.036)], 0.034, along="X", round=0.0040, steps=3, stuff=BODY)
        tube(0.0080, 0.170, at=(0, 0.074, 0.180), along="Z", sides=28, round=0.0010, stuff=STEEL)
        hose([(0, 0.046, 0.100), (0, 0.040, 0.150), (0, 0.008, 0.215), (0, -0.004, 0.262)], 0.0066, sides=24, stuff=BLACK)
        brace = plate([(0.164, 0.080), (0.186, 0.080), (0.190, 0.030), (0.178, 0.022), (0.168, 0.034)], 0.016, along="X", round=0.0030, steps=3, stuff=BODY)
        sunk(brace, [(-0.008, 0.074, 0.175)], -1, 0.0044)
        box((0.022, 0.018, 0.060), at=(0, 0.0855, 0.196), round=0.0050, steps=3, stuff=GRIP)
        end = plate([(0.252, 0.088), (0.268, 0.084), (0.274, 0.030), (0.268, -0.018), (0.252, -0.022)], 0.030, along="X", round=0.0060, steps=3, stuff=GRIP)
        for i in range(8):
            box((0.024, 0.0036, 0.004), at=(0, -0.006 + i * 0.0110, 0.2715), round=0.0010, steps=1, stuff=GRIP, on=end)
        # A ring to aim through, and its foot.
        ring(0.0115, 0.0019, at=(0, 0.1350, 0.030), turn=(90, 0, 0), stuff=BLACK)
        box((0.012, 0.012, 0.012), at=(0, 0.1195, 0.030), round=0.0016, stuff=BLACK)
        box((0.0045, 0.0100, 0.050), at=(0.0300, 0.1015, -0.050), round=0.0012, stuff=AMBER)
    with skin("front"), bone("bolt"):
        pump = plate([(-0.030, 0.034), (-0.022, 0.020), (0.022, 0.020), (0.030, 0.034), (0.030, 0.058), (0.022, 0.070), (-0.022, 0.070), (-0.030, 0.058)], 0.155, at=(0, 0, -0.400), round=0.0050, steps=3, stuff=GRIP)
        for i in range(7):
            for side in SIDES:
                cut(pump, box((0.010, 0.036, 0.0075), at=(side * 0.0320, 0.045, -0.346 - i * 0.0180), round=0), round=0.0022, steps=2)
    with skin("back"), bone("clip"):
        box((0.044, 0.026, 0.100), at=(0, 0.010, -0.170), round=0.0050, steps=3, stuff=BLACK)
        for i in range(2):
            tube(0.0090, 0.040, at=(0, 0.002, -0.190 + i * 0.034), along="X", sides=20, round=0.001, stuff=BRASS)

skeleton("../models/launcher.model")
with asset("launcher", triangles=15000):
    with bone("gun"):
        body = plate([(0.098, 0.040), (0.098, 0.098), (0.080, 0.112), (-0.080, 0.112), (-0.094, 0.104), (-0.094, 0.034), (-0.080, 0.026), (0.080, 0.026)], 0.058, along="X", round=0.0065, steps=3, stuff=OLIVE)
        for side in SIDES:
            cut(body, box((0.006, 0.030, 0.100), at=(side * 0.030, 0.076, 0.010), round=0.003), round=0.0014)
            sunk(body, [(side * 0.029, 0.100, z) for z in (-0.078, 0.082)], side, 0.0058)
            box((0.0040, 0.0100, 0.070), at=(side * 0.0285, 0.076, 0.010), round=0.0012, stuff=RED)
        for side in SIDES:
            cover = plate([(0.092, 0.034), (0.092, 0.056), (-0.050, 0.056), (-0.072, 0.034)], 0.0070, at=(side * 0.0305, 0, 0), along="X", round=0.0020, steps=3, stuff=PALE)
            sunk(cover, [(side * 0.0340, 0.045, z) for z in (0.082, -0.046)], side, 0.0044)
            if side < 0:
                words("40 MM", at=(-0.0340, 0.0450, 0.022), facing=(-1, 0, 0), on=cover, high=0.0095, color=(0.03, 0.03, 0.03))
        trigger(0.027, -0.076, -0.010, 0.0040)
        # Bars above and below the drum hold the front.
        box((0.030, 0.016, 0.200), at=(0, 0.1310, -0.185), round=0.0040, steps=3, stuff=OLIVE)
        box((0.030, 0.026, 0.040), at=(0, 0.1200, -0.080), round=0.0040, stuff=OLIVE)
        tube(0.0100, 0.24, at=(0, 0.045, -0.190), along="Z", round=0.001, sides=24, stuff=STEEL)
    with skin("front"), bone("gun"):
        yoke = tube(0.0600, 0.026, at=(0, 0.078, -0.292), along="Z", sides=48, round=0.0040, steps=3, stuff=OLIVE)
        bolts([(0.050 * math.sin(a), 0.078 + 0.050 * math.cos(a), -0.305) for a in (math.tau * (i + 0.5) / 6 for i in range(6))], (0, 0, -1), on=yoke, size=0.0062, kind="socket")
        tube(0.0350, 0.225, at=(0, 0.092, -0.410), along="Z", hole=0.0275, sides=48, round=0.0022, stuff=STEEL)
        sleeve = tube(0.0430, 0.115, at=(0, 0.092, -0.375), along="Z", hole=0.0345, sides=48, round=0.0030, stuff=BLACK)
        for i in range(3):
            for turn in (0, 45, 90, 135):
                cut(sleeve, box((0.12, 0.0120, 0.022), at=(0, 0.092, -0.345 - i * 0.0320), turn=(0, 0, turn + 22.5 * (i % 2)), round=0.004), round=0.0008, steps=1)
        lathe([(0.0350, 0), (0.0420, 0.002), (0.0420, 0.016), (0.0385, 0.020), (0.0290, 0.020), (0.0275, 0.0)] + [(0.0350, 0)], at=(0, 0.092, -0.508), turn=(-90, 0, 0), sides=48, round=0.0010, stuff=BLACK)
        ring(0.0385, 0.0025, at=(0, 0.092, -0.470), turn=(90, 0, 0), sides=48, stuff=RED)
        front = plate([(-0.350, 0.055), (-0.402, 0.055), (-0.398, 0.036), (-0.390, -0.030), (-0.384, -0.036), (-0.356, -0.036), (-0.350, -0.030), (-0.346, 0.034)], 0.036, along="X", round=0.0100, steps=4, stuff=GRIP)
        for i in range(7):
            box((0.0385, 0.0036, 0.040), at=(0, -0.022 + i * 0.0088, -0.3725), round=0.0014, steps=1, stuff=GRIP)
    with skin("back"), bone("gun"):
        handle(0.034, 0.046, 0.102, 0.038, ribs=10)
        tube(0.0150, 0.170, at=(0, 0.075, 0.180), along="Z", round=0.002, sides=32, stuff=BLACK)
        tube(0.0085, 0.150, at=(0, 0.040, 0.180), along="Z", round=0.002, sides=24, stuff=STEEL)
        shoulder = plate([(0.242, 0.100), (0.262, 0.100), (0.262, -0.042), (0.246, -0.044), (0.236, 0.020)], 0.042, along="X", round=0.0060, steps=3, stuff=OLIVE)
        for side in SIDES:
            sunk(shoulder, [(side * 0.021, y, 0.251) for y in (0.084, 0.010)], side, 0.0052)
        end = plate([(0.260, 0.103), (0.284, 0.096), (0.292, 0.030), (0.284, -0.038), (0.260, -0.046)], 0.048, along="X", round=0.0080, steps=3, stuff=GRIP)
        for i in range(11):
            box((0.038, 0.0036, 0.004), at=(0, -0.030 + i * 0.0115, 0.2885), round=0.0010, steps=1, stuff=GRIP, on=end)
    with skin("back"), bone("bolt"):
        # An open frame to look through, with a lens in front and marks for near and far.
        foot = plate([(-0.050, 0.110), (0.016, 0.110), (0.012, 0.128), (-0.046, 0.128)], 0.026, along="X", round=0.0024, steps=3, stuff=BLACK)
        hood = plate([(-0.0250, 0.0), (0.0250, 0.0), (0.0250, 0.038), (0.0180, 0.046), (-0.0180, 0.046), (-0.0250, 0.038)], 0.050, at=(0, 0.1265, -0.018), round=0.0026, steps=3, stuff=BODY)
        cut(hood, plate([(-0.0205, 0.0045), (0.0205, 0.0045), (0.0205, 0.0360), (0.0155, 0.0415), (-0.0155, 0.0415), (-0.0205, 0.0360)], 0.1, at=(0, 0.1265, -0.018), round=0.002), round=0.0010)
        for side in SIDES:
            sunk(hood, [(side * 0.025, 0.149, z) for z in (-0.036, 0.000)], side, 0.0040)
        box((0.0300, 0.0040, 0.030), at=(0, 0.1735, -0.018), round=0.0014, stuff=PALE)
        for y, wide in ((0.150, 0.0100), (0.1425, 0.0066), (0.1365, 0.0040)):
            box((wide, 0.0009, 0.0009), at=(0, y, -0.036), round=0, stuff=AMBER)
        box((0.0009, 0.0080, 0.0009), at=(0, 0.1545, -0.036), round=0, stuff=AMBER)
        tube(0.0060, 0.010, at=(0.0180, 0.122, -0.020), along="X", round=0.001, sides=20, stuff=STEEL)
    with skin("drum"), bone("clip"):
        # A drum of six, with a shell in each chamber.
        drum = tube(0.0770, 0.165, at=(0, 0.045, -0.187), along="Z", sides=64, round=0.0050, steps=3, stuff=BLACK)
        for i in range(6):
            a = math.tau * i / 6
            x, y = 0.0470 * math.sin(a), 0.045 + 0.0470 * math.cos(a)
            cut(drum, tube(0.0215, 0.05, at=(x, y, -0.275), along="Z", sides=32, round=0), round=0.0016)
            lathe([(0.0200, 0), (0.0200, 0.010), (0.0160, 0.020), (0.0080, 0.026), (0, 0.027)], at=(x, y, -0.2480), turn=(-90, 0, 0), sides=28, round=0.0006, stuff=RED if i % 2 else BRASS)
            b = a + math.tau / 12
            cut(drum, tube(0.0130, 0.120, at=(0.0830 * math.sin(b), 0.045 + 0.0830 * math.cos(b), -0.190), along="Z", sides=24, round=0), round=0.0020)
        for z in (-0.120, -0.252):
            band(0.0768, 0.010, 0.0022, at=(0, 0.045, z), turn=(90, 0, 0), sides=64, stuff=STEEL)

skeleton("../models/torch.model")
with asset("torch", triangles=12000):
    with bone("gun"):
        body = plate([(0.068, 0.034), (0.068, 0.082), (0.054, 0.096), (-0.110, 0.096), (-0.130, 0.084), (-0.130, 0.052), (-0.112, 0.034)], 0.050, along="X", round=0.0055, steps=3, stuff=BLACK)
        cover = plate([(0.022, 0.044), (0.022, 0.086), (-0.096, 0.086), (-0.108, 0.076), (-0.108, 0.052), (-0.098, 0.044)], 0.060, along="X", round=0.0050, steps=3, stuff=ORANGE)
        for side in SIDES:
            for i in range(4):
                cut(cover, box((0.010, 0.022, 0.0070), at=(side * 0.031, 0.065, -0.040 - i * 0.0135), turn=(14, 0, 0), round=0), round=0.0018)
            sunk(cover, [(side * 0.030, y, z) for y, z in ((0.052, 0.012), (0.078, 0.012), (0.053, -0.098))], side, 0.0052)
        words("WELD", at=(-0.030, 0.066, -0.008), facing=(-1, 0, 0), on=cover, high=0.010)
        trigger(0.036, -0.082, -0.010, 0.0038)
        # How hot it is.
        box((0.030, 0.007, 0.062), at=(0, 0.0980, 0.012), round=0.0020, stuff=BLACK)
        for i in range(5):
            box((0.018, 0.004, 0.0075), at=(0, 0.1010, 0.034 - i * 0.0110), round=0.0010, stuff=BLUE)
        tube(0.0100, 0.012, at=(0.0295, 0.060, 0.045), along="X", sides=28, round=0.0014, stuff=BRASS)
        for i in range(8):
            box((0.012, 0.0030, 0.0030), at=(0.0295, 0.060 + 0.0098 * math.cos(i * math.tau / 8), 0.045 + 0.0098 * math.sin(i * math.tau / 8)), turn=(math.degrees(i * math.tau / 8), 0, 0), round=0.0006, steps=1, stuff=BRASS)
    with skin("front"), bone("gun"):
        lathe([(0.0230, 0), (0.0230, 0.010), (0.0190, 0.014), (0.0190, 0.026), (0.0150, 0.030), (0.0150, 0.034)], at=(0, 0.074, -0.126), turn=(-90, 0, 0), sides=36, round=0.0010, stuff=BRASS)
        hose([(0, 0.074, -0.150), (0, 0.074, -0.225), (0, 0.070, -0.265), (0, 0.054, -0.318)], 0.0125, sides=24, smooth=10, stuff=STEEL)
        hose([(0.0165, 0.060, -0.120), (0.0165, 0.056, -0.170), (0.0150, 0.054, -0.230), (0.0100, 0.045, -0.290), (0.0060, 0.042, -0.318)], 0.0042, sides=12, smooth=10, stuff=BRASS)
        hose([(-0.0165, 0.060, -0.120), (-0.0165, 0.056, -0.170), (-0.0150, 0.054, -0.230), (-0.0100, 0.045, -0.290), (-0.0060, 0.042, -0.318)], 0.0042, sides=12, smooth=10, stuff=BRASS)
        for z in (-0.172, -0.214):
            box((0.043, 0.020, 0.0090), at=(0, 0.062, z), round=0.0024, stuff=BLACK)
        shield = plate([(-0.034, 0.030), (0.034, 0.030), (0.042, 0.052), (0.034, 0.096), (0.020, 0.108), (-0.020, 0.108), (-0.034, 0.096), (-0.042, 0.052)], 0.0032, at=(0, 0, -0.142), round=0.0010, stuff=ORANGE)
    with skin("front"), bone("bolt"):
        tip = Vector((0, 0.054, -0.315))
        lathe([(0.0125, 0), (0.0165, 0.003), (0.0165, 0.017), (0.0135, 0.022), (0.0115, 0.038), (0.0085, 0.040), (0.0080, 0.030), (0, 0.030)], at=tip, turn=(-106, 0, 0), sides=36, round=0.0008, stuff=BRASS)
        ball((0.0135, 0.0135, 0.0100), at=tip + Vector((0, -0.0100, -0.0350)), sides=20, stuff=BLUE)
    with skin("back"), bone("gun"):
        handle(0.040, 0.042, 0.100, 0.036, ribs=10)
        hose([(0.020, 0.036, 0.060), (0.034, 0.018, 0.075), (0.040, 0.026, 0.115), (0.030, 0.050, 0.135)], 0.0060, sides=14, smooth=10, stuff=GRIP)
        box((0.056, 0.012, 0.016), at=(0, 0.026, 0.092), round=0.0030, stuff=BLACK)
    with skin("back"), bone("clip"):
        # The bottle of gas.
        lathe([(0.0140, 0.062), (0.0260, 0.066), (0.0345, 0.078), (0.0360, 0.092), (0.0360, 0.196), (0.0330, 0.212), (0.0230, 0.224), (0.0150, 0.227), (0, 0.227)], at=(0, 0.062, 0), turn=(90, 0, 0), sides=48, round=0.0010, stuff=PALE)
        for z in (0.104, 0.186):
            band(0.0360, 0.012, 0.0022, at=(0, 0.062, z), turn=(90, 0, 0), sides=48, stuff=BLACK)
        band(0.0360, 0.022, 0.0008, at=(0, 0.062, 0.145), turn=(90, 0, 0), sides=48, stuff=ORANGE)
        lathe([(0.0140, 0), (0.0170, 0.002), (0.0170, 0.012), (0.0110, 0.016), (0.0110, 0.022), (0, 0.022)], at=(0, 0.062, 0.224), turn=(90, 0, 0), sides=28, round=0.0008, stuff=BRASS)
