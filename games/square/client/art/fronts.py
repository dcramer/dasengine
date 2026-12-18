"""Pieces for the fronts of old houses, one for each bay of 2.9 metres. The wall is at z = 0 and the street at -Z. The opening of
a window is 1.95 wide and 2.4 high and goes 0.38 deep, and that of a shop is 3.1 high. What takes a colour from the game: the
shutters, the wood of shops and doors."""

from das_art import *

wear_size(2.0)

STONE = keeps(up_close(stone((0.46, 0.42, 0.35), rough=0.82), "concrete"))
WHITE = keeps(paint((0.62, 0.60, 0.54), rough=0.45, wear=0.25, dirt=0.35))
WOOD = paint((0.60, 0.60, 0.58), rough=0.42, wear=0.35, dirt=0.45)
IRON = keeps(paint((0.018, 0.019, 0.021), rough=0.45, wear=0.25, dirt=0.5))
BRASS = bare((0.62, 0.47, 0.24), rough=0.28)
CURTAIN = keeps(light((0.60, 0.33, 0.14), 0.35))
WIDE, HIGH = 1.95, 2.40


def both(part):
    mirror(part)
    return part


def surround(high, sill=True):
    """The stone around an opening, with a key stone above and a sill on two brackets."""
    both(box((0.16, high + 0.02, 0.10), at=(WIDE / 2 + 0.06, high / 2, -0.035), round=0.008, stuff=STONE))
    both(box((0.05, high, 0.05), at=(WIDE / 2 - 0.01, high / 2, -0.060), round=0.006, stuff=STONE))
    # Blocks at the lintel, a little apart.
    for i in range(7):
        x = (i - 3) * 0.325
        box((0.315, 0.26 if i != 3 else 0.36, 0.115 if i != 3 else 0.17), at=(x, high + 0.12 + (0.03 if i == 3 else 0), -0.040), round=0.010, stuff=STONE)
    box((WIDE + 0.55, 0.055, 0.21), at=(0, high + 0.30, -0.085), round=0.012, stuff=STONE)
    box((WIDE + 0.44, 0.045, 0.14), at=(0, high + 0.255, -0.065), round=0.010, stuff=STONE)
    if sill:
        box((WIDE + 0.34, 0.085, 0.50), at=(0, 0.015, 0.085), round=0.014, steps=3, stuff=STONE)
        box((WIDE + 0.24, 0.035, 0.10), at=(0, -0.045, -0.085), round=0.010, stuff=STONE)
        for x in (1, -1):
            box((0.13, 0.17, 0.11), at=(x * 0.86, -0.145, -0.055), round=0.020, steps=3, stuff=STONE, taper=(1, 1.2))


def casements(high, bars=(0.36, 0.70)):
    """Two wings of wood with bars, deep in the wall."""
    z = 0.315
    for x, y, w, h in ((0, 0.075, WIDE, 0.09), (0, high - 0.035, WIDE, 0.08), (WIDE / 2 - 0.035, high / 2, 0.08, high), (-WIDE / 2 + 0.035, high / 2, 0.08, high)):
        box((w, h, 0.09), at=(x, y, z), round=0.006, stuff=WHITE)
    for x in (1, -1):
        middle, half = x * WIDE / 4, WIDE / 4 - 0.035
        for side in (1, -1):
            box((0.062, high - 0.15, 0.055), at=(middle + side * (half - 0.028), high / 2 + 0.02, z - 0.028), round=0.008, stuff=WHITE)
        for y in (0.150, high - 0.105):
            box((half * 2, 0.070, 0.053), at=(middle, y, z - 0.028), round=0.008, stuff=WHITE)
        for part in bars:
            box((half * 2, 0.030, 0.036), at=(middle, high * part, z - 0.024), round=0.006, stuff=WHITE)
        box((0.030, high - 0.2, 0.034), at=(middle, high / 2, z - 0.024), round=0.006, stuff=WHITE)
    box((0.050, high - 0.14, 0.030), at=(0, high / 2, z - 0.062), round=0.010, stuff=WHITE)
    tube(0.010, 0.12, at=(0.0, high * 0.45, z - 0.095), round=0.003, stuff=BRASS)


