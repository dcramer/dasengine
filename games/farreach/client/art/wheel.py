"""The wheel of a rover. Its middle is at 0 0 0."""

from das_art import *

SHELL = paint((0.34, 0.36, 0.39), rough=0.42, wear=0.5, dirt=0.6)
DARK = paint((0.045, 0.049, 0.056), rough=0.45, wear=0.5, dirt=0.6)
BAND = paint((0.68, 0.24, 0.030), wear=0.6, dirt=0.6)
STEEL = bare((0.45, 0.45, 0.47), rough=0.28)
BURNT = bare((0.24, 0.19, 0.17), rough=0.36, dirt=0.6)
SIDES = (-1, 1)

# The wheel of a rover, 1.5 metres high: a tyre of woven steel with rubber blocks, and a dished rim with the motor in it.
# Its axle goes along X, and it is the same from both sides, because it can be put on either.
TYRE = plastic((0.030, 0.029, 0.028), rough=0.82, dirt=0.75)
wear_size(1.2)
with asset("wheel", triangles=9000):
    lying = (0, 0, 90)
    # The carcass, with round shoulders.
    lathe([(0.46, -0.19), (0.50, -0.215), (0.60, -0.222), (0.665, -0.205), (0.700, -0.155), (0.712, -0.06), (0.712, 0.06), (0.700, 0.155), (0.665, 0.205), (0.60, 0.222), (0.50, 0.215), (0.46, 0.19), (0.46, -0.19)], turn=lying, sides=72, round=0.012, stuff=TYRE)
    # Blocks that dig in: two rows, set against each other like arrow heads.
    for i in range(22):
        for side in SIDES:
            a = 360 * (i + (0.5 if side > 0 else 0.0)) / 22
            out = turned((0, 1, 0), (a, 0, 0))
            box((0.215, 0.052, 0.092), at=out * 0.722 + Vector((side * 0.105, 0, 0)), turn=(a, side * 17, 0), round=0.012, steps=3, stuff=TYRE, taper=(0.82, 0.82))
            box((0.040, 0.13, 0.070), at=out * 0.655 + Vector((side * 0.214, 0, 0)), turn=(a, 0, side * 12), round=0.012, stuff=TYRE)
    with skin("rim"):
        for side in SIDES:
            turn = (0, 0, -90 * side)
            # Its edge, the dish that goes in, and the hub that comes out again.
            lathe([(0.475, 0.12), (0.500, 0.180), (0.485, 0.212), (0.462, 0.205), (0.445, 0.150), (0.400, 0.105), (0.250, 0.085), (0.205, 0.105), (0.190, 0.165), (0.150, 0.190), (0, 0.190)], turn=turn, sides=64, round=0.006, stuff=SHELL)
            face = lambda y, z, x: Vector((side * x, y, z))
            for i in range(8):
                a = math.radians(45 * i + 22.5)
                y, z = math.cos(a), math.sin(a)
                # Spokes with a hole between each two.
                limb(face(y * 0.19, z * 0.19, 0.125), face(y * 0.435, z * 0.435, 0.150), 0.034, 0.026, sides=16, stuff=DARK)
                b = a + math.radians(22.5)
                tube(0.052, 0.016, at=face(math.cos(b) * 0.320, math.sin(b) * 0.320, 0.098), along="X", sides=32, round=0.004, stuff=BURNT)
            for i in range(10):
                a = math.radians(36 * i)
                lathe([(0.017, 0), (0.017, 0.012), (0.011, 0.018), (0, 0.018)], at=face(math.cos(a) * 0.155, math.sin(a) * 0.155, 0.170), turn=turn, sides=6, round=0.002, stuff=STEEL)
            lathe([(0.105, 0), (0.105, 0.022), (0.090, 0.036), (0, 0.040)], at=face(0, 0, 0.186), turn=turn, sides=48, round=0.005, stuff=BAND)
            ring(0.472, 0.010, at=face(0, 0, 0.196), turn=(0, 0, 90), sides=64, stuff=STEEL)
