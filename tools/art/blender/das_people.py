"""People for art scripts: a head with a face that moves, from a few words about who it is. `from das_people import *`.

The bones stand where FACE_BONES says, whoever it is, so every face can do what `das_motion::Face` does. Everything is as
large as in life, with the feet at 0: the eyes are 1.756 high."""

from das_art import *

# Lines for the .model text that the head hangs on. It needs a bone `neck` before them.
FACE_BONES = """
bone head in neck at 0 1.62 0
bone jaw in head at 0 1.725 0.004
bone lip in head at 0 1.694 -0.095
both bone corner in head at 0.0245 1.687 -0.09
both bone brow in head at 0.034 1.777 -0.085
both bone eye in head at 0.032 1.756 -0.0745
both bone lid in head at 0.032 1.756 -0.0745
both bone low in head at 0.032 1.756 -0.0745
spot eyes in head at 0 1.756 -0.08
"""
# These are for `das_motion::Features`, by which many people share one head. Add them if they should.
FEATURE_BONES = """
bone nose in head at 0 1.722 -0.105
bone chin in jaw at 0 1.655 -0.085
both bone cheek in head at 0.050 1.735 -0.055
both bone jowl in jaw at 0.055 1.690 -0.005
"""

EYE = (0.0320, 1.7560, -0.0745)
BALL = 0.0123


def _forms(strong):
    """`strong` of 1 has a broad jaw, a heavy brow and a thick neck, and 0 has a narrow, soft face."""
    m = lambda slender, heavy: slender + (heavy - slender) * strong
    forms = [
        ball((m(0.145, 0.150), 0.176, m(0.190, 0.196)), at=(0, 1.784, 0.004)),        # skull
        ball((m(0.126, 0.132), 0.130, m(0.092, 0.094)), at=(0, 1.768, -0.046)),       # forehead and face
        ball((m(0.094, 0.104), 0.112, 0.074), at=(0, 1.702, -0.057)),                 # around the mouth
        ball((m(0.038, 0.050), m(0.036, 0.040), m(0.038, 0.042)), at=(0, m(1.655, 1.652), m(-0.076, -0.075))),    # chin
        limb((0.0, 1.700, 0.022), (0.0, 1.640, 0.026), m(0.046, 0.054), m(0.044, 0.053)),    # neck
        limb((0.0, 1.650, 0.018), (0.0, 1.610, 0.022), m(0.043, 0.051), m(0.046, 0.054)),
        ball((m(0.016, 0.022), 0.026, m(0.014, 0.022)), at=(0, 1.622, m(-0.018, -0.026))),   # throat
        ball((m(0.080, 0.092), 0.050, 0.080), at=(0, 1.664, m(-0.034, -0.032))),             # under the jaw
    ]
    for x in (1, -1):
        forms += [
            limb((x * m(0.0455, 0.053), m(1.694, 1.690), 0.002), (x * m(0.013, 0.018), 1.655, -0.072), m(0.016, 0.019), m(0.0145, 0.017)),    # jaw
            ball((m(0.030, 0.034), m(0.086, 0.080), m(0.062, 0.056)), at=(x * m(0.0470, 0.0545), m(1.710, 1.706), -0.010)),        # the muscle that chews
            ball((0.056, m(0.064, 0.066), 0.056), at=(x * m(0.0350, 0.0385), m(1.714, 1.712), m(-0.0470, -0.0485)), turn=(0, x * 25, 0)),      # cheek
            limb((x * 0.040, 1.738, -0.064), (x * m(0.061, 0.064), 1.748, -0.018), m(0.0165, 0.0170), 0.0120),                     # cheekbone
            limb((x * 0.010, 1.780, m(-0.0775, -0.081)), (x * m(0.050, 0.052), 1.778, m(-0.053, -0.056)), m(0.0125, 0.0135), 0.0105),    # brow
            limb((x * m(0.036, 0.042), 1.650, 0.035), (x * 0.014, 1.590, -0.018), m(0.0095, 0.013), m(0.009, 0.012)),              # neck muscle
        ]
    return forms


