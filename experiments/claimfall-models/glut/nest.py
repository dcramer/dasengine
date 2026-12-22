"""Grow the Nest around two open passages. Metres, up Y, gate towards -Z."""

import sys
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from carve import art, bpy, np, spline, cos, sin, pi, ramp, exp

master = Path.home() / ".local/share/claimfall-models/nest/nest.blend"
rng = np.random.default_rng(164)
tau = 2 * pi
Y = np.array((0.0, 1.0, 0.0))
X = np.array((1.0, 0.0, 0.0))
Z = np.array((0.0, 0.0, 1.0))
quality = 1
palette = dict(
    armour="543327",
    horn="b59367",
    hide="732e2a",
    crease="341619",
    gristle="966052",
    lining="51252a",
    mud="3e2725",
    floor="563628",
    rib="613c32",
    side="c6c6c6",
    tooth="c8b48a",
    lamp="ff8d27",
    heart="9b342a",
    egg="dba55f",
    lip="572521",
    talon="755039",
    nerve="ab6947",
    flange="371e21",
    socket="26151a",
)


def radial(a):
    return np.stack((sin(a), a * 0, -cos(a)), axis=-1)


def unit(p):
    return p / np.maximum(np.linalg.norm(p, axis=-1, keepdims=True), 1e-10)


def samples(n):
    return np.linspace(0, 1, round(n * quality) + 1)


def grid(n, m):
    p = np.arange((n + 1) * (m + 1)).reshape(n + 1, m + 1)[:-1, :-1].ravel()
    return p[:, None] + np.array([0, 1, m + 2, m + 1])


def patch(name, kind, p, bone="lung", solid=False, reverse=False):
    n, m = np.array(p.shape[:2]) - 1
    f = grid(n, m)
    if reverse:
        f = f[:, ::-1]
    if bone.startswith("valve") and name in ("valve", "hinge", "jaw"):
        # The back of the valve withdraws into the wall in the open pose.
        p[:, :, 2] += 3.31 * ramp(abs(p[:, :, 0]), 4.11, 9.0)
    if name in ("mulch lobe", "mulch", "rhizome", "rootlet", "fray"):
        p[:, :, 1] *= 1 - 0.968 * ramp(-p[:, :, 2], 9.0, 11.0) * ramp(abs(p[:, :, 0]), 4.53, 3.15)
    p[:, :, 1] = np.maximum(p[:, :, 1], -0.043)
    data = bpy.data.meshes.new(name)
    data.from_pydata(p.reshape(-1, 3), [], f)
    data.transform(art.ACROSS)
    data.shade_smooth()
    part = bpy.data.objects.new(name, data)
    bpy.context.collection.objects.link(part)
    if kind not in bpy.data.materials:
        mat = bpy.data.materials.new(kind)
        mat.diffuse_color = (*((np.array(list(bytes.fromhex(palette[kind]))) / 255) ** 2.2), 1)
    data.materials.append(bpy.data.materials[kind])
    part["grid"] = [int(n), int(m)]
    part["moves"] = bone
    part["solid"] = solid
    return part


def stroke(name, kind, rows, n=21, m=14, bone="lung", solid=False, axis=X, form="round"):
    # Transport the transverse axis perpendicular to the spine.
    t = samples(n)
    h = spline(rows, t)
    d = unit(np.gradient(h[:, :3], axis=0))
    b = unit(np.cross(d, axis))
    a = np.cross(b, d)
    u = t[:, None]
    v = samples(m)[None, :] * tau
    phase = rng.uniform(0, tau)
    irregular = sin(3 * v + phase + u * 4) + 0.52 * sin(7 * v - u * 6 + phase) + 0.28 * cos(11 * v + u * 19)
    r = 1 + 0.04 * irregular
    ca, sa = cos(v), sin(v)
    if form in ("plate", "door"):
        power = 0.72 if form == "plate" else 0.58
        ca, sa = [np.sign(i) * abs(i) ** power for i in (ca, sa)]
        r += 0.063 * cos(6 * v + 1.2 * cos(u * 4)) + 0.093 * exp(-(((u - 0.78) / 0.065) ** 2))
    if form == "blade":
        r += (
            0.058 * cos(9 * v + u * 3)
            + 0.092 * (1 - u) * cos(27 * u + sin(v * 2 + phase))
            + 0.018 * cos(87 * u + 2 * sin(4 * v))
        )
    if form == "fold":
        r += 0.058 * cos(31 * u + 2 * sin(v * 2) + sin(6 * v - u * 7)) + 0.015 * sin(77 * u + v * 5)
    # Crosswise puckering breaks up the taut membrane at a root.
    if kind == "side":
        r += 0.044 * sin(21 * v + u * 3 + sin(5 * v)) * ramp(u, 0.46, 0.88) + 0.011 * sin(61 * v + 2 * sin(8 * v + u))
    if kind in ("hide", "lip", "lining", "gristle", "heart"):
        r += 0.022 * sin(14 * v + u * 15 + cos(3 * v)) + 0.009 * sin(74 * u + 2 * sin(9 * v) + cos(5 * v))
    p = (
        h[:, None, :3]
        + (h[:, 3, None] * ca * r)[:, :, None] * a[:, None]
        + (h[:, 4, None] * sa * r)[:, :, None] * b[:, None]
    )
    patch(name, kind, p, bone, solid)


