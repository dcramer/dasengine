"""A crate for cargo, as they stand around in every station. The front is one of its long sides."""

from das_art import *

ORANGE = paint((0.62, 0.20, 0.035), wear=0.6, dirt=0.6)
DARK = paint((0.055, 0.060, 0.068), wear=0.5, dirt=0.5)
RUBBER = plastic((0.025, 0.025, 0.027), rough=0.75)
STEEL = bare(brushed="Y")
SIDES = (-1, 1)

with asset("crate", triangles=6000):
    wide, high, deep = 1.2, 0.8, 0.8
    x_end, z_end = wide / 2, deep / 2
    body = box((wide - 0.06, high - 0.10, deep - 0.06), at=(0, high / 2, 0), round=0.018, stuff=ORANGE)
    # Sunk fields on all sides, with ribs in the long ones.
    for side in SIDES:
        z = side * (z_end - 0.03)
        cut(body, box((0.86, 0.46, 0.05), at=(0, high / 2, z), round=0.02))
        for i in range(5):
            box((0.035, 0.42, 0.03), at=(-0.32 + i * 0.16, high / 2, z - side * 0.022), round=0.009, stuff=ORANGE)
        cut(body, box((0.05, 0.40, 0.44), at=(side * (x_end - 0.03), high / 2, 0), round=0.02))
    # A frame of dark steel around all edges.
    with skin("frame"):
        for x in SIDES:
            for z in SIDES:
                post = box((0.085, high - 0.03, 0.085), at=(x * (x_end - 0.0425), high / 2, z * (z_end - 0.0425)), round=0.012, stuff=DARK)
                bolts([(x * (x_end - 0.045), y, z * z_end) for y in (0.17, 0.63)], (0, 0, z), on=post, size=0.011)
                bolts([(x * x_end, y, z * (z_end - 0.045)) for y in (0.17, 0.63)], (x, 0, 0), on=post, size=0.011)
                for y in (0.045, high - 0.045):
                    cap = box((0.125, 0.09, 0.125), at=(x * (x_end - 0.0575), y, z * (z_end - 0.0575)), round=0.012, stuff=DARK)
                    cut(cap, tube(0.024, 0.05, at=(x * (x_end - 0.0575), y, z * z_end), along="Z", round=0, sides=24), round=0.004)
        for y in (0.045, high - 0.045):
            for side in SIDES:
                rail = box((wide - 0.2, 0.07, 0.06), at=(0, y, side * (z_end - 0.035)), round=0.01, stuff=DARK)
                bolts([(x, y, side * (z_end - 0.005)) for x in (-0.42, -0.14, 0.14, 0.42)], (0, 0, side), on=rail, size=0.009, kind="socket")
                box((0.06, 0.07, deep - 0.2), at=(side * (x_end - 0.035), y, 0), round=0.01, stuff=DARK)
        for x in (-0.36, 0.36):
            box((0.09, 0.13, 0.022), at=(x, high - 0.12, -z_end + 0.002), round=0.006, stuff=STEEL)
            tube(0.011, 0.11, at=(x, high - 0.075, -z_end - 0.012), along="X", round=0.002, sides=16, stuff=STEEL)
            box((0.05, 0.075, 0.014), at=(x, high - 0.125, -z_end - 0.013), turn=(-6, 0, 0), round=0.005, stuff=RUBBER)
        for side in SIDES:
            x = side * (x_end - 0.035)
            out = [(0, -0.13), (0.045, -0.115), (0.05, 0), (0.045, 0.115), (0, 0.13)]
            hose([(x + side * far, 0.42, z) for far, z in out], 0.011, stuff=STEEL)
            for z in (-0.13, 0.13):
                box((0.02, 0.07, 0.05), at=(x - side * 0.012, 0.42, z), round=0.005, stuff=DARK)
    # The lid, with a seam around it and strips against slipping.
    lid = box((wide - 0.22, 0.03, deep - 0.22), at=(0, high - 0.035, 0), round=0.01, stuff=ORANGE)
    top = high - 0.02
    groove([(-0.36, top, -0.2), (0.36, top, -0.2), (0.36, top, 0.2), (-0.36, top, 0.2), (-0.36, top, -0.2)], (0, 1, 0), on=lid)
    for i in range(6):
        box((0.045, 0.012, 0.30), at=(-0.25 + i * 0.1, top + 0.002, 0), round=0.005, stuff=RUBBER)
    words("CARGO 07", at=(0, 0.115, -z_end + 0.03), facing=(0, 0, -1), on=body, high=0.035)
