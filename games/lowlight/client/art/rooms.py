"""What stands about in the station, and what its walls and ceilings carry.

What stands has its foot at 0 and is exactly as large as its solid box in shared/src/map.rs. What hangs on a wall touches it at
Z = 0 and faces -Z. What hangs from a ceiling touches it at Y = 0. Runs are 2 m long, along X, and fit onto each other."""

from das_art import *

OLIVE = paint((0.23, 0.22, 0.145), rough=0.55, wear=0.6, dirt=0.7)
BLUE = paint((0.10, 0.17, 0.24), rough=0.45, wear=0.55, dirt=0.6)
GREY = paint((0.27, 0.29, 0.30), rough=0.5, wear=0.5, dirt=0.6)
DARK = paint((0.040, 0.044, 0.050), rough=0.45, wear=0.5, dirt=0.5)
AMBER = paint((0.66, 0.36, 0.035), rough=0.5, wear=0.6, dirt=0.6)
STEEL = bare((0.42, 0.42, 0.44), rough=0.32, brushed="Y")
WORN = bare((0.20, 0.20, 0.21), rough=0.38)
ZINC = bare((0.36, 0.37, 0.38), rough=0.42, dirt=0.5)
BRASS = bare((0.55, 0.34, 0.14), rough=0.3, dirt=0.4)
RUBBER = plastic((0.022, 0.022, 0.024), rough=0.7)
GREEN = light((0.20, 1.0, 0.45), 0.7)
SIDES = (-1, 1)


def container(wide, high, deep, stuff, name, ribs):
    """A box for freight: sunk walls with ribs, a frame, castings on its corners and a door in front."""
    x_end, z_end = wide / 2, deep / 2
    body = box((wide - 0.08, high - 0.10, deep - 0.08), at=(0, high / 2, 0), round=0.015, stuff=stuff)
    for side in SIDES:
        cut(body, box((0.10, high - 0.44, deep - 0.40), at=(side * (x_end - 0.04), high / 2, 0), round=0.02))
        for i in range(ribs):
            z = (i - (ribs - 1) / 2) * (deep - 0.46) / ribs
            box((0.05, high - 0.48, 0.10), at=(side * (x_end - 0.075), high / 2, z), round=0.018, stuff=stuff)
    cut(body, box((wide - 0.40, high - 0.44, 0.10), at=(0, high / 2, z_end - 0.04), round=0.02))
    for i in range(ribs):
        box((0.10, high - 0.48, 0.05), at=((i - (ribs - 1) / 2) * (wide - 0.46) / ribs, high / 2, z_end - 0.075), round=0.018, stuff=stuff)
    with skin("frame"):
        for x in SIDES:
            for z in SIDES:
                post = box((0.13, high - 0.05, 0.13), at=(x * (x_end - 0.065), high / 2, z * (z_end - 0.065)), round=0.014, stuff=stuff)
                for y in (0.07, high - 0.07):
                    cast = box((0.19, 0.14, 0.19), at=(x * (x_end - 0.095), y, z * (z_end - 0.095)), round=0.016, stuff=DARK)
                    cut(cast, box((0.09, 0.055, 0.06), at=(x * (x_end - 0.095), y, z * z_end), round=0.018), round=0.004)
                    cut(cast, box((0.06, 0.055, 0.09), at=(x * x_end, y, z * (z_end - 0.095)), round=0.018), round=0.004)
                bolts([(x * (x_end - 0.065), y, z * z_end) for y in (0.22, high / 2, high - 0.22)], (0, 0, z), on=post, size=0.018)
        for y in (0.055, high - 0.055):
            for side in SIDES:
                box((wide - 0.30, 0.11, 0.09), at=(0, y, side * (z_end - 0.047)), round=0.014, stuff=stuff)
                box((0.09, 0.11, deep - 0.30), at=(side * (x_end - 0.047), y, 0), round=0.014, stuff=stuff)
        # The doors, with bars that lock them above and below.
        door = box((wide - 0.30, high - 0.24, 0.05), at=(0, high / 2, -z_end + 0.055), round=0.010, stuff=stuff)
        groove([(0, 0.14, -z_end + 0.03), (0, high - 0.14, -z_end + 0.03)], (0, 0, -1), on=door, wide=0.014, deep=0.010)
        for x in SIDES:
            tube(0.017, high - 0.18, at=(x * 0.12, high / 2, -z_end + 0.012), sides=16, round=0.003, stuff=STEEL)
            for y in (0.20, high * 0.36, high * 0.64, high - 0.20):
                box((0.075, 0.05, 0.036), at=(x * 0.12, y, -z_end + 0.016), round=0.007, stuff=WORN)
            box((0.20, 0.032, 0.018), at=(x * 0.21, high * 0.46, -z_end + 0.008), turn=(0, 0, x * 4), round=0.006, stuff=STEEL)
            for y in (0.32, high - 0.32):
                box((0.06, 0.12, 0.030), at=(x * (wide / 2 - 0.17), y, -z_end + 0.022), round=0.007, stuff=WORN)
        words(name, at=(wide * 0.23, high * 0.76, -z_end + 0.03), facing=(0, 0, -1), on=door, high=0.075)
    roof = box((wide - 0.22, 0.05, deep - 0.22), at=(0, high - 0.055, 0), round=0.012, stuff=stuff)
    for i in range(4):
        groove([(-wide / 2 + 0.22, high - 0.03, (i - 1.5) * deep / 5), (wide / 2 - 0.22, high - 0.03, (i - 1.5) * deep / 5)], (0, 1, 0), on=roof, wide=0.035, deep=0.012)


