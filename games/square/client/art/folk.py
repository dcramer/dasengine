"""Four who live around the square, in clothes for a cool evening. Bones are in folk.model, the same for all of them. The game
gives each coat or jumper a colour. Everything else keeps its own."""

from das_people import *

skeleton("../models/folk.model")
wear_size(0.6)

LEATHER = keeps(plastic((0.050, 0.028, 0.016), rough=0.42, dirt=0.3))
BLACK = keeps(plastic((0.014, 0.013, 0.013), rough=0.38, dirt=0.25))
SOLE = keeps(plastic((0.020, 0.018, 0.017), rough=0.80))
HORN = keeps(plastic((0.045, 0.030, 0.020), rough=0.30, dirt=0.1))
BRASS = bare((0.62, 0.47, 0.24), rough=0.30)
WOOL = cloth((0.50, 0.49, 0.475), rough=0.93, dirt=0.18, thread=0.0032)
KNIT = cloth((0.50, 0.49, 0.475), rough=0.95, dirt=0.12, thread=0.0060)


def both(part):
    mirror(part)
    return part


def trousers(stuff, slim):
    """From the belt down to the shoes, a little long, so that they lie on them."""
    k = 1 - 0.14 * slim
    forms = [ball((0.315 * (1 + 0.03 * slim), 0.23, 0.205), at=(0, 0.985, 0.012))]
    for x in (1, -1):
        forms += [limb((x * 0.088, 0.955, 0.008), (x * 0.102, 0.53, -0.008), 0.094 * k, 0.068 * k),
                  limb((x * 0.102, 0.53, -0.008), (x * 0.107, 0.085, 0.030), 0.068 * k, 0.062 * k)]
    legs = merge(forms, soft=0.010, voxel=0.0100, stuff=stuff)
    hold = [((0, 1.03, 0.012), 0.17)]
    for x in (1, -1):
        hold += [((x * 0.102, 0.53, -0.07), 0.045), ((x * 0.107, 0.085, 0.030), 0.055)]
    return fold(legs, grow=0.045, hold=hold, stiff=3.0, smooth=8)


def shoes(stuff, high):
    with bone("foot.r"):
        forms = [limb((0.107, 0.060, 0.055), (0.113, 0.043, -0.110), 0.047, 0.036), ball((0.092, 0.066, 0.120), at=(0.114, 0.044, -0.105)),
                 ball((0.088, 0.100, 0.100), at=(0.107, 0.070, 0.055))]
        if high:
            forms.append(limb((0.107, 0.070, 0.045), (0.107, 0.150, 0.034), 0.046, 0.045))
        shoe = merge(forms, soft=0.008, voxel=0.0040, stuff=stuff)
        cut(shoe, box((0.3, 0.06, 0.5), at=(0.11, -0.012, -0.03), round=0), round=0.001, steps=1)
        groove([(0.070, 0.062, -0.075), (0.112, 0.090, -0.062), (0.155, 0.062, -0.075)], (0, 1, 0), on=shoe, wide=0.0025, deep=0.0018)
        both(shoe)
        both(plate([(0.076, 0.096), (0.138, 0.096), (0.143, 0.040), (0.153, -0.085), (0.142, -0.134), (0.114, -0.147), (0.087, -0.134), (0.075, -0.085), (0.071, 0.040)], 0.020, at=(0, 0.010, 0), along="Y", round=0.004, stuff=SOLE))
        for i in range(4):
            both(limb((0.094, 0.090 + i * 0.006, -0.050 + i * 0.016), (0.128, 0.090 + i * 0.006, -0.050 + i * 0.016), 0.0022, stuff=HORN))


def hands(tone):
    """Bare hands with fingers, a little bent."""
    stuff = flesh(tone, seed=3)
    with bone("hand.r"):
        parts = [ball((0.044, 0.095, 0.082), at=(0.5870, 1.057, -0.006), turn=(0, 0, 41)), limb((0.545, 1.105, 0.003), (0.578, 1.069, -0.003), 0.028, 0.029)]
        for z, long in ((-0.036, 0.92), (-0.013, 1.0), (0.010, 0.95), (0.031, 0.78)):
            a = Vector((0.606, 1.030, z))
            b, c = a + Vector((0.022, -0.032, -0.006)) * long, a + Vector((0.026, -0.064, -0.018)) * long
            parts += [limb(a, b, 0.0098, 0.0088), limb(b, c, 0.0086, 0.0070)]
        parts += [limb((0.574, 1.064, -0.034), (0.588, 1.030, -0.058), 0.0125, 0.0100), limb((0.588, 1.030, -0.058), (0.602, 1.006, -0.066), 0.0098, 0.0080)]
        both(merge(parts, soft=0.0030, voxel=0.0028, stuff=stuff))


