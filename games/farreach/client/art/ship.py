"""What ships are built from: engine, helm, lamp, wing and the frame of a window. The middle of each is at 0 0 0."""

from das_art import *

SHELL = paint((0.34, 0.36, 0.39), rough=0.42, wear=0.5, dirt=0.45)
DARK = paint((0.045, 0.049, 0.056), rough=0.45, wear=0.5, dirt=0.4)
BAND = paint((0.68, 0.24, 0.030), wear=0.6, dirt=0.5)
STEEL = bare((0.45, 0.45, 0.47), rough=0.28, brushed="Y")
BURNT = bare((0.24, 0.19, 0.17), rough=0.36, dirt=0.6)
BRASS = bare((0.60, 0.40, 0.17), rough=0.26, dirt=0.3)
RUBBER = plastic((0.022, 0.022, 0.024), rough=0.7)
FIRE = light((0.30, 0.58, 1.0))
BLUE = light((0.16, 0.62, 1.0))
AMBER = light((1.0, 0.46, 0.09))
WARM = light((1.0, 0.80, 0.55))
SIDES = (-1, 1)


def around(count, first=0.0):
    for i in range(count):
        a = math.radians(first + 360 * i / count)
        yield i, Vector((math.sin(a), math.cos(a), 0)), math.degrees(a)


wear_size(2.0)
with asset("engine", triangles=20000):
    # The housing: eight sides, with sunk panels and a collar where it meets the ship.
    e, c = 0.975, 0.30
    outline = [(-e + c, -e), (e - c, -e), (e, -e + c), (e, e - c), (e - c, e), (-e + c, e), (-e, e - c), (-e, -e + c)]
    house = plate(outline, 1.76, at=(0, 0, -0.600), round=0.030, steps=3, stuff=SHELL)
    for turn in range(4):
        out, side = turned((0, 1, 0), (0, 0, -turn * 90)), turned((1, 0, 0), (0, 0, -turn * 90))
        cut(house, box((0.96, 0.07, 0.84), at=out * e + Vector((0, 0, -0.42)), turn=(0, 0, -turn * 90), round=0.030))
        for i in range(8):
            box((0.88, 0.055, 0.045), at=out * (e - 0.030) + Vector((0, 0, -0.76 + i * 0.097)), turn=(24, 0, -turn * 90), round=0.010, stuff=DARK)
        bolts([out * e + side * x + Vector((0, 0, z)) for x in (-0.57, 0.57) for z in (-0.95, -0.42, 0.10)], out, on=house, size=0.030)
        groove([out * e + side * x + Vector((0, 0, -1.10)) for x in (-0.66, 0.66)], out, on=house, wide=0.016, deep=0.010)
        # A pipe on each slanted corner, held by clamps.
        corner = (out + side) * 0.862
        way = (out + side).normalized()
        hose([corner + Vector((0, 0, -1.10)), corner + way * 0.035 + Vector((0, 0, -0.90)), corner + way * 0.035 + Vector((0, 0, 0.05)), corner - way * 0.14 + Vector((0, 0, 0.36)), corner - way * 0.38 + Vector((0, 0, 0.55))], 0.052, sides=16, smooth=10, stuff=STEEL)
        for z in (-0.80, -0.35, 0.0):
            box((0.17, 0.10, 0.060), at=corner + way * 0.028 + Vector((0, 0, z)), turn=(0, 0, -turn * 90 - 45), round=0.012, stuff=DARK)
    words("DRIVE", at=(0, e, -1.27), facing=(0, 1, 0), on=house, high=0.12)
    plate([(x * 1.018, y * 1.018) for x, y in outline], 0.15, at=(0, 0, -0.985), round=0.018, stuff=BAND)
    with skin("nozzle"):
        plate([(x * 0.86, y * 0.86) for x, y in outline], 0.20, at=(0, 0, 0.36), round=0.020, stuff=DARK)
        neck = lathe([(0.76, 0.42), (0.80, 0.46), (0.80, 0.56), (0.70, 0.60), (0.66, 0.70), (0.68, 0.78), (0, 0.78)], turn=(90, 0, 0), sides=64, round=0.010, stuff=STEEL)
        for i, way, angle in around(16):
            box((0.050, 0.10, 0.22), at=way * 0.725 + Vector((0, 0, 0.67)), turn=(0, 0, -angle), round=0.010, stuff=DARK)
        # The bell, thin at its end, with ribs and burnt inside.
        lathe([(0.66, 0.74), (0.76, 0.86), (0.86, 1.06), (0.915, 1.28), (0.930, 1.47), (0.880, 1.48), (0.860, 1.28), (0.800, 1.06), (0.690, 0.90), (0.60, 0.82), (0.66, 0.74)], turn=(90, 0, 0), sides=72, round=0.008, stuff=BURNT)
        for z, radius in ((0.98, 0.835), (1.16, 0.895), (1.34, 0.928)):
            ring(radius, 0.022, at=(0, 0, z), turn=(90, 0, 0), sides=72, stuff=STEEL)
        for i, way, angle in around(24, 7.5):
            hose([way * 0.70 + Vector((0, 0, 0.78)), way * 0.845 + Vector((0, 0, 0.98)), way * 0.905 + Vector((0, 0, 1.16)), way * 0.938 + Vector((0, 0, 1.34))], 0.012, sides=8, smooth=4, stuff=BRASS)
        tube(0.62, 0.03, at=(0, 0, 0.83), along="Z", sides=64, round=0.004, stuff=FIRE)
        # The injectors, before the fire.
        for radius, count in ((0.20, 6), (0.44, 12)):
            for i, way, angle in around(count):
                lathe([(0.055, 0), (0.060, 0.02), (0.045, 0.07), (0.030, 0.08), (0.028, 0.03), (0, 0.03)], at=way * radius + Vector((0, 0, 0.84)), turn=(90, 0, 0), sides=20, round=0.003, stuff=BURNT)