def bud(name, kind, c, w, h, reach, bone="lung", axis=X, solid=False, n=15, m=18):
    # A pointed follicle with the neck buried in the tissue.
    c = np.array(c)
    stroke(
        name,
        kind,
        [
            (*list(c + Y * h * y), r * w, r * reach)
            for y, r in [(-1, 0), (-0.84, 0.65), (-0.25, 1), (0.44, 0.91), (0.8, 0.51), (0.99, 0)]
        ],
        n,
        m,
        bone,
        solid,
        axis,
    )


def loop(name, kind, c, a, b, radius, n=48, m=10, bone="lung", wave=0.038):
    u = samples(n)[:, None] * tau
    v = samples(m)[None, :] * tau
    d = cos(u) * a + sin(u) * b
    normal = unit(np.cross(a, b))
    along = unit(-sin(u) * a + cos(u) * b)
    away = np.cross(along, normal)
    noise = cos(3 * u + 1) + 0.58 * sin(7 * u) + 0.4 * cos(13 * u)
    r = radius * (1 + 0.14 * noise + 0.047 * cos(29 * u + sin(v) * 2))
    p = (
        c
        + (1 + wave * noise)[:, :, None] * d[:, None]
        + (r * cos(v))[:, :, None] * away[:, None]
        + (r * sin(v))[:, :, None] * normal
    )
    patch(name, kind, p, bone)