def _moves(x, y, z):
    """Which bones move the face. Jaw and head part at the lips, and share the cheeks."""
    side = np.abs(x)
    near = lambda at, reach: np.clip(1 - ((side - at[0]) / reach[0]) ** 2 - ((y - at[1]) / reach[1]) ** 2 - ((z - at[2]) / reach[2]) ** 2, 0, 1) ** 2
    line = 1.6872 + np.where(z > -0.085, (z + 0.085) * 0.42, 0)
    wide = 0.0004 + 0.024 * np.maximum(fade(side, 0.0225, 0.050), fade(z, -0.075, -0.040))
    jaw = (1 - fade(y - line, -wide, wide)) * (1 - fade(z, -0.012, 0.016))
    # The neck stays, and only its skin follows a little.
    neck = (1 - fade(y, 1.600, 1.655)) * fade(z, -0.075, -0.040)
    jaw = jaw * (1 - neck)
    corner, lip = near((0.0245, 1.687, -0.090), (0.020, 0.016, 0.022)) * 0.85, near((0, 1.694, -0.097), (0.021, 0.0125, 0.018)) * (y > 1.6872) * 0.9
    brow = near((0.034, 1.779, -0.080), (0.028, 0.017, 0.032)) * 0.9
    lip, right = lip * (1 - corner), x > 0
    rest = 1 - np.maximum(np.maximum(corner, lip), brow)
    out = {"jaw": jaw * rest, "neck": neck * rest, "lip": lip, "head": (1 - jaw - neck).clip(0, 1) * rest}
    for name, own in (("corner", corner), ("brow", brow)):
        out[f"{name}.r"], out[f"{name}.l"] = own * right, own * ~right
    if "nose" in [own[0] for own in BONES]:
        # Wide and soft, so that no edge shows wherever they go. They take their part from all others.
        parts = {
            "nose": near((0, 1.724, -0.108), (0.030, 0.036, 0.034)),
            "chin": near((0, 1.650, -0.085), (0.046, 0.030, 0.050)) * (1 - fade(y, 1.668, 1.680)) * 0.95,
        }
        for name, own in (("cheek", near((0.054, 1.735, -0.052), (0.034, 0.034, 0.050))),
                          ("jowl", near((0.058, 1.684, -0.012), (0.036, 0.040, 0.056)) * (1 - neck))):
            parts[f"{name}.r"], parts[f"{name}.l"] = own * right, own * ~right
        whole = sum(parts.values())
        parts = {name: own / np.maximum(whole, 1) for name, own in parts.items()}
        left = 1 - np.minimum(whole, 1)
        out = {name: own * left for name, own in out.items()} | parts
    return out


def short_hair(x, y, z):
    """Where hair grows. The edge runs from the forehead down in front of the ears, and around them to the neck."""
    side = np.abs(x)
    edge = np.interp(z, [-0.090, -0.060, -0.030, -0.012, -0.004, 0.030, 0.045, 0.100], [1.824, 1.820, 1.802, 1.768, 1.786, 1.784, 1.712, 1.688])
    # Older people have less of it at the temples.
    edge = edge + 0.012 * fade(side, 0.030, 0.050) * (1 - fade(z, -0.070, -0.045))
    return fade(y - edge, -0.001, 0.007) * (side < 0.0785)


def full_hair(x, y, z):
    """Where long hair grows: lower at the forehead and the temples than `short_hair`."""
    side = np.abs(x)
    edge = np.interp(z, [-0.090, -0.060, -0.030, -0.012, -0.004, 0.030, 0.045, 0.100], [1.815, 1.808, 1.788, 1.762, 1.784, 1.782, 1.706, 1.680])
    return fade(y - edge, -0.001, 0.005) * (side < 0.0785)


def _ear(x):
    """One rim, a ridge in it, the bowl and the lobe."""
    points = [(0.071, 1.744, -0.006), (0.075, 1.763, -0.005), (0.083, 1.776, 0.006), (0.087, 1.775, 0.019), (0.087, 1.760, 0.026), (0.083, 1.741, 0.022), (0.078, 1.728, 0.011), (0.074, 1.722, 0.001)]
    rim = [limb((x * a[0], *a[1:]), (x * b[0], *b[1:]), 0.0036, 0.0036) for a, b in zip(points, points[1:])]
    inner = [(0.077, 1.764, 0.008), (0.081, 1.755, 0.016), (0.079, 1.741, 0.012), (0.075, 1.734, 0.002)]
    rim += [limb((x * a[0], *a[1:]), (x * b[0], *b[1:]), 0.0034, 0.0034) for a, b in zip(inner, inner[1:])]
    rim += [ball((0.008, 0.052, 0.034), at=(x * 0.0765, 1.750, 0.009), turn=(8, x * 24, x * -8)), ball((0.009, 0.017, 0.013), at=(x * 0.0745, 1.7225, 0.003)),
            ball((0.009, 0.011, 0.007), at=(x * 0.0740, 1.7450, -0.0055))]
    return rim


