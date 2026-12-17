"""What stands around in stations: a cargo crate and a workbench. They stand on the ground."""

from das_art import *

TAN = paint((0.52, 0.34, 0.13), rough=0.50, wear=0.55, dirt=0.60)
SHELL = paint((0.30, 0.33, 0.36), rough=0.42, wear=0.5, dirt=0.5)
DARK = paint((0.050, 0.054, 0.062), rough=0.48, wear=0.5, dirt=0.5)
RED = paint((0.46, 0.055, 0.035), rough=0.40, wear=0.55, dirt=0.4)
STEEL = bare((0.46, 0.46, 0.48), rough=0.28, brushed="X")
TOP = bare((0.34, 0.34, 0.35), rough=0.36, dirt=0.65, brushed="X")
RUBBER = plastic((0.024, 0.024, 0.026), rough=0.72)
WHITE = light((0.80, 0.92, 1.0))
BLUE = light((0.16, 0.62, 1.0))
SIDES = (-1, 1)

wear_size(1.4)
with asset("cargo", triangles=5600):
    body = box((0.95, 0.95, 0.95), at=(0, 0.5, 0), round=0.020, steps=3, stuff=TAN)
    for number in range(4):
        turn = (0, number * 90, 0)

        def at(x, y, up=0.0):
            return turned((x, y, 0.475 + up), turn)

        out = turned((0, 0, 1), turn)
        # Pressed sheet with ribs, and on two sides a latch.
        cut(body, box((0.72, 0.62, 0.06), at=at(0, 0.50), turn=turn, round=0.030), round=0.006)
        for i in range(6):
            box((0.052, 0.58, 0.040), at=at(-0.30 + i * 0.12, 0.50, -0.020), turn=turn, round=0.014, steps=3, stuff=TAN)
        if number % 2 == 0:
            box((0.15, 0.12, 0.035), at=at(0, 0.805, 0.006), turn=turn, round=0.010, stuff=DARK)
            box((0.060, 0.150, 0.025), at=at(0, 0.765, 0.028), turn=turn, round=0.008, stuff=STEEL)
        else:
            hose([at(-0.11, 0.62, 0.0), at(-0.11, 0.62, 0.012), at(0.11, 0.62, 0.012), at(0.11, 0.62, 0.0)], 0.013, smooth=4, stuff=RUBBER)
            for x in SIDES:
                box((0.05, 0.07, 0.030), at=at(x * 0.11, 0.62, -0.012), turn=turn, round=0.006, stuff=STEEL)
    with skin("frame"):
        for x in SIDES:
            for z in SIDES:
                post = box((0.075, 0.99, 0.075), at=(x * 0.4615, 0.5, z * 0.4615), round=0.010, stuff=DARK)
                bolts([(x * 0.462, y, z * 0.499) for y in (0.16, 0.5, 0.84)], (0, 0, z), on=post, size=0.012)
                bolts([(x * 0.499, y, z * 0.462) for y in (0.16, 0.5, 0.84)], (x, 0, 0), on=post, size=0.012)
            for y in (0.0375, 0.9625):
                box((0.075, 0.075, 0.99), at=(x * 0.4615, y, 0), round=0.010, stuff=DARK)
                box((0.99, 0.075, 0.075), at=(0, y, x * 0.4615), round=0.010, stuff=DARK)
                # Corners, a little larger than the bars that meet in them.
                for z in SIDES:
                    box((0.092, 0.092, 0.092), at=(x * 0.4555, 0.5 + (y - 0.5) * 0.985, z * 0.4555), round=0.012, stuff=STEEL)
        lid = box((0.86, 0.030, 0.86), at=(0, 0.970, 0), round=0.010, stuff=TAN)
        for turn, up in ((45, 0.0), (-45, 0.0015)):
            box((1.05, 0.016, 0.060), at=(0, 0.987 + up, 0), turn=(0, turn, 0), round=0.005, stuff=DARK)
        words("40 KG", at=(-0.22, 0.9855, 0.02), facing=(0, 1, 0), on=lid, high=0.07)

