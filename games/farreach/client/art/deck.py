"""What stands on the deck of a station: masts with lights, railings, tanks, an antenna, a power unit, and wings that turn the
light of the sun into power. All stand on y = 0. The game shows them by their names, see `Fitting` in the shared rules."""

from das_art import *

WHITE = paint((0.66, 0.66, 0.64), rough=0.42, wear=0.45, dirt=0.55, primer=(0.30, 0.28, 0.26))
GREY = paint((0.20, 0.21, 0.23), rough=0.50, wear=0.45, dirt=0.50)
ORANGE = paint((0.72, 0.21, 0.045), rough=0.44, wear=0.45, dirt=0.50)
YELLOW = paint((0.74, 0.50, 0.05), rough=0.46, wear=0.60, dirt=0.55)
STEEL = bare((0.48, 0.48, 0.50), rough=0.32)
DARK = plastic((0.030, 0.032, 0.036), rough=0.60)
RUBBER = plastic((0.018, 0.018, 0.020), rough=0.80)
CELLS = glass((0.012, 0.022, 0.060), rough=0.12, metal=0.4)
LAMP = light((1.0, 0.86, 0.66))
SIGNAL = light((0.35, 0.80, 1.0))
SIDES = (1, -1)

wear_size(1.6)


def foot(x, z, wide=0.34):
    """A plate that is bolted to the deck."""
    base = box((wide, 0.030, wide), at=(x, 0.015, z), round=0.006, stuff=STEEL)
    far = wide * 0.38
    bolts([(x + a * far, 0.030, z + b * far) for a in SIDES for b in SIDES], (0, 1, 0), on=base, size=0.020)
    return base


with asset("mast", triangles=9000):
    foot(0, 0, 0.42)
    lathe([(0.115, 0.0), (0.115, 0.10), (0.080, 0.16), (0.062, 0.24), (0.050, 3.55), (0.0, 3.55)], at=(0, 0.03, 0), sides=28, stuff=GREY)
    for i in range(4):
        turn = (0, i * 90, 0)
        plate([(0.06, 0.03), (0.17, 0.03), (0.17, 0.06), (0.06, 0.26)], 0.012, turn=turn, stuff=GREY)
    band(0.066, 0.20, 0.004, at=(0, 1.20, 0), stuff=YELLOW)
    # The box with the switch, and a cable that goes up from it.
    cabinet = box((0.19, 0.30, 0.13), at=(0, 1.62, 0.115), round=0.014, steps=3, stuff=WHITE)
    groove([(-0.075, 1.50, 0.180), (0.075, 1.50, 0.180)], (0, 0, 1), on=cabinet, wide=0.004, deep=0.004)
    bolts([(x * 0.075, y, 0.180) for x in SIDES for y in (1.54, 1.74)], (0, 0, 1), on=cabinet, size=0.009, kind="socket")
    box((0.045, 0.012, 0.006), at=(0.03, 1.70, 0.181), round=0.002, stuff=SIGNAL)
    hose([(0.05, 1.76, 0.11), (0.05, 1.90, 0.10), (0.02, 2.05, 0.068), (0.02, 3.30, 0.060), (0.0, 3.48, 0.02)], 0.012, stuff=RUBBER)
    for y in (2.2, 2.65, 3.1):
        band(0.060, 0.030, 0.006, at=(0, y, 0), stuff=STEEL)
    # Two floodlights on a bar.
    with skin("head"):
        tube(0.034, 1.02, at=(0, 3.62, 0), along="X", stuff=GREY)
        tube(0.075, 0.13, at=(0, 3.60, 0), stuff=STEEL)
        for x in SIDES:
            for side in SIDES:
                box((0.012, 0.17, 0.05), at=(x * 0.34 + side * 0.165, 3.665, -0.03), turn=(-32, 0, 0), round=0.004, stuff=STEEL)
            shell = box((0.30, 0.215, 0.125), at=(x * 0.34, 3.72, -0.075), turn=(-32, 0, 0), round=0.022, steps=3, stuff=GREY)
            face = turned((0, 0, -1), (-32, 0, 0))
            for i in range(6):
                back = turned((0, 0, 0.072), (-32, 0, 0))
                box((0.012, 0.19, 0.05), at=(x * 0.34 - 0.11 + i * 0.044, 3.72 + back[1], -0.075 + back[2]), turn=(-32, 0, 0), round=0.003, stuff=GREY)
            front = [face[i] * 0.061 for i in range(3)]
            box((0.255, 0.170, 0.012), at=(x * 0.34, 3.72 + front[1], -0.075 + front[2]), turn=(-32, 0, 0), round=0.003, stuff=LAMP)
            for y in SIDES:
                rim = turned((0, y * 0.096, -0.068), (-32, 0, 0))
                box((0.29, 0.022, 0.020), at=(x * 0.34, 3.72 + rim[1], -0.075 + rim[2]), turn=(-32, 0, 0), round=0.005, stuff=DARK)
        tube(0.007, 0.60, at=(0, 3.92, 0), stuff=DARK)
        ball((0.05, 0.05, 0.05), at=(0, 4.23, 0), stuff=ORANGE)