def body():
    # The profile turns through the roof into the chamber, back out at the sill.
    # Start the low sectors higher to cut the open gate through both surfaces.
    u = samples(110)[:, None]
    a = (samples(260)[None, :] - 0.5) * tau
    opening = ramp(abs(a), 0.64, 0.39)
    r, y = spline(
        [
            (14.8, -0.055),
            (13.9, 0.29),
            (12.66, 1.67),
            (11.38, 4.64),
            (9.52, 6.18),
            (6.9, 7.46),
            (4.34, 9.04),
            (2.86, 10.31),
            (1.75, 10.65),
            (1.36, 10.12),
            (1.29, 8.66),
            (2.77, 7.98),
            (5.4, 7.28),
            (7.88, 5.99),
            (9.68, 4.92),
            (10.65, 3.1),
            (10.99, 0.12),
            (12.0, -0.13),
            (14.8, -0.055),
        ],
        u.ravel(),
    ).T
    fold = cos(8 * a + 0.27 * sin(u * 10)) + 0.27 * cos(16 * a + sin(u * 15)) + 0.11 * cos(32 * a + sin(u * 27))
    gate = opening * ramp(y[:, None], 7.8, 1.7)
    # Keep the roof above a full height mouth at its centre.
    y = (
        y[:, None]
        + opening * np.maximum(0, 5.95 + 0.24 * cos(a * 6) - y[:, None]) * 0.914
        + 0.092 * fold * sin(8 * pi * u)
    )
    r = (
        r[:, None]
        - gate * np.maximum(0, r[:, None] - 11.32)
        + 0.36 * fold * ramp(r[:, None], 1.4, 8) * ramp(r[:, None], 15.2, 13.4)
    )
    r += 0.12 * sin(28 * a + 3 * sin(17 * u)) + 0.048 * sin(48 * a - 16 * u) + 0.041 * cos(65 * a + 31 * u)
    r = np.minimum(r, 14.98)
    p = radial(a) * r[:, :, None] + Y * y[:, :, None]
    patch("mantle", "hide", p, "lung", True, True)
    # Level bearing layer under the ridged walking surfaces.
    t = samples(40)[:, None]
    a = tau * samples(160)[None, :]
    radius = t * (14.95 - 0.24 * sin(14 * a) ** 2)
    p = (
        radial(a) * radius[:, :, None]
        + Y
        * (
            0.027
            + 0.015 * cos(t * 116)
            + 0.017 * sin(18 * a) * sin(t * 15)
            - 0.154 * ramp(t, 0.78 + 0.07 * cos(9 * a), 0.96)
        )[:, :, None]
    )
    patch("sole", "floor", p, "base", True)
    for i in range(13):
        z = -13.1 + i * 1.35
        w = min(5.5, 4.48 + 0.55 * cos(i))
        stroke(
            "tread",
            "rib",
            [
                (s * w, 0.012, z + 0.45 * s * s, 0.084 * f, 0.78 * f)
                for s, f in [(-1, 0), (-0.83, 1), (-0.32, 1.24), (0.42, 1.1), (0.91, 0.8), (1, 0)]
            ],
            24,
            12,
            "base",
            False,
            Y,
        )
    for j in range(54):
        a = j * tau / 54
        if cos(a) > 0.956:
            continue
        v = radial(a)
        b = radial(a + pi / 2)
        reach = rng.uniform(14.1, 14.96)
        stroke(
            "mulch",
            "mud" if j % 3 else "crease",
            [
                (*(v * r + b * d + Y * y), w, h)
                for r, d, y, w, h in [
                    (11, 0, 1.7, 0.35, 0.42),
                    (12.3, 0.26, 0.85, 0.69, 0.7),
                    (13.42, -0.13, 0.36, 0.56, 0.46),
                    (reach - 0.41, -0.4, 0.075, 0.44, 0.15),
                    (reach, -0.24, -0.05, 0, 0),
                ]
            ],
            17,
            10,
            "base",
            False,
            b,
            "fold",
        )


