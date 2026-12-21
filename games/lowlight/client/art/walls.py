"""What covers the walls of the station. Every bay is 2 m wide along X, stands on the floor, touches the wall at Z = 0 and faces -Z.
Its lower part is 2.75 m high, and "upper" goes on top of it as often as it fits. A room tints whatever is PALE."""

from das_art import *

PALE = paint((0.50, 0.49, 0.46), rough=0.45, wear=0.55, dirt=0.65)
DARK = keeps(paint((0.036, 0.040, 0.047), rough=0.42, wear=0.5, dirt=0.5))
GREY = keeps(paint((0.13, 0.14, 0.15), rough=0.48, wear=0.5, dirt=0.6))
AMBER = keeps(paint((0.72, 0.25, 0.03), rough=0.5, wear=0.6, dirt=0.55))
STEEL = keeps(bare((0.42, 0.42, 0.44), rough=0.32, brushed="Y"))
WORN = keeps(bare((0.20, 0.20, 0.21), rough=0.38))
BRASS = keeps(bare((0.55, 0.34, 0.14), rough=0.3, dirt=0.4))
RUBBER = keeps(plastic((0.022, 0.022, 0.024), rough=0.7))
WHITE = keeps(light((0.80, 0.93, 1.0), 1.0))
WARM = keeps(light((1.0, 0.50, 0.14), 1.0))
TEAL = keeps(light((0.15, 0.85, 1.0), 0.8))
RED = keeps(light((1.0, 0.10, 0.04), 0.8))
SIDES = (-1, 1)
HIGH = 2.75
FRONT = (0, 0, -1)


def frame(deep=0.24, back=GREY):
    """Posts at both ends, a kick plate and a lintel, with a sunk wall between."""
    wall = box((1.98, HIGH, 0.05), at=(0, HIGH / 2, -0.025), round=0.006, stuff=back)
    for side in SIDES:
        # Half a post, so that two bays make a whole one.
        post = plate([(side * 1.0, 0), (side * 0.86, 0), (side * 0.86, HIGH - 0.30), (side * 0.72, HIGH - 0.10), (side * 0.72, HIGH), (side * 1.0, HIGH)][:: side],
                     deep, at=(0, 0, -deep / 2), along="Z", round=0.012, stuff=DARK)
        bolts([(side * 0.93, y, -deep) for y in (0.55, 1.20, 1.85, 2.50)], FRONT, on=post, size=0.022)
        box((0.030, 1.10, 0.020), at=(side * 0.93, 1.525, -deep - 0.004), round=0.004, stuff=AMBER)
    kick = box((1.74, 0.34, deep - 0.03), at=(0, 0.17, -(deep - 0.03) / 2), round=0.014, stuff=DARK)
    for i in range(4):
        cut(kick, box((0.30, 0.13, 0.05), at=((i - 1.5) * 0.40, 0.18, -deep + 0.03), round=0.012), round=0.003)
    top = box((1.46, 0.15, deep - 0.02), at=(0, HIGH - 0.075, -(deep - 0.02) / 2), round=0.012, stuff=DARK)
    groove([(-0.70, HIGH - 0.075, -deep + 0.02), (0.70, HIGH - 0.075, -deep + 0.02)], FRONT, on=top, wide=0.012, deep=0.006)
    return wall


def cover(middle, wide, high, z=-0.13, thick=0.07, chip=0.09, stuff=PALE, label=None, screws=True):
    """A pale panel with corners cut off, held by screws."""
    x, y = middle
    w, h = wide / 2, high / 2
    outline = [(-w, -h + chip), (-w + chip, -h), (w - chip, -h), (w, -h + chip), (w, h - chip), (w - chip, h), (-w + chip, h), (-w, h - chip)]
    made = plate(outline, thick, at=(x, y, z), along="Z", round=0.012, steps=3, stuff=stuff)
    face = z - thick / 2
    if screws:
        bolts([(x + a * (w - 0.055), y + b * (h - chip - 0.03), face) for a in SIDES for b in SIDES], FRONT, on=made, size=0.018)
    if label:
        words(label, at=(x, y + h - 0.13, face), facing=FRONT, on=made, high=0.055, color=(0.05, 0.05, 0.05))
    return made


