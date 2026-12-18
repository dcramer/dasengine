"""What closes a room: a sliding door, and the vent that fills it with air. The middle of each is at 0 0 0."""

from das_art import *

PALE = paint((0.60, 0.62, 0.64), rough=0.44, wear=0.45, dirt=0.40)
DARK = paint((0.050, 0.054, 0.062), rough=0.48, wear=0.45, dirt=0.45)
YELLOW = paint((0.66, 0.38, 0.045), rough=0.42, wear=0.60, dirt=0.55)
STEEL = bare((0.46, 0.46, 0.48), rough=0.28, brushed="Y")
RUBBER = plastic((0.024, 0.024, 0.026), rough=0.72)
GREEN = light((0.20, 1.0, 0.45))
SIDES = (-1, 1)

# One metre wide and two high. It is thin, so that it goes into the wall beside it.
wear_size(1.4)
with asset("door", triangles=6000):
    body = box((0.990, 1.990, 0.130), round=0.012, steps=3, stuff=PALE)
    for side in SIDES:
        z = side * 0.065
        for y, high in ((0.52, 0.66), (-0.46, 0.80)):
            cut(body, box((0.74, high, 0.040), at=(0, y, z), round=0.045), round=0.005)
            box((0.68, high - 0.06, 0.016), at=(0, y, side * 0.050), round=0.030, stuff=DARK)
            for i in range(3):
                box((0.50, 0.034, 0.022), at=(0, y + (i - 1) * high * 0.24, side * 0.060), round=0.010, stuff=PALE)
        # A band to push against, and the plate with the light.
        box((0.86, 0.090, 0.018), at=(0, 0.065, side * 0.070), round=0.006, stuff=YELLOW)
        tube(0.018, 0.30, at=(-0.36, 0.065, side * 0.102), along="Y", sides=20, round=0.004, stuff=STEEL)
        for y in (-0.06, 0.19):
            box((0.030, 0.026, 0.050), at=(-0.36, y, side * 0.084), round=0.005, stuff=STEEL)
        box((0.090, 0.150, 0.020), at=(0.37, 0.24, side * 0.070), round=0.008, stuff=DARK)
        box((0.050, 0.018, 0.008), at=(0.37, 0.275, side * 0.082), round=0.003, stuff=GREEN)
        bolts([(x * 0.445, y, z) for x in SIDES for y in (-0.92, -0.46, 0.16, 0.52, 0.92)], (0, 0, side), on=body, size=0.011)
    # What makes it tight.
    for x in SIDES:
        box((0.018, 1.96, 0.050), at=(x * 0.490, 0, 0), round=0.006, stuff=RUBBER)

wear_size(1.2)
with asset("vent", triangles=5000):
    body = box((0.494,) * 3, round=0.014, steps=3, stuff=PALE)
    for turn in ((0, 0, 0), (0, 90, 0), (0, 180, 0), (0, 270, 0), (90, 0, 0), (-90, 0, 0)):
        out = turned((0, 0, 1), turn)
        flat = (turn[0] + 90, turn[1], 0) if turn[0] == 0 else (turn[0] + 90, 0, 0)
        cut(body, lathe([(0, -0.045), (0.175, -0.045), (0.175, 0.045), (0, 0.045)], at=out * 0.247, turn=flat, sides=48), round=0.005)
        lathe([(0, -0.005), (0.172, -0.005), (0.172, 0.005), (0, 0.005)], at=out * 0.206, turn=flat, sides=48, stuff=DARK)
        lathe([(0.178, -0.012), (0.196, -0.012), (0.196, 0.010), (0.186, 0.016), (0.174, 0.010), (0.178, -0.012)], at=out * 0.244, turn=flat, sides=48, round=0.003, stuff=YELLOW)
        for i in range(5):
            x = (i - 2) * 0.062
            long = 2 * math.sqrt(0.168 ** 2 - x * x)
            box((0.012, long, 0.036), at=out * 0.232 + Vector(turned((x, 0, 0), turn)), turn=turn, round=0.003, stuff=STEEL)
