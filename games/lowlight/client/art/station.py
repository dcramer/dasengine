"""What the wardens build: core, pump, turret, supply locker and power box. Bones are in the .model files of the same names."""

from das_art import *
from mathutils import Euler

BASE = paint((0.25, 0.27, 0.28), rough=0.5, wear=0.5, dirt=0.6)
DARK = paint((0.040, 0.044, 0.050), rough=0.45, wear=0.5, dirt=0.5)
BAND = paint((0.68, 0.24, 0.025), wear=0.6, dirt=0.6)
STEEL = bare((0.45, 0.45, 0.47), rough=0.28, brushed="Y")
WORN = bare((0.20, 0.20, 0.21), rough=0.36)
BRASS = bare((0.55, 0.34, 0.14), rough=0.28, dirt=0.4)
RUBBER = plastic((0.022, 0.022, 0.024), rough=0.7)
BLUE = light((0.25, 0.72, 1.0), 1.0)
SCREEN = glass()
SIDES = (-1, 1)


def around(count, radius, first=0.0):
    """Places on a circle around Y, with the angle of each."""
    for i in range(count):
        angle = first + 360 * i / count
        yield (radius * math.sin(math.radians(angle)), radius * math.cos(math.radians(angle)), angle)


def strip(at, long, along="X", facing=(0, 0, -1)):
    """A lamp in a frame of steel."""
    turn = (0, 0, 0) if along == "X" else (0, 90, 0)
    box((long + 0.05, 0.085, 0.05), at=at, turn=turn, round=0.012, stuff=WORN)
    front = Vector(at) + Vector(facing) * 0.012
    box((long, 0.042, 0.05), at=front, turn=turn, round=0.010, stuff=BLUE)


OLIVE = cloth((0.075, 0.080, 0.050), dirt=0.6, thread=0.003, folds=0.6)
TAN = cloth((0.19, 0.145, 0.085), dirt=0.6, thread=0.003, folds=0.6)
WEB = cloth((0.028, 0.028, 0.026), dirt=0.5, thread=0.004)
CERAMIC = plastic((0.30, 0.085, 0.040), rough=0.16, dirt=0.4)
COPPER = bare((0.60, 0.27, 0.13), rough=0.30, dirt=0.5)
OLIVE_PAINT = paint((0.105, 0.115, 0.060), rough=0.5, wear=0.6, dirt=0.6)
PANEL = paint((0.115, 0.135, 0.140), rough=0.5, wear=0.6, dirt=0.7)


def frame(wide, low, high, deep, thick=0.022, middle=0.0):
    """A cage of bent tube around a box, with clamps where it is held."""
    for side in SIDES:
        x = side * wide
        pipe([(x, low, middle - deep), (x, high, middle - deep), (x, high, middle + deep), (x, low, middle + deep)], thick, bend=0.11, stuff=DARK)
        for z in SIDES:
            for part in (0.12, 0.80):
                y = low + (high - low) * part
                tube(thick * 1.45, 0.05, at=(x, y, middle + z * deep), sides=24, round=0.004, stuff=WORN)
                box((0.05, 0.034, thick * 2.2), at=(x - side * 0.035, y, middle + z * deep), round=0.005, stuff=WORN)
            tube(thick * 1.9, 0.022, at=(x, low, middle + z * deep), sides=24, round=0.005, stuff=RUBBER)


def bag(at, long, thick, stuff, turn=0, seed=0):
    """A packed bag that lies on its side, tied with two straps."""
    half = long / 2
    body = lathe([(0, -half), (thick * 0.72, -half * 0.97), (thick * 0.96, -half * 0.82), (thick, -half * 0.3), (thick * 0.97, half * 0.3), (thick * 0.94, half * 0.82), (thick * 0.70, half * 0.97), (0, half)],
                 sides=64, round=0, stuff=stuff)
    body["smooth"] = 1
    place = Matrix.Translation(at) @ Matrix.Rotation(math.radians(turn), 4, "Y") @ Matrix.Diagonal((1, 0.80, 1, 1)) @ Matrix.Rotation(math.radians(90), 4, "Z")
    body.matrix_world = place
    rough_up(body, 0.016, thick * 0.9, seed=seed, levels=1)
    for part in (-0.45, 0.45):
        strap = band(thick * 1.03, 0.042, 0.007, stuff=WEB)
        strap.matrix_world = place @ Matrix.Translation((0, part * half, 0))
        clasp = box((0.016, 0.050, 0.060), round=0.004, stuff=WORN)
        clasp.matrix_world = place @ Matrix.Translation((0, part * half, 0)) @ Matrix.Rotation(math.radians(-35), 4, "Y") @ Matrix.Translation((thick * 1.05, 0, 0))
    return body


def insulator(at, high, wide=0.052):
    """Glazed rings on a rod, with a clamp of copper on top."""
    line = [(wide * 0.55, 0)]
    rings = 5
    for i in range(rings):
        y, own = high * (i + 0.15) / rings, wide * (1 - 0.06 * i)
        line += [(wide * 0.5, y), (own, y + high * 0.05), (own * 0.96, y + high * 0.085), (wide * 0.48, y + high * 0.14)]
    line += [(wide * 0.45, high), (0, high)]
    lathe(line, at=at, sides=36, round=0.002, stuff=CERAMIC)
    tube(wide * 0.62, 0.030, at=(at[0], at[1] + high + 0.012, at[2]), sides=28, round=0.004, stuff=COPPER)


def wheel(at, facing_turn, radius=0.095, stuff=None):
    """A valve that is turned by hand."""
    stuff = stuff or paint((0.42, 0.030, 0.022), wear=0.7, dirt=0.5)
    turn = Matrix.Translation(at) @ Euler([math.radians(v) for v in facing_turn]).to_matrix().to_4x4()
    parts = [ring(radius, 0.011, sides=48, stuff=stuff), tube(0.020, 0.035, sides=24, round=0.004, stuff=stuff), tube(0.011, 0.13, at=(0, -0.06, 0), sides=20, round=0.002, stuff=STEEL)]
    for i in range(4):
        a = math.radians(45 + 90 * i)
        parts.append(limb((0, 0, 0), (math.sin(a) * radius, 0, math.cos(a) * radius), 0.0085, sides=12, stuff=stuff))
    bpy.context.view_layer.update()
    for part in parts:
        part.matrix_world = turn @ part.matrix_world


