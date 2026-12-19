"""One large thing for every room, so that people know where they are. All but the drill touch the wall at Z = 0, stand on the floor
and face -Z. Below 2.2 m they are at most 0.35 m deep, because nobody bumps into them. The drill is as large as its solid box."""

from das_art import *

PALE = paint((0.50, 0.49, 0.46), rough=0.45, wear=0.55, dirt=0.65)
DARK = paint((0.036, 0.040, 0.047), rough=0.42, wear=0.5, dirt=0.5)
GREY = paint((0.13, 0.14, 0.15), rough=0.48, wear=0.5, dirt=0.6)
AMBER = paint((0.72, 0.25, 0.03), rough=0.5, wear=0.7, dirt=0.6)
OCHRE = paint((0.62, 0.36, 0.08), rough=0.5, wear=0.7, dirt=0.7)
BLUE = paint((0.10, 0.20, 0.32), rough=0.42, wear=0.6, dirt=0.6)
STEEL = bare((0.42, 0.42, 0.44), rough=0.30, brushed="Y")
WORN = bare((0.20, 0.20, 0.21), rough=0.38)
BRASS = bare((0.55, 0.34, 0.14), rough=0.3, dirt=0.4)
RUBBER = plastic((0.022, 0.022, 0.024), rough=0.7)
WHITE = light((0.80, 0.93, 1.0), 1.0)
WARM = light((1.0, 0.50, 0.14), 1.0)
TEAL = light((0.12, 1.0, 0.72), 1.0)
ICE = light((0.20, 0.62, 1.0), 1.0)
SIDES = (-1, 1)
FRONT = (0, 0, -1)


def round_at(count, radius, middle, first=0.0):
    """Points on a circle that faces -Z, with their angle from straight up."""
    for i in range(count):
        a = math.radians(first + i * 360 / count)
        yield (middle[0] + radius * math.sin(a), middle[1] + radius * math.cos(a), middle[2]), -math.degrees(a)


wear_size(3)
with asset("drill", triangles=26000):
    # Hangs from the ceiling over the well: a collar, a motor, a column with rails, and a bit with four edges.
    lathe([(0, 5.6), (1.30, 5.6), (1.30, 5.30), (1.12, 5.18), (1.12, 4.96), (0, 4.96)], sides=72, round=0.03, stuff=DARK)
    for i in range(12):
        a = math.radians(i * 30)
        box((0.26, 0.42, 0.34), at=(1.13 * math.sin(a), 5.26, 1.13 * math.cos(a)), turn=(0, math.degrees(a), 0), round=0.025, stuff=OCHRE if i % 2 else GREY)
    lathe([(0, 4.98), (0.86, 4.98), (0.92, 4.90), (0.92, 3.96), (0.80, 3.82), (0, 3.82)], sides=64, round=0.03, stuff=OCHRE)
    with skin("motor"):
        for i in range(16):
            a = math.radians(i * 22.5)
            box((0.10, 0.80, 0.09), at=(0.945 * math.sin(a), 4.44, 0.945 * math.cos(a)), turn=(0, math.degrees(a), 0), round=0.014, stuff=DARK)
        band(0.955, 0.10, 0.05, at=(0, 4.02, 0), sides=64, stuff=WORN)
        band(0.955, 0.06, 0.03, at=(0, 4.86, 0), sides=64, stuff=WARM)
        lathe([(0, 3.84), (0.66, 3.84), (0.70, 3.76), (0.70, 3.40), (0.60, 3.30), (0, 3.30)], sides=56, round=0.02, stuff=DARK)
        for i in range(10):
            a = math.radians(i * 36)
            tube(0.045, 0.10, at=(0.60 * math.sin(a), 3.27, 0.60 * math.cos(a)), sides=6, round=0.008, stuff=STEEL)
        for i in range(6):
            a = math.radians(i * 60 + 15)
            hose([(1.02 * math.sin(a), 5.10, 1.02 * math.cos(a)), (1.22 * math.sin(a + 0.1), 4.50, 1.22 * math.cos(a + 0.1)), (1.06 * math.sin(a + 0.25), 3.70, 1.06 * math.cos(a + 0.25)), (0.66 * math.sin(a + 0.35), 3.50, 0.66 * math.cos(a + 0.35))], 0.045 if i % 2 else 0.032, sides=14, stuff=RUBBER if i % 3 else AMBER)
    with skin("column"):
        tube(0.36, 1.50, at=(0, 2.62, 0), sides=48, round=0.01, stuff=STEEL)
        for i in range(4):
            a = math.radians(i * 90 + 45)
            box((0.14, 1.46, 0.12), at=(0.40 * math.sin(a), 2.62, 0.40 * math.cos(a)), turn=(0, math.degrees(a), 0), round=0.012, stuff=GREY)
            for y in range(7):
                box((0.07, 0.07, 0.03), at=(0.465 * math.sin(a), 2.08 + y * 0.18, 0.465 * math.cos(a)), turn=(0, math.degrees(a), 0), round=0.006, stuff=WORN)
        lathe([(0, 1.98), (0.62, 1.98), (0.68, 1.90), (0.68, 1.62), (0.56, 1.50), (0, 1.50)], sides=56, round=0.025, stuff=OCHRE)
        band(0.69, 0.05, 0.03, at=(0, 1.76, 0), sides=56, stuff=WARM)
    with skin("bit"):
        lathe([(0, 1.54), (0.50, 1.54), (0.46, 1.10), (0.30, 0.50), (0.07, 0.02), (0, 0.0)], sides=48, round=0.01, stuff=WORN)
        for i in range(4):
            points = []
            for step in range(15):
                t = step / 14
                a = math.radians(i * 90 + t * 300)
                r = 0.62 * (1 - t) ** 0.85 + 0.05
                points.append(((r * math.sin(a), 1.50 - 1.46 * t, r * math.cos(a)), 0.085 * (1 - 0.65 * t)))
            for (p, thick), (q, thick_b) in zip(points, points[1:]):
                limb(p, q, thick, thick_b, sides=10, stuff=STEEL)

