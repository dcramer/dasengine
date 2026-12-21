"""The low ways that only the small fit through: 2 m wide, 1.2 m high, in pieces of 2 m along Z with their middle at 0. What is
here lines the inside of a solid box, so nothing stands out by more than a hand. The brood knows them better than anybody."""

import random

from das_art import *
from das_growth import blisters, muscles, surface, veins

SHEET = bare((0.30, 0.31, 0.32), rough=0.42, dirt=0.75, brushed="Z")
OLD = paint((0.16, 0.18, 0.18), rough=0.55, wear=0.6, dirt=0.85)
RIB = paint((0.055, 0.060, 0.066), rough=0.5, wear=0.6, dirt=0.7)
AMBER = paint((0.62, 0.27, 0.03), rough=0.55, wear=0.7, dirt=0.75)
COPPER = bare((0.50, 0.27, 0.13), rough=0.35, dirt=0.6)
RUBBER = plastic((0.022, 0.022, 0.024), rough=0.7)
GRATE = bare((0.17, 0.17, 0.18), rough=0.45, dirt=0.7)
FLESH = hide((0.150, 0.026, 0.028), under=(0.22, 0.050, 0.034), scale=0.030, wet=1.0, veins=1.0, spots=(0.080, 0.016, 0.022))
SPOT = light((1.0, 0.42, 0.10), 0.9)
SIDES = (-1, 1)

wear_size(1.2)


def sheet(at, wide, long, turn, seed):
    """Thin metal with a cross pressed into it, so that it does not hum. `turn` tips it from the floor up to a wall."""
    def build(form):
        count, down = 24, 24
        rng = random.Random(seed)
        tilt = rng.uniform(-0.004, 0.004)
        rows = []
        for i in range(count + 1):
            u = i / count * 2 - 1
            row = []
            for k in range(down + 1):
                v = k / down * 2 - 1
                high = 0.020 * (1 - max(abs(u), abs(v))) + tilt * u * v
                row.append(form.verts.new((u * wide / 2, high, v * long / 2)))
            rows.append(row)
        for i in range(count):
            for k in range(down):
                form.faces.new((rows[i][k], rows[i][k + 1], rows[i + 1][k + 1], rows[i + 1][k]))

    from das_art import _mesh, _new, _place
    thing = _place(_new(_mesh(build), SHEET, None, "sheet"), at, turn)
    thicker = thing.modifiers.new("thick", "SOLIDIFY")
    thicker.thickness, thicker.offset = 0.006, 0
    return thing


def shaft(seed):
    """What every piece has: sheets, a frame at each metre with bolts, and a floor of grating."""
    rng = random.Random(seed)
    for z in (-0.5, 0.5):
        for side in SIDES:
            rough_up(sheet((side * 0.985, 0.60, z), 1.14, 0.96, (0, 0, side * 90), seed + int(z * 2) + side), 0.006, 0.35, seed=seed + side)
        rough_up(sheet((0, 1.185, z), 1.94, 0.96, (180, 0, 0), seed + 7), 0.007, 0.40, seed=seed + 3)
    for z in (-1.0, 0.0):
        with_ = [(-1.0, 0.0), (-0.945, 0.0), (-0.945, 1.075), (-0.875, 1.145), (0.875, 1.145), (0.945, 1.075), (0.945, 0.0), (1.0, 0.0), (1.0, 1.2), (-1.0, 1.2)]
        rib = plate(with_, 0.055, at=(0, 0, z + 0.028), along="Z", round=0.006, stuff=RIB)
        bolts([(side * 0.915, 1.100, z) for side in SIDES] + [(side * 0.972, y, z) for side in SIDES for y in (0.18, 0.50, 0.82)] + [(x, 1.172, z) for x in (-0.6, -0.2, 0.2, 0.6)],
              (0, 0, -1), on=rib, size=0.016)
        # A seal between the pieces, which has come loose here and there.
        for side in SIDES:
            pipe([(side * 0.950, 0.05, z + 0.062), (side * (0.950 - rng.uniform(0, 0.02)), 0.55, z + 0.066), (side * 0.948, 1.05, z + 0.062)], 0.008, stuff=RUBBER)
    for z in (-0.75, -0.25, 0.25, 0.75):
        # Bars across, on two rails. They are flat, so claws do not catch.
        box((1.86, 0.010, 0.020), at=(0, 0.012, z), round=0.002, stuff=GRATE)
    for i in range(31):
        x = -0.90 + i * 0.06
        box((0.007, 0.018, 1.99), at=(x, 0.010, 0), round=0.0015, steps=1, stuff=GRATE)


