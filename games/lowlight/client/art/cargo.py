"""What stands, hangs and lies about in the station so that no room is made of boxes: loads under tarps, a pump on skids, battered
crates, the bulkhead of a sealed door, torn cables, what hangs from ceilings, and what people dropped.

What stands has its foot at 0 and fills its solid box in shared/src/map.rs. What hangs touches the ceiling at Y = 0."""

import random

from das_art import *
from das_gear import *
from das_growth import strand, surface

OLIVE = paint((0.22, 0.21, 0.13), rough=0.55, wear=0.75, dirt=0.8)
BLUE = paint((0.09, 0.15, 0.21), rough=0.48, wear=0.7, dirt=0.7)
RED = paint((0.42, 0.060, 0.030), rough=0.5, wear=0.8, dirt=0.75, seed=4)
AMBER = paint((0.66, 0.34, 0.030), rough=0.5, wear=0.8, dirt=0.75, seed=2)
GREY = paint((0.25, 0.27, 0.28), rough=0.5, wear=0.7, dirt=0.75)
DARK = paint((0.045, 0.049, 0.055), rough=0.46, wear=0.65, dirt=0.6)
STEEL = bare((0.42, 0.42, 0.44), rough=0.30, dirt=0.5)
WORN = bare((0.20, 0.20, 0.21), rough=0.40, dirt=0.6)
RUBBER = plastic((0.020, 0.020, 0.022), rough=0.7, dirt=0.6)
SHELL = plastic((0.030, 0.034, 0.036), rough=0.55, dirt=0.7)
TARP = cloth((0.115, 0.135, 0.095), rough=0.58, dirt=0.9, thread=0.004, folds=0.016)
SAND = cloth((0.30, 0.22, 0.12), rough=0.9, dirt=0.9, thread=0.004, folds=0.010)
ROPE = cloth((0.38, 0.27, 0.10), dirt=0.6, thread=0.006)
FOAM = plastic((0.34, 0.25, 0.11), rough=0.92, dirt=0.9)
SIDES = (-1, 1)


def dents(thing, seed, high=0.012, size=0.45):
    """Nothing here has straight sides any more."""
    return rough_up(thing, high, size, seed=seed, levels=2, detail=2)


def pallet(wide, stuff=WORN):
    for x in SIDES:
        box((0.12, 0.10, wide), at=(x * wide * 0.36, 0.05, 0), round=0.014, stuff=stuff)
    for i in range(6):
        box((wide, 0.035, wide * 0.115), at=(0, 0.115, (i - 2.5) * wide * 0.172), turn=(0, 0, (i % 3 - 1) * 0.7), round=0.008, stuff=stuff)


def covered(forms, stuff, foot, wide, high, seed):
    """Cloth over whatever is under it, with ropes that cut into it."""
    load = merge(forms, soft=0.045, voxel=0.024, stuff=stuff)
    hold = [((x * wide * 0.5, foot, z * wide * 0.5), 0.22) for x in SIDES for z in SIDES]
    fold(load, grow=0.055, hold=hold, stiff=3, smooth=3, steps=24)
    near = surface(load)
    out = wide * 0.62
    with skin("ropes"):
        for lean in (-0.23, 0.21):
            for across in (0, 1):
                points = [(-out, foot + 0.02, lean), (-out, high * 0.5, lean * 1.2), (-out * 0.8, high * 1.05, lean), (0, high * 1.2, lean * 0.7),
                          (out * 0.8, high * 1.05, lean), (out, high * 0.5, lean * 0.8), (out, foot + 0.02, lean)]
                if across:
                    points = [(z, y, x) for x, y, z in points]
                strand(near, points, 0.014, 0.013, lift=0.5, sides=10, stuff=ROPE)
        for x in SIDES:
            for z in SIDES:
                at, way = near((x * out, foot + 0.05, z * 0.22))
                ring(0.030, 0.006, at=at + way * 0.012, turn=(0, 0, 90), sides=20, stuff=STEEL)


def drum(x, z, foot, stuff, seed, turn=0, lies=False):
    line = [(0, 0), (0.27, 0), (0.285, 0.02), (0.275, 0.05), (0.272, 0.27), (0.290, 0.29), (0.272, 0.31), (0.272, 0.56), (0.290, 0.58), (0.272, 0.60), (0.275, 0.83), (0.285, 0.86),
            (0.27, 0.88), (0.25, 0.86), (0, 0.86)]
    can = lathe(line, at=(x, foot, z), turn=(0, turn, 0) if not lies else (90, turn, 0), sides=48, round=0.004, stuff=stuff)
    dents(can, seed, 0.010, 0.22)
    if not lies:
        tube(0.035, 0.022, at=(x + 0.14, foot + 0.872, z + 0.06), sides=20, round=0.005, stuff=STEEL)
    return can


