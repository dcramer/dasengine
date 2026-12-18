"""The hull of ships and stations: block, wall, floor, slope, frame, piston and rotor. The middle of each is at 0 0 0.

They fill their cells, so that neighbours meet. What takes the builder's colour is nearly white here."""

from das_art import *

PALE = paint((0.60, 0.62, 0.64), rough=0.44, wear=0.38, dirt=0.40)
FIELD = paint((0.47, 0.49, 0.51), rough=0.50, wear=0.30, dirt=0.50, seed=3)
DARK = paint((0.050, 0.054, 0.062), rough=0.48, wear=0.45, dirt=0.45)
DECK = paint((0.115, 0.122, 0.132), rough=0.55, wear=0.65, dirt=0.60)
YELLOW = paint((0.66, 0.38, 0.045), rough=0.42, wear=0.60, dirt=0.55)
STEEL = bare((0.46, 0.46, 0.48), rough=0.28, brushed="Y")
RUBBER = plastic((0.024, 0.024, 0.026), rough=0.72)
AMBER = light((1.0, 0.46, 0.09))
SIDES = (-1, 1)
GAP = 0.003
ALL = [(0, 0, 0), (0, 90, 0), (0, 180, 0), (0, 270, 0), (90, 0, 0), (-90, 0, 0)]


def face(turn, far):
    """Where a point (x, y) of a side is, `up` metres above it, and which way it faces. The side is `far` from the middle."""

    def at(x, y, up=0.0):
        return turned((x, y, far + up), turn)

    return at, turned((0, 0, 1), turn)


wear_size(1.4)
with asset("block", triangles=2400):
    half = 0.25 - GAP
    body = box((half * 2,) * 3, round=0.014, steps=3, stuff=PALE)
    for number, turn in enumerate(ALL):
        at, out = face(turn, half)
        cut(body, box((0.33, 0.33, 0.024), at=at(0, 0), turn=turn, round=0.018), round=0.004)
        box((0.29, 0.29, 0.014), at=at(0, 0, -0.008), turn=turn, round=0.010, stuff=FIELD)
        bolts([at(x * 0.205, y * 0.205) for x in SIDES for y in SIDES], out, on=body, size=0.011)

def side_of_plate(body, turn, far, wide, high):
    """One side of a plate that stands for several blocks. The larger it is, the more there is on it."""
    at, out = face(turn, far)
    if wide < high:
        # Lengthwise, whichever way it lies.
        flat = at
        wide, high, at = high, wide, lambda x, y, up=0.0: flat(-y, x, up)
        lying = True
    else:
        lying = False
    size = (lambda w, h, d: (h, w, d)) if lying else (lambda w, h, d: (w, h, d))
    if high < 0.6:
        # A narrow side: a long sunk strip between two rows of bolts, or only a few bolts on a small one.
        if wide > 0.6:
            cut(body, box(size(wide - 0.26, 0.20, 0.020), at=at(0, 0), turn=turn, round=0.030), round=0.004)
            box(size(wide - 0.30, 0.16, 0.012), at=at(0, 0, -0.006), turn=turn, round=0.022, stuff=FIELD)
        bolts([at(x * (wide / 2 - 0.055), y * 0.17) for x in SIDES for y in SIDES], out, on=body, size=0.012)
        return
    # A broad side: a large sunk field, and beside it a strip with an opening for service.
    part = 0.34 if wide > 1.2 else 0.0
    middle = -part / 2
    cut(body, box(size(wide - part - 0.20, high - 0.20, 0.028), at=at(middle, 0), turn=turn, round=0.050), round=0.005)
    sheet = box(size(wide - part - 0.26, high - 0.26, 0.018), at=at(middle, 0, -0.008), turn=turn, round=0.036, steps=3, stuff=FIELD)
    bolts([at(middle + x * ((wide - part) / 2 - 0.19), y * (high / 2 - 0.19)) for x in SIDES for y in SIDES], out, on=sheet, size=0.014)
    if part:
        groove([at(middle - (wide - part) / 2 + 0.16, 0, 0.001), at(middle + (wide - part) / 2 - 0.16, 0, 0.001)], out, on=sheet, wide=0.009, deep=0.006)
        x = wide / 2 - 0.22
        cut(body, box(size(0.22, high - 0.34, 0.036), at=at(x, 0), turn=turn, round=0.022), round=0.004)
        for i in range(int((high - 0.42) / 0.07)):
            box(size(0.18, 0.040, 0.012), at=at(x, -(high - 0.42) / 2 + 0.035 + i * 0.07, -0.010), turn=turn, round=0.005, stuff=DARK)
    for x in SIDES:
        bolts([at(x * (wide / 2 - 0.045), y) for y in (-high / 2 + 0.06, 0, high / 2 - 0.06)], out, on=body, size=0.012)