with asset("door-bay", triangles=9000):
    # The door that ships dock at. 6 m wide and 4.4 m high, shut.
    outer = [(-3.2, 0), (-2.7, 0), (-2.7, 3.7), (-2.3, 4.1), (2.3, 4.1), (2.7, 3.7), (2.7, 0), (3.2, 0), (3.2, 4.0), (2.6, 4.6), (-2.6, 4.6), (-3.2, 4.0)]
    ring_ = plate(outer, 0.34, at=(0, 0, -0.17), along="Z", round=0.03, stuff=DARK)
    bolts([(side * 2.95, y, -0.34) for side in SIDES for y in (0.4, 1.2, 2.0, 2.8, 3.6)], FRONT, on=ring_, size=0.05)
    for side in SIDES:
        leaf = box((2.72, 4.1, 0.16), at=(side * 1.37, 2.05, -0.11), round=0.02, stuff=PALE)
        for y in (0.62, 1.94, 3.26):
            big = plate([(side * a, b) for a, b in ((0.30, -0.54), (2.52, -0.54), (2.62, -0.44), (2.62, 0.44), (2.52, 0.54), (0.30, 0.54), (0.12, 0.30), (0.12, -0.30))][:: side], 0.09, at=(0, y, -0.225), along="Z", round=0.02, steps=3, stuff=PALE)
            groove([(side * 0.55, y - 0.40, -0.27), (side * 0.55, y + 0.40, -0.27)], FRONT, on=big, wide=0.020, deep=0.012)
            bolts([(side * a, y + b, -0.27) for a in (0.72, 2.48) for b in (-0.40, 0.40)], FRONT, on=big, size=0.034)
            if y == 1.94:
                words("0" if side > 0 else "1", at=(side * 1.35, y, -0.27), facing=FRONT, on=big, high=0.86, color=(0.60, 0.17, 0.02), worn=0.5)
        # Teeth where both leaves meet, and stripes that warn.
        for i in range(5):
            box((0.20, 0.36, 0.13), at=(side * 0.10, 0.45 + i * 0.80 + (0.20 if side > 0 else -0.20), -0.20), round=0.018, stuff=AMBER if i % 2 else DARK)
        for i in range(6):
            box((0.13, 0.46, 0.015), at=(side * (0.45 + i * 0.36), 0.22, -0.275), turn=(0, 0, 32), round=0.003, stuff=AMBER)
        tube(0.11, 0.10, at=(side * 2.95, 3.95, -0.36), along="Z", sides=32, round=0.012, stuff=WORN)
        ball((0.18, 0.18, 0.12), at=(side * 2.95, 3.95, -0.42), stuff=WARM)
        box((0.06, 2.6, 0.04), at=(side * 2.80, 1.90, -0.345), round=0.012, stuff=WARM)
    sign = box((3.4, 0.36, 0.10), at=(0, 4.36, -0.38), round=0.02, stuff=DARK)
    words("DOCK A    KEEP CLEAR", at=(0, 4.36, -0.43), facing=FRONT, on=sign, high=0.20, color=(0.9, 0.93, 0.95), worn=0.15)