def coil(at, radius, thick, turns, stuff, seed=0, turn=(0, 0, 0)):
    """A hose that somebody wound up in a hurry."""
    rng = random.Random(seed)
    points = []
    for i in range(turns * 10 + 1):
        a = math.tau * i / 10
        own = radius * (1 + 0.07 * math.sin(i * 0.9 + seed)) - rng.uniform(0, 0.02)
        points.append(Vector((math.cos(a) * own, thick * (1 + 1.55 * (i / 10)) + rng.uniform(-0.3, 0.3) * thick, math.sin(a) * own)))
    points.append(points[-1] + Vector((0.16, -0.02, 0.12)))
    spin = Euler([math.radians(v) for v in turn]).to_matrix()
    return hose([Vector(at) + spin @ p for p in points], thick, sides=12, stuff=stuff, smooth=3)


def hard_case(at, size, turn, stuff, seed=0):
    """A shell that is moulded, with ribs, latches and a handle."""
    wide, high, deep = size
    x, y, z = at
    spin = Matrix.Translation(at) @ Matrix.Rotation(math.radians(turn), 4, "Y")
    before = set(_names())
    body = box((wide, high, deep), at=(0, high / 2, 0), round=0.045, steps=5, stuff=stuff)
    cut(body, box((wide * 1.1, 0.012, deep * 1.1), at=(0, high * 0.62, 0), round=0.0), round=0.004)
    for i in (-0.32, -0.11, 0.11, 0.32):
        box((0.055, high * 0.98, deep * 1.022), at=(wide * i, high / 2, 0), round=0.020, steps=4, stuff=stuff)
    for i in (-0.21, 0.21):
        box((0.075, 0.10, 0.030), at=(wide * i, high * 0.62, -deep / 2 - 0.008), round=0.010, stuff=STEEL)
    pipe([(-0.085, high * 0.44, -deep / 2), (-0.085, high * 0.44, -deep / 2 - 0.045), (0.085, high * 0.44, -deep / 2 - 0.045), (0.085, high * 0.44, -deep / 2)], 0.013, bend=0.025, stuff=RUBBER)
    bpy.context.view_layer.update()
    for name in _names():
        if name not in before:
            thing = bpy.data.objects[name]
            thing.matrix_world = spin @ thing.matrix_world
    bpy.context.view_layer.update()


def _names():
    return [thing.name for thing in bpy.data.objects]


# ---------------------------------------------------------------- loads of 1.8 m

wear_size(1.4)
with asset("container", triangles=8000):
    pallet(1.66)
    forms = [box((1.42, 0.85, 1.40), at=(0, 0.58, 0), round=0.05, steps=3), box((0.80, 0.62, 0.72), at=(-0.30, 1.28, 0.28), turn=(0, 14, 4), round=0.06, steps=3),
             ball((0.42, 0.34, 0.40), at=(0.40, 1.16, -0.30)), limb((-0.55, 1.10, -0.48), (0.10, 1.22, -0.52), 0.21, 0.20), box((0.44, 0.40, 0.50), at=(0.44, 1.16, 0.38), turn=(8, 30, 0), round=0.05)]
    covered(forms, TARP, 0.17, 1.55, 1.45, 3)
    # What did not fit under it.
    limb((-0.80, 0.16, -0.80), (-0.62, 1.74, -0.70), 0.040, 0.040, stuff=STEEL)
    limb((-0.70, 0.16, -0.82), (-0.50, 1.60, -0.74), 0.028, 0.028, stuff=AMBER)
    bag((0.42, 1.60, 0.10), 0.74, 0.17, SAND, turn=34, seed=6)