wear_size(1.5)
with asset("container", triangles=5000):
    container(1.8, 1.8, 1.8, OLIVE, "ORE 114", 6)
with asset("tall", triangles=5500):
    container(1.8, 2.4, 1.8, BLUE, "COLD 08", 6)
with asset("low", triangles=5000):
    container(1.8, 1.2, 1.8, OLIVE, "BITS 31", 6)
wear_size(1.1)
with asset("case", triangles=4500):
    container(1.2, 1.2, 1.2, BLUE, "KIT 5", 4)

with asset("stand", triangles=4000):
    # A pallet with sacks of bolts and boxes under a strap.
    for z in (-0.68, 0, 0.68):
        box((1.6, 0.10, 0.16), at=(0, 0.05, z), round=0.010, stuff=WORN)
    for i in range(7):
        box((0.17, 0.03, 1.6), at=((i - 3) * 0.238, 0.115, 0), round=0.006, stuff=ZINC)
    for x, z, wide, deep, stuff in ((-0.40, -0.40, 0.76, 0.76, GREY), (0.40, -0.40, 0.76, 0.76, OLIVE), (-0.40, 0.40, 0.76, 0.76, OLIVE), (0.40, 0.40, 0.76, 0.76, GREY)):
        chest = box((wide, 0.84, deep), at=(x, 0.56, z), round=0.022, steps=3, stuff=stuff)
        groove([(x - wide / 2, 0.80, z - deep / 2), (x + wide / 2, 0.80, z - deep / 2)], (0, 0, -1), on=chest, wide=0.012, deep=0.010)
        for side in SIDES:
            box((0.10, 0.12, 0.02), at=(x + side * 0.22, 0.79, z - deep / 2 - 0.005), round=0.006, stuff=STEEL)
            box((0.022, 0.10, 0.26), at=(x + (0.40 if x > 0 else -0.40) * 0.985, 0.62, z), round=0.008, stuff=DARK)
    for x in (-0.40, 0.40):
        box((0.07, 0.012, 1.58), at=(x, 0.990, 0), round=0.003, stuff=RUBBER)
        for side in SIDES:
            box((0.07, 0.86, 0.012), at=(x, 0.56, side * 0.790), round=0.003, stuff=RUBBER)