def dots(x, y, z, stuffs, apart=0.045):
    for i, stuff in enumerate(stuffs):
        box((0.026, 0.014, 0.012), at=(x + i * apart, y, z), round=0.003, stuff=stuff)


wear_size(1.6)
with asset("bay", triangles=2600):
    # Two pale covers with a dark gap, a rail to hold on to, and a slit of light.
    frame()
    low = cover((0, 0.98), 1.66, 1.16)
    recess(low, FRONT, (-0.42, 0.98, -0.165), 0.50, 0.62, deep=0.030, stuff=GREY)
    louvres((-0.42, 0.98, -0.150), FRONT, 0.44, 9, apart=0.058, stuff=WORN)
    words("07-K", at=(0.42, 1.36, -0.165), facing=FRONT, on=low, high=0.15, color=(0.55, 0.13, 0.03))
    groove([(0.02, 0.44, -0.165), (0.02, 1.52, -0.165)], FRONT, on=low, wide=0.010, deep=0.006)
    box((0.50, 0.035, 0.012), at=(0.42, 1.20, -0.168), round=0.003, stuff=AMBER)
    high = cover((0, 2.10), 1.66, 0.78)
    groove([(-0.78, 1.93, -0.165), (0.78, 1.93, -0.165)], FRONT, on=high, wide=0.012, deep=0.008)
    for x in (-0.55, 0.55):
        cut(high, box((0.26, 0.14, 0.05), at=(x, 2.22, -0.165), round=0.012), round=0.003)
        box((0.20, 0.030, 0.03), at=(x, 2.22, -0.150), round=0.006, stuff=WORN)
    tube(0.018, 1.44, at=(0, 1.635, -0.215), along="X", sides=16, round=0.003, stuff=STEEL)
    for x in (-0.66, 0, 0.66):
        box((0.04, 0.06, 0.10), at=(x, 1.635, -0.165), round=0.008, stuff=DARK)

with asset("bay-light", triangles=2200):
    # A tall lamp behind a cage, between two narrow covers.
    frame()
    for side in SIDES:
        side_ = cover((side * 0.55, 1.46), 0.54, 2.10)
        groove([(side * 0.55 - 0.24, 1.05, -0.165), (side * 0.55 + 0.24, 1.05, -0.165)], FRONT, on=side_, wide=0.012, deep=0.008)
        groove([(side * 0.55 - 0.24, 1.95, -0.165), (side * 0.55 + 0.24, 1.95, -0.165)], FRONT, on=side_, wide=0.012, deep=0.008)
    words("LIGHT 4", at=(0.55, 2.20, -0.165), facing=FRONT, on=side_, high=0.055, color=(0.05, 0.05, 0.05))
    box((0.42, 2.14, 0.10), at=(0, 1.46, -0.075), round=0.012, stuff=DARK)
    box((0.13, 1.90, 0.05), at=(0, 1.46, -0.135), round=0.020, stuff=WARM)
    for i in range(7):
        box((0.36, 0.022, 0.030), at=(0, 0.62 + i * 0.28, -0.185), round=0.006, stuff=WORN)
    for side in SIDES:
        box((0.030, 2.0, 0.09), at=(side * 0.165, 1.46, -0.155), round=0.006, stuff=GREY)

