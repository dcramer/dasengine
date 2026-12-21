"""What the wardens build: core, pump, turret, supply locker and power box. Bones are in the .model files of the same names."""

from das_gear import *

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
OLIVE_PAINT = paint((0.105, 0.115, 0.060), rough=0.5, wear=0.6, dirt=0.6)
PANEL = paint((0.115, 0.135, 0.140), rough=0.5, wear=0.6, dirt=0.7)


def dents(thing, seed, high=0.010, size=0.6):
    """Whatever is large and flat has been hit, bent back and painted over."""
    return rough_up(thing, high, size, seed=seed, levels=2, detail=2)


def skid(at, size, seed, stuff, facing=(0, 1, 0)):
    """A plate that was bolted on later, never quite straight."""
    x, y, z = at
    wide, deep = size
    lid = box((wide, 0.022, deep), at=(x, y + 0.008, z), turn=(0, (seed * 37 % 9) - 4, 0), round=0.007, steps=2, stuff=stuff)
    bolts([(x + i * (wide / 2 - 0.05), y + 0.018, z + k * (deep / 2 - 0.05)) for i in SIDES for k in SIDES], facing, on=lid, size=0.026)
    return lid


wear_size(1.3)
with asset("core", triangles=40000):
    # The plinth, with corners cut off and a step to walk on.
    low, cut_off = 1.60, 0.34
    corners = [(-low + cut_off, -low), (low - cut_off, -low), (low, -low + cut_off), (low, low - cut_off),
               (low - cut_off, low), (-low + cut_off, low), (-low, low - cut_off), (-low, -low + cut_off)]
    floor = plate(corners, 0.40, at=(0, 0.22, 0), along="Y", round=0.045, steps=3, stuff=BASE)
    dents(floor, 3, 0.012)
    with skin("clutter"):
        # Plates to step on, of another age than the rest, cables over them, and what people leave where they work.
        skid((-1.02, 0.42, 0.30), (0.62, 1.10), 2, PANEL)
        skid((1.05, 0.42, -0.35), (0.56, 0.92), 5, WORN)
        skid((0.10, 0.42, 1.24), (1.00, 0.44), 7, OLIVE_PAINT)
        for i in range(4):
            hose([(-1.50, 0.10, -0.62 + i * 0.07), (-1.56, 0.34, -0.60 + i * 0.07), (-1.40, 0.46 + i * 0.006, -0.52 + i * 0.09), (-1.05, 0.455, -0.40 + i * 0.14), (-0.72, 0.47, -0.36 + i * 0.10), (-0.52, 0.66, -0.24 + i * 0.05)],
                 (0.030, 0.020, 0.026, 0.016)[i], stuff=(RUBBER, COPPER, RUBBER, BAND)[i])
        hose([(1.52, 0.06, 0.40), (1.60, 0.36, 0.42), (1.36, 0.46, 0.52), (1.02, 0.46, 0.80), (0.62, 0.47, 0.90)], 0.044, sides=16, stuff=RUBBER)
        bag((1.14, 0.55, 0.36), 0.62, 0.13, OLIVE, turn=62, seed=4)
        bag((-1.12, 0.53, 0.98), 0.50, 0.11, TAN, turn=20, seed=9)
        case = box((0.40, 0.22, 0.28), at=(-0.62, 0.535, 1.22), turn=(0, -14, 0), round=0.030, steps=3, stuff=OLIVE_PAINT)
        box((0.41, 0.030, 0.29), at=(-0.62, 0.60, 1.22), turn=(0, -14, 0), round=0.010, stuff=DARK)
        tube(0.075, 0.30, at=(1.22, 0.57, -1.02), sides=32, round=0.03, steps=3, stuff=BAND)
        tube(0.028, 0.06, at=(1.22, 0.75, -1.02), sides=20, round=0.006, stuff=WORN)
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
        # A frame of beams with machines hung into it, not a lid.
        roof = box((1.92, 0.26, 1.92), at=(0, 2.36, 0), round=0.05, steps=3, stuff=DARK, taper=(0.94, 0.94))
        for turn in range(4):
            way, side = turned((0, 0, -1), (0, turn * 90, 0)), turned((1, 0, 0), (0, turn * 90, 0))
            beam_ = box((2.02, 0.17, 0.12), at=way * 0.985 + Vector((0, 2.285, 0)), turn=(0, turn * 90, 0), round=0.018, stuff=BASE)
            dents(beam_, turn + 2, 0.007, 0.35)
            top_ = box((1.86, 0.10, 0.15), at=way * 0.90 + Vector((0, 2.495, 0)), turn=(0, turn * 90, 0), round=0.018, stuff=BASE)
            dents(top_, turn + 7, 0.007, 0.35)
            for x in (-0.72, -0.44, 0.44, 0.72):
                box((0.055, 0.25, 0.10), at=way * 0.95 + side * x + Vector((0, 2.39, 0)), turn=(0, turn * 90, 0), round=0.012, stuff=WORN)
            # Between the ribs: fins on two sides, pipes on the others.
            if turn % 2:
                for i in range(11):
                    box((0.018, 0.13, 0.09), at=way * 0.955 + side * (i - 5) * 0.066 + Vector((0, 2.415, 0)), turn=(0, turn * 90, 0), round=0.004, stuff=STEEL)
            else:
                for i in range(3):
                    pipe([way * 0.945 + side * -0.42 + Vector((0, 2.375 + i * 0.045, 0)), way * 0.965 + side * 0.42 + Vector((0, 2.375 + i * 0.045, 0))], 0.017, stuff=(COPPER, WORN, COPPER)[i])
        for x in SIDES:
            for z in SIDES:
                cast = box((0.30, 0.37, 0.30), at=(x * 0.93, 2.38, z * 0.93), round=0.050, steps=3, stuff=BAND if x * z > 0 else BASE, taper=(0.88, 0.88))
                dents(cast, int(3 + x + 2 * z), 0.008, 0.2)
                ring(0.055, 0.015, at=(x * 0.93, 2.60, z * 0.93), turn=(90, 45 * x * z, 0), sides=28, stuff=WORN)
        # On top: a stack that lets the heat out, a tank, a mast, and hoses that run where there was room.
        pipe([(0.70, 2.50, 0.62), (0.70, 2.78, 0.62), (0.70, 2.90, 0.86)], 0.085, bend=0.12, sides=28, stuff=WORN)
        ring(0.090, 0.014, at=(0.70, 2.66, 0.62), sides=32, stuff=BAND)
        tank = tube(0.13, 0.72, at=(-0.70, 2.66, 0.30), along="Z", sides=36, round=0.05, steps=4, stuff=OLIVE_PAINT)
        dents(tank, 6, 0.007, 0.2)
        for z in (0.10, 0.50):
            band(0.132, 0.045, 0.010, at=(-0.70, 2.66, z), turn=(90, 0, 0), stuff=WORN)
            box((0.24, 0.08, 0.06), at=(-0.70, 2.55, z), round=0.012, stuff=DARK)
        limb((-0.72, 2.50, -0.66), (-0.74, 3.10, -0.67), 0.016, 0.007, sides=12, stuff=WORN)
        for y in (2.78, 2.90):
            limb((-0.86, y, -0.67), (-0.60, y, -0.67), 0.006, sides=8, stuff=WORN)
        box((0.26, 0.15, 0.20), at=(0.66, 2.61, -0.64), turn=(0, 9, 0), round=0.022, steps=3, stuff=PANEL)
        hose([(-0.70, 2.64, -0.08), (-0.62, 2.60, -0.30), (-0.30, 2.58, -0.72), (0.20, 2.57, -0.74), (0.52, 2.62, -0.66)], 0.024, stuff=RUBBER)
        hose([(-0.66, 2.62, 0.70), (-0.40, 2.57, 0.80), (0.10, 2.60, 0.74), (0.52, 2.58, 0.70), (0.66, 2.62, 0.66)], 0.032, stuff=RUBBER)
        hose([(0.66, 2.58, -0.54), (0.80, 2.57, -0.20), (0.74, 2.58, 0.24), (0.70, 2.60, 0.50)], 0.019, stuff=COPPER)
        hose([(0.98, 2.44, -0.50), (1.08, 2.20, -0.46), (1.02, 1.80, -0.62), (0.96, 1.40, -0.86), (1.08, 0.90, -1.02), (1.16, 0.56, -1.00)], 0.026, stuff=RUBBER)
        for turn in range(4):
            way, side = turned((0, 0, -1), (0, turn * 90, 0)), turned((1, 0, 0), (0, turn * 90, 0))
            strip(way * 1.055 + Vector((0, 2.285, 0)), 0.92, along="X" if turn % 2 == 0 else "Z", facing=way)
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
    shell = box((1.40, 1.58, 0.88), at=(0, 0.90, 0), round=0.045, steps=3, stuff=OLIVE_PAINT)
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
    cage(0.755, 0.05, 1.80, 0.43, thick=0.020)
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
        for z in SIDES:
            box((0.15, 0.040, 0.014), at=(-0.765, y, z * 0.394), round=0.005, stuff=WORN)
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
    cage(0.665, 0.05, 1.83, 0.26, thick=0.018, middle=0.02)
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
    valve((-0.755, 0.70, 0.10), (0, 0, 90), radius=0.070)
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