wear_size(2.2)
with asset("core", triangles=26000):
    # The plinth, with corners cut off and a step to walk on.
    low, cut_off = 1.60, 0.34
    corners = [(-low + cut_off, -low), (low - cut_off, -low), (low, -low + cut_off), (low, low - cut_off),
               (low - cut_off, low), (-low + cut_off, low), (-low, low - cut_off), (-low, -low + cut_off)]
    floor = plate(corners, 0.40, at=(0, 0.22, 0), along="Y", round=0.045, steps=3, stuff=BASE)
    plate([(x * 1.012, z * 1.012) for x, z in corners], 0.075, at=(0, 0.045, 0), along="Y", round=0.012, stuff=RUBBER)
    for turn in range(4):
        way = turned((0, 0, -1), (0, turn * 90, 0))
        side = turned((1, 0, 0), (0, turn * 90, 0))
        cut(floor, box((1.7, 0.17, 0.12), at=way * low + Vector((0, 0.24, 0)), turn=(0, turn * 90, 0), round=0.02))
        for i in range(9):
            box((0.10, 0.13, 0.04), at=way * (low - 0.035) + side * (i - 4) * 0.18 + Vector((0, 0.24, 0)), turn=(0, turn * 90, 0), round=0.012, stuff=WORN)
        bolts([way * (low - 0.13) + side * x + Vector((0, 0.42, 0)) for x in (-1.0, -0.5, 0.5, 1.0)], (0, 1, 0), on=floor, size=0.030)
    groove([(-1.32, 0.42, -1.32), (1.32, 0.42, -1.32), (1.32, 0.42, 1.32), (-1.32, 0.42, 1.32), (-1.32, 0.42, -1.32)], (0, 1, 0), on=floor, wide=0.02, deep=0.012)
    words("CORE 01", at=(-0.98, 0.42, -1.40), facing=(0, 1, 0), on=floor, high=0.11)

    with skin("middle"):
        # The vessel: glass with light in it, held by steel rings.
        lathe([(0.98, 0.40), (1.02, 0.46), (0.98, 0.54), (0.80, 0.60), (0.70, 0.66), (0.56, 0.68), (0.56, 0.74), (0, 0.74)], sides=64, round=0.012, stuff=DARK)
        tube(0.40, 1.42, at=(0, 1.38, 0), sides=48, round=0.02, stuff=BLUE)
        for y in (0.88, 1.20, 1.52, 1.84):
            ring(0.455, 0.060, at=(0, y, 0), flat=0.75, sides=64, stuff=STEEL)
            for x, z, angle in around(8, 0.500, 22.5):
                box((0.10, 0.10, 0.075), at=(x, y, z), turn=(0, angle, 0), round=0.012, stuff=WORN)
        for x, z, angle in around(8, 0.500, 22.5):
            tube(0.020, 1.40, at=(x, 1.38, z), round=0.002, sides=16, stuff=BRASS)
        lathe([(0, 1.98), (0.54, 1.98), (0.60, 2.02), (0.66, 2.10), (0.66, 2.16), (0, 2.16)], sides=64, round=0.012, stuff=DARK)
        for x, z, angle in around(16, 0.86, 11.25):
            box((0.045, 0.10, 0.16), at=(x, 0.575, z), turn=(0, angle, 0), round=0.010, stuff=WORN)

    with skin("frame"):
        for x in SIDES:
            for z in SIDES:
                a, b = Vector((x * 1.18, 0.38, z * 1.18)), Vector((x * 0.86, 2.20, z * 0.86))
                way = (b - a).normalized()
                turn = (math.degrees(math.asin(way.z)), 0, -math.degrees(math.asin(way.x)))
                leg = box((0.24, 1.86, 0.24), at=a.lerp(b, 0.5), turn=turn, round=0.030, stuff=DARK, taper=(0.78, 0.78))
                for side in ((x, 0, 0), (0, 0, z)):
                    bolts([a.lerp(b, part) + Vector(side) * (0.118 - part * 0.028) for part in (0.14, 0.24, 0.76, 0.86)], side, on=leg, size=0.026)
                box((0.31, 0.10, 0.31), at=a.lerp(b, 0.30), turn=turn, round=0.016, stuff=WORN)
                box((0.29, 0.10, 0.29), at=a.lerp(b, 0.72), turn=turn, round=0.016, stuff=WORN)
                foot = box((0.46, 0.20, 0.46), at=(x * 1.24, 0.46, z * 1.24), round=0.035, steps=3, stuff=BAND, taper=(0.84, 0.84))
                bolts([(x * (1.24 + i * 0.145), 0.56, z * (1.24 + k * 0.145)) for i in SIDES for k in SIDES], (0, 1, 0), on=foot, size=0.028)
                # A strut from the leg to the vessel, and a cable along it.
                limb(a.lerp(b, 0.30), Vector((x * 0.40, 0.88, z * 0.40)), 0.036, sides=16, stuff=STEEL)
                hose([a.lerp(b, 0.72) + Vector((-x * 0.10, 0, 0)), Vector((x * 0.72, 1.48, z * 0.62)), Vector((x * 0.42, 1.52, z * 0.36))], 0.024, stuff=RUBBER)

    with skin("top"):
        roof = box((2.10, 0.42, 2.10), at=(0, 2.35, 0), round=0.07, steps=3, stuff=BASE, taper=(0.90, 0.90))
        for turn in range(4):
            way, side = turned((0, 0, -1), (0, turn * 90, 0)), turned((1, 0, 0), (0, turn * 90, 0))
            strip(way * 1.03 + Vector((0, 2.27, 0)), 1.15, along="X" if turn % 2 == 0 else "Z", facing=way)
            bolts([way * 1.00 + side * x + Vector((0, 2.35, 0)) for x in (-0.86, 0.86)], way, on=roof, size=0.028)
        fan = lathe([(0.60, 2.54), (0.62, 2.60), (0.56, 2.63), (0.50, 2.60), (0.50, 2.54), (0.60, 2.54)], sides=56, round=0.008, stuff=DARK)
        tube(0.50, 0.02, at=(0, 2.555, 0), sides=48, round=0.002, stuff=RUBBER)
        for x, z, angle in around(9, 0.28):
            box((0.13, 0.012, 0.42), at=(x, 2.585, z), turn=(0, angle, 24), round=0.004, stuff=WORN)
        lathe([(0, 2.55), (0.11, 2.55), (0.10, 2.61), (0.06, 2.635), (0, 2.64)], sides=32, round=0.004, stuff=WORN)
        # Where people work: a desk with a slanted screen.
        desk = box((0.96, 0.66, 0.34), at=(0, 0.74, -1.18), turn=(-14, 0, 0), round=0.030, steps=3, stuff=DARK)
        cut(desk, box((0.76, 0.36, 0.10), at=(0, 0.88, -1.37), turn=(-14, 0, 0), round=0.012))
        box((0.74, 0.34, 0.03), at=(0, 0.875, -1.330), turn=(-14, 0, 0), round=0.006, stuff=SCREEN)
        for i, long in enumerate((0.52, 0.38, 0.46, 0.24)):
            box((long, 0.020, 0.012), at=(-0.32 + long / 2, 0.985 - i * 0.062, -1.372 + i * 0.0155), turn=(-14, 0, 0), round=0.002, stuff=BLUE)
        for i in range(8):
            box((0.055, 0.030, 0.035), at=(-0.31 + i * 0.088, 0.615, -1.290), turn=(-14, 0, 0), round=0.007, stuff=BAND if i in (1, 6) else WORN)
        # Two bottles of coolant at the back.
        for x in SIDES:
            tube(0.150, 0.80, at=(x * 0.70, 0.86, 0.95), sides=40, round=0.055, steps=4, stuff=STEEL)
            for y in (0.62, 1.10):
                band(0.150, 0.055, 0.012, at=(x * 0.70, y, 0.95), stuff=DARK)
            lathe([(0.055, 1.25), (0.055, 1.31), (0.030, 1.32), (0.030, 1.37), (0, 1.37)], at=(x * 0.70, 0, 0.95), sides=24, round=0.004, stuff=BRASS)
            hose([(x * 0.70, 1.34, 0.95), (x * 0.66, 1.52, 0.86), (x * 0.52, 1.62, 0.60), (x * 0.34, 1.62, 0.36)], 0.034, stuff=RUBBER)