with asset("bay-pipes", triangles=5200):
    # Open: pipes from floor to ceiling, a valve and gauges.
    frame()
    for i, (x, radius, stuff) in enumerate(((-0.64, 0.075, STEEL), (-0.44, 0.055, BRASS), (-0.28, 0.035, RUBBER), (-0.17, 0.035, AMBER), (0.10, 0.095, PALE), (0.42, 0.055, STEEL), (0.62, 0.045, BRASS))):
        tube(radius, HIGH - 0.36, at=(x, HIGH / 2 + 0.10, -0.06 - radius), sides=24, round=0, stuff=stuff)
        for y in (0.62, 1.95, 2.42):
            band(radius + 0.008, 0.055, 0.016, at=(x, y + 0.05 * (i % 2), -0.06 - radius), sides=24, stuff=DARK)
    for y in (0.52, 2.28):
        box((1.60, 0.06, 0.05), at=(0, y, -0.075), round=0.008, stuff=WORN)
    # The wheel of a valve on the thick one.
    ring(0.15, 0.016, at=(0.10, 1.30, -0.285), turn=(90, 0, 0), sides=40, stuff=AMBER)
    for turn in (0, 60, 120):
        box((0.29, 0.022, 0.014), at=(0.10, 1.30, -0.283), turn=(0, 0, turn), round=0.004, stuff=AMBER)
    tube(0.028, 0.14, at=(0.10, 1.30, -0.230), along="Z", sides=20, round=0.004, stuff=WORN)
    ball((0.27, 0.30, 0.25), at=(0.10, 1.30, -0.155), stuff=GREY)
    for x, y in ((0.44, 1.60), (0.62, 1.32)):
        tube(0.080, 0.07, at=(x, y, -0.185), along="Z", sides=32, round=0.008, stuff=WORN)
        tube(0.064, 0.072, at=(x, y, -0.187), along="Z", sides=32, round=0.002, stuff=keeps(light((0.75, 0.78, 0.70), 0.25)))
        limb((x, y, -0.226), (x + 0.03, y + 0.045, -0.226), 0.005, sides=8, stuff=RUBBER)

with asset("bay-screen", triangles=4200):
    # A desk to stand at, with a large screen, two small ones and keys.
    frame()
    body = cover((0, 1.72), 1.66, 1.36, z=-0.10, thick=0.09)
    screen = box((0.94, 0.62, 0.05), at=(-0.30, 1.88, -0.160), turn=(-6, 0, 0), round=0.020, stuff=DARK)
    box((0.86, 0.54, 0.012), at=(-0.30, 1.88, -0.186), turn=(-6, 0, 0), round=0.006, stuff=keeps(light((0.05, 0.30, 0.36), 0.35)))
    for i in range(7):
        box((0.10 + 0.07 * (i * 5 % 6), 0.018, 0.004), at=(-0.62 + (0.05 + 0.035 * (i * 5 % 6)), 2.07 - i * 0.055, -0.176 - 0.0055 * i), round=0, stuff=TEAL if i % 3 else WARM)
    for i in range(9):
        high = 0.05 + 0.028 * (i * 7 % 9)
        box((0.022, high, 0.004), at=(-0.08 + i * 0.030, 1.66 + high / 2, -0.216 + 0.05 * high), round=0, stuff=TEAL)
    for y in (1.72, 2.05):
        box((0.42, 0.27, 0.05), at=(0.52, y, -0.160), round=0.014, stuff=DARK)
        box((0.36, 0.21, 0.010), at=(0.52, y, -0.187), round=0.004, stuff=keeps(light((0.30, 0.13, 0.03), 0.35)))
        for i in range(4):
            box((0.05 + 0.055 * (i * 3 % 4), 0.014, 0.004), at=(0.40 + 0.027 * (i * 3 % 4), y + 0.06 - i * 0.038, -0.193), round=0, stuff=WARM)
    desk = plate([(0, 0), (-0.27, -0.03), (-0.27, -0.10), (-0.05, -0.26), (0, -0.26)], 1.62, at=(0, 1.10, 0), turn=(0, -90, 0), along="Z", round=0.012, stuff=DARK)
    for row in range(3):
        for i in range(13):
            box((0.040, 0.012, 0.034), at=(-0.62 + i * 0.050, 1.098 - row * 0.005, -0.120 - row * 0.045), turn=(-6, 0, 0), round=0.004, stuff=PALE if (i + row) % 5 else AMBER)
    dots(0.24, 1.10, -0.13, (WARM, TEAL, TEAL, RED, WARM, TEAL), 0.07)
    dots(0.24, 1.096, -0.19, (TEAL, WARM, TEAL, TEAL), 0.07)
    lower = cover((0, 0.60), 1.62, 0.44, z=-0.11)
    recess(lower, FRONT, (0.36, 0.60, -0.145), 0.60, 0.26, deep=0.028, stuff=GREY)
    louvres((0.36, 0.60, -0.130), FRONT, 0.54, 4, apart=0.055, stuff=WORN)