wear_size(0.7)
with asset("helm", triangles=12000):
    stand = plate([(-0.17, -0.44), (0.19, -0.44), (0.17, -0.10), (0.19, 0.055), (-0.19, 0.115), (-0.20, -0.06), (-0.12, -0.18)], 0.80, along="X", round=0.016, steps=3, stuff=SHELL)
    for side in SIDES:
        cut(stand, box((0.03, 0.22, 0.16), at=(side * 0.40, -0.28, 0.03), round=0.012))
        bolts([(side * 0.40, y, z) for y, z in ((-0.40, -0.12), (-0.40, 0.14), (-0.10, 0.12))], (side, 0, 0), on=stand, size=0.012)
        plate([(-0.21, -0.02), (0.21, -0.02), (0.235, 0.13), (0.15, 0.185), (-0.19, 0.225), (-0.235, 0.19)], 0.030, at=(side * 0.465, 0, 0), along="X", round=0.008, steps=3, stuff=DARK)
    for i in range(6):
        box((0.52, 0.016, 0.012), at=(0, -0.36 + i * 0.036, 0.182 - i * 0.0018), round=0.003, stuff=DARK)
    foot = box((0.98, 0.055, 0.48), at=(0, -0.470, 0), round=0.012, steps=3, stuff=DARK)
    bolts([(x * 0.44, -0.443, z * 0.19) for x in SIDES for z in SIDES], (0, 1, 0), on=foot, size=0.016)
    for side in SIDES:
        hose([(side * 0.30, -0.43, -0.17), (side * 0.30, -0.25, -0.19), (side * 0.26, -0.10, -0.16), (side * 0.20, -0.02, -0.14)], 0.016, stuff=RUBBER)
    with skin("desk"):
        # The desk leans to the pilot, who sits at +Z.
        lean = (9, 0, 0)
        desk = box((0.90, 0.10, 0.42), at=(0, 0.105, 0), turn=lean, round=0.012, steps=3, stuff=SHELL)

        def on_desk(x, up, z):
            return turned((x, up, z), lean) + Vector((0, 0.105, 0))

        for x, wide in ((0, 0.40), (-0.31, 0.17), (0.31, 0.17)):
            cut(desk, box((wide, 0.03, 0.17), at=on_desk(x, 0.055, -0.095), turn=lean, round=0.006))
            box((wide - 0.012, 0.010, 0.158), at=on_desk(x, 0.0445, -0.095), turn=lean, round=0.003, stuff=glass())
        # Lines on the screens: a circle for the way, bars for the rest.
        for radius in (0.030, 0.062):
            ring(radius, 0.0018, at=on_desk(0, 0.0505, -0.095), turn=lean, sides=40, stuff=BLUE)
        for size, x, z in (((0.15, 0.003, 0.002), 0, -0.095), ((0.002, 0.003, 0.13), 0, -0.095), ((0.020, 0.004, 0.010), 0.030, -0.120)):
            box(size, at=on_desk(x, 0.0505, z), turn=lean, round=0.0005, stuff=AMBER if x else BLUE)
        for side in SIDES:
            for i in range(6):
                long = (0.055, 0.032, 0.048, 0.022, 0.060, 0.040)[(i + (side > 0) * 2) % 6]
                box((long, 0.003, 0.008), at=on_desk(side * 0.155 + side * long / 2 - side * 0.0, 0.0505, -0.155 + i * 0.024), turn=lean, round=0.0005, stuff=BLUE)
                box((0.014, 0.003, 0.018 + 0.09 * abs(math.sin(i * 1.7 + side))), at=on_desk(side * 0.31 - 0.056 + i * 0.022, 0.0505, -0.095), turn=lean, round=0.0005, stuff=AMBER if i == 3 else BLUE)
        # Switches, knobs and keys.
        for i in range(10):
            box((0.026, 0.014, 0.020), at=on_desk(-0.144 + i * 0.032, 0.054, 0.030), turn=lean, round=0.004, steps=3, stuff=AMBER if i in (0, 9) else RUBBER)
        for side in SIDES:
            for k in range(2):
                at = on_desk(side * (0.355 - k * 0.070), 0.050, 0.050)
                lathe([(0.020, 0), (0.021, 0.004), (0.017, 0.022), (0.015, 0.024), (0, 0.024)], at=at, turn=lean, sides=24, round=0.0015, stuff=STEEL)
                box((0.003, 0.004, 0.014), at=at + turned((0, 0.0245, -0.006), lean), turn=lean, round=0.0005, stuff=AMBER)
            for k in range(3):
                at = on_desk(side * 0.285 + (k - 1) * 0.030, 0.050, 0.130)
                tube(0.0060, 0.010, at=at, turn=lean, sides=16, round=0.001, stuff=STEEL)
                limb(at, at + turned((0, 0.026, (-0.008, 0.008, -0.008)[k]), lean), 0.0032, 0.0045, sides=12, stuff=STEEL)
        bolts([on_desk(x * 0.435, 0.050, z * 0.195) for x in SIDES for z in SIDES], turned((0, 1, 0), lean), on=desk, size=0.009, kind="socket")
        words("HELM", at=on_desk(0, 0.050, 0.075), facing=turned((0, 1, 0), lean), on=desk, high=0.018)
        # The two sticks, in boots of rubber.
        for side in SIDES:
            base = on_desk(side * 0.215, 0.050, 0.145)
            lathe([(0.040, 0), (0.042, 0.006), (0.032, 0.012), (0.034, 0.018), (0.025, 0.024), (0.027, 0.030), (0.018, 0.037), (0.012, 0.042), (0, 0.042)], at=base, turn=lean, sides=32, round=0.0015, stuff=RUBBER)
            top = base + Vector((side * -0.008, 0.120, -0.012))
            limb(base + Vector((0, 0.03, 0)), top - Vector((0, 0.045, 0)), 0.0070, sides=16, stuff=STEEL)
            grip = plate([(-0.018, -0.045), (0.016, -0.045), (0.019, -0.015), (0.015, 0.015), (0.020, 0.040), (0.006, 0.052), (-0.016, 0.046), (-0.020, 0.018), (-0.015, -0.010)], 0.030, at=top, along="X", round=0.010, steps=4, stuff=RUBBER)
            tube(0.0065, 0.006, at=top + Vector((0, 0.050, -0.004)), sides=16, round=0.0015, stuff=AMBER)
            box((0.012, 0.018, 0.008), at=top + Vector((0, 0.018, -0.0195)), round=0.003, stuff=STEEL)