wear_size(1.2)
with asset("supply", triangles=26000):
    box((1.36, 0.13, 0.86), at=(0, 0.065, 0), round=0.015, stuff=DARK)
    shell = box((1.40, 1.58, 0.88), at=(0, 0.90, 0), round=0.045, steps=3, stuff=BASE)
    cut(shell, box((1.10, 0.96, 0.42), at=(0, 0.98, -0.44), round=0.025))
    box((1.18, 1.04, 0.02), at=(0, 0.98, -0.225), round=0.004, stuff=DARK)
    for side in SIDES:
        # Two pressed fields with a post between them, which carries the handle.
        for z in (-0.225, 0.225):
            field = recess(shell, (side, 0, 0), (side * 0.70, 1.00, z), 0.30, 0.98, stuff=DARK)
            bolts([(side * 0.681, 1.00 + y * 0.42, z + k * 0.095) for y in SIDES for k in SIDES], (side, 0, 0), on=field, size=0.010, kind="socket")
        louvres((side * 0.690, 0.72, 0.225), (side, 0, 0), 0.20, 6, stuff=WORN)
        groove([(side * 0.70, 0.36, -0.36), (side * 0.70, 0.36, 0.38)], (side, 0, 0), on=shell, wide=0.012, deep=0.008)
        for z in (-0.44, 0.44):
            for y in (0.11, 1.69):
                corner((side * 0.70, y, z), 0.13, stuff=WORN)
        box((0.045, 0.86, 0.10), at=(side * 0.712, 0.98, 0), round=0.012, stuff=DARK)
        hose([(side * 0.72, 1.20, -0.02), (side * 0.785, 1.17, -0.02), (side * 0.785, 0.80, -0.02), (side * 0.72, 0.77, -0.02)], 0.013, stuff=STEEL)
        bolts([(side * 0.61, y, -0.44) for y in (0.45, 0.80, 1.16, 1.50)], (0, 0, -1), on=shell, size=0.016)
    # Behind: a hatch on hinges, air for the cooler, and what it is fed by.
    hatch = recess(shell, (0, 0, 1), (-0.17, 1.02, 0.44), 0.80, 1.06, stuff=BASE)
    groove([(-0.52, 0.56, 0.418), (0.18, 0.56, 0.418), (0.18, 1.48, 0.418), (-0.52, 1.48, 0.418), (-0.52, 0.56, 0.418)], (0, 0, 1), on=hatch, wide=0.010, deep=0.006)
    bolts([(-0.17 + x * 0.33, 1.02 + y * 0.44, 0.421) for x in SIDES for y in (-1, 0, 1)], (0, 0, 1), on=hatch, size=0.012)
    for y in (0.70, 1.34):
        tube(0.017, 0.15, at=(-0.545, y, 0.440), sides=20, round=0.004, stuff=STEEL)
    louvres((-0.17, 1.28, 0.426), (0, 0, 1), 0.46, 6, stuff=WORN)
    box((0.16, 0.050, 0.030), at=(0.10, 0.98, 0.432), round=0.010, stuff=DARK)
    hose([(0.05, 0.98, 0.440), (0.05, 0.98, 0.478), (0.15, 0.98, 0.478), (0.15, 0.98, 0.440)], 0.009, stuff=STEEL)
    words("TO COOL, KEEP FREE", at=(-0.17, 0.665, 0.421), facing=(0, 0, 1), on=hatch, high=0.034)
    box((0.22, 0.30, 0.055), at=(0.50, 0.52, 0.455), round=0.014, stuff=DARK)
    for i, stuff in enumerate((RUBBER, RUBBER, BAND)):
        x = 0.445 + i * 0.055
        tube(0.021, 0.05, at=(x, 0.685, 0.462), sides=20, round=0.004, stuff=STEEL)
        hose([(x, 0.69, 0.462), (x, 0.95, 0.470), (x + 0.012, 1.25, 0.466), (x, 1.52, 0.458), (x, 1.60, 0.40)], 0.014, stuff=stuff)
    for y in (0.98, 1.38):
        box((0.21, 0.035, 0.022), at=(0.50, y, 0.484), round=0.006, stuff=WORN)
    # On top: a tray for whatever is put down there, and two eyes to lift it by.
    cut(shell, box((1.16, 0.05, 0.62), at=(0, 1.69, 0.02), round=0.02), round=0.008)
    for i in range(7):
        box((0.030, 0.014, 0.58), at=(-0.45 + i * 0.15, 1.672, 0.02), round=0.005, stuff=RUBBER)
    for side in SIDES:
        ring(0.045, 0.012, at=(side * 0.635, 1.725, 0.02), turn=(0, 0, 90), sides=32, stuff=STEEL)
    frame(0.755, 0.05, 1.80, 0.43, thick=0.020)
    # Fields of darker paint, so that it is not one grey box.
    for side in SIDES:
        box((0.115, 0.92, 0.014), at=(side * 0.625, 0.98, -0.438), round=0.006, stuff=PANEL)
    kick = box((1.24, 0.24, 0.018), at=(0, 0.33, -0.440), round=0.008, stuff=PANEL)
    bolts([(x, 0.33, -0.449) for x in (-0.57, 0.57)], (0, 0, -1), on=kick, size=0.014)
    # What did not fit inside is strapped on top.
    bag((-0.20, 1.80, 0.05), 0.86, 0.150, OLIVE, turn=4, seed=2)
    bag((0.02, 1.80, -0.24), 0.62, 0.105, TAN, turn=-7, seed=5)
    tube(0.075, 0.42, at=(0.50, 1.765, 0.10), along="Z", sides=36, round=0.012, stuff=TAN)
    for z in (-0.02, 0.22):
        band(0.076, 0.030, 0.006, at=(0.50, 1.765, z), turn=(90, 0, 0), stuff=WEB)
    # Two cans on the side, in a rack.
    for z in (-0.20, 0.20):
        can = box((0.105, 0.36, 0.25), at=(-0.775, 0.37, z), round=0.022, steps=3, stuff=OLIVE_PAINT)
        groove([(-0.8275, 0.25, z - 0.08), (-0.8275, 0.49, z + 0.08)], (-1, 0, 0), on=can, wide=0.014, deep=0.006)
        groove([(-0.8275, 0.49, z - 0.08), (-0.8275, 0.25, z + 0.08)], (-1, 0, 0), on=can, wide=0.014, deep=0.006)
        tube(0.022, 0.04, at=(-0.775, 0.57, z - 0.075), sides=24, round=0.005, stuff=WORN)
        hose([(-0.775, 0.55, z - 0.02), (-0.775, 0.592, z), (-0.775, 0.592, z + 0.07), (-0.775, 0.55, z + 0.095)], 0.011, stuff=OLIVE_PAINT)
    for y in (0.21, 0.45):
        box((0.014, 0.040, 0.80), at=(-0.835, y, 0), round=0.005, stuff=WORN)
    strip((0, 1.565, -0.445), 0.90)
    words("SUPPLY", at=(-0.02, 0.33, -0.449), facing=(0, 0, -1), on=kick, high=0.12)
    with skin("inside"):
        for y in (0.525, 0.98):
            shelf = box((1.09, 0.028, 0.30), at=(0, y, -0.33), round=0.006, stuff=STEEL)
            box((1.09, 0.055, 0.016), at=(0, y + 0.012, -0.475), round=0.005, stuff=WORN)
        # Boxes of rounds.
        for x, y, turn in ((-0.35, 0.655, 3), (-0.35, 0.845, -4), (0.36, 0.655, -2)):
            case = box((0.31, 0.175, 0.20), at=(x, y, -0.345), turn=(0, turn, 0), round=0.014, stuff=BAND if turn > 0 else BASE)
            box((0.32, 0.030, 0.21), at=(x, y + 0.060, -0.345), turn=(0, turn, 0), round=0.007, stuff=DARK)
            box((0.05, 0.06, 0.018), at=(x, y + 0.035, -0.452), turn=(0, turn, 0), round=0.005, stuff=STEEL)
            words("7.62", at=(x - 0.09, y - 0.035, -0.446), facing=(0, 0, -1), on=case, high=0.04)
        for i in range(4):
            tube(0.028, 0.20, at=(-0.06 + i * 0.062, 0.642, -0.36 + (i % 2) * 0.03), sides=24, round=0.008, steps=3, stuff=BRASS)
        # Bottles of air above, and a kit for wounds.
        for x in (-0.44, -0.29, -0.14):
            tube(0.058, 0.27, at=(x, 1.135, -0.35), sides=32, round=0.024, steps=4, stuff=STEEL)
            band(0.058, 0.030, 0.005, at=(x, 1.09, -0.35), stuff=BAND)
            tube(0.020, 0.045, at=(x, 1.290, -0.35), sides=20, round=0.004, stuff=BRASS)
        kit = box((0.34, 0.25, 0.17), at=(0.20, 1.125, -0.35), round=0.022, steps=3, stuff=paint((0.62, 0.62, 0.58), wear=0.4, dirt=0.4))
        for size in ((0.11, 0.034, 0.008), (0.034, 0.11, 0.008)):
            box(size, at=(0.20, 1.125, -0.436), round=0.002, stuff=light((0.20, 1.0, 0.45), 0.7))
        hose([(0.11, 1.25, -0.35), (0.14, 1.292, -0.35), (0.26, 1.292, -0.35), (0.29, 1.25, -0.35)], 0.009, stuff=RUBBER)
        hose([(0.46, 1.41, -0.27), (0.45, 1.25, -0.33), (0.49, 1.10, -0.34), (0.44, 1.02, -0.30)], 0.014, stuff=RUBBER)