with asset("container-2", triangles=13000):
    # A pump with its motor on skids.
    for x in SIDES:
        beam = box((0.14, 0.17, 1.76), at=(x * 0.68, 0.085, 0), round=0.014, stuff=DARK)
        for z in SIDES:
            limb((x * 0.68, 0.10, z * 0.84), (x * 0.68, 0.20, z * 0.90), 0.05, 0.03, stuff=DARK)
    deck = box((1.56, 0.05, 1.50), at=(0, 0.19, 0), round=0.012, stuff=WORN)
    motor = lathe([(0, -0.44), (0.24, -0.44), (0.30, -0.40), (0.33, -0.32), (0.33, 0.32), (0.30, 0.40), (0.20, 0.45), (0, 0.46)], at=(-0.32, 0.62, 0.22), turn=(90, 0, 0), sides=56, round=0.02, stuff=BLUE)
    for i in range(18):
        a = math.tau * i / 18
        box((0.018, 0.060, 0.62), at=(-0.32 + math.sin(a) * 0.345, 0.62 + math.cos(a) * 0.345, 0.22), turn=(0, 0, -math.degrees(a)), round=0.006, stuff=BLUE)
    lump = [ball((0.36, 0.36, 0.30), at=(-0.32, 0.62, -0.44)), limb((-0.32, 0.62, -0.44), (-0.32, 1.14, -0.44), 0.17, 0.13), limb((-0.32, 0.62, -0.44), (0.10, 0.52, -0.52), 0.18, 0.15), ball((0.20, 0.17, 0.20), at=(0.14, 0.52, -0.52))]
    merge(lump, soft=0.03, voxel=0.018, stuff=RED)
    with skin("pipes"):
        tube(0.17, 0.05, at=(-0.32, 1.15, -0.44), sides=36, round=0.008, stuff=RED)
        bolts([(-0.32 + math.sin(a) * 0.135, 1.18, -0.44 + math.cos(a) * 0.135) for a in (math.tau * i / 8 for i in range(8))], (0, 1, 0), on=deck, size=0.022)
        pipe([(-0.32, 1.14, -0.44), (-0.32, 1.52, -0.44), (0.42, 1.52, -0.44), (0.42, 1.52, 0.55), (0.42, 1.10, 0.55)], 0.075, bend=0.18, sides=24, stuff=STEEL)
        pipe([(0.14, 0.52, -0.52), (0.60, 0.52, -0.52), (0.60, 0.30, -0.10), (0.60, 0.30, 0.60)], 0.06, bend=0.14, sides=20, stuff=WORN)
        valve((0.05, 1.68, -0.44), (0, 0, 0), radius=0.13)
        tube(0.022, 0.16, at=(0.05, 1.60, -0.44), sides=16, stuff=IRON)
        tank = lathe([(0, 0), (0.18, 0.02), (0.26, 0.09), (0.28, 0.18), (0.28, 0.78), (0.26, 0.88), (0.16, 0.97), (0, 1.0)], at=(0.44, 0.22, 0.42), sides=48, round=0.02, stuff=AMBER)
        dents(tank, 5, 0.008, 0.2)
        for y in (0.42, 0.98):
            band(0.287, 0.05, 0.010, at=(0.44, y, 0.42), stuff=WORN)
        tube(0.075, 0.04, at=(0.20, 1.18, -0.62), along="Z", sides=32, round=0.008, stuff=STEEL)
        limb((0.20, 1.18, -0.60), (0.20, 1.44, -0.46), 0.012, stuff=STEEL)
        hose([(-0.60, 0.72, 0.30), (-0.80, 0.52, 0.10), (-0.74, 0.24, -0.30), (-0.44, 0.24, -0.78), (0.20, 0.25, -0.80), (0.52, 0.40, -0.72)], 0.026, stuff=RUBBER)
        hose([(-0.50, 0.92, 0.40), (-0.30, 1.22, 0.60), (0.20, 1.10, 0.74), (0.40, 0.90, 0.74)], 0.020, stuff=RUBBER)
        coil((-0.34, 1.00, 0.30), 0.23, 0.026, 3, RUBBER, seed=2)
    cage(0.80, 0.18, 1.74, 0.80, thick=0.028, stuff=AMBER)
    pipe([(-0.80, 1.70, 0.80), (0.80, 1.70, 0.80)], 0.024, stuff=AMBER)