wear_size(2.2)
with asset("pillar", triangles=6500):
    # Four steel posts around a shaft with cables, and a shoe at each end.
    box((0.80, 5.9, 0.80), at=(0, 3.0, 0), round=0.02, stuff=DARK)
    for x in SIDES:
        for z in SIDES:
            box((0.20, 5.9, 0.055), at=(x * 0.44, 3.0, z * 0.545), round=0.010, stuff=GREY)
            box((0.055, 5.9, 0.20), at=(x * 0.545, 3.0, z * 0.44), round=0.010, stuff=GREY)
    for y, high in ((0.20, 0.40), (5.85, 0.30)):
        shoe = box((1.2, high, 1.2), at=(0, y, 0), round=0.025, steps=3, stuff=AMBER if y < 1 else GREY)
        for turn in range(4):
            way, side = turned((0, 0, -1), (0, turn * 90, 0)), turned((1, 0, 0), (0, turn * 90, 0))
            bolts([way * 0.60 + side * x + Vector((0, y, 0)) for x in (-0.48, -0.16, 0.16, 0.48)], way, on=shoe, size=0.034)
    with skin("bands"):
        for y in (1.35, 2.75, 4.15):
            for turn in range(4):
                way, side = turned((0, 0, -1), (0, turn * 90, 0)), turned((1, 0, 0), (0, turn * 90, 0))
                bar = box((1.12, 0.17, 0.035), at=way * 0.575 + Vector((0, y, 0)), turn=(0, turn * 90, 0), round=0.008, stuff=GREY)
                bolts([way * 0.593 + side * x + Vector((0, y, 0)) for x in (-0.46, -0.38, 0.38, 0.46)], way, on=bar, size=0.024)
        for turn in range(4):
            way, side = turned((0, 0, -1), (0, turn * 90, 0)), turned((1, 0, 0), (0, turn * 90, 0))
            for i in range(3):
                tube(0.030 + 0.008 * (i % 2), 5.2, at=way * 0.455 + side * (i - 1) * 0.11 + Vector((0, 3.0, 0)), sides=16, round=0, stuff=(ZINC, BRASS, RUBBER)[(i + turn) % 3])
        plate_ = box((0.42, 0.42, 0.03), at=(0, 2.05, -0.505), round=0.010, stuff=AMBER)
        words("C-3", at=(0, 2.05, -0.52), facing=(0, 0, -1), on=plate_, high=0.16, color=(0.03, 0.03, 0.03))

with asset("tank", triangles=9000):
    # A vessel for coolant that stands on a ring.
    lathe([(0, 0), (1.40, 0), (1.45, 0.05), (1.45, 0.30), (1.30, 0.36), (0, 0.36)], sides=72, round=0.02, stuff=DARK)
    lathe([(1.28, 0.34), (1.36, 0.50), (1.38, 0.70), (1.38, 3.70), (1.32, 4.00), (1.10, 4.24), (0.70, 4.38), (0, 4.42)], sides=72, round=0.05, steps=4, stuff=STEEL)
    with skin("bands"):
        for y in (0.95, 1.95, 2.95):
            band(1.385, 0.14, 0.030, at=(0, y, 0), sides=72, stuff=GREY)
        for i in range(8):
            angle = math.radians(i * 45 + 22.5)
            foot = box((0.16, 0.62, 0.12), at=(1.40 * math.sin(angle), 0.46, 1.40 * math.cos(angle)), turn=(0, math.degrees(angle), 0), round=0.014, stuff=AMBER)
        lathe([(0.34, 4.36), (0.44, 4.40), (0.44, 4.50), (0.36, 4.54), (0, 4.56)], sides=48, round=0.012, stuff=DARK)
        for side in SIDES:
            # A gauge and pipes, in front and behind.
            z = side * 1.38
            board = box((0.62, 0.80, 0.10), at=(0, 1.45, z), round=0.018, stuff=DARK)
            tube(0.15, 0.05, at=(-0.12, 1.60, z + side * 0.06), along="Z", sides=40, round=0.008, stuff=WORN)
            tube(0.125, 0.052, at=(-0.12, 1.60, z + side * 0.062), along="Z", sides=40, round=0.002, stuff=light((0.75, 0.78, 0.70), 0.25))
            limb((-0.12, 1.60, z + side * 0.090), (-0.05, 1.68, z + side * 0.090), 0.006, sides=8, stuff=RUBBER)
            for i in range(3):
                box((0.07, 0.035, 0.03), at=(0.17, 1.72 - i * 0.11, z + side * 0.055), round=0.006, stuff=GREEN if i == 0 else WORN)
            words("COOLANT", at=(0, 1.22, z + side * 0.05), facing=(0, 0, side), on=board, high=0.085)
            for x in (0.52, 0.72):
                hose([(x, 0.10, side * 1.30), (x, 0.60, side * 1.36), (x, 2.40, side * 1.30), (x * 0.9, 3.60, side * 1.27), (x * 0.6, 4.16, side * 0.95), (x * 0.4, 4.42, side * 0.30)], 0.050, sides=16, stuff=ZINC if x < 0.6 else BRASS)
                for y in (0.95, 1.95, 2.95):
                    box((0.15, 0.07, 0.16), at=(x, y, side * 1.32), round=0.010, stuff=DARK)
            # A wheel to close it.
            ring(0.17, 0.018, at=(-0.62, 0.86, side * 1.36), turn=(90, 0, 0), sides=40, stuff=AMBER)
            for turn in (0, 60, 120):
                box((0.33, 0.022, 0.022), at=(-0.62, 0.86, side * 1.36), turn=(0, 0, turn), round=0.005, stuff=AMBER)