wear_size(0.9)
WARM = light((1.0, 0.66, 0.22), 1.0)
with asset("power", triangles=22000):
    box((1.16, 0.12, 0.48), at=(0, 0.06, 0), round=0.014, stuff=DARK)
    shell = box((1.20, 1.66, 0.44), at=(0, 0.92, 0.02), round=0.032, steps=3, stuff=BASE)
    cut(shell, box((0.56, 0.92, 0.27), at=(-0.22, 1.10, -0.20), round=0.018))
    groove([(0.12, 0.24, -0.20), (0.12, 1.62, -0.20), (0.55, 1.62, -0.20), (0.55, 0.24, -0.20), (0.12, 0.24, -0.20)], (0, 0, -1), on=shell, wide=0.010, deep=0.007)
    bolts([(x, y, -0.20) for x in (-0.55, 0.075) for y in (0.55, 1.65)], (0, 0, -1), on=shell, size=0.016)
    for y in (0.45, 1.35):
        box((0.030, 0.11, 0.030), at=(0.565, y, -0.205), round=0.006, stuff=STEEL)
    for side in SIDES:
        # Heat goes out through fins at the sides.
        recess(shell, (side, 0, 0), (side * 0.60, 1.06, 0.03), 0.31, 0.98, stuff=DARK)
        for i in range(17):
            box((0.052, 0.012, 0.27), at=(side * 0.592, 0.65 + i * 0.051, 0.03), round=0.003, stuff=WORN)
        for z in (-0.20, 0.24):
            for y in (0.09, 1.75):
                corner((side * 0.60, y, z), 0.095, stuff=WORN)
        bolts([(side * 0.60, 0.42, z) for z in (-0.10, 0.16)], (side, 0, 0), on=shell, size=0.014)
    frame(0.665, 0.05, 1.83, 0.26, thick=0.018, middle=0.02)
    field = box((0.58, 0.25, 0.016), at=(-0.225, 0.42, -0.202), round=0.007, stuff=PANEL)
    door = box((0.42, 1.36, 0.016), at=(0.335, 0.93, -0.202), round=0.010, stuff=PANEL)
    bolts([(0.335 + x * 0.185, 0.93 + y * 0.63, -0.210) for x in SIDES for y in SIDES], (0, 0, -1), on=door, size=0.012)
    # On top, bars of copper on glazed insulators carry the current from one side to the other.
    bed = box((0.98, 0.050, 0.34), at=(0, 1.772, 0.02), round=0.012, stuff=DARK)
    bolts([(x * 0.45, 1.797, 0.02 + z * 0.13) for x in SIDES for z in SIDES], (0, 1, 0), on=bed, size=0.014)
    for k, z in enumerate((-0.075, 0.11)):
        for x in (-0.30, -0.02, 0.26):
            insulator((x, 1.795, z), 0.17 + 0.05 * k)
        y = 1.795 + 0.17 + 0.05 * k + 0.033
        bar = box((0.72, 0.012, 0.045), at=(-0.02, y, z), round=0.003, stuff=COPPER)
        bolts([(x, y + 0.006, z) for x in (-0.30, -0.02, 0.26)], (0, 1, 0), on=bar, size=0.012)
        hose([(0.32, y, z), (0.42, y + 0.01, z), (0.50, y - 0.07, z), (0.505, 1.86, z * 0.6), (0.505, 1.78, z * 0.5)], 0.017, stuff=RUBBER)
    # Coolant comes up one side in a bent pipe.
    pipe([(-0.59, 0.28, 0.10), (-0.693, 0.28, 0.10), (-0.693, 1.62, 0.10), (-0.59, 1.62, 0.10)], 0.026, bend=0.06, sides=20, stuff=COPPER)
    for y in (0.42, 0.95, 1.38):
        tube(0.037, 0.040, at=(-0.693, y, 0.10), sides=24, round=0.005, stuff=DARK)
    wheel((-0.755, 0.70, 0.10), (0, 0, 90), radius=0.070)
    # Behind: two doors with a bar across, and pipes for the cables that come from below.
    for side in SIDES:
        door = recess(shell, (0, 0, 1), (side * 0.245, 1.12, 0.24), 0.44, 0.98, stuff=BASE)
        bolts([(side * 0.245 + x * 0.165, 1.12 + y * 0.42, 0.221) for x in SIDES for y in SIDES], (0, 0, 1), on=door, size=0.012)
        groove([(side * 0.245 - 0.12, 0.86, 0.218), (side * 0.245 + 0.12, 0.86, 0.218)], (0, 0, 1), on=door, wide=0.012, deep=0.006)
        louvres((side * 0.245, 1.42, 0.226), (0, 0, 1), 0.28, 4, stuff=WORN)
        for y in (0.76, 1.48):
            tube(0.014, 0.11, at=(side * 0.455, y, 0.240), sides=20, round=0.003, stuff=STEEL)
    box((0.62, 0.050, 0.024), at=(0, 1.12, 0.246), round=0.008, stuff=BAND)
    for x in (-0.25, 0.25):
        box((0.045, 0.10, 0.034), at=(x, 1.12, 0.244), round=0.008, stuff=DARK)
    back = box((0.98, 0.26, 0.030), at=(0, 0.36, 0.245), round=0.008, stuff=DARK)
    bolts([(x, 0.36 + y * 0.095, 0.260) for x in (-0.44, 0.44) for y in SIDES], (0, 0, 1), on=back, size=0.014)
    for i in range(5):
        x = -0.30 + i * 0.15
        tube(0.044, 0.045, at=(x, 0.40, 0.268), along="Z", sides=28, round=0.006, stuff=STEEL)
        hose([(x, 0.40, 0.27), (x, 0.395, 0.315), (x, 0.33, 0.335), (x, 0.18, 0.325), (x, 0.03, 0.315)], 0.024, stuff=RUBBER if i % 2 else DARK)
    words("DANGER", at=(-0.22, 0.475, -0.210), facing=(0, 0, -1), on=field, high=0.085)
    words("440 V", at=(-0.22, 0.36, -0.210), facing=(0, 0, -1), on=field, high=0.06)
    with skin("inside"):
        # The coil, behind bars.
        tube(0.066, 0.78, at=(-0.22, 1.10, -0.10), sides=32, round=0.012, stuff=WARM)
        for i in range(9):
            ring(0.092, 0.015, at=(-0.22, 0.79 + i * 0.0775, -0.10), sides=40, stuff=BRASS)
        for y in (0.675, 1.525):
            tube(0.115, 0.05, at=(-0.22, y, -0.10), sides=32, round=0.008, stuff=DARK)
        for i in range(6):
            tube(0.008, 0.90, at=(-0.445 + i * 0.09, 1.10, -0.212), round=0.001, sides=12, stuff=WORN)
        for y in (0.80, 1.10, 1.40):
            box((0.55, 0.020, 0.010), at=(-0.22, y, -0.220), round=0.003, stuff=WORN)
        sign = box((0.30, 0.22, 0.016), at=(0.335, 1.42, -0.208), round=0.005, stuff=BAND)
        words("POWER", at=(0.335, 1.42, -0.216), facing=(0, 0, -1), on=sign, high=0.055, color=(0.03, 0.03, 0.03))
        panel = box((0.32, 0.34, 0.030), at=(0.335, 1.02, -0.210), round=0.008, stuff=DARK)
        bolts([(0.335 + x * 0.135, 1.02 + y * 0.145, -0.225) for x in SIDES for y in SIDES], (0, 0, -1), on=panel, size=0.008, kind="socket")
        box((0.07, 0.17, 0.022), at=(0.335, 1.02, -0.228), round=0.008, stuff=WORN)
        limb((0.335, 0.985, -0.225), (0.335, 1.075, -0.300), 0.013, 0.013, sides=16, stuff=STEEL)
        ball((0.052, 0.052, 0.052), at=(0.335, 1.085, -0.308), stuff=BAND)
        for i in range(3):
            tube(0.016, 0.018, at=(0.255 + i * 0.080, 0.765, -0.208), along="Z", round=0.003, sides=20, stuff=WORN)
            ball((0.022, 0.022, 0.016), at=(0.255 + i * 0.080, 0.765, -0.219), sides=16, stuff=WARM)
        box((0.29, 0.034, 0.025), at=(0.335, 0.66, -0.205), round=0.006, stuff=WARM)
        hose([(-0.50, 1.76, 0.10), (-0.50, 1.84, 0.16), (-0.50, 1.80, 0.25), (-0.50, 1.60, 0.262), (-0.50, 0.10, 0.262)], 0.020, stuff=RUBBER)