def top(stuff, slim, long, wide=1.0, grow=0.05):
    """A coat, jacket or jumper with its sleeves. It ends `long` metres above the ground."""
    k = (1 - 0.10 * slim) * wide
    forms = [ball((0.355 * k, 0.330, 0.255 * k), at=(0, 1.345, 0.018)), limb((-0.110 * k, 1.440, 0.022), (0.110 * k, 1.440, 0.022), 0.086),
             ball((0.318 * k * (1 - 0.05 * slim), 0.44, 0.228 * k), at=(0, 1.180, 0.014)), ball((0.350 * wide, 0.30, 0.245 * wide), at=(0, 1.000, 0.012)),
             limb((0, 1.47, 0.022), (0, 1.560, 0.018), 0.082, 0.064)]
    if slim:
        forms += [ball((0.140, 0.135, 0.095), at=(x * 0.056, 1.345, -0.060)) for x in (1, -1)]
    if long < 0.9:
        # The skirt of the coat, one form around both legs.
        steps = 12
        for i in range(steps):
            y = 0.97 + (long - 0.97) * i / (steps - 1)
            forms += [limb((-0.064 - 0.0045 * i, y, 0.012), (0.064 + 0.0045 * i, y, 0.012), 0.114 * wide + 0.0024 * i)]
    for x in (1, -1):
        forms += [limb((x * 0.050, 1.490, 0.022), (x * 0.190, 1.462, 0.022), 0.068 * k, 0.065 * k),
                  limb((x * 0.200, 1.452, 0.022), (x * 0.3992, 1.266, 0.030), 0.064 * k, 0.050 * k),
                  limb((x * 0.3992, 1.266, 0.030), (x * 0.553, 1.096, 0.004), 0.049 * k, 0.042 * k)]
    coat = merge(forms, soft=0.030, voxel=0.0105, stuff=stuff)
    # Flat where it ends.
    if long < 0.9:
        cut(coat, box((1.4, 0.40, 1.0), at=(0, long - 0.20, 0), round=0), round=0.003, steps=1)
    else:
        cut(coat, box((0.60, 0.40, 1.0), at=(0, long - 0.20, 0), round=0), round=0.003, steps=1)
    hold = [((0, 1.55, 0.015), 0.11), ((0, 1.37, 0.16), 0.15), ((0, 1.40, -0.12), 0.14)]
    for x in (1, -1):
        hold += [((x * 0.553, 1.096, 0.004), 0.050), ((x * 0.17, 1.49, 0.02), 0.10), ((x * 0.402, 1.262, 0.055), 0.030)]
    if long < 0.9:
        hold += [((0, 1.14, 0.014), 0.17)]
    else:
        hold += [((x * 0.10, long, 0.01), 0.13) for x in (1, -1)]
    return fold(coat, grow=grow, hold=hold, stiff=3.0, smooth=8)


def front(coat, stuff, low, hips=False):
    """Where the coat closes: one side over the other, buttons, and flaps of pockets."""
    with bone("soft"):
        lay([(-0.004, low), (0.030, low), (0.030, 1.240), (0.010, 1.290), (-0.004, 1.270)], coat, 0.004, stuff=stuff)
        for x in (1, -1):
            y = 0.990 if hips else 1.050
            lay([(x * 0.066, y), (x * 0.138, y + 0.016), (x * 0.136, y + 0.056), (x * 0.064, y + 0.040)], coat, 0.005, stuff=stuff)
    for y in (0.90, 1.00, 1.10, 1.20):
        if y > low + 0.05:
            with bone("chest" if y > 1.15 else "spine" if y > 1.05 else "hips"):
                lay([(0.013 + 0.0105 * math.cos(i * math.tau / 14), y + 0.0105 * math.sin(i * math.tau / 14)) for i in range(14)], coat, 0.0085, stuff=HORN)