wear_size(1.5)
with asset("barrier", triangles=4000):
    # A low wall of armour, sloped on both sides.
    side_view = [(-0.30, 0), (0.30, 0), (0.30, 0.16), (0.20, 0.34), (0.17, 1.02), (0.12, 1.10), (-0.12, 1.10), (-0.17, 1.02), (-0.20, 0.34), (-0.30, 0.16)]
    for i in range(3):
        z = (i - 1) * 1.667
        wall = plate(side_view, 1.62, at=(0, 0, z), along="Z", round=0.016, stuff=GREY if i == 1 else AMBER)
        for side in SIDES:
            box((0.022, 0.42, 1.20), at=(side * 0.192, 0.68, z), turn=(0, 0, side * 2.5), round=0.008, stuff=DARK)
            bolts([(side * 0.204, y, z + k) for y in (0.52, 0.84) for k in (-0.52, 0.52)], (side, 0, 0), on=wall, size=0.022)
        box((0.20, 0.05, 0.26), at=(0, 1.085, z), round=0.012, stuff=WORN)
    for z in (-0.833, 0.833):
        box((0.38, 0.92, 0.06), at=(0, 0.50, z), round=0.010, stuff=RUBBER)

with asset("bench", triangles=7500):
    # A bench to work at, 5 m long: drawers, a thick top, a vice, tools and a lamp.
    top = box((5.0, 0.09, 1.40), at=(0, 0.955, 0), round=0.012, stuff=STEEL)
    for x in (-2.30, -0.78, 0.78, 2.30):
        for z in (-0.58, 0.58):
            box((0.10, 0.92, 0.10), at=(x, 0.46, z), round=0.010, stuff=DARK)
    box((4.7, 0.035, 1.16), at=(0, 0.20, 0), round=0.008, stuff=ZINC)
    with skin("drawers"):
        for x in (-1.54, 1.54):
            box((1.36, 0.66, 1.18), at=(x, 0.575, 0), round=0.014, stuff=BLUE)
            for side in SIDES:
                for i in range(3):
                    for k in SIDES:
                        front = box((0.62, 0.185, 0.03), at=(x + k * 0.33, 0.36 + i * 0.21, side * 0.60), round=0.010, stuff=BLUE)
                        box((0.24, 0.022, 0.030), at=(x + k * 0.33, 0.395 + i * 0.21, side * 0.622), round=0.006, stuff=STEEL)
        for x, y, z, size, stuff in ((-0.35, 0.27, 0.1, (0.55, 0.16, 0.40), OLIVE), (0.30, 0.30, -0.2, (0.40, 0.22, 0.34), AMBER), (0.25, 0.27, 0.3, (0.46, 0.14, 0.30), GREY)):
            box(size, at=(x, y, z), turn=(0, x * 20, 0), round=0.016, stuff=stuff)
    with skin("tools"):
        box((0.20, 0.05, 0.26), at=(-1.9, 1.02, -0.50), round=0.010, stuff=WORN)
        for z in (-0.60, -0.42):
            box((0.24, 0.12, 0.06), at=(-1.9, 1.10, z), round=0.010, stuff=BLUE)
        tube(0.018, 0.46, at=(-1.9, 1.085, -0.60), along="Z", round=0.002, sides=16, stuff=STEEL)
        tube(0.010, 0.26, at=(-1.9, 1.085, -0.81), along="X", round=0.003, sides=12, stuff=STEEL)
        toolbox = box((0.52, 0.22, 0.26), at=(-0.9, 1.11, 0.20), turn=(0, 12, 0), round=0.014, stuff=AMBER)
        hose([(-1.08, 1.21, 0.24), (-1.05, 1.30, 0.23), (-0.75, 1.30, 0.17), (-0.72, 1.21, 0.16)], 0.012, stuff=STEEL)
        for i in range(5):
            tube(0.010 + i * 0.002, 0.20 + i * 0.03, at=(0.1 + i * 0.09, 1.012, -0.36 + 0.02 * (i % 2)), along="Z", round=0.002, sides=12, stuff=STEEL if i % 2 else WORN)
        box((0.36, 0.05, 0.28), at=(1.0, 1.025, 0.25), turn=(0, -18, 0), round=0.008, stuff=DARK)
        box((0.30, 0.004, 0.22), at=(1.0, 1.052, 0.25), turn=(0, -18, 0), round=0.001, stuff=light((0.25, 0.72, 1.0), 0.5))
        tube(0.075, 0.24, at=(2.1, 1.12, 0.35), sides=32, round=0.012, stuff=GREY)
        tube(0.055, 0.19, at=(1.85, 1.095, 0.48), sides=32, round=0.010, stuff=OLIVE)