# Several blocks of one colour that lie side by side: the game shows one of these in their place.
for cells, most in (((4, 4, 1), 5200), ((4, 2, 2), 5200), ((4, 2, 1), 4200), ((2, 2, 2), 5600), ((4, 1, 1), 4200), ((2, 2, 1), 2800), ((2, 1, 1), 2000)):
    wear_size(1.6)
    with asset("hull-%d%d%d" % cells, triangles=most):
        x, y, z = (n * 0.25 - GAP for n in cells)
        body = box((x * 2, y * 2, z * 2), round=0.018, steps=3, stuff=PALE)
        for turn, far, wide, high in ((ALL[0], z, x, y), (ALL[2], z, x, y), (ALL[1], x, z, y), (ALL[3], x, z, y), (ALL[4], y, x, z), (ALL[5], y, x, z)):
            side_of_plate(body, turn, far, wide * 2, high * 2)

wear_size(1.6)
with asset("wall", triangles=5000):
    wide, deep = 1.0 - GAP, 0.25 - GAP
    body = box((wide * 2, wide * 2, deep * 2), round=0.020, steps=3, stuff=PALE)
    for turn in ((0, 0, 0), (0, 180, 0)):
        at, out = face(turn, deep)
        with skin("front" if turn[1] == 0 else "back"):
            # One large sunk field, two small ones, and a strip with a handle.
            for x, y, w, h in ((-0.30, 0.22, 1.10, 1.24), (0.62, 0.52, 0.50, 0.64), (0.62, -0.14, 0.50, 0.52)):
                cut(body, box((w, h, 0.050), at=at(x, y), turn=turn, round=0.050), round=0.006)
                sheet = box((w - 0.07, h - 0.07, 0.030), at=at(x, y, -0.015), turn=turn, round=0.034, steps=3, stuff=FIELD)
                bolts([at(x + i * (w / 2 - 0.075), y + j * (h / 2 - 0.075)) for i in SIDES for j in SIDES], out, on=sheet, size=0.015)
            groove([at(-0.30, y) for y in (0.80, -0.36)], out, on=body, wide=0.010, deep=0.006)
            cut(body, box((1.70, 0.24, 0.060), at=at(0, -0.71), turn=turn, round=0.030), round=0.006)
            for i in range(14):
                box((0.075, 0.19, 0.014), at=at(-0.74 + i * 0.092, -0.71, -0.018), turn=turn, round=0.005, stuff=DARK)
            hose([at(0.60, -0.71, -0.028), at(0.60, -0.71, 0.006), at(0.80, -0.71, 0.006), at(0.80, -0.71, -0.028)], 0.012, smooth=3, stuff=STEEL)
            bolts([at(x * 0.945, y) for x in SIDES for y in (-0.92, -0.46, 0.0, 0.46, 0.92)], out, on=body, size=0.014)
            groove([at(-0.98, 0.925), at(0.98, 0.925)], out, on=body, wide=0.008, deep=0.006)