def ribs():
    for j in range(8):
        a = (j + 0.5) * tau / 8 + 0.15 * (int(j == 0) - int(j == 7))
        f = radial(a)
        b = radial(a + pi / 2)

        def place(r, y, d=0):
            return f * r + Y * y + b * d

        # Outer fans spiral forward into the crown. The central panes admit light.
        spine = [
            (2.3, 10.18),
            (4.3, 8.95),
            (6.7, 7.53),
            (9.1, 6.5),
            (10.98, 4.76),
            (12.17, 2.54),
            (13.4, 0.91),
            (14.77, 0.04),
        ]

        def at(t):
            r, y = spline(spine, np.atleast_1d(t))[0]
            return place(r, y, 0.23 * sin(8 * t + a))

        stroke(
            "buttress",
            "flange",
            [
                (*at(i / 7), w, h)
                for i, (w, h) in enumerate(
                    [
                        (0.62, 0.47),
                        (1, 0.75),
                        (1.32, 0.89),
                        (1.5, 0.94),
                        (1.66, 1.12),
                        (1.72, 1.25),
                        (1.6, 0.91),
                        (0, 0),
                    ]
                )
            ],
            42,
            26,
            "lung",
            False,
            b,
            "fold",
        )
        for i in range(7):
            t = 0.044 + i * 0.123
            w = 0.77 + 1.14 * sin(pi * t * 0.9)
            side = j in (0, 2, 5, 7) and i in (0, 1, 2, 3, 4, 5)
            if side:
                w *= 1.16 if i < 5 else 0.84
            rows = []
            for u, scale, h in [
                (-0.102, 0, 0),
                (-0.041, 0.84, 0.58),
                (0.009, 1, 0.96),
                (0.061, 0.94, 1),
                (0.072, 0.87, 0.78),
                (0.078, 0.66, 0.45),
                (0.098, 0, 0),
            ]:
                c = at(max(0, t + u)) + 0.26 * (Y + f * 0.58)
                rows.append((*c, w * scale, h * (0.70 + 0.43 * sin(pi * t))))
            stroke("scute", "side" if side else "armour", rows, 23, 30, "lung", False, b, "plate")
        if j in (0, 3, 4, 7, 1, 6):
            q = 1 if j < 4 else -1
            # Thick implanted socket, long recurved tip.
            off = -0.58 * q if j in (0, 7) else 0.25 * q
            length = rng.uniform(0.93, 1.06)
            rows = [
                (*place(r, y * length, off + s * q), w, h)
                for r, y, s, w, h in [
                    (11.7, 0.34, 0, 0.4, 0.5),
                    (12.41, 1.44, 0, 1.16, 1.25),
                    (13.0, 2.56, 0, 1.03, 1.14),
                    (14.11, 4.56, 0.13, 0.94, 0.88),
                    (14.16, 6.88, 0.23, 0.64, 0.61),
                    (13.54, 8.04, 0, 0.35, 0.31),
                    (12.42, 8.99, -0.36, 0, 0),
                ]
            ]
            stroke("crook", "horn", rows, 56, 29, "lung", False, b, "blade")
            stroke(
                "socket",
                "talon",
                rows[:3] + [(*place(13.19, 3.15, off), 1.06, 1.09), (*place(13.18, 3.46, off), 0.61, 0.81)],
                25,
                28,
                "lung",
                False,
                b,
                "plate",
            )
        # Arterial vault inside. The lower ends bear against the walking surface.
        if j not in (0, 7):
            stroke(
                "pier",
                "rib",
                [
                    (*place(r, y, d), w, h)
                    for r, y, d, w, h in [
                        (9.76, -0.12, 0, 1.35, 1.4),
                        (9.58, 0.7, 0.08, 1.11, 1.23),
                        (9.85, 2.66, 0.1, 0.63, 0.88),
                        (9.02, 4.51, 0.23, 0.89, 0.95),
                        (6.4, 6.56, 0.07, 0.72, 0.58),
                        (3.25, 7.92, 0, 0.46, 0.46),
                        (1.45, 8.48, 0, 0.11, 0.21),
                    ]
                ],
                43,
                21,
                "lung",
                True,
                b,
                "fold",
            )
        # Chewing ring around the air shaft.
        stroke(
            "crown",
            "armour",
            [
                (*place(r, y, d), w, w * 0.86)
                for r, y, d, w in [
                    (3.48, 8.35, 0, 0.42),
                    (3.21, 9.61, 0.18, 1.02),
                    (2.54, 10.48, 0.2, 0.77),
                    (2.01, 10.86, 0.23, 0.32),
                    (1.87, 11.0, 0.24, 0),
                ]
            ],
            24,
            18,
            "lung",
            False,
            b,
            "plate",
        )
        stroke(
            "gnasher",
            "tooth",
            [
                (*place(r, y, d), w, w * 0.74)
                for r, y, d, w in [
                    (2.81, 9.74, 0, 0.34),
                    (2.59, 10.56, 0.12, 0.56),
                    (2.5, 11.24, 0.21, 0.37),
                    (2.04, 11.7, 0.16, 0.19),
                    (1.49, 11.957 - 0.24 * (j % 2), -0.13, 0),
                ]
            ],
            28,
            15,
            "crown" + str(j),
            False,
            b,
            "blade",
        )
    for j in range(1, 8):
        a = j * tau / 8
        b = radial(a + pi / 2)
        f = radial(a)
        for d, r, y, size in [(0, 8.34, 7.07, 1.0), (-0.93, 9.68, 6.26, 0.41), (0.62, 9.86, 6.04, 0.23)]:
            c = f * r + b * d + Y * y
            bud("luminous bursa", "lining", c, size * 1.49, size * 1.19, size * 1.93, axis=b)
            c = c + 0.58 * size * (Y + f)
            loop("lid", "lip", c, b * size, unit(Y - f) * size * 1.18, 0.19 * size)
            bud("ocellus", "lamp", c, size, 0.76 * size, size, "lung", b)