wear_size(0.5)
with asset("lamp", triangles=6000):
    s = 0.245
    for x in SIDES:
        for y in SIDES:
            for axis in range(3):
                at, size = [x * (s - 0.029), y * (s - 0.029)], [0.046, 0.046]
                at.insert(axis, 0)
                size.insert(axis, 2 * s - 0.05)
                box(size, at=at, round=0.007, stuff=DARK)
    for x in SIDES:
        for y in SIDES:
            for z in SIDES:
                corner = Vector((x, y, z))
                knob = box((0.092, 0.092, 0.092), at=corner * (s - 0.046), round=0.014, steps=3, stuff=SHELL)
                for axis in range(3):
                    way = Vector((0, 0, 0))
                    way[axis] = corner[axis]
                    middle = corner * (s - 0.046)
                    middle[axis] = corner[axis] * s
                    bolts([middle], way, on=knob, size=0.016, kind="socket")
                limb(corner * 0.200, corner * 0.105, 0.012, 0.010, sides=14, stuff=STEEL)
    ball(0.340, sides=48, stuff=WARM)
    for turn in ((0, 0, 0), (90, 0, 0), (0, 0, 90)):
        ring(0.176, 0.0085, turn=turn, sides=56, stuff=STEEL)

wear_size(1.6)
with asset("wing", triangles=8000):
    # Real wings are round in front, thickest at a third, and end in a thin edge. The front is at -Z.
    upper = [(-0.480, 0.030), (-0.455, 0.072), (-0.390, 0.108), (-0.270, 0.133), (-0.120, 0.135), (0.060, 0.112), (0.250, 0.074), (0.480, 0.020)]
    lower = [(0.480, 0.006), (0.250, -0.030), (0.060, -0.055), (-0.120, -0.068), (-0.270, -0.068), (-0.390, -0.052), (-0.455, -0.024), (-0.480, 0.010)]
    skin_of = plate(upper + lower, 1.996, along="X", round=0.004, steps=2, stuff=SHELL)
    skin_of["smooth"] = 1

    def high(z, side=1):
        line = upper if side > 0 else [(a, b) for a, b in reversed(lower)]
        for (a, h), (b, k) in zip(line, line[1:]):
            if a <= z <= b:
                return h + (k - h) * (z - a) / (b - a)
        return 0.0

    for side in SIDES:
        up = (0, side, 0)
        for z in (-0.33, 0.02):
            groove([(-0.99, high(z, side), z), (0.99, high(z, side), z)], up, on=skin_of, wide=0.007, deep=0.004)
        for x in (-0.5, 0.0, 0.5):
            groove([(x, high(z, side), z) for z in (-0.33, -0.15, 0.02, 0.25)], up, on=skin_of, wide=0.007, deep=0.004)
        bolts([(x * 0.10 - 0.95, high(z, side), z) for x in range(20) for z in (-0.31, 0.0)], up, on=skin_of, size=0.009, kind="socket")
        bolts([(x + 0.02, high(z, side), z) for x in (-0.5, 0.0, 0.5) for z in (-0.24, -0.16, -0.08)], up, on=skin_of, size=0.009, kind="socket")
    # The edge in front is bare metal, and the flap behind hangs on hinges.
    front = [(z * 1.004 - 0.002, y * 1.03) for z, y in lower[-3:] + upper[:3]]
    plate(front + [(-0.40, 0.09), (-0.44, 0.05), (-0.44, 0.0), (-0.40, -0.04)], 1.985, along="X", round=0.002, stuff=STEEL)
    # The flap is a piece of its own behind a gap, moved by arms in long fairings below.
    cut(skin_of, box((1.90, 0.30, 0.018), at=(0, 0.04, 0.215), round=0), round=0.003)
    for x in (-0.66, 0.0, 0.66):
        limb((x, -0.066, -0.02), (x, -0.030, 0.34), 0.040, 0.012, stuff=SHELL)
        box((0.030, 0.050, 0.10), at=(x, -0.015, 0.215), round=0.008, stuff=STEEL)
        for side in SIDES:
            box((0.060, 0.012, 0.075), at=(x + 0.12, high(0.215, side) + side * 0.001, 0.215), turn=(12 * side, 0, 0), round=0.004, stuff=DARK)
    # Two hatches with their own bolts, the cap of a tank, and a stripe that says which way is out.
    for x in (-0.25, 0.75):
        for a, b in (((x - 0.17, -0.27), (x + 0.17, -0.27)), ((x + 0.17, -0.27), (x + 0.17, -0.06)), ((x + 0.17, -0.06), (x - 0.17, -0.06)), ((x - 0.17, -0.06), (x - 0.17, -0.27))):
            groove([(a[0], high(a[1]), a[1]), (b[0], high(b[1]), b[1])], (0, 1, 0), on=skin_of, wide=0.008, deep=0.006)
        bolts([(x + i * 0.075, high(z), z) for i in (-2, -1, 0, 1, 2) for z in (-0.25, -0.08)], (0, 1, 0), on=skin_of, size=0.008, kind="socket")
    lathe([(0.052, 0), (0.052, 0.010), (0.040, 0.014), (0.036, 0.008), (0, 0.008)], at=(-0.75, high(-0.165) - 0.002, -0.165), sides=36, stuff=STEEL)
    box((0.055, 0.008, 0.012), at=(-0.75, high(-0.165) + 0.008, -0.165), round=0.003, stuff=DARK)
    stripe = [(z, high(z) + 0.0025) for z in (-0.38, -0.27, -0.12, 0.06, 0.19)]
    plate(stripe + [(z, y - 0.006) for z, y in reversed(stripe)], 0.085, at=(0.36, 0, 0), along="X", round=0.001, stuff=BAND)
    words("NO STEP", at=(-0.72, high(0.12), 0.12), facing=(0, 1, 0), on=skin_of, high=0.045, color=(0.65, 0.10, 0.03))