def collar(coat, stuff, shirt):
    """Two lapels, the edge where the coat closes, and the part that stands up behind the neck."""
    with bone("chest"):
        # What one wears under it.
        lay([(0, 1.285), (0.034, 1.420), (0.050, 1.560), (-0.050, 1.560), (-0.034, 1.420)], coat, 0.0025, stuff=shirt)
        for x in (1, -1):
            lay([(x * 0.004, 1.270), (x * 0.060, 1.405), (x * 0.106, 1.448), (x * 0.092, 1.462), (x * 0.102, 1.484), (x * 0.062, 1.535), (x * 0.046, 1.520)], coat, 0.006, stuff=stuff)
        points = [(0.078 * math.sin(a), 1.578 - 0.060 * (1 - math.cos(a)) / 2, 0.022 + 0.070 * math.cos(a)) for a in (math.radians(v) for v in range(-140, 141, 20))]
        join([limb(a, b, 0.017, stuff=stuff) for a, b in zip(points, points[1:])])


def scarf(color, ends=True):
    stuff = keeps(cloth(color, rough=0.95, dirt=0.05, thread=0.0050))
    with bone("chest"):
        forms = []
        for level, wide, thick in ((1.565, 0.078, 0.029), (1.600, 0.069, 0.026)):
            points = [(wide * math.sin(a), level + 0.010 * math.sin(a * 2) - 0.012 * math.cos(a) * -1, 0.014 + (wide + 0.002) * math.cos(a)) for a in (i * math.tau / 20 for i in range(21))]
            forms += [limb(a, b, thick, sides=14) for a, b in zip(points, points[1:])]
        if ends:
            forms += [limb((0.030, 1.550, -0.082), (0.045, 1.430, -0.130), 0.026, 0.022), limb((0.045, 1.430, -0.130), (0.050, 1.300, -0.138), 0.022, 0.026)]
        fold(merge(forms, soft=0.006, voxel=0.0048, stuff=stuff), grow=0.10, hold=[((0, 1.57, 0.09), 0.05)], smooth=3)


def comb(thing, crown, high=0.0055):
    """Draws locks into a form of hair. They run from the crown down on all sides, a little wavy, large ones and small."""
    mesh = thing.data
    at, out = np.empty(len(mesh.vertices) * 3, dtype=np.float32), np.empty(len(mesh.vertices) * 3, dtype=np.float32)
    mesh.vertices.foreach_get("co", at)
    mesh.vertices.foreach_get("normal", out)
    at, out = at.reshape(-1, 3), out.reshape(-1, 3)
    x, y, z = (at - np.array(crown)).T
    around, far = np.arctan2(x, z), np.sqrt(x * x + y * y + z * z)
    around = around + 0.10 * np.sin(far * 38 + 2.0 * around) + 0.05 * np.sin(far * 90 + 5.0 * around)
    ridge = lambda many, turn: 1 - np.abs(np.sin(around * many / 2 + turn))
    locks = 0.55 * ridge(26, 0.0) + 0.30 * ridge(59, 1.1) + 0.15 * ridge(131, 2.3)
    at += out * ((locks - 0.5) * high * 2 * fade(far, 0.010, 0.050))[:, None]
    mesh.vertices.foreach_set("co", at.ravel())
    mesh.update()


def hair(color, style):
    """Combed hair as one form, which is enough for people that one only meets."""
    stuff = keeps(fur(color, long=0.050, way="Y", dirt=0.05, rough=0.55))
    with skin("hair"), bone("head"):
        forms = [ball((0.164, 0.120, 0.208), at=(0, 1.830, 0.012)), ball((0.160, 0.150, 0.110), at=(0, 1.795, 0.056))]
        if style == "short":
            forms += [ball((0.126, 0.044, 0.070), at=(0.012, 1.862, -0.058), turn=(0, 0, -8))]
            forms += [ball((0.018, 0.056, 0.050), at=(x * 0.074, 1.784, 0.000)) for x in (1, -1)]
        else:
            forms += [ball((0.058, 0.046, 0.074), at=(x * 0.036, 1.854, -0.052), turn=(0, 0, -x * 24)) for x in (1, -1)]
            forms += [limb((x * 0.066, 1.825, -0.036), (x * 0.082, 1.750, 0.012), 0.017, 0.022) for x in (1, -1)]
        if style == "bun":
            forms += [ball((0.092, 0.086, 0.080), at=(0, 1.812, 0.128)), ball((0.140, 0.110, 0.060), at=(0, 1.752, 0.068))]
        if style == "long":
            forms += [limb((x * 0.079, 1.760, 0.018), (x * 0.082, 1.610, 0.040), 0.024, 0.026) for x in (1, -1)]
            forms += [limb((x * 0.036, 1.760, 0.078), (x * 0.036, 1.590, 0.080), 0.042, 0.040) for x in (1, 0, -1)]
            forms += [ball((0.150, 0.300, 0.085), at=(0, 1.690, 0.082))]
        cap = merge(forms, soft=0.008, voxel=0.0024, stuff=stuff)
        comb(cap, (0.018, 1.900, 0.045))