wear_size(1.0)
skeleton("../models/pump.model")
with asset("pump", triangles=38000):
    with bone("root"):
        ground = box((1.80, 0.30, 1.80), at=(0, 0.16, 0), round=0.045, steps=3, stuff=BASE, taper=(0.93, 0.93))
        cut(ground, tube(0.42, 0.5, at=(0, 0.30, 0), round=0, sides=48))
        ring(0.44, 0.040, at=(0, 0.31, 0), sides=56, flat=0.7, stuff=WORN)
        bolts([(x, 0.325, z) for x, z, _ in around(12, 0.44)], (0, 1, 0), on=ground, size=0.022)
        dents(ground, 5, 0.012, 0.5)
        # Skids that carry it, and what has been laid over the edge since.
        for z in SIDES:
            skid_ = box((1.96, 0.13, 0.16), at=(0, 0.065, z * 0.80), round=0.022, stuff=DARK)
            for x in SIDES:
                ring(0.050, 0.014, at=(x * 0.95, 0.10, z * 0.80), turn=(0, 0, 90), sides=24, stuff=WORN)
        hose([(0.92, 0.05, 0.36), (0.98, 0.24, 0.34), (0.78, 0.35, 0.40), (0.52, 0.345, 0.52), (0.24, 0.36, 0.44), (0.10, 0.50, 0.16)], 0.040, sides=16, stuff=RUBBER)
        hose([(-0.94, 0.04, 0.50), (-0.98, 0.24, 0.48), (-0.74, 0.345, 0.56), (-0.40, 0.34, 0.60), (-0.12, 0.40, 0.30), (-0.08, 0.56, 0.12)], 0.028, stuff=COPPER)
        bag((-0.52, 0.42, 0.66), 0.44, 0.095, TAN, turn=12, seed=3)
        # A drum with oil that has run down it, strapped to the frame.
        drum_ = tube(0.15, 0.46, at=(0.60, 0.55, 0.56), sides=36, round=0.012, stuff=OLIVE_PAINT)
        dents(drum_, 8, 0.008, 0.16)
        for y in (0.42, 0.66):
            ring(0.152, 0.009, at=(0.60, y, 0.56), sides=36, stuff=OLIVE_PAINT)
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
            valve((x, 0.655, -0.64), (0, 20 * i, 0), radius=0.056)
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
            roof = box((1.04, 0.24, 0.80), at=(0, 2.31, 0), round=0.045, steps=3, stuff=DARK, taper=(0.93, 0.91))
            for z in SIDES:
                girder = box((1.14, 0.10, 0.085), at=(0, 2.225, z * 0.40), round=0.014, stuff=BASE)
                dents(girder, 4 + z, 0.006, 0.25)
                girder = box((1.02, 0.075, 0.095), at=(0, 2.42, z * 0.36), round=0.014, stuff=BASE)
                dents(girder, 9 + z, 0.006, 0.25)
                for x in (-0.40, 0.40):
                    box((0.05, 0.20, 0.07), at=(x, 2.33, z * 0.395), round=0.010, stuff=WORN)
            for x in SIDES:
                for z in SIDES:
                    cast = box((0.17, 0.27, 0.17), at=(x * 0.51, 2.32, z * 0.36), round=0.032, steps=3, stuff=BASE)
                    dents(cast, int(4 + x + 2 * z), 0.006, 0.14)
            hose([(-0.30, 2.52, 0.10), (-0.10, 2.50, 0.26), (0.14, 2.48, 0.28), (0.26, 2.52, 0.14)], 0.018, stuff=RUBBER)
            hose([(-0.42, 2.46, -0.10), (-0.60, 2.40, -0.16), (-0.62, 2.10, -0.24), (-0.60, 1.60, -0.36), (-0.70, 1.00, -0.50), (-0.62, 0.50, -0.62)], 0.017, stuff=RUBBER)
            cut(roof, tube(0.125, 0.6, at=(0, 2.32, 0), round=0, sides=40))
            band(0.125, 0.07, 0.035, at=(0, 2.44, 0), stuff=WORN)
            for z in SIDES:
                strip((0, 2.325, z * 0.420), 0.56, facing=(0, 0, z))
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
with asset("turret", triangles=20000):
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
            lathe([(0.098, 0.0), (0.100, 0.018), (0.082, 0.034), (0.045, 0.048), (0.036, 0.075), (0, 0.080)], at=(x, 0, z), sides=32, round=0.004, stuff=RUBBER)
            tube(0.047, 0.018, at=(x, 0.052, z), sides=28, round=0.003, stuff=BAND)
            # A spike beside each foot, driven into the floor.
            side = out.cross(Vector((0, 1, 0))) * 0.085
            tube(0.009, 0.130, at=Vector((x, 0.062, z)) + side, sides=14, round=0.001, stuff=STEEL)
            tube(0.017, 0.012, at=Vector((x, 0.128, z)) + side, sides=14, round=0.002, stuff=WORN)
            box((0.050, 0.010, 0.110), at=Vector((x, 0.034, z)) + side * 0.55, turn=(0, angle + 90, 0), round=0.003, stuff=WORN)
        # What drives it hangs on the column.
        for y in (0.56, 0.80):
            band(0.079, 0.030, 0.008, at=(0, y, 0), sides=40, stuff=WORN)
        pack = box((0.150, 0.210, 0.085), at=(0, 0.680, 0.125), round=0.010, steps=3, stuff=BASE)
        hatch = recess(pack, (0, 0, 1), (0, 0.680, 0.1675), 0.110, 0.160, deep=0.012, stuff=DARK, gap=0.008)
        bolts([(px, py, 0.165) for px in (-0.036, 0.036) for py in (0.622, 0.738)], (0, 0, 1), on=hatch, size=0.010)
        box((0.050, 0.012, 0.012), at=(0, 0.760, 0.168), round=0.003, stuff=BLUE)
        for px in SIDES:
            pipe([(px * 0.050, 0.575, 0.120), (px * 0.050, 0.500, 0.120), (px * 0.050, 0.440, 0.070)], 0.010, bend=0.03, stuff=STEEL)
        hose([(0.05, 0.86, 0.06), (0.10, 0.70, 0.11), (0.06, 0.50, 0.10), (0.02, 0.40, 0.07)], 0.011, stuff=RUBBER)
    with bone("head"):
        with skin("head"):
            # A fork carries the core, and armour stands off from it all around, so that nothing is a bare box.
            tube(0.120, 0.05, at=(0, 1.010, 0), sides=40, round=0.006, stuff=WORN)
            box((0.27, 0.045, 0.17), at=(0, 1.050, 0.02), round=0.012, stuff=DARK)
            for side in SIDES:
                arm = plate([(-0.075, 1.035), (0.115, 1.035), (0.070, 1.235), (-0.030, 1.235)], 0.030, at=(side * 0.128, 0, 0), along="X", round=0.008, stuff=BASE)
                lathe([(0, 0), (0.052, 0), (0.052, 0.014), (0.040, 0.020), (0.022, 0.020), (0.018, 0.030), (0, 0.030)], at=(side * 0.140, 1.190, 0.02), turn=(0, 0, -side * 90), sides=32, round=0.002, stuff=STEEL)
                bolts([(side * 0.143, 1.075, z) for z in (-0.035, 0.075)], (side, 0, 0), on=arm, size=0.012)
            core = plate([(-0.200, 1.110), (-0.160, 1.075), (0.190, 1.075), (0.225, 1.120), (0.225, 1.250), (0.180, 1.290), (-0.170, 1.290), (-0.200, 1.260)],
                         0.205, along="X", round=0.012, steps=3, stuff=DARK)
            for side in SIDES:
                louvres((side * 0.104, 1.150, 0.150), (side, 0, 0), 0.085, 3, apart=0.026, stuff=WORN)
                hose([(side * 0.085, 1.110, -0.12), (side * 0.125, 1.085, -0.06), (side * 0.112, 1.095, 0.10), (side * 0.080, 1.120, 0.19)], 0.008, stuff=RUBBER)
            # The shield: two plates like a prow, each with a lip, and between them the slit that the eye looks through.
            for side in SIDES:
                turn = (0, side * -24, 0)
                outline = [(-0.082, -0.120), (0.052, -0.150), (0.088, -0.105), (0.088, 0.055), (0.050, 0.125), (-0.045, 0.125), (-0.045, 0.100), (-0.030, 0.080), (-0.030, -0.030), (-0.045, -0.050), (-0.082, -0.050)]
                outline = [(x * side, y) for x, y in outline]
                slab = plate(outline[::side], 0.020, at=(side * 0.094, 1.205, -0.252), turn=turn, along="Z", round=0.005, steps=3, stuff=BASE)
                face = lambda x, y: Vector((side * 0.094, 1.205, -0.252)) + turned((side * x, y, -0.010), turn)
                bolts([face(*at) for at in ((0.066, -0.095), (0.068, 0.045), (0.040, 0.105), (-0.028, 0.110), (-0.062, -0.105))], turned((0, 0, -1), turn), on=slab, size=0.012)
                groove([face(*at) for at in ((-0.060, -0.075), (0.020, -0.085), (0.070, -0.050))], turned((0, 0, -1), turn), on=slab, wide=0.005, deep=0.004)
                limb((side * 0.075, 1.135, -0.17), (side * 0.095, 1.130, -0.245), 0.012, sides=14, stuff=STEEL)
                limb((side * 0.075, 1.270, -0.16), (side * 0.095, 1.285, -0.240), 0.012, sides=14, stuff=STEEL)
            box((0.030, 0.090, 0.020), at=(0, 1.105, -0.292), round=0.005, stuff=BAND)
            # The eye: a deep lens with a glowing ring.
            lathe([(0.044, 0), (0.054, 0.004), (0.054, 0.060), (0.041, 0.060), (0.036, 0.012), (0, 0.012)], at=(0, 1.228, -0.205), turn=(-90, 0, 0), sides=40, round=0.002, stuff=WORN)
            ring(0.044, 0.0065, at=(0, 1.228, -0.266), turn=(90, 0, 0), sides=48, stuff=BLUE)
            ball((0.072, 0.072, 0.030), at=(0, 1.228, -0.226), stuff=BLUE)
            # The roof is a bent sheet on stilts, with air below it.
            roof = plate([(-0.225, 1.325), (-0.120, 1.352), (0.110, 1.352), (0.215, 1.300), (0.222, 1.312), (0.114, 1.366), (-0.123, 1.366), (-0.229, 1.338)],
                         0.225, along="X", round=0.004, steps=2, stuff=BASE)
            for i in range(4):
                cut(roof, box((0.120, 0.060, 0.012), at=(-0.030, 1.36, -0.02 + i * 0.030), round=0.005), round=0.002, steps=1)
            for x in SIDES:
                for z in (-0.105, 0.095):
                    tube(0.010, 0.075, at=(x * 0.088, 1.318, z), sides=16, round=0.001, stuff=STEEL)
            bolts([(x * 0.088, 1.366, z) for x in SIDES for z in (-0.105, 0.095)], (0, 1, 0), on=roof, size=0.013)
            words("T-04", at=(-0.030, 1.366, -0.085), facing=(0, 1, 0), on=roof, high=0.030)
            # A second eye on top, off the middle.
            box((0.060, 0.030, 0.070), at=(0.070, 1.380, 0.055), round=0.006, stuff=WORN)
            pod = box((0.082, 0.070, 0.105), at=(0.070, 1.432, 0.045), round=0.012, steps=3, stuff=DARK)
            bolts([(0.111, y, z) for y in (1.410, 1.454) for z in (0.010, 0.080)], (1, 0, 0), on=pod, size=0.007, kind="socket")
            for y, wide in ((1.446, 0.017), (1.414, 0.011)):
                tube(wide + 0.005, 0.030, at=(0.070, y, -0.012), along="Z", hole=wide, sides=28, round=0.002, stuff=WORN)
                ball((wide * 2, wide * 2, 0.014), at=(0.070, y, -0.012), stuff=SCREEN)
            tube(0.005, 0.20, at=(-0.080, 1.460, 0.110), round=0.001, sides=12, stuff=RUBBER)
            lathe([(0.013, 1.36), (0.015, 1.37), (0.010, 1.41), (0, 1.41)], at=(-0.080, 0, 0.110), sides=16, round=0.001, stuff=WORN)
            # The drum with the rounds, held by a strap.
            drum = tube(0.115, 0.170, at=(0, 1.165, 0.325), along="X", sides=48, round=0.010, stuff=OLIVE_PAINT)
            for x in SIDES:
                ring(0.108, 0.010, at=(x * 0.082, 1.165, 0.325), turn=(0, 0, 90), sides=48, stuff=WORN)
                bolts([(x * 0.085, 1.165 + 0.075 * math.cos(math.radians(a)), 0.325 + 0.075 * math.sin(math.radians(a))) for a in range(0, 360, 60)], (x, 0, 0), on=drum, size=0.012)
                tube(0.026, 0.020, at=(x * 0.090, 1.165, 0.325), along="X", sides=24, round=0.004, stuff=STEEL)
            band(0.1175, 0.030, 0.005, at=(0, 1.165, 0.325), turn=(0, 0, 90), sides=48, stuff=BAND)
            box((0.044, 0.030, 0.030), at=(0, 1.287, 0.325), round=0.005, stuff=STEEL)
            box((0.110, 0.040, 0.050), at=(0, 1.100, 0.225), round=0.008, stuff=WORN)
        with skin("guns"):
            for side in SIDES:
                x = side * 0.232
                # The works of the gun lie open between two plates.
                box((0.062, 0.095, 0.300), at=(x, 1.180, 0.000), round=0.008, stuff=DARK)
                box((0.040, 0.030, 0.210), at=(x, 1.240, 0.020), round=0.006, stuff=WORN)
                tube(0.013, 0.180, at=(x, 1.262, -0.030), along="Z", round=0.002, sides=20, stuff=STEEL)
                tube(0.042, 0.130, at=(side * 0.180, 1.190, 0.020), along="X", round=0.005, stuff=WORN)
                guard = plate([(-0.175, 1.120), (-0.120, 1.085), (0.105, 1.085), (0.165, 1.140), (0.165, 1.205), (0.095, 1.270), (-0.100, 1.270), (-0.175, 1.225)],
                              0.014, at=(side * 0.284, 0, 0), along="X", round=0.004, steps=3, stuff=BASE)
                cut(guard, box((0.05, 0.020, 0.105), at=(side * 0.284, 1.212, 0.030), round=0.008), round=0.002, steps=1)
                bolts([(side * 0.291, y, z) for y, z in ((1.115, -0.115), (1.245, -0.095), (1.112, 0.095), (1.240, 0.088))], (side, 0, 0), on=guard, size=0.012)
                box((0.004, 0.030, 0.110), at=(side * 0.2925, 1.150, -0.045), round=0.001, stuff=BAND)
                for y, z in ((1.115, -0.115), (1.245, -0.095), (1.112, 0.095), (1.240, 0.088)):
                    tube(0.008, 0.030, at=(side * 0.268, y, z), along="X", sides=12, round=0.001, stuff=STEEL)
                tube(0.020, 0.420, at=(x, 1.18, -0.350), along="Z", hole=0.011, sides=32, round=0.002, stuff=STEEL)
                for i in range(9):
                    tube(0.036 - i * 0.0008, 0.0075, at=(x, 1.18, -0.180 - i * 0.021), along="Z", hole=0.018, sides=32, round=0.0015, steps=1, stuff=WORN)
                tube(0.0075, 0.230, at=(x, 1.222, -0.265), along="Z", sides=16, round=0.001, stuff=STEEL)
                box((0.020, 0.058, 0.018), at=(x, 1.204, -0.385), round=0.004, stuff=DARK)
                brake = tube(0.031, 0.080, at=(x, 1.18, -0.550), along="Z", hole=0.014, sides=32, round=0.004, stuff=DARK)
                for i in range(2):
                    cut(brake, box((0.10, 0.014, 0.014), at=(x, 1.18, -0.535 - i * 0.030), round=0.003), round=0.001, steps=1)
                # The belt from the drum: rounds side by side in a chute.
                path = [Vector(at) for at in ((side * 0.095, 1.120, 0.270), (side * 0.150, 1.075, 0.235), (side * 0.205, 1.080, 0.185), (side * 0.230, 1.115, 0.140))]
                hose(path, 0.012, stuff=RUBBER)
                for i in range(12):
                    t = i / 11 * 3
                    k = min(int(t), 2)
                    at = path[k].lerp(path[k + 1], t - k)
                    along = (path[k + 1] - path[k]).normalized()
                    across = along.cross(Vector((0, 1, 0))).normalized() * 0.034
                    limb(at - across, at + across, 0.0068, 0.0040, sides=10, stuff=BRASS)