def person(tone=(0.42, 0.235, 0.155), red=1.0, iris=(0.10, 0.17, 0.20), hair_color=(0.075, 0.060, 0.050), mouth=(0.38, 0.12, 0.10), strong=1.0,
           age=1.0, nose=1.0, lips=1.0, stubble=1.0, brows=1.0, lashes=0.0, hair=None, hairs=5000, grows=short_hair, seed=0):
    """A head and neck with eyes, teeth, lids and brows, inside of an `asset` and after `skeleton`. Without `lashes` and with 1
    everywhere it is a weathered man of sixty.

    `strong` goes from a narrow and soft face at 0 to a broad and heavy one at 1, and `age` from smooth to lined. `nose`, `lips`,
    `brows` and `stubble` say how much of it there is. `hair` is a file beside the models that says where hair grows, for
    `das_motion::Hair::roots`, with `hairs` of them where `grows` allows it."""
    shade, scalp_tone = tuple(v * f for v, f in zip(tone, (0.62, 0.85, 1.10))), tuple(v * 1.15 for v in hair_color)
    ruddy = lambda r, g, b: tuple(v * f for v, f in zip(tone, (r, g, b)))
    skin_of = flesh(tone, seed=seed, marks=[
        ((0, 1.688, -0.103), (0.026, 0.0085, 0.02), mouth, 0.75),                            # lips
        ((0, 1.716, -0.120), (0.022, 0.018, 0.022), ruddy(1.24, 0.81, 0.84), 0.55 * red),    # nose
        ((0.048, 1.722, -0.075), (0.026, 0.020, 0.03), ruddy(1.24, 0.85, 0.90), 0.40 * red), # cheeks
        ((0.032, 1.742, -0.085), (0.017, 0.007, 0.02), ruddy(0.71, 0.64, 0.84), 0.40 * age), # under the eyes
        ((0, 1.650, -0.085), (0.075, 0.034, 0.075), shade, 0.45 * stubble),
        ((0.058, 1.668, -0.020), (0.022, 0.040, 0.050), shade, 0.40 * stubble),
        ((0, 1.703, -0.100), (0.030, 0.008, 0.02), shade, 0.40 * stubble),
        ((0, 1.687, -0.072), (0.030, 0.006, 0.017), (0.045, 0.008, 0.007), 1.0),             # inside of the mouth
        ((0.066, 1.772, 0.022), (0.022, 0.040, 0.030), scalp_tone, 0.85),                    # skin under the hair
        ((0, 1.862, 0.010), (0.070, 0.036, 0.085), scalp_tone, 0.80),
        ((0, 1.735, 0.085), (0.075, 0.050, 0.045), scalp_tone, 0.85),
    ])
    # All of these keep their colour, whatever coat a game gives to somebody.
    tooth, white = keeps(tusk((0.70, 0.64, 0.50), rough=0.25)), keeps(plastic((0.62, 0.58, 0.54), rough=0.12, dirt=0, grain=0))
    iris_of, black = keeps(plastic(iris, rough=0.10, dirt=0, grain=0)), keeps(glass((0.004, 0.004, 0.005), rough=0.05))
    fuzz = keeps(fur(hair_color, long=0.012, way="Y", dirt=0.1))

    with skin("face"), bone("soft"):
        face = merge(_forms(strong), soft=0.0190 - 0.0050 * strong, voxel=0.0019, stuff=skin_of)
        # Nose and ears are made of forms too, but their edges are harder than those of the skull.
        more = [limb((0, 1.766, -0.0870), (0, 1.724, -0.1085), 0.0085 * nose, 0.0090 * nose), ball((0.0205 * nose, 0.0185 * nose, 0.0200), at=(0, 1.7180, -0.1080))]
        for x in (1, -1):
            more += [ball((0.0140 * nose, 0.0140, 0.0200), at=(x * 0.0108 * nose, 1.7145, -0.1000)), *_ear(x)]
        face = merge([face] + more, soft=0.0038, voxel=0.0016, stuff=skin_of)
        press(face, [
            # Eye sockets, deepest beside the nose.
            ((0.0310, 1.7570, -0.0900), (0, 0, 0.0075), (0.0250, 0.0170, 0.030), "both"),
            ((0.0165, 1.7600, -0.0920), (0, 0, 0.0065), (0.0120, 0.0150, 0.022), "both"),
            # The sides of the nose run into the cheeks.
            ((0.0130, 1.7400, -0.0960), (0, 0, -0.0030), (0.0110, 0.0230, 0.020), "both"),
            # Temples and the hollow of the cheek.
            ((0.0700, 1.7900, -0.0380), (-0.0040, 0, 0), (0.0300, 0.0300, 0.034), "both"),
            ((0.0590, 1.7100, -0.0420), (-0.0030 * (0.4 + 0.6 * strong), 0, 0.0010), (0.0240, 0.0240, 0.030), "both"),
            # Bags under the eyes.
            ((0.0320, 1.7400, -0.0850), (0, 0, -0.0022 * age), (0.0150, 0.0060, 0.016), "both"),
            ((0.0330, 1.7340, -0.0850), (0, 0, 0.0018 * age), (0.0170, 0.0040, 0.016), "both"),
            # Folds from the nose to the corners of the mouth.
            ((0.0205, 1.7100, -0.0980), (0, 0, 0.0028 * (0.25 + 0.75 * age)), (0.0055, 0.0090, 0.014), "both"),
            ((0.0265, 1.6990, -0.0950), (0, 0, 0.0018 * age), (0.0070, 0.0110, 0.014), "both"),
            ((0.0325, 1.7090, -0.0900), (0, 0, -0.0028 * (0.3 + 0.7 * age)), (0.0115, 0.0140, 0.018), "both"),
            # The groove under the nose, and lips.
            ((0, 1.7010, -0.1000), (0, 0, 0.0016), (0.0040, 0.0080, 0.012)),
            ((0.0060, 1.6925, -0.0980), (0, 0.0004, -0.0075 * lips), (0.0170, 0.0056, 0.014), "both"),
            ((0, 1.6825, -0.0980), (0, 0, -0.0105 * lips), (0.0210, 0.0066, 0.016)),
            ((0, 1.6715, -0.0950), (0, 0, 0.0046), (0.0240, 0.0070, 0.016)),
            ((0.0270, 1.6865, -0.0920), (0, 0, 0.0020), (0.0085, 0.0085, 0.012), "both"),
            # Chin.
            ((0, 1.6560, -0.0960), (0, 0, -0.0060), (0.0180, 0.0130, 0.020)),
            ((0, 1.6530, -0.1000), (0, 0, 0.0014), (0.0035, 0.0080, 0.012)),
            # Wings and holes of the nose.
            ((0.0066 * nose, 1.7075, -0.1080), (0, 0.0065, 0), (0.0040, 0.0050, 0.0062), "both"),
            ((0.0195 * nose, 1.7160, -0.0990), (0, 0, 0.0030), (0.0040, 0.0090, 0.010), "both"),
            # Lines of a long life.
            ((0.0, 1.8020, -0.0920), (0, 0, 0.0012 * age), (0.0400, 0.0022, 0.020)),
            ((0.0, 1.8110, -0.0910), (0, 0, 0.0011 * age), (0.0380, 0.0021, 0.020)),
            ((0.0050, 1.7810, -0.0930), (0, 0, 0.0014 * age), (0.0018, 0.0080, 0.012), "both"),
            ((0.0600, 1.7600, -0.0600), (-0.0008 * age, 0, 0.0008 * age), (0.0100, 0.0016, 0.012), "both"),
            ((0.0600, 1.7530, -0.0600), (-0.0008 * age, 0, 0.0008 * age), (0.0100, 0.0016, 0.012), "both"),
        ])
        # The opening of the mouth, and the holes for the eyes.
        cut(face, plate([(-0.0245, 1.6868), (-0.012, 1.6882), (0, 1.6875), (0.012, 1.6882), (0.0245, 1.6868), (0.012, 1.6862), (0, 1.6857), (-0.012, 1.6862)], 0.05, at=(0, 0, -0.090), along="Z", round=0), round=0.0008, steps=2)
        for x in (1, -1):
            cut(face, ball((0.0290, 0.0160, 0.050), at=(x * (EYE[0] + 0.0005), EYE[1], EYE[2] - 0.012), turn=(0, 0, x * 4), sides=40), round=0.0010, steps=2)
        if hair:
            roots(hair, face, hairs, grows)
        hang(face, _moves)
    with skin("eyes"):
        # Teeth, on a curve.
        for bone_name, y, high in (("head", 1.6905, 0.0085), ("jaw", 1.6815, 0.0080)):
            with bone(bone_name):
                for i in range(-5, 6):
                    a = i * 0.27
                    wide = 0.0074 if abs(i) < 2 and bone_name == "head" else 0.0058
                    box((wide, high, 0.004), at=(0.0245 * math.sin(a), y, -0.0600 - 0.0245 * math.cos(a)), turn=(0, -math.degrees(a), 0), round=0.0014, steps=2, stuff=tooth)
    with skin("hair"):
        for x, side in ((1, "r"), (-1, "l")):
            with bone(f"brow.{side}"):
                hairs = []
                for i in range(int(120 * brows)):
                    part = (i * 0.618) % 1.0
                    # On a narrow face they begin further out.
                    part = part + 0.18 * (1 - strong) * (1 - part)
                    row = (i * 0.383) % 1.0 - 0.5
                    at = Vector((x * (0.0125 + part * 0.040), 1.7770 + 0.0055 * math.sin(part * 2.6) - part * 0.003 + row * 0.0078, -0.0955 + part * part * 0.026))
                    way = Vector((x * (0.0040 + part * 0.0045), 0.0042 - part * 0.0055, 0.0006 + part * 0.004))
                    hairs.append(horn([at, at + way * 0.6 + Vector((0, 0, -0.0010)), at + way * 1.3], 0.00065 * (0.6 + 0.4 * brows), tip=0.0001, sides=4, stuff=fuzz))
                join(hairs)

    with skin("eyes"):
        for x, side in ((1, "r"), (-1, "l")):
            at = Vector((x * EYE[0], EYE[1], EYE[2]))
            with bone(f"eye.{side}"):
                ball((BALL * 2,) * 3, at=at, sides=40, stuff=white)
                lathe([(0, 0), (0.0061, -0.0014), (0.0058, -0.0004), (0, 0.0006)], at=at + Vector((0, 0, -BALL + 0.0002)), turn=(-90, 0, 0), sides=36, round=0, stuff=iris_of)
                lathe([(0, 0), (0.0026, 0), (0, 0.0005)], at=at + Vector((0, 0, -BALL - 0.0003)), turn=(-90, 0, 0), sides=28, round=0, stuff=black)
    with skin("face"):
        for x, side in ((1, "r"), (-1, "l")):
            at = Vector((x * EYE[0], EYE[1], EYE[2]))
            # Lids are the skins of balls that are a little larger than the eye, and turn around its middle.
            for name, lean, out in (("lid", 20, 0.0016), ("low", -17, 0.0013)):
                with bone(f"{name}.{side}"):
                    lid = ball(((BALL + out) * 2,) * 3, at=at, sides=44, stuff=skin_of)
                    away = 0.02 if name == "lid" else -0.02
                    a = math.radians(lean)
                    middle = at + Vector((0, -math.cos(a), -math.sin(a) * 0)) * (away + 0.0) + Vector((0, 0, 0))
                    # Everything on the other side of a flat cut through the middle of the eye goes.
                    middle = at - Vector((0, math.cos(a), math.sin(a))) * away
                    cut(lid, box((0.06, 0.04, 0.06), at=middle, turn=(lean, 0, 0), round=0), round=0.0007, steps=2)
            if lashes:
                # They stand on the edge of the upper lid, and go with it.
                with bone(f"lid.{side}"):
                    a, hairs_ = math.radians(20), []
                    ahead = Vector((0, math.sin(a), -math.cos(a)))
                    for i in range(34):
                        t = math.radians(-58 + 116 * i / 33)
                        way = Vector((math.sin(t), 0, 0)) + ahead * math.cos(t)
                        foot, long = at + way * (BALL + 0.0014), 0.0062 * lashes * (0.75 + 0.25 * abs(math.sin(i * 2.4)))
                        hairs_.append(horn([foot, foot + way * long * 0.7 + Vector((0, long * 0.15, 0)), foot + way * long + Vector((0, long * 0.65, 0))], 0.00034, tip=0.00008, sides=4, stuff=fuzz))
                    join(hairs_)