with asset("rail", triangles=4200):
    # Two metres of it, from -1 to 1. The outside is at -Z.
    for x in (-0.985, 0.0):
        foot(x, 0, 0.16)
        tube(0.024, 1.03, at=(x, 0.545, 0), stuff=YELLOW)
        ball((0.056, 0.056, 0.056), at=(x, 1.06, 0), stuff=YELLOW)
    for y, thick in ((1.055, 0.024), (0.60, 0.017)):
        tube(thick, 2.0, at=(0, y, 0), along="X", round=0.001, stuff=YELLOW)
    kick = box((1.99, 0.13, 0.008), at=(0, 0.095, -0.028), round=0.002, stuff=GREY)
    bolts([(x, 0.095, -0.024) for x in (-0.93, -0.08, 0.08, 0.93)], (0, 0, 1), on=kick, size=0.014)
    for x in (-0.985, 0.0):
        for y in (0.60, 1.055):
            weld([(x - 0.026, y - 0.02, 0.018), (x, y - 0.027, 0.022), (x + 0.026, y - 0.02, 0.018)], on=kick, thick=0.005, stuff=STEEL)

with asset("tanks", triangles=20000):
    # Two tanks side by side in a cradle, 3.4 m long.
    for x in SIDES:
        with skin("tank"):
            shell = lathe([(0.0, 0.0), (0.26, 0.035), (0.44, 0.13), (0.52, 0.28), (0.54, 0.42), (0.54, 2.88), (0.52, 3.02), (0.44, 3.17), (0.26, 3.265), (0.0, 3.30)],
                          at=(x * 0.60, 0.80, -1.65), turn=(90, 0, 0), sides=64, stuff=WHITE)
            for z in (-1.02, 0.0, 1.02):
                band(0.545, 0.075, 0.010, at=(x * 0.60, 0.80, z), turn=(90, 0, 0), sides=64, stuff=STEEL)
            weld([(x * 0.60 + 0.541 * math.cos(i * math.tau / 40), 0.80 + 0.541 * math.sin(i * math.tau / 40), -0.52) for i in range(41)], on=shell, thick=0.008, stuff=STEEL)
            words("OXYGEN" if x > 0 else "FUEL", at=(x * 1.142, 0.88, 0.48 if x > 0 else 0.50), facing=(x, 0, 0), on=shell, high=0.15, color=(0.65, 0.16, 0.03))
            # The far end: a flange with a blind lid, a glass that shows how full it is, a seam all round, and a plate with small print.
            lathe([(0.17, 0), (0.17, 0.05), (0.20, 0.05), (0.20, 0.080), (0.06, 0.090), (0.0, 0.090)], at=(x * 0.60, 0.80, 1.625), turn=(90, 0, 0), sides=36, stuff=GREY)
            for i in range(8):
                a = (i + 0.5) * math.tau / 8
                tube(0.014, 0.05, at=(x * 0.60 + 0.178 * math.cos(a), 0.80 + 0.178 * math.sin(a), 1.705), along="Z", sides=6, stuff=STEEL)
            ring(0.541, 0.007, at=(x * 0.60, 0.80, 1.22), turn=(90, 0, 0), stuff=STEEL)
            for y in (0.58, 1.02):
                box((0.05, 0.05, 0.12), at=(x * 0.60 + x * 0.30, y, 1.545), round=0.008, stuff=STEEL)
            tube(0.018, 0.46, at=(x * 0.90, 0.80, 1.605), sides=20, stuff=glass())
            tube(0.010, 0.30, at=(x * 0.90, 0.72, 1.622), sides=12, stuff=SIGNAL)
            # Hoops to lift it by.
            for z in (-0.76, 0.86):
                hose([(x * 0.60 - 0.07, 1.335, z), (x * 0.60 - 0.06, 1.41, z), (x * 0.60 + 0.06, 1.41, z), (x * 0.60 + 0.07, 1.335, z)], 0.014, stuff=STEEL)
            # A manhole on top.
            lathe([(0.15, 0), (0.15, 0.05), (0.19, 0.05), (0.19, 0.085), (0.0, 0.095)], at=(x * 0.60, 1.325, 0.50), sides=36, stuff=GREY)
            bolts([(x * 0.60 + 0.168 * math.cos(a * math.tau / 10), 1.411, 0.50 + 0.168 * math.sin(a * math.tau / 10)) for a in range(10)], (0, 1, 0), on=shell, size=0.018)
    with skin("frame"):
        for z in (-1.02, 1.02):
            saddle = plate([(-1.18, 0.03), (1.18, 0.03), (1.18, 0.62), (1.10, 0.62), (0.98, 0.42), (0.78, 0.29), (0.60, 0.25), (0.42, 0.29), (0.22, 0.42), (0.10, 0.62),
                            (-0.10, 0.62), (-0.22, 0.42), (-0.42, 0.29), (-0.60, 0.25), (-0.78, 0.29), (-0.98, 0.42), (-1.10, 0.62), (-1.18, 0.62)], 0.09, at=(0, 0, z), stuff=ORANGE)
            for x in (-1.0, 0.0, 1.0):
                foot(x, z, 0.26)
        for x in SIDES:
            box((0.09, 0.10, 2.04), at=(x * 1.05, 0.12, 0), round=0.010, stuff=ORANGE)
        # Pipes and valves in front.
        for x in SIDES:
            hose([(x * 0.60, 0.80, -1.62), (x * 0.60, 0.80, -1.80), (x * 0.60, 0.62, -1.86), (x * 0.60, 0.40, -1.84), (x * 0.40, 0.34, -1.82), (x * 0.12, 0.34, -1.82)], 0.036, sides=18, stuff=STEEL)
            lathe([(0.075, 0), (0.075, 0.03), (0.050, 0.03), (0.050, 0.07), (0.0, 0.07)], at=(x * 0.60, 0.80, -1.62), turn=(-90, 0, 0), sides=28, stuff=GREY)
            tube(0.055, 0.12, at=(x * 0.60, 0.56, -1.86), stuff=GREY)
            ring(0.080, 0.010, at=(x * 0.60, 0.56, -1.965), turn=(90, 0, 0), stuff=ORANGE)
            tube(0.012, 0.11, at=(x * 0.60, 0.56, -1.91), along="Z", stuff=STEEL)
            for turn in (0, 90):
                box((0.150, 0.012, 0.010), at=(x * 0.60, 0.56, -1.965), turn=(0, 0, turn), round=0.003, stuff=ORANGE)
        dial = box((0.24, 0.30, 0.12), at=(0, 0.40, -1.80), round=0.016, steps=3, stuff=GREY)
        for x in SIDES:
            lathe([(0.044, 0), (0.044, 0.020), (0.036, 0.020), (0.036, 0.012), (0.0, 0.012)], at=(x * 0.058, 0.46, -1.86), turn=(-90, 0, 0), sides=28, stuff=STEEL)
            box((0.004, 0.030, 0.003), at=(x * 0.058, 0.468, -1.875), turn=(0, 0, x * 35), round=0.001, stuff=ORANGE)
        box((0.10, 0.030, 0.008), at=(0, 0.34, -1.862), round=0.003, stuff=SIGNAL)