with asset("reactor", triangles=16000):
    # A ring as high as the room around a glowing heart, on a frame with two feet.
    middle = (0, 3.05, -0.18)
    band(2.30, 0.36, 0.30, at=middle, turn=(90, 0, 0), sides=112, stuff=DARK)
    tube(2.28, 0.10, at=(0, 3.05, -0.06), along="Z", sides=112, round=0, stuff=GREY)
    for at, turn in round_at(24, 2.44, (0, 3.05, -0.36)):
        box((0.34, 0.26, 0.16), at=at, turn=(0, 0, turn), round=0.020, stuff=PALE if round(turn / 15) % 3 else AMBER)
    with skin("inside"):
        band(1.72, 0.30, 0.16, at=(0, 3.05, -0.26), turn=(90, 0, 0), sides=96, stuff=STEEL)
        for at, turn in round_at(36, 2.06, (0, 3.05, -0.20)):
            box((0.12, 0.40, 0.20), at=at, turn=(0, 14, turn), round=0.012, stuff=WORN)
        for at, turn in round_at(12, 1.20, (0, 3.05, -0.22), 15):
            box((0.30, 0.78, 0.12), at=at, turn=(0, 0, turn), round=0.030, stuff=DARK)
            box((0.10, 0.62, 0.05), at=(at[0], at[1], -0.295), turn=(0, 0, turn), round=0.016, stuff=TEAL)
        band(1.62, 0.06, 0.03, at=(0, 3.05, -0.42), turn=(90, 0, 0), sides=96, stuff=TEAL)
    with skin("heart"):
        band(0.70, 0.36, 0.14, at=(0, 3.05, -0.30), turn=(90, 0, 0), sides=64, stuff=BRASS)
        ball((1.30, 1.30, 0.55), at=(0, 3.05, -0.22), sides=56, stuff=TEAL)
        for at, turn in round_at(8, 0.82, (0, 3.05, -0.44)):
            box((0.16, 0.34, 0.12), at=at, turn=(0, 0, turn), round=0.016, stuff=DARK)
    for side in SIDES:
        plate([(side * a, b) for a, b in ((1.2, 0), (2.9, 0), (2.9, 0.5), (2.3, 1.5), (1.9, 1.3), (1.2, 0.62))][:: side], 0.33, at=(0, 0, -0.165), along="Z", round=0.025, stuff=GREY)
        for i in range(3):
            hose([(side * (2.62 - i * 0.18), 0.05, -0.36), (side * (2.72 - i * 0.18), 0.9, -0.40), (side * (2.80 - i * 0.12), 2.0 + i * 0.2, -0.32), (side * 2.56, 2.5 + i * 0.35, -0.36)], 0.055, sides=16, stuff=(RUBBER, AMBER, BRASS)[i])

with asset("cryo", triangles=15000):
    # Six glasses of something very cold, as high as three people, with what cools them on top.
    box((5.9, 0.42, 0.34), at=(0, 0.21, -0.17), round=0.02, stuff=DARK)
    head = box((5.9, 0.60, 0.62), at=(0, 4.30, -0.31), round=0.025, stuff=PALE)
    recess(head, FRONT, (0, 4.30, -0.62), 5.2, 0.34, deep=0.05, stuff=GREY)
    louvres((0, 4.30, -0.59), FRONT, 5.0, 6, apart=0.052, stuff=WORN)
    for i in range(6):
        x = (i - 2.5) * 0.96
        with skin("glass"):
            tube(0.31, 3.40, at=(x, 2.20, -0.33), sides=40, round=0.02, stuff=ICE)
        with skin("bands"):
            for y in (0.52, 1.45, 2.38, 3.31, 3.94):
                band(0.315, 0.16 if y in (0.52, 3.94) else 0.075, 0.035, at=(x, y, -0.33), sides=40, stuff=DARK if y in (0.52, 3.94) else STEEL)
            for turn in (150, 180, 210):
                a = math.radians(turn)
                box((0.035, 3.40, 0.030), at=(x + 0.33 * math.sin(a), 2.22, -0.33 + 0.33 * math.cos(a)), round=0.006, stuff=GREY)
            for side in SIDES:
                hose([(x + side * 0.12, 4.02, -0.33), (x + side * 0.18, 4.10, -0.66), (x + side * 0.14, 4.30, -0.70), (x + side * 0.05, 4.46, -0.62)], 0.030, sides=12, stuff=AMBER if side > 0 else RUBBER)
            tag = box((0.24, 0.15, 0.02), at=(x, 1.02, -0.655), round=0.005, stuff=AMBER)
            words(f"C{i + 1}", at=(x, 1.02, -0.665), facing=FRONT, on=tag, high=0.10, color=(0.03, 0.03, 0.03))

