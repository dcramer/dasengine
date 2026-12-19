"""The marines' rifle. The right hand holds it at 0 0 0, and it points to -Z. Bones and spots are in rifle.model.

Whoever holds it sees its back, its left side and its top from close by, so that is where the detail is. The stock is thin,
because it would hide half of the picture. What the screen at the back shows is drawn by the game: see `src/hands.rs`."""

from das_art import *

skeleton("../models/rifle.model")

wear_size(0.32)
BODY = paint((0.040, 0.044, 0.050), rough=0.40, wear=0.50, dirt=0.35)
PALE = paint((0.50, 0.51, 0.48), rough=0.44, wear=0.60, dirt=0.50)
GRIP = plastic((0.022, 0.022, 0.024), rough=0.68, grain=0.0005)
STEEL = bare((0.40, 0.40, 0.42), rough=0.28, brushed="Z")
BLACK = bare((0.085, 0.085, 0.092), rough=0.36)
BRASS = bare((0.62, 0.42, 0.18), rough=0.25, dirt=0.2)
BAND = paint((0.80, 0.25, 0.02), wear=0.5)
SCREEN = glass(color=(0.006, 0.012, 0.016), rough=0.10)
LIGHT = light((0.20, 0.70, 1.0), 1.4)
LAMP = light((0.85, 0.92, 1.0), 2.0)
SIDES = (-1, 1)


def side_plate(side, outline, x, thick, stuff=PALE):
    """A cover on one side, with its edges cut at a slant."""
    made = plate(outline, thick, at=(side * x, 0, 0), along="X", round=0.0022, steps=3, stuff=stuff)
    return made