with asset("shelf", triangles=8000):
    # Shelves, 5 m along Z and open to both sides, with cases and cans on them.
    for z in (-2.45, -0.82, 0.82, 2.45):
        for x in SIDES:
            box((0.07, 2.6, 0.07), at=(x * 0.465, 1.30, z), round=0.008, stuff=BLUE)
            for i in range(2):
                box((0.075, 0.08, 0.11), at=(x * 0.462, 0.10 + i * 2.40, z), round=0.008, stuff=WORN)
        limb((-0.46, 0.25, z), (0.46, 1.20, z), 0.014, sides=10, stuff=ZINC)
        limb((0.46, 1.40, z), (-0.46, 2.35, z), 0.014, sides=10, stuff=ZINC)
    for y in (0.16, 0.96, 1.76, 2.54):
        box((0.94, 0.035, 4.94), at=(0, y, 0), round=0.006, stuff=ZINC)
        for x in SIDES:
            box((0.030, 0.10, 4.90), at=(x * 0.480, y - 0.02, 0), round=0.006, stuff=AMBER)
    with skin("goods"):
        goods = ((0.18, -1.95, 0.62, 0.66, 0.80, OLIVE), (0.18, -1.15, 0.58, 0.50, 0.50, GREY), (0.18, 0.05, 0.70, 0.60, 1.10, BLUE), (0.18, 1.62, 0.66, 0.64, 1.10, OLIVE),
                 (0.98, -1.70, 0.60, 0.46, 1.10, GREY), (0.98, -0.10, 0.56, 0.60, 0.66, AMBER), (0.98, 0.52, 0.50, 0.36, 0.36, GREY), (0.98, 1.75, 0.70, 0.52, 0.90, BLUE),
                 (1.78, -2.02, 0.50, 0.40, 0.56, BLUE), (1.78, -1.36, 0.50, 0.32, 0.50, OLIVE), (1.78, 0.10, 0.66, 0.56, 1.12, OLIVE), (1.78, 1.40, 0.54, 0.40, 0.70, AMBER))
        for i, (y, z, wide, high, deep, stuff) in enumerate(goods):
            it = box((wide, high, deep), at=(0.02 * (i % 3 - 1), y + high / 2, z), turn=(0, (i * 37) % 9 - 4, 0), round=0.020, stuff=stuff)
            box((wide + 0.02, 0.05, deep + 0.02), at=(0.02 * (i % 3 - 1), y + high * 0.80, z), turn=(0, (i * 37) % 9 - 4, 0), round=0.008, stuff=DARK)
        for y, z in ((0.98, -0.82), (0.98, 1.05), (1.78, -0.82), (1.78, 2.05), (1.78, 0.86)):
            for x in (-0.24, 0.10):
                tube(0.12, 0.34, at=(x, y + 0.17, z), sides=32, round=0.018, stuff=STEEL if x < 0 else GREY)