with asset("press", triangles=14000):
    # An arm that builds, over a table with a half-made pump.
    for side in SIDES:
        box((0.44, 4.5, 0.34), at=(side * 2.1, 2.25, -0.17), round=0.025, stuff=AMBER)
        for i in range(8):
            box((0.30, 0.10, 0.03), at=(side * 2.1, 0.55 + i * 0.50, -0.345), turn=(0, 0, 30), round=0.006, stuff=DARK)
    beam = box((4.8, 0.52, 0.60), at=(0, 4.26, -0.30), round=0.025, stuff=AMBER)
    words("LIFT 4 T", at=(1.1, 4.26, -0.60), facing=FRONT, on=beam, high=0.26, color=(0.03, 0.03, 0.03), worn=0.4)
    back = box((3.76, 3.9, 0.10), at=(0, 2.0, -0.05), round=0.01, stuff=GREY)
    for i in range(5):
        box((0.62, 3.3, 0.06), at=((i - 2) * 0.74, 2.05, -0.12), round=0.015, stuff=PALE)
    with skin("arm"):
        carriage = box((0.80, 0.42, 0.72), at=(-0.55, 3.90, -0.42), round=0.03, stuff=DARK)
        tube(0.26, 0.66, at=(-0.55, 3.50, -0.55), sides=40, round=0.02, stuff=PALE)
        tube(0.22, 0.42, at=(-0.55, 3.10, -0.55), along="X", sides=40, round=0.02, stuff=DARK)
        limb((-0.55, 3.10, -0.55), (0.55, 2.62, -0.62), 0.17, 0.13, sides=28, stuff=PALE)
        limb((-0.40, 3.34, -0.60), (0.40, 2.94, -0.64), 0.045, sides=16, stuff=STEEL)
        tube(0.17, 0.36, at=(0.55, 2.62, -0.62), along="Z", sides=36, round=0.015, stuff=AMBER)
        limb((0.55, 2.62, -0.62), (0.30, 1.98, -0.50), 0.12, 0.08, sides=24, stuff=PALE)
        tube(0.075, 0.20, at=(0.29, 1.90, -0.49), sides=28, round=0.01, stuff=DARK)
        for x in (-0.05, 0.05):
            box((0.028, 0.24, 0.05), at=(0.29 + x, 1.74, -0.49), turn=(0, 0, x * 160), round=0.006, stuff=STEEL)
        hose([(-0.55, 3.70, -0.80), (0.0, 3.30, -0.86), (0.45, 2.95, -0.84), (0.62, 2.4, -0.78), (0.34, 2.05, -0.60)], 0.030, sides=12, stuff=RUBBER)
    with skin("table"):
        box((3.4, 0.10, 0.34), at=(0, 0.92, -0.17), round=0.012, stuff=WORN)
        for i in range(4):
            box((0.78, 0.74, 0.30), at=((i - 1.5) * 0.84, 0.46, -0.15), round=0.012, stuff=BLUE)
            box((0.40, 0.030, 0.03), at=((i - 1.5) * 0.84, 0.70, -0.315), round=0.008, stuff=STEEL)
        lathe([(0, 0), (0.15, 0), (0.15, 0.10), (0.10, 0.14), (0.10, 0.44), (0.14, 0.48), (0, 0.50)], at=(0.29, 0.97, -0.17), sides=32, round=0.008, stuff=BRASS)
        box((2.8, 0.07, 0.08), at=(0, 2.60, -0.17), round=0.016, stuff=WARM)
        for i in range(9):
            limb((-1.5 + i * 0.13, 1.90, -0.16), (-1.5 + i * 0.13, 1.62 - 0.03 * (i % 4), -0.16), 0.014, sides=10, stuff=STEEL if i % 2 else AMBER)