def mouth():
    for s in (-1, 1):
        bone = "valve" + str(s)

        # Each half withdraws into its own cheek. The tooth sockets face inward.
        def jaw(name, kind, rows, form="fold", n=34, m=22):
            stroke(name, kind, [(s * x, y, z, w, h) for x, y, z, w, h in rows], n, m, bone, False, X, form)

        jaw(
            "valve",
            "lining",
            [
                (6.3, -0.32, -10.12, 2.73, 0.31),
                (6.28, 0.46, -10.22, 2.72, 0.51),
                (6.35, 2.3, -10.25, 2.66, 0.74),
                (6.31, 4.86, -10.29, 2.68, 0.48),
                (6.15, 6.13, -10.39, 2.87, 0.38),
            ],
            "door",
            44,
            34,
        )
        jaw(
            "jaw",
            "lip",
            [
                (4.21, -0.25, -10.6, 0.46, 0.5),
                (4.09, 1.1, -10.89, 0.67, 0.72),
                (4.41, 2.44, -11.16, 0.67, 0.94),
                (4.16, 4.23, -11.32, 0.79, 0.92),
                (3.57, 5.46, -11.41, 0.71, 0.56),
                (2.6, 5.83, -11.46, 0, 0),
            ],
            "fold",
            45,
            31,
        )
        for i in range(7):
            y = 0.32 + i * 0.69 + (0.27 if s > 0 else 0)
            x = 4.09 + 0.28 * sin(y * 0.79) - 0.53 * ramp(y, 3.3, 4.66)
            z = -11.32 - 0.47 * sin(y * 0.42)
            w = rng.uniform(0.2, 0.302)
            bud("gum", "crease", (s * x, y, z), w * 1.56, w * 1.37, w * 1.27, bone)
            jaw(
                "ripper",
                "tooth",
                [
                    (x + 0.25, y, z, w * 0.63, w * 0.91),
                    (x - 0.14, y, z - 0.08, w, w),
                    (x - 0.51, y + 0.04, z - 0.29, w * 0.65, w * 0.8),
                    (x - rng.uniform(0.59, 1.27), y + 0.24, z - 0.57, 0, 0),
                ],
                "blade",
                22,
                13,
            )
        stroke(
            "maxilla",
            "armour",
            [
                (s * x, y, z, w, h)
                for x, y, z, w, h in [
                    (5.83, -0.22, -11.27, 1.02, 0.82),
                    (5.89, 2.15, -11.62, 1.22, 0.94),
                    (5.15, 4.53, -11.79, 1.26, 0.92),
                    (3.0, 5.95, -11.4, 0.98, 0.81),
                    (-0.35, 5.9, -11.19, 0.38, 0.67),
                ]
            ],
            39,
            23,
            "lung",
            True,
            Z,
            "fold",
        )
        for i in range(3):
            x = 0.53 + i * 1.04
            y = 5.65 - 0.07 * i
            stroke(
                "canine",
                "horn",
                [
                    (s * x, y + 0.49, -11.31, 0.11, 0.15),
                    (s * x, y, -11.75, 0.36, 0.41),
                    (s * (x - 0.04), y - 0.56, -11.91, 0.24, 0.22),
                    (s * (x - 0.25), y - 1.11 - 0.16 * i, -11.57, 0, 0),
                ],
                26,
                16,
                "lung",
                False,
                X,
                "blade",
            )
    stroke(
        "brow",
        "armour",
        [
            (x, y, z, w, h)
            for x, y, z, w, h in [
                (-5.15, 3.24, -10.87, 0.46, 0.71),
                (-4.13, 5.42, -11.68, 0.85, 1.0),
                (-2.24, 6.07, -11.57, 0.92, 0.85),
                (0, 6.13, -11.36, 0.98, 0.77),
                (2.24, 6.07, -11.58, 0.92, 0.84),
                (4.13, 5.47, -11.7, 0.87, 0.91),
                (5.15, 3.24, -10.87, 0.49, 0.64),
            ]
        ],
        62,
        23,
        "lung",
        False,
        Z,
        "fold",
    )
    for s in (-1, 1):
        for i in range(5):
            # Older, scalloped shields down the cheek, above the moving jaw.
            y = 1.25 + i * 0.96
            x = 5.88 - 0.077 * y * y
            for j in range(2):
                z = -12.05 + 0.17 * j
                stroke(
                    "cheek plate",
                    "rib" if j else "armour",
                    [
                        (s * (x + k + 0.39 * j), y + h, z + d, w, r)
                        for k, h, d, w, r in [
                            (0.43, 0.91, 0.54, 0, 0),
                            (0.14, 0.51, -0.03, 0.51, 0.43),
                            (-0.05, 0.02, -0.31, 0.58, 0.46),
                            (-0.21, -0.23, -0.43, 0.44, 0.28),
                            (-0.54, -0.51, -0.48, 0, 0),
                        ]
                    ],
                    16,
                    16,
                    "lung",
                    False,
                    X,
                    "plate",
                )
            stroke(
                "cheek hook",
                "talon",
                [
                    (s * (x + k), y + h, -12.41 + d, w, w * 0.73)
                    for k, h, d, w in [
                        (0.36, 0.26, -0.13, 0.08),
                        (0.15, -0.06, -0.24, 0.23),
                        (0.12, -0.27, -0.45, 0.159),
                        (-0.14, -0.65, -0.62, 0),
                    ]
                ],
                17,
                11,
                "lung",
                False,
                X,
                "blade",
            )
    # Low threshold also leads to the spawn floor.
    stroke(
        "threshold",
        "rib",
        [(x, 0.008, -12.8 + 0.04 * x * x, 0.09 * w, 1.34 * w) for x, w in [(-5, 0), (-4, 1), (0, 1), (4, 1), (5, 0)]],
        33,
        14,
        "base",
        False,
        Y,
    )