with asset("dish", triangles=22000):
    foot(0, 0, 0.90)
    lathe([(0.34, 0), (0.34, 0.12), (0.24, 0.20), (0.20, 0.30), (0.20, 1.10), (0.25, 1.16), (0.25, 1.30), (0.0, 1.30)], at=(0, 0.03, 0), sides=40, stuff=WHITE)
    door = box((0.22, 0.46, 0.03), at=(0, 0.72, -0.195), round=0.010, stuff=GREY)
    bolts([(x * 0.09, y, -0.210) for x in SIDES for y in (0.53, 0.91)], (0, 0, -1), on=door, size=0.012)
    for x in SIDES:
        plate([(-0.17, 1.30), (0.17, 1.30), (0.12, 1.86), (0.05, 1.95), (-0.05, 1.95), (-0.12, 1.86)], 0.05, at=(x * 0.21, 0, 0), along="X", stuff=GREY)
        tube(0.075, 0.09, at=(x * 0.245, 1.82, 0), along="X", stuff=STEEL)
    box((0.34, 0.26, 0.42), at=(0, 1.82, 0.08), turn=(28, 0, 0), round=0.030, steps=3, stuff=WHITE)
    # The bowl looks up and to the front.
    tilt = (-62, 0, 0)

    def on_bowl(x, y, z):
        v = turned((x, y, z), tilt)
        return (v[0], 1.90 + v[1], -0.13 + v[2])

    with skin("bowl"):
        inside = [(r, 0.30 * (r / 1.45) ** 2 * 1.45) for r in (0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.45)]
        lathe(inside + [(1.475, 0.435), (1.475, 0.405)] + [(r, y - 0.035) for r, y in reversed(inside[:-1])], at=on_bowl(0, 0.05, 0), turn=tilt, sides=72, stuff=WHITE)
        for i in range(12):
            a = i * math.tau / 12
            points = [(r * math.cos(a), 0.05 + 0.30 * (r / 1.45) ** 2 * 1.45 - 0.055, r * math.sin(a)) for r in (0.22, 0.55, 0.9, 1.2, 1.42)]
            hose([on_bowl(*p) for p in points], 0.016, sides=8, stuff=GREY)
            # In front the sheets overlap a little, with rivets on both sides of each seam.
            face = [on_bowl(r * math.cos(a), 0.0525 + 0.30 * (r / 1.45) ** 2 * 1.45, r * math.sin(a)) for r in (0.24, 0.5, 0.75, 1.0, 1.25, 1.44)]
            hose(face, 0.007, sides=8, stuff=STEEL)
            for r in (0.35, 0.55, 0.75, 0.95, 1.15, 1.35):
                for off in SIDES:
                    b = a + off * 0.030 / r
                    ball((0.022, 0.010, 0.022), at=on_bowl(r * math.cos(b), 0.053 + 0.30 * (r / 1.45) ** 2 * 1.45, r * math.sin(b)), turn=tilt, sides=10, stuff=STEEL)
        for r in (0.24, 0.82):
            ring(r, 0.007, at=on_bowl(0, 0.0525 + 0.30 * (r / 1.45) ** 2 * 1.45, 0), turn=tilt, stuff=STEEL)
        lathe([(0.20, 0), (0.20, 0.018), (0.09, 0.030), (0.06, 0.16), (0.035, 0.18), (0, 0.18)], at=on_bowl(0, 0.055, 0), turn=tilt, sides=36, stuff=GREY)
        ring(0.62, 0.016, at=on_bowl(0, 0.05 + 0.079 - 0.06, 0), turn=tilt, stuff=GREY)
        for i in range(3):
            a = i * math.tau / 3 + 0.5
            hose([on_bowl(1.30 * math.cos(a), 0.39, 1.30 * math.sin(a)), on_bowl(0.05 * math.cos(a), 1.12, 0.05 * math.sin(a))], 0.013, sides=10, stuff=STEEL)
        lathe([(0.0, 0), (0.085, 0.01), (0.10, 0.05), (0.10, 0.17), (0.05, 0.22), (0.0, 0.22)], at=on_bowl(0, 1.05, 0), turn=tilt, sides=32, stuff=ORANGE)
    hose([(0.10, 1.70, 0.24), (0.14, 1.35, 0.36), (0.16, 0.90, 0.26), (0.18, 0.40, 0.24), (0.22, 0.10, 0.26)], 0.020, stuff=RUBBER)