with asset("container-3", triangles=11000):
    # A crate that has been dropped, with gear thrown on top of it.
    body = box((1.68, 1.06, 1.62), at=(0, 0.58, 0), round=0.05, steps=3, stuff=OLIVE)
    for side in SIDES:
        recess(body, (0, 0, side), (0, 0.60, side * 0.81), 1.34, 0.72, deep=0.07)
        recess(body, (side, 0, 0), (side * 0.84, 0.60, 0), 1.26, 0.72, deep=0.07)
    dents(body, 9, 0.030, 0.55)
    for side in SIDES:
        limb((-0.62, 0.28, side * 0.765), (0.60, 0.92, side * 0.765), 0.045, 0.045, stuff=OLIVE)
    with skin("edges"):
        for x in SIDES:
            for z in SIDES:
                horn([(x * 0.82, 0.04, z * 0.79), (x * 0.84, 0.40, z * 0.80), (x * 0.82, 0.80, z * 0.81), (x * 0.81, 1.14, z * 0.78)], 0.075, tip=0.070, sides=14, stuff=WORN)
        for x in (-0.5, 0.5):
            box((0.16, 0.12, 1.66), at=(x, 0.06, 0), round=0.018, stuff=WORN)
        lid = box((1.72, 0.09, 1.66), at=(0.03, 1.17, -0.02), turn=(1.6, 3.0, -1.4), round=0.030, steps=3, stuff=OLIVE)
        dents(lid, 12, 0.022, 0.5)
        words("ORE 114", at=(0, 0.62, -0.745), facing=(0, 0, -1), on=body, high=0.17, worn=0.6)
    with skin("gear"):
        coil((0.42, 1.22, 0.34), 0.34, 0.034, 4, RUBBER, seed=5)
        bag((-0.30, 1.42, -0.36), 0.90, 0.21, TARP, turn=-18, seed=2)
        hard_case((-0.42, 1.22, 0.38), (0.62, 0.26, 0.46), 24, SHELL)
        limb((-0.10, 1.26, 0.76), (0.76, 1.30, -0.62), 0.030, 0.030, stuff=STEEL)

# ---------------------------------------------------------------- loads of 1.2 m

wear_size(0.9)
with asset("case", triangles=9000):
    hard_case((0.02, 0, 0.0), (1.12, 0.40, 0.98), 2, OLIVE)
    hard_case((-0.10, 0.405, 0.06), (0.86, 0.32, 0.72), -9, SHELL)
    hard_case((0.06, 0.73, 0.08), (0.62, 0.24, 0.48), 16, GREY)
    bag((-0.02, 1.08, 0.04), 0.66, 0.13, SAND, turn=8, seed=3)
    coil((0.40, 0.41, -0.26), 0.15, 0.016, 3, RUBBER, seed=1)

with asset("case-2", triangles=8000):
    drum(-0.29, -0.28, 0.0, BLUE, 3, turn=20)
    drum(0.30, -0.27, 0.0, RED, 8, turn=70)
    drum(0.02, 0.29, 0.0, BLUE, 14, turn=140)
    with skin("more"):
        bag((0.0, 0.985, -0.18), 0.92, 0.15, TARP, turn=6, seed=8)
        coil((0.04, 0.89, 0.30), 0.19, 0.022, 4, RUBBER, seed=4)
        for y in (0.44, 0.72):
            hose([(-0.29, y, -0.575), (0.30, y, -0.565), (0.555, y, -0.40), (0.585, y, -0.20), (0.29, y, 0.40), (0.02, y, 0.585), (-0.25, y, 0.40), (-0.575, y, -0.20), (-0.55, y, -0.40), (-0.29, y, -0.575)], 0.014, stuff=ROPE)

# ---------------------------------------------------------------- one half of the bulkhead of a sealed door