for name, triangles in (("coat", 26000), ("jacket", 26000), ("scarf", 26000), ("lady", 26000)):
    with asset(name, triangles=triangles):
        if name == "coat":
            tone, SHIRT = (0.42, 0.250, 0.165), keeps(cloth((0.055, 0.062, 0.080), dirt=0.05))
            person(tone=tone, hair_color=(0.10, 0.09, 0.08), age=0.8, strong=0.9, stubble=0.6, seed=2)
            hair((0.085, 0.078, 0.070), "short")
            with skin("legs"), bone("soft"):
                trousers(keeps(cloth((0.040, 0.042, 0.050), dirt=0.2)), 0)
            with skin("coat"), bone("soft"):
                coat = top(WOOL, 0, 0.56, wide=1.06)
            with skin("coat"):
                collar(coat, WOOL, SHIRT)
                front(coat, WOOL, 0.565, hips=True)
            with skin("small"):
                shoes(BLACK, False)
            with skin("face"):
                hands(tone)
        elif name == "jacket":
            tone, SHIRT = (0.20, 0.105, 0.062), keeps(cloth((0.56, 0.55, 0.52), dirt=0.05))
            person(tone=tone, iris=(0.05, 0.03, 0.02), hair_color=(0.018, 0.015, 0.013), mouth=(0.24, 0.085, 0.070), age=0.2, strong=0.7, stubble=0.9, nose=1.12, lips=1.3, seed=7)
            hair((0.020, 0.017, 0.015), "short")
            with skin("legs"), bone("soft"):
                trousers(keeps(cloth((0.050, 0.075, 0.130), dirt=0.3, thread=0.0026)), 0)
            with skin("coat"), bone("soft"):
                coat = top(WOOL, 0, 0.965, wide=1.03, grow=0.06)
            with skin("coat"):
                collar(coat, WOOL, SHIRT)
                front(coat, WOOL, 0.975)
            with skin("small"):
                shoes(LEATHER, True)
            with skin("face"):
                hands(tone)
        elif name == "scarf":
            tone = (0.50, 0.300, 0.215)
            person(tone=tone, iris=(0.07, 0.14, 0.17), hair_color=(0.16, 0.075, 0.030), mouth=(0.42, 0.115, 0.105), age=0.15, strong=0.1, stubble=0, nose=0.85, lips=1.2, brows=0.8, seed=9)
            hair((0.20, 0.095, 0.038), "bun")
            with skin("legs"), bone("soft"):
                trousers(keeps(cloth((0.055, 0.050, 0.046), dirt=0.2)), 1)
            with skin("coat"), bone("soft"):
                top(KNIT, 1, 0.955, grow=0.05)
            with skin("small"):
                scarf((0.36, 0.055, 0.040))
                shoes(LEATHER, True)
            with skin("face"):
                hands(tone)
        else:
            tone, SHIRT = (0.40, 0.225, 0.140), keeps(cloth((0.20, 0.035, 0.045), dirt=0.05))
            person(tone=tone, iris=(0.06, 0.04, 0.02), hair_color=(0.030, 0.020, 0.015), mouth=(0.36, 0.070, 0.070), age=0.3, strong=0.0, stubble=0, nose=0.95, lips=1.25, brows=0.8, seed=12)
            hair((0.034, 0.022, 0.016), "long")
            with skin("legs"), bone("soft"):
                trousers(keeps(cloth((0.020, 0.020, 0.023), dirt=0.1)), 1)
            with skin("coat"), bone("soft"):
                coat = top(WOOL, 1, 0.50)
            with skin("coat"):
                collar(coat, WOOL, SHIRT)
                front(coat, WOOL, 0.505, hips=True)
            with skin("small"):
                with bone("hips"):
                    lathe([(0.150, 0), (0.153, 0.004), (0.153, 0.034), (0.150, 0.038), (0.120, 0.038), (0.120, 0), (0.150, 0)], at=(0, 1.115, 0.012), sides=44, stuff=LEATHER)
                    box((0.046, 0.046, 0.010), at=(0, 1.134, -0.142), round=0.003, stuff=BRASS)
                shoes(BLACK, True)
            with skin("face"):
                hands(tone)