def curtains(high):
    """Hanging cloth with the light of the room behind it."""
    for x in (1, -1):
        points = [(x * (0.93 - i * 0.030), 0.345 + 0.014 * math.sin(i * 1.55)) for i in range(18)]
        outline = points + [(a, b + 0.006) for a, b in reversed(points)]
        cloth_ = plate(outline if x < 0 else outline[::-1], high - 0.14, at=(0, high / 2 + 0.02, 0), along="Y", round=0, stuff=CURTAIN)
    box((WIDE - 0.14, 0.20, 0.012), at=(0, high - 0.17, 0.338), round=0.003, stuff=CURTAIN)


def shutters(high):
    """Open, against the wall on both sides, with slats."""
    wide = 0.30
    with skin("shutter"):
        for side in (1, -1):
            middle = side * (WIDE / 2 + 0.17 + wide / 2)
            for x in (1, -1):
                box((0.060, high - 0.02, 0.042), at=(middle + x * (wide / 2 - 0.030), high / 2, -0.110), round=0.006, stuff=WOOD)
            for y in (0.045, high * 0.45, high - 0.050):
                box((wide, 0.085, 0.040), at=(middle, y, -0.110), round=0.006, stuff=WOOD)
            box((wide - 0.1, high - 0.1, 0.010), at=(middle, high / 2, -0.096), round=0, stuff=WOOD)
            for low, top in ((0.09, high * 0.45 - 0.045), (high * 0.45 + 0.045, high - 0.095)):
                many = int((top - low) / 0.052)
                for i in range(many):
                    box((wide - 0.115, 0.050, 0.009), at=(middle, low + (i + 0.5) * (top - low) / many, -0.115), turn=(38, 0, 0), round=0.002, steps=1, stuff=WOOD)
            for y in (0.30, high - 0.30):
                box((0.16, 0.032, 0.007), at=(middle - side * 0.065, y, -0.134), round=0.002, stuff=IRON)
                tube(0.013, 0.075, at=(middle - side * (wide / 2 + 0.008), y, -0.112), round=0.003, stuff=IRON)


def rail(high):
    """A low rail of bent iron before a tall window."""
    with skin("iron"):
        for y in (0.10, high):
            box((WIDE + 0.12, 0.022, 0.034), at=(0, y, -0.190), round=0.005, stuff=IRON)
        for x in (1, -1):
            for y in (0.10, high):
                box((0.022, 0.022, 0.19), at=(x * (WIDE / 2 + 0.05), y, -0.105), round=0.004, stuff=IRON)
        for i in range(15):
            x = (i - 7) * 0.142
            tube(0.0075, high - 0.10, at=(x, high / 2 + 0.05, -0.190), sides=12, round=0.002, stuff=IRON)
            if i % 2 == 0 and i < 14:
                ring(0.050, 0.0065, at=(x + 0.071, high * 0.58, -0.190), turn=(90, 0, 0), sides=28, stuff=IRON)


for name, lit, more, triangles in (("window", False, None, 2600), ("window-lit", True, None, 3000), ("shutters", False, shutters, 5200), ("shutters-lit", True, shutters, 5600), ("rail", False, rail, 5200), ("rail-lit", True, rail, 5600)):
    with asset(name, triangles=triangles):
        with skin("stone"):
            surround(HIGH)
        with skin("frame"):
            casements(HIGH)
            if lit:
                curtains(HIGH)
        if more is shutters:
            shutters(HIGH)
        elif more is rail:
            rail(0.62)

with asset("cornice", triangles=1600), skin("stone"):
    for y, high, out in ((0.02, 0.10, 0.10), (0.24, 0.06, 0.30), (0.31, 0.09, 0.44), (0.385, 0.06, 0.50)):
        box((2.905, high, out + 0.1), at=(0, y, -out / 2 + 0.05), round=0.012, steps=3, stuff=STONE)
    for i in range(12):
        box((0.115, 0.125, 0.17), at=((i - 5.5) * 0.2417, 0.145, -0.115), round=0.010, stuff=STONE)

with asset("ledge", triangles=500), skin("stone"):
    for y, high, out in ((0.0, 0.07, 0.10), (0.07, 0.08, 0.17), (0.125, 0.03, 0.20)):
        box((2.905, high, out + 0.1), at=(0, y, -out / 2 + 0.05), round=0.012, steps=3, stuff=STONE)