with asset("floor", triangles=5200):
    wide, deep = 1.0 - GAP, 0.25 - GAP
    body = box((wide * 2, deep * 2, wide * 2), round=0.014, steps=3, stuff=DARK)
    for up, name in ((1, "top"), (-1, "under")):
        with skin(name):
            for x in SIDES:
                for z in SIDES:
                    middle = Vector((x * 0.497, up * deep, z * 0.497))
                    cut(body, box((0.93, 0.060, 0.93), at=middle, round=0.020), round=0.004)
                    if up > 0:
                        tread = box((0.905, 0.040, 0.905), at=middle - Vector((0, 0.022, 0)), round=0.008, stuff=DECK)
                        # Tears that shoes hold on to. They lie across each other.
                        for i in range(13):
                            for j in range(13):
                                spot = middle + Vector((-0.40 + i * 0.0667, -0.0015, -0.40 + j * 0.0667))
                                ball((0.044, 0.011, 0.014), at=spot, turn=(0, 45 if (i + j) % 2 else -45, 0), sides=12, stuff=DECK, on=tread)
                        bolts([middle + Vector((i * 0.42, -0.002, j * 0.42)) for i in SIDES for j in SIDES], (0, 1, 0), on=tread, size=0.013, kind="socket")
                    else:
                        for i in range(9):
                            box((0.90, 0.10, 0.022), at=middle + Vector((0, 0.020, -0.40 + i * 0.10)), round=0.004, stuff=STEEL)
    for turn in ALL[:4]:
        at, out = face(turn, wide)
        bolts([at(x, 0) for x in (-0.8, -0.4, 0.0, 0.4, 0.8)], out, on=body, size=0.016)
        groove([at(-0.96, 0.10), at(0.96, 0.10)], out, on=body, wide=0.008, deep=0.006)

wear_size(1.4)
with asset("slope", triangles=3600):
    half = 0.5 - GAP
    body = plate([(-half, -half), (half, -half), (half, -half + 0.012), (-half + 0.012, half), (-half, half)], half * 2, along="X", round=0.012, steps=3, stuff=PALE)
    lean = (45, 0, 0)
    out = Vector((0, 1, 1)).normalized()

    def on_slope(x, along, up=0.0):
        """`along` goes up the slope."""
        return Vector((x, 0, 0)) + Vector((0, 1, -1)).normalized() * along + out * (up + 0.0045)

    for x in SIDES:
        cut(body, box((0.40, 0.034, 1.10), at=on_slope(x * 0.225, 0), turn=lean, round=0.024), round=0.004)
        sheet = box((0.36, 0.020, 1.06), at=on_slope(x * 0.225, 0, -0.012), turn=lean, round=0.014, stuff=FIELD)
        bolts([on_slope(x * 0.225 + i * 0.145, j * 0.49, -0.002) for i in SIDES for j in SIDES], out, on=sheet, size=0.013)
    bolts([on_slope(x * 0.468, y) for x in SIDES for y in (-0.5, 0.0, 0.5)], out, on=body, size=0.011)
    for side in SIDES:
        cut(body, plate([(-0.40, -0.40), (0.24, -0.40), (-0.40, 0.24)], 0.05, at=(side * half, 0, 0), along="X", round=0.010), round=0.004)
        plate([(-0.375, -0.375), (0.18, -0.375), (-0.375, 0.18)], 0.026, at=(side * (half - 0.016), 0, 0), along="X", round=0.008, stuff=FIELD)
    for turn in ((0, 180, 0), (90, 0, 0)):
        at, away = face(turn, half)
        bolts([at(x * 0.42, y * 0.42) for x in SIDES for y in SIDES], away, on=body, size=0.014)

with asset("frame", triangles=5200):
    half, thick = 0.5 - GAP, 0.062
    far = half - thick / 2
    # Twelve bars, each an open profile, with corner blocks and thin braces across.
    for axis in range(3):
        for a in SIDES:
            for b in SIDES:
                size, spot = [thick] * 3, [0, 0, 0]
                size[axis] = 1.0 - 2 * GAP
                spot[(axis + 1) % 3], spot[(axis + 2) % 3] = a * far, b * far
                bar = box(size, at=spot, round=0.007, stuff=YELLOW)
                for other, sign in (((axis + 1) % 3, a), ((axis + 2) % 3, b)):
                    slot, where = [0.030] * 3, list(spot)
                    slot[axis] = 0.74
                    where[other] += sign * thick / 2
                    cut(bar, box(slot, at=where, round=0.006))
    for x in SIDES:
        for y in SIDES:
            for z in SIDES:
                knot = box((0.108,) * 3, at=(x * (half - 0.0525), y * (half - 0.0525), z * (half - 0.0525)), round=0.012, stuff=DARK)
                for i in range(3):
                    way, spot = [0, 0, 0], [x * (half - 0.0525), y * (half - 0.0525), z * (half - 0.0525)]
                    way[i] = (x, y, z)[i]
                    spot[i] = way[i] * (half + 0.0015)
                    bolts([spot], way, on=knot, size=0.018)