with asset("bay-lockers", triangles=3600):
    # Three doors with handles, vents and names.
    frame()
    for i in range(3):
        x = (i - 1) * 0.55
        door = box((0.53, 2.04, 0.09), at=(x, 1.42, -0.125), round=0.014, steps=3, stuff=PALE)
        recess(door, FRONT, (x, 1.18, -0.170), 0.38, 1.05, deep=0.014, stuff=PALE)
        louvres((x, 2.12, -0.166), FRONT, 0.32, 5, apart=0.040, stuff=WORN)
        box((0.040, 0.20, 0.045), at=(x + 0.21, 1.42, -0.190), round=0.010, stuff=WORN)
        words(("ASH", "PIKE", "VALE")[i], at=(x - 0.03, 1.86, -0.170), facing=FRONT, on=door, high=0.070, color=(0.05, 0.05, 0.05))
        dots(x + 0.13, 1.86, -0.174, (TEAL if i else RED,))

with asset("bay-vent", triangles=4200):
    # A fan behind a grille, as wide as the bay.
    frame()
    plate_ = cover((0, 1.44), 1.68, 1.94, z=-0.10, thick=0.09, chip=0.22, screws=False)
    cut(plate_, tube(0.66, 0.3, at=(0, 1.44, -0.12), along="Z", sides=64, round=0), round=0.012)
    tube(0.66, 0.02, at=(0, 1.44, -0.050), along="Z", sides=64, round=0, stuff=RUBBER)
    band(0.66, 0.16, 0.035, at=(0, 1.44, -0.135), turn=(90, 0, 0), sides=64, stuff=DARK)
    for i in range(9):
        a = math.radians(i * 40)
        box((0.24, 0.50, 0.014), at=(0.34 * math.sin(a), 1.44 + 0.34 * math.cos(a), -0.095), turn=(0, 28, -math.degrees(a)), round=0.005, stuff=WORN)
    tube(0.15, 0.08, at=(0, 1.44, -0.13), along="Z", sides=40, round=0.016, stuff=AMBER)
    for radius in (0.28, 0.42, 0.56):
        ring(radius, 0.008, at=(0, 1.44, -0.205), turn=(90, 0, 0), sides=56, stuff=STEEL)
    for turn in range(4):
        box((1.30, 0.030, 0.014), at=(0, 1.44, -0.200), turn=(0, 0, turn * 45), round=0.004, stuff=DARK)
    bolts([(0.75 * math.sin(math.radians(a)), 1.44 + 0.75 * math.cos(math.radians(a)), -0.145) for a in range(15, 360, 30)], FRONT, on=plate_, size=0.026)
    words("AIR 2", at=(-0.58, 0.62, -0.145), facing=FRONT, on=plate_, high=0.075, color=(0.05, 0.05, 0.05))