with asset("cabinet", triangles=7000):
    # A machine tool, 3.2 m along Z: a housing with a window, a motor and a desk to steer it.
    base = box((1.4, 0.55, 3.2), at=(0, 0.275, 0), round=0.025, steps=3, stuff=DARK)
    hull = box((1.3, 1.60, 2.30), at=(0, 1.35, -0.40), round=0.045, steps=3, stuff=GREY)
    for side in SIDES:
        cut(hull, box((0.30, 0.86, 1.36), at=(side * 0.62, 1.48, -0.44), round=0.04))
        box((0.02, 0.80, 1.30), at=(side * 0.478, 1.48, -0.44), round=0.004, stuff=glass())
        for z in (-1.10, 0.22):
            box((0.05, 0.92, 0.05), at=(side * 0.655, 1.48, z), round=0.010, stuff=STEEL)
        box((0.05, 0.05, 1.42), at=(side * 0.655, 1.93, -0.44), round=0.010, stuff=STEEL)
        bolts([(side * 0.65, y, z) for y in (0.72, 2.04) for z in (-1.42, -0.9, -0.3, 0.3, 0.62)], (side, 0, 0), on=hull, size=0.022)
        for i in range(7):
            box((0.03, 0.022, 0.90), at=(side * 0.70, 0.16 + i * 0.05, -0.85), round=0.006, stuff=WORN)
    with skin("motor"):
        tube(0.36, 0.72, at=(0, 0.95, 1.14), along="Z", sides=48, round=0.03, stuff=BLUE)
        for i in range(8):
            ring(0.365, 0.016, at=(0, 0.95, 0.86 + i * 0.072), turn=(90, 0, 0), sides=48, stuff=BLUE)
        tube(0.30, 0.06, at=(0, 0.95, 1.53), along="Z", sides=48, round=0.010, stuff=DARK)
        box((0.80, 0.14, 0.76), at=(0, 0.60, 1.14), round=0.014, stuff=WORN)
        box((0.40, 0.34, 0.34), at=(0.36, 1.40, 1.02), round=0.020, stuff=GREY)
        for side in SIDES:
            desk = box((0.10, 0.42, 0.50), at=(side * 0.64, 1.32, 0.52), round=0.014, stuff=DARK)
            box((0.012, 0.20, 0.36), at=(side * 0.692, 1.40, 0.52), round=0.003, stuff=light((0.25, 0.72, 1.0), 0.5))
            for i in range(5):
                tube(0.018, 0.022, at=(side * 0.695, 1.20, 0.36 + i * 0.08), along="X", round=0.004, sides=16, stuff=AMBER if i == 0 else WORN)
        hose([(0.36, 1.55, 1.02), (0.36, 1.92, 0.98), (0.30, 2.14, 0.60), (0.24, 2.14, 0.20)], 0.040, sides=16, stuff=RUBBER)
        hose([(-0.20, 1.28, 1.20), (-0.34, 1.66, 1.10), (-0.36, 2.02, 0.80), (-0.36, 2.12, 0.40)], 0.032, sides=16, stuff=BRASS)
        for z in (-1.2, -0.5):
            box((0.90, 0.06, 0.46), at=(0, 2.165, z), round=0.012, stuff=WORN)

with asset("counter", triangles=4500):
    # A counter of the crew deck, 3 m along Z.
    box((0.86, 0.10, 2.86), at=(0, 0.05, 0), round=0.008, stuff=DARK)
    box((0.92, 0.90, 2.92), at=(0, 0.55, 0), round=0.016, stuff=GREY)
    box((1.0, 0.08, 3.0), at=(0, 1.035, 0), round=0.020, steps=3, stuff=STEEL)
    for side in SIDES:
        for i in range(4):
            z = (i - 1.5) * 0.72
            door = box((0.03, 0.74, 0.66), at=(side * 0.468, 0.57, z), round=0.010, stuff=BLUE if i % 3 else GREY)
            box((0.030, 0.022, 0.24), at=(side * 0.492, 0.86, z), round=0.006, stuff=STEEL)
            for k in range(3):
                box((0.012, 0.014, 0.34), at=(side * 0.484, 0.32 + k * 0.035, z), round=0.003, stuff=DARK)

wear_size(1.8)
with asset("rib", triangles=3500):
    # A post that holds up a long way, 0.6 wide and 0.9 deep.
    box((0.40, 3.4, 0.86), at=(0, 1.70, 0), round=0.016, stuff=GREY)
    for side in SIDES:
        box((0.57, 3.4, 0.10), at=(0, 1.70, side * 0.385), round=0.014, stuff=GREY)
        for y in (0.75, 1.70, 2.65):
            box((0.09, 0.06, 0.70), at=(side * 0.245, y, 0), round=0.010, stuff=GREY)
        tube(0.035, 3.3, at=(side * 0.245, 1.70, 0.12), sides=16, round=0, stuff=BRASS)
        tube(0.028, 3.3, at=(side * 0.240, 1.70, -0.10), sides=16, round=0, stuff=RUBBER)
    shoe = box((0.60, 0.26, 0.90), at=(0, 0.13, 0), round=0.016, stuff=AMBER)
    for side in SIDES:
        bolts([(side * 0.30, 0.13, z) for z in (-0.32, 0, 0.32)], (side, 0, 0), on=shoe, size=0.028)
        bolts([(x, 0.13, side * 0.45) for x in (-0.2, 0.2)], (0, 0, side), on=shoe, size=0.028)

# Walls and ceilings.
wear_size(1.3)
with asset("skirting", triangles=700):
    channel = box((2.0, 0.20, 0.07), at=(0, 0.10, -0.035), round=0.008, stuff=DARK)
    box((1.96, 0.12, 0.02), at=(0, 0.11, -0.072), round=0.006, stuff=GREY)
    for x in (-0.94, 0, 0.94):
        clip = box((0.06, 0.22, 0.030), at=(x, 0.11, -0.072), round=0.006, stuff=WORN)

