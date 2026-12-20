"""What machines and equipment carry, so that none is a bare box: cages of tube, packed bags, insulators, valves.
`from das_gear import *`. `games/lowlight/client/art/station.py` shows all of them."""

from das_art import *
from mathutils import Euler

IRON = bare((0.20, 0.20, 0.21), rough=0.36)
BLACK = plastic((0.022, 0.022, 0.024), rough=0.7)
WEB = cloth((0.028, 0.028, 0.026), dirt=0.5, thread=0.004)
CERAMIC = plastic((0.30, 0.085, 0.040), rough=0.16, dirt=0.4)
COPPER = bare((0.60, 0.27, 0.13), rough=0.30, dirt=0.5)


def cage(wide, low, high, deep, thick=0.022, middle=0.0, stuff=None):
    """Bent tube around a box, with clamps where it is held. `wide` and `deep` are from the middle, on the ground plan."""
    for side in (-1, 1):
        x = side * wide
        pipe([(x, low, middle - deep), (x, high, middle - deep), (x, high, middle + deep), (x, low, middle + deep)], thick, bend=0.11, stuff=stuff or IRON)
        for z in (-1, 1):
            for part in (0.12, 0.80):
                y = low + (high - low) * part
                tube(thick * 1.45, 0.05, at=(x, y, middle + z * deep), sides=24, round=0.004, stuff=IRON)
                box((0.05, 0.034, thick * 2.2), at=(x - side * 0.035, y, middle + z * deep), round=0.005, stuff=IRON)
            tube(thick * 1.9, 0.022, at=(x, low, middle + z * deep), sides=24, round=0.005, stuff=BLACK)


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
        clasp = box((0.016, 0.050, 0.060), round=0.004, stuff=IRON)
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


def valve(at, facing_turn, radius=0.095, stuff=None):
    """A valve that is turned by hand."""
    stuff = stuff or paint((0.42, 0.030, 0.022), wear=0.7, dirt=0.5)
    turn = Matrix.Translation(at) @ Euler([math.radians(v) for v in facing_turn]).to_matrix().to_4x4()
    parts = [ring(radius, 0.011, sides=48, stuff=stuff), tube(0.020, 0.035, sides=24, round=0.004, stuff=stuff), tube(0.011, 0.13, at=(0, -0.06, 0), sides=20, round=0.002, stuff=IRON)]
    for i in range(4):
        a = math.radians(45 + 90 * i)
        parts.append(limb((0, 0, 0), (math.sin(a) * radius, 0, math.cos(a) * radius), 0.0085, sides=12, stuff=stuff))
    bpy.context.view_layer.update()
    for part in parts:
        part.matrix_world = turn @ part.matrix_world