with asset("shop", triangles=5200):
    with skin("shutter"):
        # Panels below the window, posts, and a board for a name.
        box((WIDE, 0.62, 0.16), at=(0, 0.31, 0.24), round=0.008, stuff=WOOD)
        for i in range(3):
            x = (i - 1) * 0.62
            for dx, dy, w, h in ((0, 0.20, 0.52, 0.045), (0, -0.20, 0.52, 0.045), (0.24, 0, 0.045, 0.44), (-0.24, 0, 0.045, 0.44)):
                box((w, h, 0.030), at=(x + dx, 0.33 + dy, 0.155), round=0.009, stuff=WOOD)
        box((WIDE + 0.06, 0.050, 0.24), at=(0, 0.645, 0.215), round=0.010, stuff=WOOD)
        for x in (1, -1):
            box((0.20, 3.10, 0.30), at=(x * (WIDE / 2 + 0.02), 1.55, 0.09), round=0.012, stuff=WOOD)
            box((0.12, 2.10, 0.022), at=(x * (WIDE / 2 + 0.02), 1.72, -0.068), round=0.008, stuff=WOOD)
            box((0.25, 0.20, 0.36), at=(x * (WIDE / 2 + 0.02), 0.10, 0.07), round=0.012, stuff=WOOD)
            box((0.25, 0.42, 0.30), at=(x * (WIDE / 2 + 0.02), 3.20, 0.00), round=0.020, steps=3, stuff=WOOD, taper=(1, 1.3))
        box((WIDE + 0.24, 0.46, 0.14), at=(0, 3.22, -0.04), round=0.010, stuff=WOOD)
        box((WIDE + 0.55, 0.055, 0.34), at=(0, 3.475, -0.10), round=0.014, stuff=WOOD)
        for y in (3.055, 3.395):
            box((WIDE - 0.05, 0.022, 0.020), at=(0, y, -0.115), round=0.006, stuff=BRASS)
        for x in (-0.33, 0.33):
            box((0.055, 2.36, 0.075), at=(x, 1.84, 0.275), round=0.010, stuff=WOOD)
        box((WIDE, 0.055, 0.075), at=(0, 2.44, 0.275), round=0.010, stuff=WOOD)

with asset("door", triangles=5200):
    with skin("stone"):
        surround(3.00, sill=False)
        box((WIDE + 0.10, 0.15, 0.62), at=(0, 0.075, 0.02), round=0.014, stuff=STONE)
    with skin("shutter"):
        for x in (1, -1):
            middle, wide = x * 0.475, 0.93
            box((wide, 2.18, 0.060), at=(middle, 1.24, 0.300), round=0.006, stuff=WOOD)
            for y, h in ((0.48, 0.50), (1.12, 0.52), (1.88, 0.76)):
                for dx, dy, w, hh in ((0, h / 2, 0.66, 0.042), (0, -h / 2, 0.66, 0.042), (0.31, 0, 0.042, h), (-0.31, 0, 0.042, h)):
                    box((w, hh, 0.034), at=(middle + dx, y + dy, 0.262), round=0.010, stuff=WOOD)
                box((0.48, h - 0.17, 0.030), at=(middle, y, 0.262), round=0.012, stuff=WOOD)
        box((0.055, 2.18, 0.040), at=(0, 1.24, 0.255), round=0.010, stuff=WOOD)
        box((WIDE, 0.10, 0.12), at=(0, 2.375, 0.285), round=0.012, stuff=WOOD)
        for i in range(5):
            box((0.030, 0.56, 0.030), at=((i - 2) * 0.33, 2.70, 0.300), round=0.006, stuff=WOOD)
    with skin("iron"):
        for x in (1, -1):
            ball((0.075, 0.075, 0.060), at=(x * 0.075, 1.16, 0.205), stuff=BRASS)
            lathe([(0.045, 0), (0.045, 0.008), (0.020, 0.014), (0, 0.014)], at=(x * 0.075, 1.16, 0.250), turn=(-90, 0, 0), sides=28, stuff=BRASS)
            box((0.30, 0.050, 0.006), at=(x * 0.475, 0.75, 0.268), round=0.002, stuff=BRASS)