with asset("bay-bottles", triangles=5200):
    # Six bottles of air behind two straps, and a box for hoses.
    frame()
    for i in range(6):
        x = -0.66 + i * 0.19
        stuff = PALE if i % 3 else AMBER
        lathe([(0, 0.40), (0.078, 0.40), (0.084, 0.42), (0.084, 1.58), (0.070, 1.68), (0.030, 1.74), (0.030, 1.80), (0, 1.80)], at=(x, 0, -0.145), sides=28, round=0.006, stuff=stuff)
        tube(0.020, 0.08, at=(x, 1.83, -0.145), sides=16, round=0.003, stuff=BRASS)
        tube(0.034, 0.020, at=(x, 1.88, -0.145), sides=20, round=0.004, stuff=WORN)
        hose([(x, 1.80, -0.17), (x + 0.01, 1.92, -0.19), (x + 0.05, 2.02, -0.14), (x + 0.05, 2.14, -0.10)], 0.010, sides=8, stuff=RUBBER)
    for y in (0.72, 1.36):
        box((1.16, 0.060, 0.012), at=(-0.185, y, -0.236), round=0.004, stuff=RUBBER)
        for x in (-0.78, 0.41):
            box((0.05, 0.10, 0.22), at=(x, y, -0.13), round=0.008, stuff=WORN)
    tube(0.030, 1.60, at=(0, 2.15, -0.10), along="X", sides=20, round=0, stuff=STEEL)
    side = cover((0.63, 1.24), 0.36, 1.50)
    words("O2", at=(0.63, 1.80, -0.165), facing=FRONT, on=side, high=0.13, color=(0.55, 0.13, 0.03))
    tube(0.075, 0.05, at=(0.63, 1.46, -0.185), along="Z", sides=32, round=0.008, stuff=WORN)
    tube(0.060, 0.052, at=(0.63, 1.46, -0.187), along="Z", sides=32, round=0.002, stuff=keeps(light((0.75, 0.78, 0.70), 0.25)))
    limb((0.63, 1.46, -0.216), (0.60, 1.50, -0.216), 0.005, sides=8, stuff=RUBBER)
    dots(0.565, 1.24, -0.172, (TEAL, TEAL, RED), 0.065)
    lid = cover((0, 2.38), 1.36, 0.36)
    groove([(0, 2.21, -0.165), (0, 2.55, -0.165)], FRONT, on=lid, wide=0.010, deep=0.006)

with asset("upper", triangles=1500):
    # On top of a bay: 1.5 m high.
    box((1.98, 1.5, 0.05), at=(0, 0.75, -0.025), round=0.006, stuff=GREY)
    for side in SIDES:
        box((0.14, 1.5, 0.20), at=(side * 0.93, 0.75, -0.10), round=0.012, stuff=DARK)
        box((0.030, 0.60, 0.020), at=(side * 0.93, 0.75, -0.204), round=0.004, stuff=AMBER)
    main = cover((0, 0.75), 1.68, 1.36, z=-0.10, chip=0.16)
    groove([(-0.36, 0.09, -0.135), (-0.36, 1.41, -0.135)], FRONT, on=main, wide=0.014, deep=0.010)
    groove([(0.36, 0.09, -0.135), (0.36, 1.41, -0.135)], FRONT, on=main, wide=0.014, deep=0.010)
    for i in range(3):
        cut(main, box((0.44, 0.06, 0.05), at=(0, 0.45 + i * 0.30, -0.135), round=0.016), round=0.004)

# Signs over the ways. Each names the room that the way leads to.
wear_size(1.0)
for number, name in enumerate(("LANDING", "THE DEEP", "FORUM", "REACTOR", "LABORATORY", "WORKSHOP", "PUMPS", "CAFETERIA", "ICE CAVE", "DOCKS", "GARDENS", "SMELTER", "INFIRMARY", "OBSERVATORY", "FREIGHT", "THE BREACH", "STORES", "CREW QUARTERS", "HANGAR"), 1):
    with asset(f"sign-{number}", triangles=500):
        case_ = box((2.60, 0.46, 0.14), at=(0, 0, -0.07), round=0.020, stuff=DARK)
        face = box((1.86, 0.36, 0.03), at=(-0.30, 0, -0.140), round=0.008, stuff=DARK)
        words(name, at=(-0.30, 0.0, -0.155), facing=FRONT, on=face, high=0.22 if len(name) < 11 else 0.19, color=(0.92, 0.95, 0.96), worn=0.12)
        tag = box((0.46, 0.36, 0.03), at=(0.94, 0, -0.140), round=0.008, stuff=AMBER)
        number = {17: 8, 18: 13, 19: 15}.get(number, number)
        words(str(number), at=(0.94, 0.0, -0.155), facing=FRONT, on=tag, high=0.28 if number < 10 else 0.24, color=(0.02, 0.02, 0.02), worn=0.12)
        for y in SIDES:
            box((2.44, 0.018, 0.02), at=(0, y * 0.212, -0.142), round=0.003, stuff=WHITE)