wear_size(1.6)
skeleton("../models/pump.model")
with asset("pump", triangles=27000):
    with bone("root"):
        ground = box((1.80, 0.30, 1.80), at=(0, 0.16, 0), round=0.045, steps=3, stuff=BASE, taper=(0.93, 0.93))
        cut(ground, tube(0.42, 0.5, at=(0, 0.30, 0), round=0, sides=48))
        ring(0.44, 0.040, at=(0, 0.31, 0), sides=56, flat=0.7, stuff=WORN)
        bolts([(x, 0.325, z) for x, z, _ in around(12, 0.44)], (0, 1, 0), on=ground, size=0.022)
        bolts([(x * 0.74, 0.31, z * 0.10) for x in SIDES for z in SIDES], (0, 1, 0), on=ground, size=0.026)
        words("WELL HEAD", at=(0, 0.17, -0.878), facing=(0, 0, -1), on=ground, high=0.10)
        tube(0.36, 0.10, at=(0, 0.10, 0), sides=40, round=0.01, stuff=RUBBER)
        lathe([(0.30, 0.12), (0.30, 0.24), (0.21, 0.30), (0.15, 0.36), (0.15, 0.62), (0.21, 0.64), (0.21, 0.72), (0.15, 0.74), (0.15, 1.10),
               (0.20, 1.12), (0.20, 1.20), (0.11, 1.22), (0, 1.22)], sides=48, round=0.006, stuff=STEEL)
        # Treads of steel to stand on, and dark plates along the edge.
        for x in SIDES:
            tread = box((0.34, 0.022, 0.80), at=(x * 0.66, 0.318, 0), round=0.006, stuff=PANEL)
            for i in range(9):
                box((0.30, 0.012, 0.020), at=(x * 0.66, 0.332, -0.36 + i * 0.09), round=0.004, stuff=WORN)
        # A box with a screen, where somebody reads how much comes up, and what leads to it.
        limb((0.30, 0.30, -0.66), (0.30, 0.98, -0.66), 0.030, sides=20, stuff=WORN)
        lathe([(0.075, 0), (0.075, 0.018), (0.034, 0.030), (0, 0.030)], at=(0.30, 0.31, -0.66), sides=32, round=0.004, stuff=WORN)
        desk = box((0.34, 0.26, 0.13), at=(0.30, 1.08, -0.67), turn=(18, 0, 0), round=0.018, steps=3, stuff=PANEL)
        turned_at = Matrix.Translation((0.30, 1.08, -0.67)) @ Matrix.Rotation(math.radians(18), 4, "X")
        for size, at, stuff in (((0.20, 0.13, 0.014), (-0.045, 0.030, -0.066), BLUE), ((0.23, 0.16, 0.010), (-0.045, 0.030, -0.064), DARK), ((0.040, 0.040, 0.026), (0.115, 0.065, -0.070), BAND),
                                ((0.030, 0.050, 0.022), (0.115, -0.005, -0.070), WORN), ((0.24, 0.018, 0.018), (-0.02, -0.085, -0.066), WORN)):
            box(size, at=turned_at @ Vector(at), turn=(18, 0, 0), round=0.004, stuff=stuff)
        hose([(0.30, 0.97, -0.61), (0.31, 0.72, -0.52), (0.27, 0.45, -0.46), (0.21, 0.345, -0.38), (0.10, 0.34, -0.28)], 0.016, stuff=RUBBER)
        # Hoses over the ground from the well to a block of valves.
        block = box((0.46, 0.20, 0.17), at=(-0.32, 0.42, -0.64), round=0.016, steps=3, stuff=DARK)
        bolts([(-0.32 + x * 0.19, 0.42 + y * 0.065, -0.725) for x in SIDES for y in SIDES], (0, 0, -1), on=block, size=0.014)
        for i in range(3):
            x = -0.46 + i * 0.14
            tube(0.026, 0.07, at=(x, 0.545, -0.64), sides=24, round=0.005, stuff=BRASS)
            wheel((x, 0.655, -0.64), (0, 20 * i, 0), radius=0.056)
            hose([(x, 0.42, -0.56), (x + 0.01, 0.40, -0.48), (x * 0.75, 0.345, -0.40), (x * 0.45, 0.35, -0.32), (x * 0.33, 0.44, -0.20), (x * 0.25, 0.50, -0.13)], 0.024, sides=16, stuff=(RUBBER, COPPER, RUBBER)[i])
        with skin("frame"):
            # A ladder at the back.
            low, high = Vector((0, 0.32, 0.80)), Vector((0, 2.22, 0.45))
            for x in SIDES:
                limb(low + Vector((x * 0.17, 0, 0)), high + Vector((x * 0.17, 0, 0)), 0.018, sides=16, stuff=BAND)
            for i in range(8):
                at = low.lerp(high, (i + 0.7) / 8.4)
                limb(at - Vector((0.17, 0, 0)), at + Vector((0.17, 0, 0)), 0.013, sides=14, stuff=WORN)
            for x in SIDES:
                for z in SIDES:
                    a, b = Vector((x * 0.74, 0.28, z * 0.62)), Vector((x * 0.42, 2.24, z * 0.31))
                    way = (b - a).normalized()
                    turn = (math.degrees(math.asin(way.z)), 0, -math.degrees(math.asin(way.x)))
                    box((0.115, 1.98, 0.135), at=a.lerp(b, 0.5), turn=turn, round=0.016, stuff=DARK, taper=(0.75, 0.75))
                    for part in (0.33, 0.66):
                        box((0.145, 0.075, 0.160), at=a.lerp(b, part), turn=turn, round=0.010, stuff=WORN)
                    shoe = box((0.26, 0.09, 0.26), at=(x * 0.745, 0.345, z * 0.625), round=0.014, stuff=BAND)
                    bolts([(x * 0.745 + i * 0.09, 0.39, z * 0.625 + k * 0.09) for i in SIDES for k in SIDES], (0, 1, 0), on=shoe, size=0.020)
                # Braces that cross on both sides.
                limb((x * 0.690, 0.62, -0.565), (x * 0.525, 1.60, 0.415), 0.020, sides=14, stuff=STEEL)
                limb((x * 0.690, 0.62, 0.565), (x * 0.525, 1.60, -0.415), 0.020, sides=14, stuff=STEEL)
                # A pipe that leads the ore away.
                hose([(x * 0.16, 0.68, 0), (x * 0.40, 0.70, 0), (x * 0.62, 0.62, 0), (x * 0.66, 0.40, 0), (x * 0.66, 0.24, 0)], 0.060, sides=16, stuff=STEEL)
                for at, turn in (((x * 0.23, 0.685, 0), (0, 0, 90)), ((x * 0.655, 0.38, 0), (0, 0, 0))):
                    band(0.058, 0.045, 0.024, at=at, turn=turn, stuff=DARK)
        with skin("top"):
            roof = box((1.10, 0.26, 0.86), at=(0, 2.32, 0), round=0.045, steps=3, stuff=BASE, taper=(0.93, 0.91))
            cut(roof, tube(0.125, 0.6, at=(0, 2.32, 0), round=0, sides=40))
            band(0.125, 0.07, 0.035, at=(0, 2.44, 0), stuff=WORN)
            for z in SIDES:
                strip((0, 2.31, z * 0.425), 0.62, facing=(0, 0, z))
                bolts([(x * 0.46, 2.32, z * 0.41) for x in SIDES], (0, 0, z), on=roof, size=0.022)
            # Plates of darker paint, and a rail around the top.
            for x in SIDES:
                cheek = box((0.016, 0.17, 0.56), at=(x * 0.530, 2.32, 0), turn=(0, 0, x * -8), round=0.007, stuff=PANEL)
                pipe([(x * 0.46, 2.42, -0.33), (x * 0.47, 2.66, -0.33), (x * 0.47, 2.66, 0.33), (x * 0.46, 2.42, 0.33)], 0.017, stuff=BAND)
            # The motor that lifts it.
            tube(0.115, 0.34, at=(0.33, 2.52, 0), along="Z", round=0.02, stuff=DARK)
            for i in range(7):
                ring(0.115, 0.012, at=(0.33, 2.52, -0.12 + i * 0.04), turn=(90, 0, 0), stuff=WORN)
            box((0.20, 0.10, 0.26), at=(0.33, 2.46, 0), round=0.012, stuff=DARK)
            box((0.22, 0.14, 0.20), at=(-0.36, 2.50, 0.08), round=0.018, stuff=BAND)
    with bone("head"), skin("top"):
        tube(0.090, 1.40, at=(0, 2.02, 0), round=0.004, sides=40, stuff=STEEL)
        lathe([(0, 1.34), (0.20, 1.34), (0.26, 1.39), (0.26, 1.57), (0.20, 1.62), (0, 1.62)], sides=48, round=0.010, stuff=BAND)
        for y in (1.41, 1.55):
            ring(0.262, 0.014, at=(0, y, 0), sides=56, stuff=WORN)
        lathe([(0, 2.62), (0.15, 2.62), (0.19, 2.66), (0.19, 2.75), (0.14, 2.80), (0, 2.80)], sides=40, round=0.008, stuff=DARK)

