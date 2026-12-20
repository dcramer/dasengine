"""One leaf of a sliding door: 2 m wide, 3.4 m high and 0.16 m deep, the same from both sides. The leaves meet at X = -1, and the
other one is this one turned around. A wide door is stretched a little."""

from das_art import *

BASE = paint((0.30, 0.29, 0.26), rough=0.45, wear=0.62, dirt=0.65)
DARK = paint((0.040, 0.044, 0.050), rough=0.44, wear=0.55, dirt=0.5)
AMBER = paint((0.72, 0.27, 0.025), rough=0.5, wear=0.65, dirt=0.55)
STEEL = bare((0.42, 0.42, 0.44), rough=0.30, brushed="Y")
WORN = bare((0.20, 0.20, 0.21), rough=0.38)
RUBBER = plastic((0.018, 0.018, 0.020), rough=0.75)
LAMP = light((1.0, 0.62, 0.20), 1.0)
SIDES = (-1, 1)

wear_size(2.0)
with asset("door-leaf", triangles=9000):
    core = box((1.98, 3.38, 0.085), at=(0.0, 1.70, 0), round=0.010, stuff=DARK)
    # The edge where the leaves meet: rubber, and teeth of steel that go into the other one.
    box((0.035, 3.36, 0.10), at=(-0.985, 1.70, 0), round=0.012, stuff=RUBBER)
    for y in (0.55, 1.70, 2.85):
        box((0.20, 0.30, 0.150), at=(-0.875, y, 0), round=0.014, stuff=WORN)
    for side in SIDES:
        face = (0, 0, side)
        z = side * 0.055
        # Three slabs, the middle one with a slanting edge, so that both leaves together show an arrow.
        low = plate([(-0.74, 0.10), (0.94, 0.10), (0.94, 1.06), (-0.46, 1.06), (-0.74, 0.80)], 0.050, at=(0, 0, z), along="Z", round=0.014, steps=3, stuff=BASE)
        mid = plate([(-0.42, 1.14), (0.94, 1.14), (0.94, 2.20), (-0.42, 2.20), (-0.72, 1.90), (-0.72, 1.44)], 0.050, at=(0, 0, z), along="Z", round=0.014, steps=3, stuff=BASE)
        top = plate([(-0.46, 2.28), (0.94, 2.28), (0.94, 3.30), (-0.74, 3.30), (-0.74, 2.54)], 0.050, at=(0, 0, z), along="Z", round=0.014, steps=3, stuff=BASE)
        front = side * 0.080
        bolts([(0.86, y, front) for y in (0.20, 0.96, 1.24, 2.10, 2.38, 3.20)], face, on=low, size=0.024)
        bolts([(-0.64, y, front) for y in (0.20, 3.20)], face, on=low, size=0.024)
        groove([(-0.30, 0.34, front), (0.76, 0.34, front)], face, on=low, wide=0.014, deep=0.010)
        groove([(-0.30, 3.06, front), (0.76, 3.06, front)], face, on=top, wide=0.014, deep=0.010)
        # A field with ribs, and a grip to push it by hand when there is no power.
        recess(low, face, (0.24, 0.70, front), 0.96, 0.42, deep=0.022, stuff=DARK)
        for i in range(5):
            box((0.90, 0.030, 0.030), at=(0.24, 0.56 + i * 0.070, side * 0.066), round=0.008, stuff=WORN)
        recess(mid, face, (-0.36, 1.67, front), 0.20, 0.52, deep=0.026, stuff=DARK)
        tube(0.017, 0.46, at=(-0.36, 1.67, side * 0.078), along="Y", sides=20, round=0.004, stuff=STEEL)
        words("PUSH", at=(-0.03, 1.40, front), facing=face, on=mid, high=0.070, color=(0.05, 0.05, 0.05))
        words("SEAL", at=(0.42, 1.86, front), facing=face, on=mid, high=0.21, color=(0.50, 0.14, 0.03))
        # Stripes along the foot, and the lamp that shows whether there is power.
        for i in range(7):
            box((0.075, 0.150, 0.012), at=(-0.50 + i * 0.22, 0.205, side * 0.081), turn=(0, 0, side * 30), round=0.004, stuff=AMBER)
        box((0.050, 0.94, 0.022), at=(-0.795, 1.12, side * 0.066), round=0.008, stuff=WORN)
        box((0.022, 0.88, 0.024), at=(-0.795, 1.12, side * 0.070), round=0.006, stuff=LAMP)
        box((0.050, 0.94, 0.022), at=(-0.795, 2.28, side * 0.066), round=0.008, stuff=WORN)
        box((0.022, 0.88, 0.024), at=(-0.795, 2.28, side * 0.070), round=0.006, stuff=LAMP)
        louvres((0.34, 2.72, side * 0.082), face, 0.70, 5, stuff=WORN)
