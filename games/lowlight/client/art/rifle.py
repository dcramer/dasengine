"""The marines' rifle. The right hand holds it at 0 0 0, and it points to -Z. Bones and spots are in rifle.model."""

from das_art import *

skeleton("../models/rifle.model")

wear_size(0.32)
BODY = paint((0.085, 0.092, 0.098), rough=0.42, wear=0.45, dirt=0.35)
PALE = paint((0.42, 0.43, 0.40), rough=0.46, wear=0.55, dirt=0.45)
GRIP = plastic((0.022, 0.022, 0.024), rough=0.68, grain=0.0005)
STEEL = bare((0.40, 0.40, 0.42), rough=0.28, brushed="Z")
BLACK = bare((0.10, 0.10, 0.11), rough=0.34)
BRASS = bare((0.62, 0.42, 0.18), rough=0.25, dirt=0.2)
BAND = paint((0.78, 0.26, 0.03), wear=0.5)
LIGHT = light((0.25, 0.75, 1.0))
SIDES = (-1, 1)

with asset("rifle", triangles=16000):
    with bone("gun"):
        # The receiver: upper and lower half with a seam between them.
        upper = plate([(0.095, 0.064), (0.102, 0.098), (0.080, 0.110), (-0.285, 0.110), (-0.30, 0.100), (-0.30, 0.064)],
                      0.052, along="X", round=0.0045, steps=3, stuff=BODY)
        lower = plate([(0.095, 0.061), (-0.245, 0.061), (-0.245, 0.030), (-0.235, 0.018), (-0.150, 0.018), (-0.135, 0.030),
                       (0.052, 0.030), (0.066, 0.020), (0.095, 0.034)], 0.046, along="X", round=0.0035, steps=3, stuff=BODY)
        # The window where empty shells come out, on the right.
        cut(upper, box((0.02, 0.024, 0.086), at=(0.028, 0.084, -0.082), round=0.003))
        for side in SIDES:
            cut(upper, box((0.006, 0.009, 0.12), at=(side * 0.026, 0.084, -0.225), round=0.002))
            bolts([(side * 0.023, 0.046, z) for z in (0.072, -0.128, -0.232)], (side, 0, 0), on=lower, size=0.0042, kind="socket")
            bolts([(side * 0.026, 0.100, z) for z in (0.066, -0.165)], (side, 0, 0), on=upper, size=0.0030, kind="socket")
            groove([(side * 0.026, 0.0725, 0.088), (side * 0.026, 0.0725, -0.165), (side * 0.026, 0.105, -0.180)], (side, 0, 0), on=upper, wide=0.0011, deep=0.001)
            box((0.0035, 0.013, 0.070), at=(side * 0.0265, 0.0835, -0.225), round=0.001, stuff=BAND)
        words("AR-9", at=(-0.026, 0.093, -0.045), facing=(-1, 0, 0), on=upper, high=0.0085)
        words("SAFE   FIRE", at=(-0.023, 0.052, 0.004), facing=(-1, 0, 0), on=lower, high=0.0042)
        tube(0.0065, 0.006, at=(-0.0255, 0.0425, 0.004), along="X", round=0.001, sides=20, stuff=BLACK)
        box((0.004, 0.0055, 0.019), at=(-0.0295, 0.0425, -0.002), turn=(12, 0, 0), round=0.0014, stuff=BLACK)
        # A rail along the top. Its teeth are real, because they stand against the light.
        box((0.0165, 0.006, 0.43), at=(0, 0.1125, -0.155), round=0.001, stuff=BLACK)
        for i in range(27):
            box((0.0212, 0.0044, 0.0085), at=(0, 0.1172, 0.050 - i * 0.0158), round=0.0009, steps=1, stuff=BLACK)

    with skin("front"), bone("gun"):
        # Around the barrel: a pale shell with windows, and the steel inside.
        shell = plate([(-0.018, 0.0), (0.018, 0.0), (0.0265, 0.012), (0.0265, 0.050), (0.018, 0.064), (-0.018, 0.064), (-0.0265, 0.050), (-0.0265, 0.012)],
                      0.200, at=(0, 0.0475, -0.396), round=0.003, steps=3, stuff=PALE)
        for i in range(4):
            cut(shell, box((0.08, 0.0115, 0.030), at=(0, 0.0805, -0.330 - i * 0.043), turn=(0, 0, 0), round=0.005, steps=3))
        cut(shell, tube(0.0155, 0.30, at=(0, 0.082, -0.4), along="Z", round=0, sides=32))
        for side in SIDES:
            bolts([(side * 0.0265, 0.066, z) for z in (-0.312, -0.480)], (side, 0, 0), on=shell, size=0.0036, kind="socket")
        tube(0.0105, 0.42, at=(0, 0.082, -0.44), along="Z", round=0.001, sides=32, stuff=STEEL)
        tube(0.0052, 0.21, at=(0, 0.0995, -0.40), along="Z", round=0.001, sides=16, stuff=BLACK)
        lathe([(0.0105, 0), (0.0165, 0.004), (0.0165, 0.016), (0.0105, 0.020)], at=(0, 0.082, -0.508), turn=(-90, 0, 0), sides=32, round=0.001, stuff=BLACK)
        box((0.012, 0.022, 0.016), at=(0, 0.096, -0.516), round=0.0025, stuff=BLACK)
        # What takes the flash apart: slots all around.
        brake = tube(0.0178, 0.082, at=(0, 0.082, -0.612), along="Z", hole=0.0085, sides=40, round=0.0018, stuff=BLACK)
        for i in range(3):
            for turn in (0, 90):
                cut(brake, box((0.060, 0.0085, 0.0088), at=(0, 0.082, -0.592 - i * 0.0175), turn=(0, 0, turn + 45), round=0.002), round=0.0008, steps=1)
        for i in range(5):
            lathe([(0.0105, 0), (0.0128, 0.0010), (0.0105, 0.0020)], at=(0, 0.082, -0.552 - i * 0.0032), turn=(-90, 0, 0), sides=32, round=0, stuff=STEEL)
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
        # The stock: a tube, a frame and a rubber end.
        tube(0.0150, 0.115, at=(0, 0.072, 0.145), along="Z", round=0.002, sides=32, stuff=BLACK)
        lathe([(0.0150, 0), (0.0195, 0.002), (0.0195, 0.010), (0.0150, 0.012)], at=(0, 0.072, 0.096), turn=(90, 0, 0), sides=24, round=0.001, stuff=STEEL)
        stock = plate([(0.125, 0.094), (0.245, 0.097), (0.245, -0.038), (0.226, -0.040), (0.205, 0.006), (0.150, 0.042), (0.125, 0.050)], 0.042,
                      along="X", round=0.007, steps=4, stuff=BODY)
        cut(stock, plate([(0.170, 0.050), (0.224, 0.050), (0.224, -0.002), (0.212, 0.010)], 0.1, along="X", round=0.004, steps=3))
        for side in SIDES:
            bolts([(side * 0.021, 0.074, z) for z in (0.142, 0.226)], (side, 0, 0), on=stock, size=0.004, kind="socket")
            groove([(side * 0.021, 0.064, 0.132), (side * 0.021, 0.064, 0.240)], (side, 0, 0), on=stock, wide=0.0011, deep=0.001)
        end = plate([(0.244, 0.099), (0.258, 0.095), (0.262, 0.030), (0.258, -0.036), (0.244, -0.042)], 0.044, along="X", round=0.005, steps=3, stuff=GRIP)
        for i in range(12):
            box((0.036, 0.0030, 0.003), at=(0, -0.028 + i * 0.0102, 0.2605), round=0.0009, steps=1, stuff=GRIP)
        # The counter for whoever aims.
        box((0.030, 0.026, 0.012), at=(0, 0.090, 0.100), round=0.003, stuff=BLACK)
        box((0.022, 0.018, 0.004), at=(0, 0.090, 0.1052), round=0.001, stuff=LIGHT)

    with skin("sight"), bone("gun"):
        # A sight to look through: a hood around two panes.
        box((0.030, 0.010, 0.062), at=(0, 0.124, -0.050), round=0.0025, stuff=BLACK)
        hood = plate([(-0.019, 0.0), (0.019, 0.0), (0.019, 0.034), (0.013, 0.042), (-0.013, 0.042), (-0.019, 0.034)], 0.062, at=(0, 0.1285, -0.050), round=0.0028, steps=3, stuff=BODY)
        cut(hood, plate([(-0.0145, 0.004), (0.0145, 0.004), (0.0145, 0.032), (0.0105, 0.0375), (-0.0105, 0.0375), (-0.0145, 0.032)], 0.1, at=(0, 0.1285, -0.050), round=0.002), round=0.0012)
        for side in SIDES:
            bolts([(side * 0.019, 0.142, z) for z in (-0.028, -0.072)], (side, 0, 0), on=hood, size=0.0028, kind="socket")
        tube(0.0062, 0.008, at=(0.0225, 0.150, -0.050), along="X", round=0.001, sides=20, stuff=BLACK)
        for i in range(10):
            box((0.0062, 0.0016, 0.0016), at=(0.0226, 0.150 + 0.0060 * math.cos(i * math.tau / 10), -0.050 + 0.0060 * math.sin(i * math.tau / 10)), turn=(math.degrees(i * math.tau / 10), 0, 0), round=0.0003, steps=1, stuff=BLACK)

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