with asset("duct-1", triangles=5200):
    shaft(3)
    # Cables in a corner, held by clips, and one that has slipped out.
    for i, (x, y, thick, stuff) in enumerate(((-0.905, 1.020, 0.022, RUBBER), (-0.870, 1.065, 0.017, COPPER), (-0.825, 1.095, 0.020, RUBBER), (-0.780, 1.110, 0.012, AMBER))):
        sag = 0.012 + i * 0.006
        pipe([(x, y, -1.0), (x + 0.004, y - sag, -0.5), (x, y, 0.0), (x - 0.004, y - sag * 1.6, 0.5), (x, y, 1.0)], thick, bend=0.3, stuff=stuff)
    for z in (-0.96, 0.04):
        box((0.22, 0.018, 0.035), at=(-0.862, 1.098, z), turn=(0, 0, 38), round=0.004, stuff=RIB)
    # A box with a small lamp that never goes out.
    case = box((0.060, 0.150, 0.300), at=(0.950, 0.780, -0.50), round=0.010, stuff=AMBER)
    bolts([(0.919, 0.780 + y, -0.50 + z) for y in (-0.055, 0.055) for z in (-0.125, 0.125)], (-1, 0, 0), on=case, size=0.012)
    with skin("lamp"):
        box((0.012, 0.030, 0.170), at=(0.918, 0.780, -0.50), round=0.004, stuff=SPOT)
    louvres((0.955, 0.52, 0.50), (-1, 0, 0), 0.62, 7, apart=0.055, stuff=RIB)

with asset("duct-2", triangles=7000):
    shaft(11)
    # A pipe with lagging that has torn, and what grows out of it.
    pipe([(0.880, 1.040, -1.0), (0.880, 1.040, 1.0)], 0.050, sides=20, stuff=OLD)
    for z in (-0.62, 0.40):
        ring(0.054, 0.012, at=(0.880, 1.040, z), turn=(90, 0, 0), stuff=COPPER)
    with skin("flesh"):
        rng = random.Random(5)
        strands = []
        for i in range(13):
            side = -1 if i % 3 else 1
            y = rng.uniform(0.05, 1.05)
            points = [(side * 0.955, y, -1.02)]
            for k in range(1, 7):
                y = min(max(y + rng.uniform(-0.18, 0.18), 0.03), 1.12)
                inward = 0.955 - (0.05 if y > 1.02 else 0.0) - rng.uniform(0, 0.012)
                points.append((side * inward, y, -1.02 + k * 0.34))
            strands.append(pipe(points, rng.uniform(0.010, 0.030), bend=0.14, sides=12))
        for i in range(8):
            x, z = rng.uniform(-0.8, 0.8), rng.uniform(-0.9, 0.9)
            strands.append(pipe([(-0.95, 1.10, z), (x * 0.5 - 0.3, 1.150, z + rng.uniform(-0.2, 0.2)), (x, 1.160, z + rng.uniform(-0.3, 0.3)), (0.95, 1.12, z + rng.uniform(-0.3, 0.3))], rng.uniform(0.008, 0.022), bend=0.16, sides=12))
        for i in range(5):
            x, z = rng.uniform(-0.7, 0.7), rng.uniform(-0.8, 0.8)
            strands.append(limb((x, 1.17, z), (x + 0.01, 1.17 - rng.uniform(0.05, 0.16), z), 0.020, 0.004, sides=10))
        rough_up(merge(strands, soft=0.010, voxel=0.009, stuff=FLESH), 0.004, 0.030, seed=5)

# One step of the stairs in the forum, 2 m wide, 0.2 m high and 0.36 m deep, with its foot at 0. It is climbed from either side.
with asset("step", triangles=1500):
    tray = box((1.96, 0.030, 0.35), at=(0, 0.172, 0), round=0.004, stuff=GRATE)
    for i in range(29):
        # What feet hold on to.
        box((0.030, 0.007, 0.250), at=(-0.91 + i * 0.065, 0.1895, 0), round=0.003, stuff=SHEET)
    for side in SIDES:
        nose = box((1.98, 0.036, 0.046), at=(0, 0.180, side * 0.157), round=0.008, stuff=AMBER)
        bolts([(x, 0.180, side * 0.180) for x in (-0.86, -0.43, 0.0, 0.43, 0.86)], (0, 0, side), on=nose, size=0.011)
        # A part of the beam that carries all of them. The next step up is 0.35 m towards -Z and 0.2 m higher.
        rise, half = 0.2 / 0.35, 0.180
        beam = plate([(-half, 0.115 + half * rise), (half, 0.115 - half * rise), (half, -0.135 - half * rise), (-half, -0.135 + half * rise)], 0.030,
                     at=(side * 0.985, 0, 0), along="X", round=0.003, stuff=RIB)
        bolts([(side * 1.0, 0.06 - z * rise, z) for z in (-0.10, 0.10)], (side, 0, 0), on=beam, size=0.020)
        box((0.050, 0.110, 0.30), at=(side * 0.945, 0.095, 0), round=0.006, stuff=OLD)
    box((1.88, 0.050, 0.060), at=(0, 0.130, 0), round=0.006, stuff=OLD)
    with skin("lamp"):
        for side in SIDES:
            box((1.30, 0.010, 0.012), at=(0, 0.150, side * 0.166), round=0.002, stuff=SPOT)