with asset("tray", triangles=2600):
    # Cables on a tray that stands out from the wall. Its upper edge is at 0.
    for z in (-0.06, -0.36):
        box((2.0, 0.075, 0.012), at=(0, -0.10, z), round=0.003, stuff=ZINC)
    for i in range(8):
        box((0.045, 0.012, 0.30), at=((i - 3.5) * 0.25, -0.135, -0.21), round=0.003, stuff=ZINC)
    for i, (radius, stuff) in enumerate(((0.026, RUBBER), (0.020, AMBER), (0.032, RUBBER), (0.018, BLUE), (0.030, RUBBER), (0.022, GREY))):
        z = -0.095 - i * 0.047
        lift = 0.012 * math.sin(i * 2.1)
        # Both ends are the same, so that the next piece goes on.
        hose([(-1.0, -0.10, z), (-0.5, -0.10 + lift, z + 0.006), (0, -0.104, z - 0.004), (0.5, -0.10 - lift * 0.4, z + 0.005), (1.0, -0.10, z)], radius, sides=10, stuff=stuff)
    for x in (-0.5, 0.5):
        box((0.05, 0.34, 0.03), at=(x, -0.20, -0.015), round=0.005, stuff=WORN)
        box((0.045, 0.035, 0.38), at=(x, -0.160, -0.20), round=0.005, stuff=WORN)
        limb((x, -0.345, -0.02), (x, -0.17, -0.34), 0.012, sides=8, stuff=WORN)

with asset("pipes", triangles=3000):
    # Three pipes of different size on brackets. The upper edge is at 0.
    for y, radius, stuff in ((-0.12, 0.075, ZINC), (-0.32, 0.055, BLUE), (-0.47, 0.035, BRASS)):
        z = -0.05 - radius
        tube(radius, 2.0, at=(0, y, z), along="X", sides=28, round=0, stuff=stuff)
        ring_at = 0.62 if radius > 0.06 else -0.34
        for x in (ring_at - 0.022, ring_at + 0.022):
            band(radius + 0.022, 0.034, 0.030, at=(x, y, z), turn=(0, 0, 90), sides=28, stuff=WORN)
        for x in (-0.75, 0.25):
            band(radius, 0.05, 0.010, at=(x, y, z), turn=(0, 0, 90), sides=28, stuff=DARK)
            box((0.05, 0.05, abs(z)), at=(x, y, z / 2), round=0.006, stuff=DARK)
    for x in (-0.75, 0.25):
        box((0.07, 0.52, 0.025), at=(x, -0.29, -0.0125), round=0.006, stuff=DARK)

with asset("duct", triangles=1800):
    # A duct for air under a ceiling.
    body = box((2.0, 0.42, 0.62), at=(0, -0.30, 0), round=0.012, stuff=ZINC)
    for x in (-0.97, 0.97):
        box((0.045, 0.49, 0.69), at=(x, -0.30, 0), round=0.007, stuff=WORN)
    for side in SIDES:
        for a, b in ((-0.9, 0), (0, 0.9)):
            groove([(a, -0.49, side * 0.31), (b, -0.12, side * 0.31)], (0, 0, side), on=body, wide=0.016, deep=0.010)
            groove([(a, -0.12, side * 0.31), (b, -0.49, side * 0.31)], (0, 0, side), on=body, wide=0.016, deep=0.010)
    box((0.62, 0.03, 0.36), at=(0.35, -0.515, 0), round=0.006, stuff=DARK)
    for i in range(6):
        box((0.56, 0.010, 0.036), at=(0.35, -0.532, (i - 2.5) * 0.052), turn=(30, 0, 0), round=0.002, stuff=WORN)
    for x in (-0.60, 0.80):
        for side in SIDES:
            tube(0.008, 0.11, at=(x, -0.05, side * 0.335), sides=8, round=0, stuff=WORN)
        box((0.04, 0.02, 0.74), at=(x, -0.525, 0), round=0.004, stuff=WORN)
        for side in SIDES:
            box((0.04, 0.52, 0.012), at=(x, -0.27, side * 0.350), round=0.003, stuff=WORN)