def nursery():
    # The rear wall is blind, with two passages around it to the works.
    for s in (-1, 1):
        stroke(
            "septum",
            "crease",
            [
                (s * x, y, z, w, h)
                for x, y, z, w, h in [
                    (2.18, -0.23, 2.78, 2.61, 0.81),
                    (2.23, 1.23, 2.9, 2.85, 0.74),
                    (2.24, 3.74, 3.04, 2.66, 0.49),
                    (2.04, 5.74, 2.96, 2.47, 0.56),
                    (2.05, 7.8, 2.23, 2.54, 0.86),
                ]
            ],
            36,
            37,
            "lung",
            True,
            X,
            "door",
        )
        for i in range(4):
            x = 0.67 + 1.2 * i
            stroke(
                "partition rib",
                "rib",
                [
                    (s * k * x, y, z, w, h)
                    for k, y, z, w, h in [
                        (0.81, -0.07, 2.32, 0.97, 0.88),
                        (1.01, 1.0, 2.39, 0.67, 0.63),
                        (1, 3.2, 2.62, 0.49, 0.54),
                        (1.11, 5.43, 2.54, 0.47, 0.69),
                        (0.77, 7.63, 1.98, 0.65, 0.75),
                    ]
                ],
                29,
                17,
                "lung",
                False,
                X,
                "fold",
            )
        # Low cover leaves clear routes on either side.
        for x, z in [(6.77, -4.92), (7.0, -1.37)]:
            bud("cover", "armour", (x * s, 0.14, z), 1.13, 1.34, 1.16, "base", X, True, 19, 24)
            loop("lip", "flange", np.array((x * s, 0.69, z)), X * 0.97, Z * 1.05, 0.18, bone="base")
    stroke(
        "counter",
        "armour",
        [
            (x, y, -0.82 - 0.04 * x * x, w, h)
            for x, y, w, h in [
                (-4.79, 0.1, 0, 0),
                (-4.04, 0.38, 0.7, 0.91),
                (-2.11, 0.41, 0.62, 1.21),
                (0.03, 0.38, 0.61, 1.19),
                (1.38, 0.25, 0.63, 0.98),
                (1.93, 0, 0, 0),
            ]
        ],
        38,
        21,
        "base",
        True,
        Y,
        "plate",
    )
    for i in range(5):
        x = -3.92 + i * 1.22
        c = np.array((x, 1.02, -0.89 - 0.04 * x * x))
        loop("egg cup", "gristle", c, X * 0.47, Z * 0.51, 0.158, 31, 12, "base")
        bud("albumen", "crease", c, 0.47, 0.17, 0.49, "base")
        if i != 1:
            h = [0.92, 0, 0.65, 1.04, 0.51][i]
            bud("brood", "egg", c + Y * 0.18, 0.415, h, 0.4, "base", n=19, m=21)
        for s in (-1, 1):
            stroke(
                "clasp",
                "talon",
                [
                    (*(c + X * s * u + Y * v - Z * 0.34), w, w)
                    for u, v, w in [(0.38, -0.53, 0.09), (0.46, -0.12, 0.17), (0.33, 0.15, 0.104), (0.15, 0.24, 0)]
                ],
                15,
                9,
                "base",
                False,
                Z,
                "blade",
            )
    # The heart is ensnared by the broken ends of the back ribs.
    bud("cardiac bulb", "heart", (0, 2.81, 6.88), 2.04, 2.68, 1.58, "pump", X, True, 46, 46)
    for s in (-1, 1):
        for i in range(4):
            y = 1.3 + i * 0.91
            stroke(
                "cardiac rib",
                "talon",
                [
                    (s * x, y + v, z, w, w * 0.88)
                    for x, v, z, w in [
                        (0.18, 0.13, 8.42, 0.18),
                        (1.66, 0.05, 7.9, 0.47),
                        (2.02, -0.05, 6.32, 0.32),
                        (1.55, 0.12, 5.54, 0.18),
                        (0.93, 0.67, 5.42, 0),
                    ]
                ],
                29,
                15,
                "pump",
                False,
                Y,
                "blade",
            )
        stroke(
            "artery",
            "lip",
            [
                (s * x, y, z, w, h)
                for x, y, z, w, h in [
                    (0.71, 3.81, 6.77, 0.64, 0.59),
                    (1.12, 4.94, 6.72, 0.52, 0.5),
                    (2.07, 5.49, 6.28, 0.43, 0.49),
                    (3.58, 6.59, 5.26, 0.38, 0.41),
                ]
            ],
            27,
            16,
            "lung",
            False,
            Z,
            "fold",
        )
    c = np.array((0.0, 2.91, 5.43))
    loop("heart sac", "lip", c, X * 1.1, Y * 1.63, 0.26, 64, 16, "pump")
    bud("furnace", "lamp", c - Z * 0.085, 1.15, 1.59, 0.66, "pump", n=31, m=34)
    for i in range(6):
        s = 1 if i % 2 else -1
        y = 1.66 + i * 0.46
        stroke(
            "nerve",
            "nerve",
            [
                (s * x, y + v, z, w, w)
                for x, v, z, w in [
                    (1.52, -0.36, 5.84, 0.23),
                    (1.0, -0.21, 5.12, 0.14),
                    (0.64, 0, 4.66, 0.09),
                    (0.036, 0.44, 4.62, 0),
                ]
            ],
            19,
            9,
            "pump",
            False,
            Y,
        )