wear_size(0.8)
skeleton("../models/turret.model")
with asset("turret", triangles=14000):
    with bone("root"):
        lathe([(0.050, 0.30), (0.070, 0.31), (0.090, 0.36), (0.090, 0.46), (0.075, 0.50), (0.075, 0.84), (0.115, 0.87), (0.165, 0.90), (0.165, 0.955), (0.120, 0.985), (0, 0.985)],
              sides=40, round=0.004, stuff=DARK)
        ring(0.140, 0.016, at=(0, 0.985, 0), sides=48, stuff=STEEL)
        bolts([(x, 0.93, z) for x, z, _ in around(8, 0.165)], (0, -1, 0), on=box((0.02, 0.02, 0.02), at=(0, 0.6, 0), stuff=DARK), size=0.010)
        for x, z, angle in ((0, -0.38, 180), (0.33, 0.20, 58.8), (-0.33, 0.20, -58.8)):
            foot, out = Vector((x, 0.06, z)), Vector((x, 0, z)).normalized()
            hip, knee = out * 0.085 + Vector((0, 0.44, 0)), out * 0.27 + Vector((0, 0.30, 0))
            limb(hip, knee, 0.034, 0.030, sides=20, stuff=BASE)
            limb(knee, foot, 0.028, 0.022, sides=20, stuff=STEEL)
            tube(0.040, 0.085, at=knee, turn=(0, angle, 90), round=0.006, sides=28, stuff=WORN)
            limb(out * 0.080 + Vector((0, 0.70, 0)), knee + Vector((0, 0.030, 0)), 0.013, sides=12, stuff=STEEL)
            lathe([(0.098, 0.0), (0.100, 0.018), (0.082, 0.034), (0.045, 0.048), (0.036, 0.075), (0, 0.080)], at=(x, 0, z), sides=32, round=0.004, stuff=BAND)
        hose([(0.05, 0.86, 0.06), (0.10, 0.70, 0.11), (0.06, 0.50, 0.10), (0.02, 0.40, 0.07)], 0.011, stuff=RUBBER)
    with bone("head"):
        with skin("head"):
            tube(0.115, 0.06, at=(0, 1.015, 0), sides=40, round=0.006, stuff=WORN)
            hull = plate([(-0.22, 1.10), (-0.17, 1.045), (0.20, 1.045), (0.255, 1.12), (0.255, 1.27), (0.19, 1.345), (-0.10, 1.345), (-0.215, 1.28)],
                         0.30, along="X", round=0.022, steps=3, stuff=BASE)
            cut(hull, box((0.200, 0.125, 0.10), at=(0, 1.225, -0.225), round=0.016))
            for side in SIDES:
                cut(hull, box((0.03, 0.10, 0.20), at=(side * 0.150, 1.20, 0.095), round=0.010))
                for i in range(5):
                    box((0.020, 0.075, 0.010), at=(side * 0.143, 1.20, 0.025 + i * 0.035), turn=(0, side * 28, 0), round=0.002, stuff=WORN)
                bolts([(side * 0.150, y, z) for y in (1.09, 1.30) for z in (-0.14, 0.20)], (side, 0, 0), on=hull, size=0.010, kind="socket")
            # The eye: a deep lens with a glowing ring.
            lathe([(0.052, 0), (0.060, 0.004), (0.060, 0.050), (0.046, 0.050), (0.040, 0.012), (0, 0.012)], at=(0, 1.228, -0.180), turn=(-90, 0, 0), sides=40, round=0.002, stuff=DARK)
            ring(0.049, 0.0065, at=(0, 1.228, -0.230), turn=(90, 0, 0), sides=48, stuff=BLUE)
            ball((0.080, 0.080, 0.030), at=(0, 1.228, -0.196), stuff=BLUE)
            for x in SIDES:
                tube(0.013, 0.035, at=(x * 0.078, 1.256, -0.195), along="Z", round=0.002, sides=20, stuff=SCREEN)
            box((0.19, 0.045, 0.21), at=(0, 1.362, 0.07), round=0.012, stuff=DARK)
            for i in range(5):
                box((0.150, 0.014, 0.018), at=(0, 1.388, 0.0 + i * 0.034), round=0.003, stuff=WORN)
            tube(0.006, 0.17, at=(0.075, 1.455, 0.155), round=0.001, sides=12, stuff=RUBBER)
            lathe([(0.012, 1.37), (0.014, 1.38), (0.010, 1.40), (0, 1.40)], at=(0.075, 0, 0.155), sides=16, round=0.001, stuff=WORN)
            words("T-04", at=(0.151, 1.135, -0.08), facing=(1, 0, 0), on=hull, high=0.032)
            words("T-04", at=(-0.151, 1.135, -0.08), facing=(-1, 0, 0), on=hull, high=0.032)
        with skin("guns"):
            for side in SIDES:
                x = side * 0.232
                pod = plate([(-0.17, 1.09), (0.13, 1.09), (0.16, 1.13), (0.16, 1.24), (0.12, 1.285), (-0.13, 1.285), (-0.17, 1.25)], 0.115, at=(x, 0, 0), along="X", round=0.014, steps=3, stuff=DARK)
                tube(0.045, 0.10, at=(side * 0.165, 1.19, 0.0), along="X", round=0.005, stuff=WORN)
                bolts([(side * 0.2895, y, z) for y, z in ((1.12, -0.13), (1.255, -0.10), (1.12, 0.12), (1.25, 0.10))], (side, 0, 0), on=pod, size=0.009, kind="socket")
                box((0.008, 0.045, 0.16), at=(side * 0.291, 1.185, 0.0), round=0.003, stuff=BAND)
                tube(0.021, 0.40, at=(x, 1.18, -0.33), along="Z", hole=0.011, sides=32, round=0.002, stuff=STEEL)
                shroud = tube(0.034, 0.20, at=(x, 1.18, -0.26), along="Z", hole=0.024, sides=32, round=0.003, stuff=WORN)
                for i in range(4):
                    for turn in (0, 60, 120):
                        cut(shroud, box((0.10, 0.012, 0.024), at=(x, 1.18, -0.195 - i * 0.042), turn=(0, 0, turn + 30 * (i % 2)), round=0.004), round=0.001, steps=1)
                brake = tube(0.031, 0.075, at=(x, 1.18, -0.545), along="Z", hole=0.014, sides=32, round=0.003, stuff=DARK)
                for i in range(2):
                    cut(brake, box((0.10, 0.014, 0.014), at=(x, 1.18, -0.530 - i * 0.028), round=0.003), round=0.001, steps=1)
                # The belt that feeds it.
                hose([(side * 0.12, 1.06, 0.17), (side * 0.20, 1.01, 0.14), (side * 0.235, 1.05, 0.08), (side * 0.232, 1.10, 0.05)], 0.018, stuff=BRASS)