wear_size(1.8)
with asset("beam", triangles=900):
    # A beam under a ceiling, like an H on its side.
    for y in (-0.018, -0.342):
        box((2.0, 0.036, 0.26), at=(0, y, 0), round=0.006, stuff=GREY)
    web = box((2.0, 0.32, 0.030), at=(0, -0.18, 0), round=0.004, stuff=GREY)
    for x in (-0.985, 0):
        for side in SIDES:
            box((0.030, 0.30, 0.11), at=(x, -0.18, side * 0.070), round=0.005, stuff=GREY)
    for side in SIDES:
        bolts([(x, y, side * 0.015) for x in (-0.80, -0.70, 0.70, 0.80) for y in (-0.10, -0.26)], (0, 0, side), on=web, size=0.020)

with asset("lamp", triangles=1500):
    # The housing of a lamp. Its glass is a box of its own, 0.25 m under the ceiling.
    box((1.44, 0.10, 0.50), at=(0, -0.05, 0), round=0.012, stuff=DARK)
    for side in SIDES:
        box((1.40, 0.24, 0.05), at=(0, -0.17, side * 0.205), turn=(side * 14, 0, 0), round=0.010, stuff=GREY)
        box((0.06, 0.24, 0.42), at=(side * 0.68, -0.17, 0), round=0.012, stuff=AMBER)
    for i in range(5):
        for side in SIDES:
            box((0.014, 0.012, 0.24), at=((i - 2) * 0.24, -0.300, side * 0.10), round=0.003, stuff=WORN)

wear_size(2.4)
with asset("gate", triangles=6000):
    # Around a way that is 4 m wide and 3.4 m high. It lies on the wall and leaves the way itself free.
    outer = [(-2.42, 0), (-2.0, 0), (-2.0, 3.4), (2.0, 3.4), (2.0, 0), (2.42, 0), (2.42, 3.40), (2.05, 3.86), (-2.05, 3.86), (-2.42, 3.40)]
    frame = plate(outer, 0.16, at=(0, 0, -0.08), along="Z", round=0.016, stuff=GREY)
    for side in SIDES:
        inner = box((0.10, 3.4, 0.24), at=(side * 2.052, 1.70, -0.12), round=0.014, stuff=DARK)
        foot = box((0.38, 0.70, 0.26), at=(side * 2.22, 0.35, -0.13), round=0.022, stuff=AMBER)
        bolts([(side * 2.22 + x, y, -0.26) for x in (-0.13, 0.13) for y in (0.14, 0.56)], (0, 0, -1), on=foot, size=0.032)
        for y in (1.25, 2.15, 3.05):
            box((0.24, 0.07, 0.05), at=(side * 2.24, y, -0.175), round=0.010, stuff=WORN)
        box((0.05, 1.50, 0.05), at=(side * 2.30, 1.90, -0.17), round=0.010, stuff=DARK)
        box((0.022, 1.42, 0.05), at=(side * 2.30, 1.90, -0.178), round=0.006, stuff=light((1.0, 0.62, 0.20), 0.8))
    with skin("top"):
        box((4.1, 0.10, 0.24), at=(0, 3.452, -0.12), round=0.014, stuff=DARK)
        case_ = box((1.70, 0.30, 0.20), at=(0, 3.66, -0.16), round=0.022, stuff=DARK)
        for x in (-1.45, 1.45):
            tube(0.075, 0.12, at=(x, 3.66, -0.20), along="Z", sides=32, round=0.010, stuff=WORN)
            ball((0.13, 0.13, 0.09), at=(x, 3.66, -0.255), stuff=light((1.0, 0.45, 0.10), 0.8))
        for i in range(11):
            box((0.07, 0.20, 0.03), at=((i - 5) * 0.135, 3.66, -0.262), turn=(0, 0, 24), round=0.006, stuff=AMBER)

with asset("hatch", triangles=3000):
    # Around a low way, 2 m wide and 1.2 m high.
    outer = [(-1.24, 0), (-1.0, 0), (-1.0, 1.2), (1.0, 1.2), (1.0, 0), (1.24, 0), (1.24, 1.26), (1.06, 1.46), (-1.06, 1.46), (-1.24, 1.26)]
    frame = plate(outer, 0.12, at=(0, 0, -0.06), along="Z", round=0.014, stuff=AMBER)
    bolts([(x, y, -0.12) for x in (-1.12, 1.12) for y in (0.15, 0.60, 1.05)] + [(x, 1.33, -0.12) for x in (-0.8, -0.27, 0.27, 0.8)], (0, 0, -1), on=frame, size=0.032)
    for side in SIDES:
        box((0.05, 1.2, 0.17), at=(side * 1.027, 0.60, -0.085), round=0.010, stuff=DARK)
    box((2.1, 0.05, 0.17), at=(0, 1.227, -0.085), round=0.010, stuff=DARK)