wear_size(1.0)
with asset("piston", triangles=4200):
    foot = box((0.494, 0.12, 0.494), at=(0, -0.437, 0), round=0.012, steps=3, stuff=DARK)
    bolts([(x * 0.195, -0.377, z * 0.195) for x in SIDES for z in SIDES], (0, 1, 0), on=foot, size=0.020)
    lathe([(0.185, -0.38), (0.185, 0.30), (0.215, 0.31), (0.215, 0.40), (0.150, 0.41), (0, 0.41)], sides=48, round=0.008, stuff=YELLOW)
    for y in (-0.26, 0.0, 0.22):
        band(0.187, 0.045, 0.010, at=(0, y, 0), sides=48, stuff=DARK)
    lathe([(0.150, 0.38), (0.150, 0.440), (0.118, 0.452), (0.118, 0.40)], sides=40, round=0.004, stuff=RUBBER)
    lathe([(0.112, 0.35), (0.112, 0.470), (0, 0.470)], sides=40, round=0.004, stuff=STEEL)
    cap = box((0.40, 0.030, 0.40), at=(0, 0.482, 0), round=0.010, stuff=DARK)
    # Four posts carry the load, and two hoses the pressure.
    for x in SIDES:
        for z in SIDES:
            tube(0.026, 0.76, at=(x * 0.195, 0.0, z * 0.195), sides=20, round=0.003, stuff=STEEL)
    for side in SIDES:
        hose([(side * 0.225, -0.36, 0), (side * 0.240, -0.10, 0.02), (side * 0.238, 0.14, 0.02), (side * 0.200, 0.32, 0)], 0.017, stuff=RUBBER)
        tube(0.026, 0.05, at=(side * 0.225, -0.35, 0), sides=16, round=0.003, stuff=STEEL)

with asset("rotor", triangles=3600):
    foot = box((0.494, 0.27, 0.494), at=(0, -0.1115, 0), round=0.016, steps=3, stuff=DARK)
    for turn in ALL[:4]:
        at, out = face(turn, 0.247)
        cut(foot, box((0.34, 0.13, 0.030), at=at(0, -0.11), turn=turn, round=0.014), round=0.004)
        for i in range(4):
            box((0.31, 0.014, 0.022), at=at(0, -0.155 + i * 0.030, -0.006), turn=turn, round=0.004, stuff=STEEL)
        bolts([at(x * 0.21, y) for x in SIDES for y in (-0.21, -0.01)], out, on=foot, size=0.012)
        ball((0.022, 0.022, 0.010), at=at(0.19, -0.11), turn=turn, sides=16, stuff=AMBER)
    lathe([(0.236, 0.02), (0.236, 0.060), (0.205, 0.075), (0.205, 0.105), (0.228, 0.112), (0.228, 0.190), (0.214, 0.204), (0, 0.204)], sides=56, round=0.005, stuff=STEEL)
    for i in range(28):
        a = math.tau * i / 28
        box((0.018, 0.060, 0.022), at=(0.230 * math.sin(a), 0.151, 0.230 * math.cos(a)), turn=(0, math.degrees(a), 0), round=0.003, stuff=DARK)
    ring(0.160, 0.012, at=(0, 0.206, 0), sides=48, stuff=YELLOW)
    lathe([(0.10, 0.19), (0.10, 0.236), (0.055, 0.243), (0, 0.243)], sides=36, round=0.004, stuff=DARK)