with asset("rifle", triangles=22000):
    with bone("gun"):
        # The dark inside, which shows in the gaps between the covers.
        upper = plate([(0.080, 0.062), (0.080, 0.102), (0.066, 0.110), (-0.290, 0.110), (-0.300, 0.100), (-0.300, 0.062)],
                      0.040, along="X", round=0.003, steps=3, stuff=BODY)
        lower = plate([(0.080, 0.064), (-0.245, 0.064), (-0.245, 0.030), (-0.235, 0.018), (-0.150, 0.018), (-0.135, 0.030),
                       (0.040, 0.030), (0.052, 0.022), (0.074, 0.030)], 0.044, along="X", round=0.0035, steps=3, stuff=BODY)
        cut(upper, box((0.02, 0.024, 0.086), at=(0.024, 0.084, -0.082), round=0.003))
        for side in SIDES:
            # Two pale covers on each side, with a slanted gap between them. The right one leaves the shells a way out.
            if side < 0:
                back = side_plate(side, [(0.070, 0.070), (0.074, 0.092), (0.060, 0.106), (-0.070, 0.106), (-0.094, 0.070)], 0.0235, 0.0095)
                groove([(-0.0283, 0.078, 0.062), (-0.0283, 0.078, -0.040), (-0.0283, 0.098, -0.056)], (-1, 0, 0), on=back, wide=0.0012, deep=0.001)
                words("AR-9", at=(-0.0283, 0.0895, 0.026), facing=(-1, 0, 0), on=back, high=0.0095, color=(0.03, 0.03, 0.03))
            else:
                back = side_plate(side, [(0.070, 0.070), (0.074, 0.092), (0.060, 0.106), (-0.022, 0.106), (-0.034, 0.070)], 0.0235, 0.0095)
            bolts([(side * 0.0283, 0.0765, z) for z in (0.064,)] + [(side * 0.0283, 0.0995, 0.050)], (side, 0, 0), on=back, size=0.0036, kind="socket")
            front = side_plate(side, [(-0.108 if side < 0 else -0.140, 0.070), (-0.084 if side < 0 else -0.140, 0.106), (-0.236, 0.106), (-0.262, 0.094), (-0.262, 0.070)], 0.0235, 0.0095)
            bolts([(side * 0.0283, y, z) for y, z in ((0.0765, -0.252), (0.0995, -0.226), (0.0765, -0.150))], (side, 0, 0), on=front, size=0.0036, kind="socket")
            for i in range(3):
                cut(front, box((0.02, 0.0045, 0.030), at=(side * 0.027, 0.0800 + i * 0.0078, -0.196), turn=(0, 0, 0), round=0), round=0.0008, steps=1)
            box((0.0030, 0.0055, 0.050), at=(side * 0.0285, 0.0655, -0.200), round=0.001, stuff=BAND)
            # The lower half has a recess with ribs, and pins.
            cut(lower, plate([(0.020, 0.036), (0.020, 0.058), (-0.104, 0.058), (-0.118, 0.036)], 0.006, at=(side * 0.0225, 0, 0), along="X", round=0.001), round=0.001)
            for i in range(6):
                box((0.0030, 0.0155, 0.0052), at=(side * 0.0202, 0.047, -0.030 - i * 0.0125), turn=(18, 0, 0), round=0.0010, steps=2, stuff=BLACK)
            bolts([(side * 0.022, 0.046, z) for z in (0.060, -0.132, -0.232)], (side, 0, 0), on=lower, size=0.0048, kind="socket")
        # A line of light that says the rifle is awake.
        box((0.0024, 0.0028, 0.040), at=(-0.0262, 0.0672, 0.010), round=0.0008, stuff=LIGHT)
        words("SAFE   FIRE", at=(-0.022, 0.0535, 0.046), facing=(-1, 0, 0), on=lower, high=0.0036)
        tube(0.0068, 0.006, at=(-0.0240, 0.0425, 0.024), along="X", round=0.001, sides=24, stuff=BLACK)
        box((0.0044, 0.0058, 0.021), at=(-0.0282, 0.0435, 0.017), turn=(12, 0, 0), round=0.0014, stuff=BAND)
        # The top: a raised spine with vents behind the sight, and a short rail that carries it.
        spine = plate([(-0.0125, 0.108), (0.0125, 0.108), (0.0095, 0.1165), (-0.0095, 0.1165)], 0.150, at=(0, 0, -0.205), round=0.0016, steps=2, stuff=BODY)
        for i in range(5):
            cut(spine, box((0.0125, 0.010, 0.0085), at=(0, 0.1165, -0.150 - i * 0.0220), turn=(0, 0, 0), round=0), round=0.0014, steps=2)
        box((0.0165, 0.006, 0.135), at=(0, 0.1125, -0.040), round=0.001, stuff=BLACK)
        for i in range(9):
            box((0.0212, 0.0044, 0.0085), at=(0, 0.1172, 0.0195 - i * 0.0150), round=0.0009, steps=1, stuff=BLACK)

        # The screen: a wedge at the back that leans towards the eye.
        with skin("screen"):
            case_ = box((0.0660, 0.0480, 0.0200), at=(0, 0.1235, 0.0700), turn=(-34, 0, 0), round=0.0040, steps=3, stuff=BODY)
            cut(case_, box((0.0560, 0.0360, 0.0060), at=(0, 0.1294, 0.0788), turn=(-34, 0, 0), round=0.0020), round=0.0010)
            box((0.0550, 0.0350, 0.0010), at=(0, 0.1276, 0.0761), turn=(-34, 0, 0), round=0.0003, stuff=SCREEN)
            for side in SIDES:
                box((0.0060, 0.0400, 0.0240), at=(side * 0.0352, 0.1225, 0.0690), turn=(-34, 0, 0), round=0.0020, stuff=PALE)
                box((0.0070, 0.0120, 0.0100), at=(side * 0.0352, 0.1100, 0.0760), turn=(-34, 0, 0), round=0.0020, stuff=BAND)
            # What holds it to the rifle, and a cable that goes forward.
            plate([(0.030, 0.104), (0.080, 0.104), (0.074, 0.118), (0.050, 0.126)], 0.034, along="X", round=0.002, stuff=BLACK)
            hose([(-0.024, 0.112, 0.062), (-0.030, 0.113, 0.040), (-0.0285, 0.1115, 0.000), (-0.0265, 0.1115, -0.090), (-0.024, 0.110, -0.130)], 0.0026, sides=12, stuff=GRIP)
            for z in (0.010, -0.050, -0.110):
                ring(0.0028, 0.0010, at=(-0.0275, 0.1115, z), turn=(90, 0, 0), stuff=STEEL)

    with skin("front"), bone("gun"):
        # Around the barrel: a pale shell with slanted windows, and the steel inside.
        shell = plate([(-0.016, 0.0), (0.016, 0.0), (0.0255, 0.013), (0.0255, 0.046), (0.0150, 0.062), (-0.0150, 0.062), (-0.0255, 0.046), (-0.0255, 0.013)],
                      0.176, at=(0, 0.0475, -0.396), round=0.003, steps=3, stuff=PALE)
        for i in range(4):
            cut(shell, box((0.08, 0.0150, 0.0240), at=(0, 0.0790, -0.334 - i * 0.040), turn=(24, 0, 0), round=0.004, steps=3))
        for i in range(5):
            cut(shell, box((0.0130, 0.02, 0.0140), at=(0, 0.1090, -0.330 - i * 0.032), round=0.003, steps=2), round=0.0012)
        cut(shell, tube(0.0155, 0.30, at=(0, 0.082, -0.4), along="Z", round=0, sides=32))
        for z in (-0.306, -0.486):
            plate([(-0.018, -0.002), (0.018, -0.002), (0.0275, 0.012), (0.0275, 0.047), (0.0160, 0.0640), (-0.0160, 0.0640), (-0.0275, 0.047), (-0.0275, 0.012)],
                  0.012, at=(0, 0.0475, z), round=0.0016, steps=2, stuff=BLACK)
        for side in SIDES:
            bolts([(side * 0.0255, 0.066, z) for z in (-0.320, -0.472)], (side, 0, 0), on=shell, size=0.0038, kind="socket")
        tube(0.0105, 0.42, at=(0, 0.082, -0.44), along="Z", round=0.001, sides=32, stuff=STEEL)
        for i in range(9):
            lathe([(0.0105, 0), (0.0142, 0.0008), (0.0142, 0.0040), (0.0105, 0.0048)], at=(0, 0.082, -0.318 - i * 0.0098), turn=(-90, 0, 0), sides=32, round=0.0004, steps=1, stuff=BRASS)
        tube(0.0052, 0.21, at=(0, 0.1005, -0.40), along="Z", round=0.001, sides=16, stuff=BLACK)
        lathe([(0.0105, 0), (0.0170, 0.004), (0.0170, 0.018), (0.0105, 0.022)], at=(0, 0.082, -0.504), turn=(-90, 0, 0), sides=32, round=0.001, stuff=BLACK)
        box((0.012, 0.022, 0.016), at=(0, 0.096, -0.516), round=0.0025, stuff=BLACK)
        # What takes the flash apart: slots all around.
        brake = lathe([(0.0088, 0), (0.0165, 0.001), (0.0188, 0.010), (0.0188, 0.070), (0.0170, 0.082), (0.0088, 0.082)], at=(0, 0.082, -0.571), turn=(-90, 0, 0), sides=40, round=0.0014, stuff=BLACK)
        for i in range(3):
            for turn in (0, 90):
                cut(brake, box((0.060, 0.0085, 0.0088), at=(0, 0.082, -0.592 - i * 0.0175), turn=(0, 0, turn + 45), round=0.002), round=0.0008, steps=1)
        for i in range(5):
            lathe([(0.0105, 0), (0.0128, 0.0010), (0.0105, 0.0020)], at=(0, 0.082, -0.552 - i * 0.0032), turn=(-90, 0, 0), sides=32, round=0, stuff=STEEL)
        # A lamp on the left, where its light comes from.
        box((0.012, 0.018, 0.034), at=(-0.0310, 0.074, -0.440), round=0.002, stuff=BLACK)
        lathe([(0, 0), (0.0095, 0.001), (0.0105, 0.012), (0.0105, 0.056), (0.0130, 0.064), (0.0130, 0.078), (0.0100, 0.079), (0.0095, 0.074), (0, 0.074)],
              at=(-0.0440, 0.074, -0.406), turn=(-90, 0, 0), sides=32, round=0.0010, stuff=BODY)
        tube(0.0088, 0.0016, at=(-0.0440, 0.074, -0.4815), along="Z", sides=24, round=0.0004, stuff=LAMP)
        for i in range(4):
            ring(0.0106, 0.0010, at=(-0.0440, 0.074, -0.424 - i * 0.0052), turn=(90, 0, 0), stuff=BLACK)
        # The front grip, with ribs for the fingers.
        grip = plate([(-0.312, 0.046), (-0.415, 0.046), (-0.408, 0.030), (-0.392, -0.004), (-0.340, -0.004), (-0.324, 0.028)], 0.036,
                     along="X", round=0.008, steps=4, stuff=GRIP)
        for i in range(5):
            box((0.0385, 0.0035, 0.052), at=(0, 0.004 + i * 0.0072, -0.366), round=0.0016, stuff=GRIP)

    with skin("back"), bone("gun"):
        # The hand's grip, leaning back.
        hand = plate([(-0.012, 0.034), (0.050, 0.034), (0.054, 0.012), (0.046, -0.012), (0.062, -0.084), (0.056, -0.096), (0.008, -0.096), (0.002, -0.088), (0.000, -0.030), (-0.010, 0.006)],
                     0.034, along="X", round=0.010, steps=4, stuff=GRIP)
        for side in SIDES:
            for i in range(9):
                box((0.0022, 0.0030, 0.036), at=(side * 0.0168, -0.020 - i * 0.0068, 0.028 + i * 0.0012), turn=(-8, 0, 0), round=0.0009, steps=1, stuff=GRIP, on=hand)
            tube(0.0055, 0.004, at=(side * 0.0168, 0.010, 0.022), along="X", round=0.001, sides=20, stuff=BLACK)
        # A guard around the trigger.
        guard = [(0, 0.031, -0.076), (0, 0.004, -0.076), (0, -0.0075, -0.062), (0, -0.0095, -0.038), (0, -0.0075, -0.014), (0, 0.002, -0.004)]
        hose(guard, 0.0034, sides=12, stuff=BLACK)
        hose([(0, 0.030, -0.034), (0, 0.016, -0.038), (0, 0.004, -0.0335), (0, -0.001, -0.0290)], 0.0030, sides=12, stuff=STEEL)
        # The stock: two thin tubes and a narrow end, so that the eye looks past it.
        plate([(0.076, 0.054), (0.076, 0.100), (0.092, 0.092), (0.096, 0.060)], 0.036, along="X", round=0.003, steps=3, stuff=BLACK)
        for y in (0.084, 0.064):
            tube(0.0055, 0.150, at=(0, y, 0.165), along="Z", round=0.001, sides=24, stuff=STEEL)
        box((0.015, 0.034, 0.016), at=(0, 0.074, 0.150), round=0.002, stuff=BODY)
        end = plate([(0.236, 0.094), (0.250, 0.092), (0.254, 0.030), (0.250, -0.012), (0.238, -0.012), (0.232, 0.040)], 0.024, along="X", round=0.004, steps=3, stuff=GRIP)

    with skin("sight"), bone("gun"):
        # A sight to look through: a wide hood on a mount that is high enough to look over the screen.
        box((0.034, 0.010, 0.066), at=(0, 0.124, -0.050), round=0.0025, stuff=BLACK)
        for side in SIDES:
            plate([(-0.020, 0.128), (-0.076, 0.128), (-0.070, 0.156), (-0.030, 0.156)], 0.006, at=(side * 0.0125, 0, 0), along="X", round=0.0016, steps=2, stuff=BODY)
            box((0.0050, 0.0075, 0.014), at=(side * 0.0195, 0.1245, -0.050), round=0.0012, stuff=STEEL)
        hood = plate([(-0.0270, 0.0), (0.0270, 0.0), (0.0290, 0.004), (0.0290, 0.036), (0.0200, 0.048), (-0.0200, 0.048), (-0.0290, 0.036), (-0.0290, 0.004)],
                     0.050, at=(0, 0.1540, -0.050), round=0.0028, steps=3, stuff=BLACK)
        cut(hood, plate([(-0.0235, 0.0045), (0.0235, 0.0045), (0.0235, 0.0345), (0.0175, 0.0435), (-0.0175, 0.0435), (-0.0235, 0.0345)], 0.1, at=(0, 0.1540, -0.050), round=0.002), round=0.0012)
        # A pale brow over it, and a stripe on each side.
        plate([(-0.0215, 0.0470), (0.0215, 0.0470), (0.0165, 0.0525), (-0.0165, 0.0525)], 0.040, at=(0, 0.1540, -0.054), round=0.0014, steps=2, stuff=PALE)
        for side in SIDES:
            bolts([(side * 0.0290, 0.164, z) for z in (-0.032, -0.068)], (side, 0, 0), on=hood, size=0.0034, kind="socket")
            box((0.0024, 0.0040, 0.026), at=(side * 0.0296, 0.182, -0.050), round=0.0008, stuff=BAND)
        tube(0.0070, 0.009, at=(0.0325, 0.174, -0.050), along="X", round=0.001, sides=24, stuff=BLACK)
        for i in range(10):
            box((0.0070, 0.0016, 0.0016), at=(0.0327, 0.174 + 0.0068 * math.cos(i * math.tau / 10), -0.050 + 0.0068 * math.sin(i * math.tau / 10)), turn=(math.degrees(i * math.tau / 10), 0, 0), round=0.0003, steps=1, stuff=BLACK)

    with skin("back"), bone("clip"):
        clip = plate([(-0.166, 0.026), (-0.234, 0.026), (-0.236, -0.010), (-0.226, -0.070), (-0.207, -0.124), (-0.143, -0.106), (-0.158, -0.062), (-0.167, -0.010)], 0.028,
                     along="X", round=0.004, steps=3, stuff=PALE)
        for side in SIDES:
            for i in range(4):
                z = -0.222 + i * 0.0165
                box((0.0024, 0.074, 0.0055), at=(side * 0.0140, -0.036, z + 0.0065), turn=(10, 0, 0), round=0.0014, steps=2, stuff=PALE)
            box((0.0024, 0.010, 0.052), at=(side * 0.0140, -0.094, -0.183), turn=(17, 0, 0), round=0.001, stuff=BAND)
        plate([(-0.212, -0.122), (-0.140, -0.102), (-0.1365, -0.112), (-0.2085, -0.133)], 0.033, along="X", round=0.003, steps=3, stuff=GRIP)

    with skin("sight"), bone("bolt"):
        box((0.0035, 0.0215, 0.082), at=(0.0212, 0.084, -0.082), round=0.001, stuff=STEEL)
        box((0.020, 0.009, 0.013), at=(0.0335, 0.0855, -0.048), round=0.0022, steps=3, stuff=BLACK)
        for i in range(3):
            box((0.0205, 0.0014, 0.0016), at=(0.0335, 0.0905, -0.044 - i * 0.0036), round=0.0004, steps=1, stuff=BLACK)