wear_size(2.2)
with asset("bulkhead", triangles=16000):
    # The other half is this one, turned around. They meet at X = -1.
    rng = random.Random(3)
    core = box((2.06, 3.46, 0.62), at=(0.03, 1.72, 0), round=0.035, steps=3, stuff=DARK)
    for side in SIDES:
        z = side * 0.31
        # A thick slab with slanting edges, bulged as doors against pressure are.
        slab_ = plate([(-0.86, 0.16), (0.74, 0.16), (0.94, 0.42), (0.94, 3.02), (0.72, 3.30), (-0.86, 3.30)], 0.16, at=(0, 0, side * 0.38), along="Z", round=0.045, steps=4, stuff=GREY)
        dents(slab_, 4 + side, 0.012, 0.8)
        for y in (0.62, 1.72, 2.82):
            # Ribs that are cast, thicker in the middle.
            rib = [limb((-0.92, y, side * 0.44), (0.05, y, side * 0.52), 0.10, 0.15), limb((0.05, y, side * 0.52), (0.96, y, side * 0.42), 0.15, 0.11)]
            merge(rib, soft=0.03, voxel=0.024, stuff=AMBER if y == 1.72 else GREY)
        with skin("works"):
            for y in (1.17, 2.27):
                # Bolts as thick as an arm, that go into the other half.
                tube(0.075, 1.02, at=(-0.62, y, side * 0.50), along="X", sides=32, round=0.012, stuff=STEEL)
                for x in (-0.86, -0.30):
                    box((0.15, 0.27, 0.17), at=(x, y, side * 0.49), round=0.030, steps=3, stuff=DARK)
                    bolts([(x, y + v * 0.10, side * 0.578) for v in SIDES], (0, 0, side), on=slab_, size=0.034)
                tube(0.050, 0.42, at=(0.10, y, side * 0.50), along="X", sides=28, round=0.008, stuff=STEEL)
                tube(0.088, 0.50, at=(0.52, y, side * 0.50), along="X", sides=36, round=0.016, stuff=DARK)
                hose([(0.74, y, side * 0.50), (0.88, y + 0.10, side * 0.56), (0.84, y + 0.40, side * 0.57), (0.60, 1.74 if y < 1.7 else 2.84, side * 0.62)], 0.022, stuff=RUBBER)
            ring(0.30, 0.026, at=(-0.18, 1.72, side * 0.76), turn=(90, 0, 0), sides=56, stuff=RED)
            tube(0.075, 0.22, at=(-0.18, 1.72, side * 0.70), along="Z", sides=32, round=0.014, stuff=STEEL)
            for i in range(5):
                a = math.tau * i / 5 + 0.4
                limb((-0.18, 1.72, side * 0.76), (-0.18 + math.sin(a) * 0.30, 1.72 + math.cos(a) * 0.30, side * 0.76), 0.018, 0.014, stuff=RED)
            # Scrap that somebody has welded across the gap, in a hurry.
            for x, y, wide, high, turn in ((-0.80, 0.86, 0.62, 0.24, 12), (-0.76, 2.55, 0.70, 0.20, -17), (0.66, 0.34, 0.44, 0.30, 24)):
                scrap = box((wide, high, 0.030), at=(x, y, side * 0.485), turn=(0, 0, turn), round=0.004, stuff=WORN)
                dents(scrap, int(y * 10), 0.014, 0.25)
                t = math.radians(turn)
                ends = [Vector((x + sx * wide / 2 * math.cos(t) - sy * high / 2 * math.sin(t), y + sx * wide / 2 * math.sin(t) + sy * high / 2 * math.cos(t), side * 0.498)) for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
                hose(ends + [ends[0]], 0.013, sides=8, stuff=STEEL, smooth=1)
        with skin("foam"):
            # Foam that was sprayed into every gap, and ran down.
            blobs = []
            for i in range(30):
                y = 0.02 + i * 0.115
                own = rng.uniform(0.07, 0.12)
                blobs.append(ball((own, own * 1.9, own * 0.55), at=(0.985 + rng.uniform(-0.03, 0.03), y, side * (0.345 + rng.uniform(-0.01, 0.02))), sides=16))
                if i % 5 == 1:
                    blobs.append(limb((0.95, y, side * 0.47), (0.93, y - rng.uniform(0.2, 0.4), side * 0.475), 0.045, 0.028))
            for i in range(17):
                own = rng.uniform(0.06, 0.11)
                blobs.append(ball((own * 1.9, own, own * 0.55), at=(-0.9 + i * 0.115, 3.39 + rng.uniform(-0.03, 0.02), side * (0.345 + rng.uniform(-0.01, 0.02))), sides=16))
            rough_up(merge(blobs, soft=0.035, voxel=0.018, stuff=FOAM), 0.014, 0.07, seed=side + 2)
        words("SEALED", at=(0.42, 1.98, side * 0.465), facing=(0, 0, side), on=slab_, high=0.13, color=(0.75, 0.10, 0.04), worn=0.45)

# ---------------------------------------------------------------- what hangs from ceilings, 2 m along X


def sag(rng, x_from, x_to, z_from, z_to, low, start=-0.03):
    middle = (x_from + x_to) / 2 + rng.uniform(-0.2, 0.2)
    return [(x_from, start, z_from), (x_from + (middle - x_from) * 0.45, -low * 0.68, z_from + rng.uniform(-0.08, 0.08)), (middle, -low, (z_from + z_to) / 2),
            (x_to + (middle - x_to) * 0.45, -low * 0.62, z_to + rng.uniform(-0.08, 0.08)), (x_to, start, z_to)]


wear_size(1.2)
with asset("hangs-1", triangles=6000):
    rng = random.Random(6)
    for i in range(9):
        z = rng.uniform(-0.5, 0.5)
        hose(sag(rng, -1.15, 1.15, z, z + rng.uniform(-0.25, 0.25), rng.uniform(0.08, 0.50)), rng.choice((0.012, 0.018, 0.028, 0.036)), sides=10, stuff=rng.choice((RUBBER, RUBBER, WORN, ROPE, RED)), smooth=8)
    for x in (-0.95, 0.0, 0.95):
        pipe([(x, 0, -0.62), (x, -0.14, -0.62), (x, -0.14, 0.62), (x, 0, 0.62)], 0.014, bend=0.05, stuff=WORN)

with asset("hangs-2", triangles=7000):
    # A duct that has come down on one side, and what was behind it.
    rng = random.Random(12)
    line, parts = [], []
    for i in range(25):
        t = i / 24
        line.append(Vector((-1.12 + 2.24 * t, -0.20 - 0.34 * math.sin(t * math.pi) ** 2 - 0.05 * t, 0.10 * math.sin(t * 5))))
    duct = hose(line, 0.155, sides=28, stuff=STEEL, smooth=2)
    for i in range(1, 24):
        way = (line[i + 1] - line[i - 1]).normalized()
        hoop = ring(0.158, 0.0085, sides=32, stuff=STEEL)
        hoop.rotation_mode = "QUATERNION"
        hoop.location, hoop.rotation_quaternion = line[i], way.to_track_quat("Y", "Z")
    bpy.context.view_layer.update()
    for i in (3, 12, 21):
        for side in SIDES:
            limb(line[i] + Vector((0, 0.05, side * 0.15)), (line[i].x, 0.0, side * 0.20), 0.008, 0.008, stuff=WORN)
    for i in range(6):
        x, z = rng.uniform(-0.9, 0.9), rng.uniform(0.25, 0.55) * rng.choice(SIDES)
        hose([(x, 0, z), (x + 0.04, -0.20, z), (x + rng.uniform(-0.2, 0.2), -rng.uniform(0.45, 0.80), z + rng.uniform(-0.1, 0.1))], rng.choice((0.008, 0.013)), sides=8, stuff=rng.choice((RUBBER, ROPE, RED)))

with asset("hangs-3", triangles=5000):
    # A sheet of the ceiling that hangs by one edge, with wires.
    rng = random.Random(21)
    sheet = box((1.25, 0.014, 0.92), at=(0.05, -0.26, 0.10), turn=(31, 4, 5), round=0.004, stuff=GREY)
    dents(sheet, 7, 0.045, 0.5)
    for i in range(8):
        x, z = rng.uniform(-0.8, 0.8), rng.uniform(-0.45, 0.3)
        low = rng.uniform(0.35, 0.95)
        hose([(x, 0, z), (x + rng.uniform(-0.06, 0.06), -low * 0.5, z + 0.03), (x + rng.uniform(-0.18, 0.18), -low, z + rng.uniform(-0.12, 0.12))], rng.choice((0.007, 0.010, 0.016)), sides=8, stuff=rng.choice((RUBBER, RUBBER, ROPE, RED)))
    for i in range(3):
        hose(sag(rng, -0.95, 0.95, rng.uniform(-0.4, 0), rng.uniform(-0.3, 0.3), rng.uniform(0.15, 0.40)), 0.018, sides=10, stuff=RUBBER, smooth=8)

# ---------------------------------------------------------------- what lies on the floor, flat enough to walk over

wear_size(0.6)


def crumpled(at, size, seed, stuff):
    sheet = box((size, 0.006, size * 1.35), at=at, turn=(0, seed * 47, 0), round=0.001, steps=1, stuff=stuff)
    return rough_up(sheet, 0.022, size * 0.5, seed=seed, levels=4, detail=2)


PAPER = cloth((0.42, 0.40, 0.34), rough=0.9, dirt=0.7, thread=0.001)
with asset("mess-1", triangles=5000):
    rng = random.Random(2)
    for i in range(5):
        z = rng.uniform(-0.12, 0.12)
        points = [(-1.15 + 2.3 * t / 6, 0.016 + 0.012 * (i % 3), z + 0.16 * math.sin(t * 1.3 + i * 0.5) + rng.uniform(-0.03, 0.03)) for t in range(7)]
        hose(points, rng.choice((0.010, 0.014, 0.020)), sides=10, stuff=(RUBBER, RUBBER, ROPE, RED, RUBBER)[i])
    for x in (-0.6, 0.55):
        cover = box((0.34, 0.035, 0.62), at=(x, 0.035, 0.0), turn=(0, x * 20, 3), round=0.014, steps=3, stuff=AMBER)
        dents(cover, 3, 0.010, 0.2)
    crumpled((0.1, 0.012, 0.42), 0.20, 4, PAPER)

with asset("mess-2", triangles=6000):
    rng = random.Random(5)
    grate = box((0.80, 0.030, 0.66), at=(-0.25, 0.055, 0.05), turn=(3, 24, -4), round=0.006, stuff=WORN)
    dents(grate, 2, 0.030, 0.4)
    for i in range(16):
        x, z, own = rng.uniform(-0.9, 0.9), rng.uniform(-0.7, 0.7), rng.uniform(0.02, 0.07)
        chip = box((own * 2, own * 0.5, own * 1.2), at=(x, own * 0.3, z), turn=(rng.uniform(-12, 12), rng.uniform(0, 180), rng.uniform(-12, 12)), round=0.003, stuff=rng.choice((WORN, GREY, DARK, SHELL)))
    limb((0.20, 0.030, -0.45), (0.78, 0.026, 0.12), 0.024, 0.024, stuff=STEEL)
    limb((0.35, 0.020, 0.50), (0.56, 0.020, 0.28), 0.013, 0.010, stuff=STEEL)
    tube(0.040, 0.13, at=(-0.62, 0.040, -0.45), along="X", sides=24, round=0.006, stuff=RED)
    crumpled((0.45, 0.012, 0.58), 0.21, 1, PAPER)
    crumpled((-0.70, 0.012, 0.52), 0.19, 6, PAPER)
    hose([(-0.9, 0.012, -0.2), (-0.5, 0.014, -0.55), (0.1, 0.012, -0.35), (0.5, 0.014, -0.62), (0.95, 0.012, -0.5)], 0.011, sides=10, stuff=RUBBER)

with asset("mess-3", triangles=6000):
    # Somebody has slept or bled here: a blanket, a bag, tins.
    rng = random.Random(9)
    sheet = box((1.25, 0.03, 0.72), at=(0, 0.035, 0), turn=(0, 12, 0), round=0.010, steps=2, stuff=SAND)
    rough_up(sheet, 0.045, 0.22, seed=3, levels=5, detail=2)
    for x, z, stuff, lies in ((0.72, 0.30, RED, False), (0.80, -0.15, STEEL, True), (-0.78, 0.40, BLUE, True), (0.62, 0.46, STEEL, False)):
        can = tube(0.034, 0.115, at=(x, 0.036 if lies else 0.058, z), along="X" if lies else "Y", sides=24, round=0.005, stuff=stuff)
        dents(can, int(x * 10) + 11, 0.004, 0.04)
    for i in range(3):
        crumpled((rng.uniform(-0.8, 0.8), 0.012, -0.55 + i * 0.09), 0.17, i + 2, PAPER)

with asset("torn-cable", triangles=2500):
    # Its bare end stands up at the middle.
    points = [(0, 0.22, 0), (0.05, 0.13, 0.01), (0.17, 0.045, 0.04), (0.42, 0.028, 0.18), (0.75, 0.028, 0.10), (1.05, 0.028, -0.16), (1.45, 0.028, -0.12), (1.85, 0.028, 0.16), (2.2, 0.028, 0.18)]
    hose(points, 0.027, sides=16, stuff=AMBER, smooth=8)
    for i in range(8):
        a = math.tau * i / 8
        horn([(math.cos(a) * 0.010, 0.20, math.sin(a) * 0.010), (math.cos(a) * 0.022, 0.26, math.sin(a) * 0.022), (math.cos(a) * (0.05 + 0.02 * (i % 3)), 0.29 + 0.02 * (i % 2), math.sin(a) * 0.05)], 0.0055, tip=0.003, sides=8, stuff=COPPER)
    ring(0.028, 0.006, at=(0, 0.215, 0), turn=(8, 0, 20), sides=20, stuff=RUBBER)