wear_size(0.8)
with asset("window", triangles=5000):
    def frame(out, inside, deep, corner, stuff, round=0.006):
        def eight(half, cut_off):
            return [(-half + cut_off, -half), (half - cut_off, -half), (half, -half + cut_off), (half, half - cut_off),
                    (half - cut_off, half), (-half + cut_off, half), (-half, half - cut_off), (-half, -half + cut_off)]
        thing = plate(eight(out, 0.004 if corner < 0.05 else corner), deep, round=round, steps=3, stuff=stuff)
        return cut(thing, plate(eight(inside, corner), deep * 3, round=0), round=round)

    outer = frame(0.497, 0.425, 0.150, 0.075, SHELL, round=0.009)
    frame(0.440, 0.408, 0.172, 0.082, DARK)
    frame(0.420, 0.400, 0.070, 0.086, RUBBER, round=0.004)
    for z in SIDES:
        for turn in range(4):
            for x in (-0.36, -0.12, 0.12, 0.36):
                at = turned((x, 0.468, z * 0.075), (0, 0, turn * 90))
                bolts([at], (0, 0, z), on=outer, size=0.013)
        for x in SIDES:
            for y in SIDES:
                box((0.095, 0.022, 0.012), at=(x * 0.405, y * 0.405, z * 0.083), turn=(0, 0, -45 * x * y), round=0.004, stuff=STEEL)