with asset("power", triangles=15000):
    # A unit of 1.6 by 1.5 by 0.9 m that hums.
    body = box((1.60, 1.28, 0.90), at=(0, 0.78, 0), round=0.045, steps=4, stuff=WHITE)
    for x in SIDES:
        box((0.16, 0.14, 0.96), at=(x * 0.62, 0.07, 0), round=0.015, stuff=GREY)
    cut(body, box((0.70, 0.86, 0.10), at=(-0.36, 0.80, -0.45), round=0.02), round=0.008)
    for i in range(13):
        box((0.68, 0.012, 0.075), at=(-0.36, 0.41 + i * 0.065, -0.432), turn=(-34, 0, 0), round=0.003, stuff=GREY)
    door = box((0.62, 1.02, 0.03), at=(0.40, 0.78, -0.455), round=0.012, steps=3, stuff=WHITE)
    bolts([(0.40 + x * 0.275, y, -0.470) for x in SIDES for y in (0.33, 0.78, 1.23)], (0, 0, -1), on=door, size=0.014)
    box((0.030, 0.20, 0.035), at=(0.17, 0.76, -0.487), round=0.008, stuff=STEEL)
    cut(door, box((0.28, 0.17, 0.03), at=(0.44, 1.10, -0.470), round=0.008))
    box((0.265, 0.155, 0.012), at=(0.44, 1.10, -0.461), round=0.003, stuff=glass())
    for i in range(4):
        box((0.030, 0.030 + 0.022 * (i % 3), 0.003), at=(0.36 + i * 0.050, 1.065 + 0.011 * (i % 3), -0.4685), round=0.001, steps=1, stuff=SIGNAL)
    words("DANGER", at=(0.40, 0.55, -0.470), facing=(0, 0, -1), on=door, high=0.075, color=(0.65, 0.10, 0.03))
    for x in SIDES:
        with skin("top"):
            # A fan under a grid.
            lathe([(0.30, 0), (0.30, 0.09), (0.27, 0.11), (0.26, 0.10), (0.26, 0.0), (0.30, 0.0)], at=(x * 0.37, 1.42, 0), sides=44, stuff=GREY)
            tube(0.258, 0.01, at=(x * 0.37, 1.425, 0), stuff=DARK)
            for i in range(7):
                box((0.075, 0.006, 0.225), at=(x * 0.37 + 0.14 * math.sin(i * math.tau / 7), 1.452, 0.14 * math.cos(i * math.tau / 7)), turn=(0, i * 360 / 7, 24), round=0.002, stuff=STEEL)
            tube(0.055, 0.05, at=(x * 0.37, 1.455, 0), stuff=DARK)
            for far in (0.09, 0.155, 0.22):
                ring(far, 0.0045, at=(x * 0.37, 1.518, 0), stuff=STEEL)
            for turn in (0, 60, 120):
                box((0.56, 0.010, 0.010), at=(x * 0.37, 1.512, 0), turn=(0, turn, 0), round=0.004, stuff=STEEL)
        hose([(x * 0.52, 0.55, 0.44), (x * 0.52, 0.50, 0.56), (x * 0.50, 0.25, 0.60), (x * 0.40, 0.05, 0.66)], 0.034, sides=16, stuff=RUBBER)
        lathe([(0.065, 0), (0.065, 0.03), (0.045, 0.045), (0.045, 0.07), (0, 0.07)], at=(x * 0.52, 0.55, 0.445), turn=(90, 0, 0), sides=28, stuff=STEEL)
    # Behind: two hatches with air for the coils, a lock between them, and guards on all corners.
    for x in SIDES:
        hatch = recess(body, (0, 0, 1), (x * 0.36, 0.98, 0.45), 0.62, 0.68, deep=0.026, stuff=WHITE)
        bolts([(x * 0.36 + a * 0.25, 0.98 + b * 0.28, 0.433) for a in SIDES for b in SIDES], (0, 0, 1), on=hatch, size=0.013)
        louvres((x * 0.36, 1.06, 0.440), (0, 0, 1), 0.40, 7, apart=0.042, stuff=GREY)
        for y in (0.78, 1.18):
            tube(0.015, 0.12, at=(x * 0.665, y, 0.452), sides=20, stuff=STEEL)
        box((0.10, 0.045, 0.024), at=(x * 0.13, 0.98, 0.440), round=0.008, stuff=DARK)
        side = recess(body, (x, 0, 0), (x * 0.80, 0.86, 0.02), 0.62, 0.84, deep=0.026, stuff=WHITE)
        bolts([(x * 0.783, 0.86 + a * 0.36, 0.02 + b * 0.25) for a in SIDES for b in SIDES], (x, 0, 0), on=side, size=0.013)
        groove([(x * 0.783, 0.62, -0.22), (x * 0.783, 0.62, 0.26)], (x, 0, 0), on=side, wide=0.010, deep=0.006)
        hose([(x * 0.79, 0.98, -0.11), (x * 0.85, 0.96, -0.11), (x * 0.85, 0.96, 0.15), (x * 0.79, 0.98, 0.15)], 0.012, stuff=STEEL)
        for z in SIDES:
            corner((x * 0.80, 1.42, z * 0.45), 0.11, stuff=GREY)
    words("480 V  3~", at=(0.0, 0.47, 0.45), facing=(0, 0, 1), on=body, high=0.060, color=(0.65, 0.10, 0.03))
    band_at = box((1.612, 0.10, 0.912), at=(0, 0.22, 0), round=0.045, steps=4, stuff=ORANGE)