with asset("sill", triangles=4200):
    # Under a wide window, 2 m of it: a deep shelf, a heater behind a grille, and pipes along the foot.
    body = box((1.98, 0.62, 0.20), at=(0, 0.31, -0.10), round=0.012, stuff=GREY)
    recess(body, FRONT, (0, 0.36, -0.20), 1.56, 0.36, deep=0.05, stuff=DARK)
    louvres((0, 0.36, -0.175), FRONT, 1.48, 7, apart=0.046, stuff=WORN)
    shelf = plate([(-0.02, 0.62), (-0.46, 0.66), (-0.50, 0.70), (-0.50, 0.78), (-0.46, 0.82), (-0.02, 0.86)], 1.98, at=(0, 0, 0), along="X", round=0.010, steps=3, stuff=PALE)
    for x in (-0.62, 0.62):
        plate([(-0.04, 0.24), (-0.18, 0.24), (-0.42, 0.66), (-0.04, 0.66)], 0.07, at=(x, 0, 0), along="X", round=0.008, stuff=DARK)
        box((0.10, 0.12, 0.03), at=(x, 0.74, -0.505), round=0.006, stuff=AMBER)
    box((0.86, 0.020, 0.014), at=(0, 0.735, -0.503), round=0.004, stuff=WARM)
    for y, thick in ((0.075, 0.045), (0.185, 0.030)):
        tube(thick, 1.98, at=(0, y, -0.265), along="X", sides=20, round=0, stuff=WORN if thick > 0.04 else BRASS)
    for x in (-0.80, 0.0, 0.80):
        box((0.05, 0.25, 0.09), at=(x, 0.13, -0.245), round=0.008, stuff=DARK)

with asset("shutter", triangles=3600):
    # Over a wide window, 2 m of it: the box that a steel blind rolls into, with its last slats hanging out. Hangs from Y = 0.
    box((1.98, 0.62, 0.34), at=(0, -0.36, -0.17), round=0.03, steps=3, stuff=DARK)
    face = box((1.70, 0.40, 0.05), at=(0, -0.34, -0.345), round=0.012, stuff=PALE)
    bolts([(x, y, -0.37) for x in (-0.78, 0.78) for y in (-0.20, -0.48)], FRONT, on=face, size=0.020)
    words("BLIND  A-3", at=(-0.42, -0.34, -0.37), facing=FRONT, on=face, high=0.075, color=(0.05, 0.05, 0.05))
    for i in range(5):
        box((0.055, 0.22, 0.012), at=(0.30 + i * 0.10, -0.34, -0.372), turn=(0, 0, -28), round=0.002, stuff=AMBER if i % 2 == 0 else DARK)
    for i in range(3):
        box((1.94, 0.085, 0.030), at=(0, -0.70 - i * 0.092, -0.12), turn=(12, 0, 0), round=0.010, stuff=STEEL)
    box((1.94, 0.06, 0.06), at=(0, -0.985, -0.12), round=0.012, stuff=WORN)
    for side in SIDES:
        box((0.05, 0.34, 0.10), at=(side * 0.965, -0.82, -0.12), round=0.008, stuff=DARK)

with asset("mullion", triangles=900):
    # A slanted strut before the glass, 3.6 m high, that starts at Y = 0.
    post = plate([(-0.10, 0), (0.10, 0), (0.075, 0.24), (0.075, 3.36), (0.10, 3.6), (-0.10, 3.6), (-0.075, 3.36), (-0.075, 0.24)], 0.16, at=(0, 0, -0.08), along="Z", round=0.012, stuff=DARK)
    bolts([(0, y, -0.16) for y in (0.16, 0.9, 1.8, 2.7, 3.44)], FRONT, on=post, size=0.026)