wear_size(1.0)
with asset("bench", triangles=11000):
    # The top is at 0.82 metres, two metres long. Drawers on the left, a shelf on the right, a vice and tools on it.
    box((2.0, 0.045, 0.80), at=(0, 0.800, 0), round=0.008, steps=3, stuff=TOP)
    box((1.96, 0.040, 0.76), at=(0, 0.758, 0), round=0.006, stuff=DARK)
    for x in SIDES:
        for z in SIDES:
            leg = box((0.070, 0.74, 0.070), at=(x * 0.94, 0.37, z * 0.345), round=0.008, stuff=SHELL)
            box((0.12, 0.020, 0.12), at=(x * 0.93, 0.010, z * 0.335), round=0.005, stuff=DARK)
        box((0.050, 0.060, 0.62), at=(x * 0.94, 0.16, 0), round=0.006, stuff=SHELL)
    box((1.02, 0.025, 0.66), at=(0.42, 0.18, 0), round=0.005, stuff=SHELL)
    with skin("drawers"):
        box((0.78, 0.66, 0.66), at=(-0.52, 0.405, 0), round=0.012, steps=3, stuff=RED)
        for z in SIDES:
            for y, high in ((0.655, 0.12), (0.515, 0.12), (0.315, 0.24)):
                front = box((0.71, high, 0.026), at=(-0.52, y, z * 0.332), round=0.008, stuff=RED)
                hose([(-0.70, y + high * 0.22, z * 0.340), (-0.70, y + high * 0.22, z * 0.374), (-0.34, y + high * 0.22, z * 0.374), (-0.34, y + high * 0.22, z * 0.340)], 0.009, smooth=3, stuff=STEEL)
        # Boxes on the shelf.
        for x, wide, high, stuff in ((0.12, 0.30, 0.22, SHELL), (0.50, 0.34, 0.28, DARK), (0.80, 0.17, 0.18, RED)):
            box((wide, high, 0.40), at=(x, 0.1925 + high / 2, 0.02), round=0.014, steps=3, stuff=stuff)
            box((wide + 0.012, 0.030, 0.412), at=(x, 0.1925 + high * 0.8, 0.02), round=0.008, stuff=stuff)
    with skin("tools"):
        # A vice.
        box((0.17, 0.030, 0.22), at=(0.66, 0.836, 0.10), round=0.006, stuff=SHELL)
        box((0.11, 0.055, 0.17), at=(0.66, 0.868, 0.10), round=0.010, stuff=SHELL)
        for z in (0.055, 0.150):
            box((0.150, 0.040, 0.034), at=(0.66, 0.880, z), round=0.006, stuff=STEEL)
        tube(0.013, 0.16, at=(0.66, 0.866, 0.235), along="Z", sides=20, stuff=STEEL)
        tube(0.006, 0.15, at=(0.66, 0.866, 0.310), along="X", sides=14, stuff=STEEL)
        # A mat with tools, and a flat screen that shows the plans.
        box((0.62, 0.005, 0.44), at=(-0.05, 0.825, 0.03), round=0.002, stuff=RUBBER)
        for i, (long, stuff) in enumerate(((0.19, RED), (0.16, TAN), (0.21, RED), (0.14, DARK))):
            x = -0.26 + i * 0.075
            tube(0.013, 0.085, at=(x, 0.841, 0.14), along="Z", sides=16, round=0.004, stuff=stuff)
            tube(0.0045, long, at=(x, 0.841, 0.10 - long / 2), along="Z", sides=12, round=0.001, stuff=STEEL)
        wrench = plate([(-0.016, -0.11), (0.016, -0.11), (0.013, 0.07), (0.034, 0.10), (0.030, 0.135), (0.012, 0.115), (-0.012, 0.115), (-0.030, 0.135), (-0.034, 0.10), (-0.013, 0.07)], 0.010, at=(0.12, 0.834, 0.03), turn=(0, 20, 0), along="Y", round=0.003, stuff=STEEL)
        slab = box((0.34, 0.016, 0.24), at=(-0.62, 0.832, 0.02), round=0.007, stuff=DARK)
        box((0.31, 0.004, 0.21), at=(-0.62, 0.8405, 0.02), round=0.002, stuff=glass())
        for z, wide in ((-0.05, 0.20), (-0.01, 0.26), (0.03, 0.14), (0.07, 0.22)):
            box((wide, 0.0015, 0.008), at=(-0.62 - (0.28 - wide) / 2, 0.8430, 0.02 + z), round=0.0005, stuff=BLUE)
        # A lamp on an arm.
        lathe([(0.055, 0.822), (0.055, 0.840), (0.020, 0.848), (0, 0.848)], at=(0.90, 0, -0.30), sides=28, round=0.003, stuff=DARK)
        hose([(0.90, 0.84, -0.30), (0.90, 1.02, -0.34), (0.90, 1.17, -0.30), (0.90, 1.20, -0.20)], 0.009, smooth=8, stuff=STEEL)
        box((0.10, 0.026, 0.19), at=(0.90, 1.195, -0.13), turn=(12, 0, 0), round=0.010, stuff=DARK)
        box((0.078, 0.008, 0.16), at=(0.90, 1.181, -0.133), turn=(12, 0, 0), round=0.002, stuff=WHITE)