with asset("wing", triangles=16000):
    # Eight metres to +X, from its root at 0. The cells look up and to the front.
    tube(0.075, 7.9, at=(3.95, 0.9, 0), along="X", stuff=STEEL)
    lathe([(0.24, 0), (0.24, 0.10), (0.16, 0.16), (0.16, 0.42), (0.12, 0.46), (0, 0.46)], at=(0.0, 0.9, 0), turn=(0, 0, -90), sides=40, stuff=WHITE)
    foot(0.12, 0, 0.50)
    box((0.26, 0.80, 0.26), at=(0.12, 0.44, 0), round=0.020, stuff=GREY)
    tilt = (-38, 0, 0)
    for part in range(3):
        middle = 1.92 + part * 2.30
        with skin("cells"):
            for side in SIDES:
                near = turned((0, 0, side * 0.93), tilt)
                sheet = box((2.16, 0.035, 1.62), at=(middle, 0.9 + near[1], near[2]), turn=tilt, round=0.006, stuff=CELLS)
                up = turned((0, 1, 0), tilt)
                for i in range(1, 9):
                    offset = turned((0, 0.0175, 0), tilt)
                    x = middle - 1.08 + i * 0.24
                    a, b = turned((0, 0.0175, side * 0.93 - 0.80), tilt), turned((0, 0.0175, side * 0.93 + 0.80), tilt)
                    groove([(x, 0.9 + a[1], a[2]), (x, 0.9 + b[1], b[2])], up, on=sheet, wide=0.010, deep=0.004)
                for i in range(1, 7):
                    a = turned((0, 0.0175, side * 0.93 - 0.81 + i * 1.62 / 7), tilt)
                    groove([(middle - 1.07, 0.9 + a[1], a[2]), (middle + 1.07, 0.9 + a[1], a[2])], up, on=sheet, wide=0.010, deep=0.004)
        with skin("frame"):
            for side in SIDES:
                for end in SIDES:
                    edge = turned((0, 0, side * 0.93 + end * 0.825), tilt)
                    box((2.22, 0.060, 0.045), at=(middle, 0.9 + edge[1], edge[2]), turn=tilt, round=0.006, stuff=WHITE)
                    centre = turned((0, 0, side * 0.93), tilt)
                    box((0.045, 0.060, 1.69), at=(middle + end * 1.09, 0.9 + centre[1], centre[2]), turn=tilt, round=0.006, stuff=WHITE)
            for end in SIDES:
                box((0.05, 0.11, 3.40), at=(middle + end * 0.66, 0.9 + turned((0, -0.075, 0), tilt)[1], turned((0, -0.075, 0), tilt)[2]), turn=tilt, round=0.008, stuff=STEEL)
                tube(0.095, 0.12, at=(middle + end * 0.66, 0.9, 0), along="X", stuff=ORANGE)