with asset("pump-wheel", triangles=15000):
    # The house of a pump with its lid off: a wheel with bent blades, wide as a truck.
    middle = (0, 2.45, 0)
    band(2.02, 0.34, 0.24, at=(0, 2.45, -0.17), turn=(90, 0, 0), sides=104, stuff=BLUE)
    tube(2.0, 0.06, at=(0, 2.45, -0.05), along="Z", sides=104, round=0, stuff=DARK)
    for at, turn in round_at(20, 2.15, (0, 2.45, -0.36)):
        tube(0.055, 0.07, at=at, along="Z", sides=6, round=0.008, stuff=STEEL)
    with skin("wheel"):
        for i in range(11):
            first = math.radians(i * 360 / 11)
            points = []
            for step in range(8):
                t = step / 7
                a = first + t * 1.0
                r = 0.42 + 1.46 * t
                points.append((r * math.sin(a), 2.45 + r * math.cos(a), -0.20))
            for p, q in zip(points, points[1:]):
                mid = tuple((a + b) / 2 for a, b in zip(p, q))
                turn = math.degrees(math.atan2(q[1] - p[1], q[0] - p[0]))
                box((math.dist(p, q) + 0.04, 0.045, 0.24), at=mid, turn=(0, 0, turn), round=0.010, stuff=STEEL)
        tube(1.94, 0.02, at=(0, 2.45, -0.085), along="Z", sides=104, round=0, stuff=ICE)
        lathe([(0, 0), (0.46, 0), (0.46, 0.20), (0.34, 0.34), (0.16, 0.42), (0, 0.43)], at=(0, 2.45, -0.06), turn=(-90, 0, 0), sides=56, round=0.015, stuff=BRASS)
    with skin("pipes"):
        for side in SIDES:
            tube(0.34, 2.2, at=(side * 2.62, 1.10, -0.34), sides=48, round=0.01, stuff=BLUE)
            for y in (0.12, 1.55, 2.12):
                band(0.36, 0.11, 0.07, at=(side * 2.62, y, -0.34), sides=48, stuff=WORN)
            limb((side * 2.62, 2.2, -0.34), (side * 2.05, 3.1, -0.30), 0.34, 0.30, sides=40, stuff=BLUE)
        box((4.4, 0.30, 0.34), at=(0, 0.15, -0.17), round=0.02, stuff=DARK)
        for side in SIDES:
            plate([(side * a, b) for a, b in ((0.7, 0.28), (1.9, 0.28), (1.65, 1.0), (1.2, 0.72))][:: side], 0.30, at=(0, 0, -0.15), along="Z", round=0.02, stuff=GREY)
    tag = box((0.9, 0.30, 0.03), at=(0, 0.50, -0.345), round=0.01, stuff=PALE)
    words("PUMP 2", at=(0, 0.50, -0.36), facing=FRONT, on=tag, high=0.18, color=(0.05, 0.05, 0.05))

with asset("window", triangles=11000):
    # A round window with a deep frame, and seats under it. Behind it is the ice, lit from outside.
    band(1.62, 0.34, 0.34, at=(0, 2.35, -0.17), turn=(90, 0, 0), sides=96, stuff=PALE)
    band(1.52, 0.12, 0.10, at=(0, 2.35, -0.30), turn=(90, 0, 0), sides=96, stuff=DARK)
    tube(1.56, 0.02, at=(0, 2.35, -0.05), along="Z", sides=96, round=0, stuff=ICE)
    for at, turn in round_at(16, 1.79, (0, 2.35, -0.35), 11):
        box((0.16, 0.10, 0.05), at=at, turn=(0, 0, turn), round=0.014, stuff=AMBER)
    for turn in (0, 60, 120):
        box((3.1, 0.075, 0.12), at=(0, 2.35, -0.20), turn=(0, 0, turn), round=0.014, stuff=DARK)
    tube(0.28, 0.14, at=(0, 2.35, -0.22), along="Z", sides=40, round=0.02, stuff=DARK)
    with skin("around"):
        for side in SIDES:
            plate([(side * a, b) for a, b in ((1.20, 0.55), (2.95, 0.55), (2.95, 4.15), (1.20, 4.15), (1.90, 3.35), (2.10, 2.35), (1.90, 1.35))][:: side], 0.14, at=(0, 0, -0.07), along="Z", round=0.018, stuff=PALE)
            box((0.06, 2.8, 0.05), at=(side * 2.55, 2.35, -0.155), round=0.014, stuff=WARM)
        box((5.9, 0.12, 0.34), at=(0, 0.46, -0.17), round=0.03, steps=3, stuff=DARK)
        for i in range(5):
            box((1.10, 0.13, 0.33), at=((i - 2) * 1.16, 0.555, -0.17), round=0.045, steps=4, stuff=AMBER)
        box((5.8, 0.40, 0.26), at=(0, 0.20, -0.13), round=0.015, stuff=GREY)