def grow(scale):
    global quality
    quality = scale
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.preferences.edit.use_global_undo = False
    body()
    ribs()
    mouth()
    nursery()
    from nest_details import crown, rim, lips, organs, vents

    crown()
    rim()
    lips()
    organs()
    vents()
    # Gritty cords under the overhanging mulch, flattened by traffic at the gate.
    for i in range(120):
        a = tau * i / 120
        f, b = radial(a), radial(a + pi / 2)
        reach = rng.uniform(14.57, 14.92)
        spread = rng.uniform(-0.48, 0.48)
        width = rng.uniform(0.16, 0.43)
        size = 0.18 if cos(a) > 0.96 else 1.0
        stroke(
            "fray",
            "mud" if i % 4 else "crease",
            [
                (*(f * (reach + r) + Y * y * size + b * d * spread), width * w, h * size)
                for r, d, y, w, h in [
                    (-1.9, 0.09, 0.39, 0.79, 0.34),
                    (-0.97, 0.8, 0.24, 1, 0.26),
                    (-0.51, 0.25, 0.13, 0.89, 0.18),
                    (-0.16, -0.33, 0.062, 0.55, 0.08),
                    (0.06, 0.08, -0.012, 0, 0),
                ]
            ],
            12,
            8,
            "base",
            False,
            b,
            "fold",
        )
    objects = list(bpy.context.scene.objects)
    print(
        "Sculpt", sum(len(o.data.polygons) * 2 for o in objects), "triangles on", len(objects), "surfaces", flush=True
    )
    return objects


if __name__ == "__main__":
    sys.modules["nest"] = sys.modules[__name__]
    grow(5)
    master.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=str(master), compress=True)
