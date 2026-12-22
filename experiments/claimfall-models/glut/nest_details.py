"""Hooks, ventral scutes, vascular cords and the transition to mulch."""

from nest import X, Y, Z, tau, pi, unit, np, rng, sin, cos, radial, ramp, stroke, loop, spline


def crown():
    for j in range(8):
        a = (j + 0.5) * tau / 8 + 0.15 * (int(j == 0) - int(j == 7))
        f = radial(a)
        b = radial(a + pi / 2)
        q = 1 if j < 4 else -1
        if j in (0, 1, 3, 4, 6, 7):
            off = -0.58 * q if j in (0, 7) else 0.25 * q
            # Three older shields overlap the growing root of each blade.
            for i in range(3):
                c = f * (12.71 + 0.46 * i) + b * off + Y * (2.04 + 0.95 * i)
                size = 1.25 - 0.082 * i
                rows = [
                    (*(c + f * r + Y * h + b * d * q), w * size, z * size)
                    for r, h, d, w, z in [
                        (-0.67, -1.31, 0, 0, 0),
                        (-0.29, -0.31, 0, 0.84, 0.95),
                        (0.02, 0.16, 0.03, 1, 1),
                        (0.11, 0.53, 0.05, 0.95, 1.0),
                        (0.21, 0.64, 0.19, 0.72, 0.79),
                        (0.45, 1.12, 0.36, 0, 0),
                    ]
                ]
                stroke("greave", "talon" if i == 2 else "armour", rows, 19, 24, "lung", False, b, "plate")
                stroke(
                    "barb",
                    "horn",
                    [
                        (*(c + f * r + Y * h + b * d * q), w, w * 0.87)
                        for r, h, d, w in [
                            (0.2, -0.26, 0, 0.11),
                            (0.85, 0.26, 0, 0.33),
                            (1.25, 0.62, 0.046, 0.24),
                            (1.42, 1.17, 0.086, 0),
                        ]
                    ],
                    14,
                    10,
                    "lung",
                    False,
                    b,
                    "blade",
                )
        # Horn lips bind the field to the rest of the rib.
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
        for i in range(5):
            t = 0.044 + i * 0.123
            w = (0.77 + 1.14 * sin(pi * t * 0.9)) * (1.16 if j in (0, 2, 5, 7) else 1.0)

            def plate(u):
                r, y = spline(spine, np.atleast_1d(u))[0]
                return f * (r + 0.15) + b * (0.23 * sin(8 * u + a)) + Y * (y + 0.26)

            normal = unit(np.cross(b, plate(t + 0.04) - plate(t)))
            if normal[1] < 0:
                normal = -normal
            c = plate(t + 0.066)
            h = 0.70 + 0.43 * sin(pi * t)
            rows = []
            for d in np.linspace(-1, 1, 13):
                r = (1 - abs(d) ** 2) ** 0.35
                pt = c + b * d * w + normal * h * r + f * 0.15 * (1 - d * d)
                rows.append((*pt, 0.109 * r, 0.17 * r))
            stroke("scute rim", "armour", rows, 22, 10, "lung", False, f, "fold")
            c = plate(t + 0.03) + normal * 0.96 * h
            stroke(
                "midrib",
                "rib" if i % 2 else "flange",
                [
                    (*(c + f * u + normal * v), r, r * 0.71)
                    for u, v, r in [
                        (-1, -0.46, 0),
                        (-0.22, -0.03, 0.19),
                        (0.27, 0.09, 0.23),
                        (0.67, 0.24, 0.122),
                        (1.15, 0.41, 0),
                    ]
                ],
                18,
                11,
                "lung",
                False,
                b,
                "blade",
            )
    # A keel in the bald saddle behind the upper jaw.
    for i in range(4):
        y = 6.24 + i * 0.73
        z = -10.73 + i * 1.72
        w = 2.41 - 0.43 * i
        stroke(
            "brow scale",
            "armour",
            [
                (0, y + v, z + d, r * w, r * 0.78)
                for v, d, r in [
                    (1.22, 1.71, 0),
                    (0.48, 0.39, 0.79),
                    (0.25, -0.31, 1),
                    (0.24, -0.83, 0.63),
                    (0.1, -1.33, 0),
                ]
            ],
            23,
            23,
            "lung",
            False,
            X,
            "plate",
        )
        stroke(
            "brow tooth",
            "horn",
            [
                (0, y + v, z + d, r, r * 0.82)
                for v, d, r in [(0.4, 0.29, 0.16), (0.93, -0.31, 0.43), (1.63, -0.65, 0.29), (2.1, -0.5, 0)]
            ],
            19,
            13,
            "lung",
            False,
            X,
            "blade",
        )


def rim():
    for j in range(65):
        a = (j + rng.uniform(-0.23, 0.23)) * tau / 65
        f = radial(a)
        b = radial(a + pi / 2)
        d = rng.uniform(-1, 1)
        reach = rng.uniform(14.0, 14.98)
        if cos(a) > 0.928:
            continue
        # Run a tendon from the mantle to two tendrils vanishing in earth.
        c = f * (reach - 1.24)
        sizes = rng.uniform(0.68, 1.38)
        stroke(
            "rhizome",
            "crease" if j % 4 else "lip",
            [
                (*(c + f * v + b * o * d + Y * y), w * sizes, h * sizes)
                for v, o, y, w, h in [
                    (-3.3, 0.42, 4.48, 0, 0),
                    (-2.1, -0.37, 3, 0.22, 0.48),
                    (-1.38, 0.16, 1.51, 0.41, 0.56),
                    (-0.38, 0.54, 0.57, 0.54, 0.49),
                    (0.67, 0.06, 0.104, 0.41, 0.17),
                    (1.23, 0.37, 0.001, 0, 0),
                ]
            ],
            24,
            13,
            "lung",
            False,
            b,
            "fold",
        )
        for s in (-1, 1):
            stroke(
                "rootlet",
                "mud",
                [
                    (*(c + f * v + b * (o * s + 0.3 * d) + Y * y), w, w * 0.71)
                    for v, o, y, w in [
                        (-1.0, 0, 0.52, 0.08),
                        (-0.21, 0.28, 0.42, 0.31),
                        (0.47, 0.58, 0.19, 0.26),
                        (0.84, 1.1, 0.098, 0.149),
                        (1.14, 1.41, 0, 0),
                    ]
                ],
                12,
                8,
                "base",
                False,
                b,
            )
    # The pale throat comb signals scale and direction.
    for i in range(11):
        z = -13.74 + i * 1.36
        for s in (-1, 1):
            stroke(
                "palate",
                "floor" if i % 3 else "rib",
                [
                    (s * x, y, z + d, w, h)
                    for x, y, d, w, h in [
                        (0, 0.037, 0.41, 0, 0),
                        (0.57, 0.064, 0.24, 0.061, 0.24),
                        (2.21, 0.059, -0.13, 0.072, 0.38),
                        (3.12, 0.05, -0.08, 0.091, 0.4),
                        (4.03, 0.017, 0.43, 0, 0),
                    ]
                ],
                24,
                11,
                "base",
                False,
                Y,
                "plate",
            )


def lips():
    for s in (-1, 1):
        bone = "valve" + str(s)
        for i in range(7):
            y = 0.32 + i * 0.69 + (0.27 if s > 0 else 0)
            x = 4.09 + 0.28 * sin(y * 0.79) - 0.53 * ramp(y, 3.3, 4.66)
            z = -11.32 - 0.47 * sin(y * 0.42)
            c = np.array((s * x, y, z))
            loop(
                "alveolus",
                "lining",
                c - X * s * 0.176 - Z * 0.046,
                Y * 0.262,
                unit(Z - X * 0.36 * s) * 0.344,
                0.081,
                21,
                8,
                bone,
            )
            stroke(
                "marginal tendon",
                "gristle",
                [
                    (*(c + X * s * u + Z * v + Y * d), r, r * 0.61)
                    for u, v, d, r in [
                        (-0.1, -0.33, 0.15, 0),
                        (0.12, -0.34, 0.21, 0.087),
                        (0.39, -0.21, 0.34, 0.066),
                        (0.57, 0.13, 0.63, 0),
                    ]
                ],
                12,
                8,
                bone,
                False,
                Y,
            )
        for i in range(5):
            y = 0.22 + i * 1.07
            stroke(
                "hinge",
                "lip",
                [
                    (s * x, y + v, z, w, w * 0.89)
                    for x, v, z, w in [
                        (4.12, 0.53, -11.29, 0.28),
                        (5.05, 0.12, -10.87, 0.53),
                        (6.24, 0.24, -10.86, 0.49),
                        (8.47, 0.62, -10.32, 0.28),
                    ]
                ],
                20,
                14,
                bone,
                False,
                Y,
                "fold",
            )
    for i in range(9):
        x = (i - 4) * 1.02
        y = 6.09 - 0.039 * x * x
        stroke(
            "maxillary scale",
            "rib",
            [
                (x * r, y + v, z, w, h)
                for r, v, z, w, h in [
                    (0.9, 0.68, -11.29, 0, 0),
                    (1, 0.42, -11.96, 0.52, 0.41),
                    (1.02, -0.12, -12.27, 0.62, 0.32),
                    (0.99, -0.41, -12.41, 0.49, 0.18),
                    (0.95, -0.77, -12.44, 0, 0),
                ]
            ],
            18,
            15,
            "lung",
            False,
            X,
            "plate",
        )


def organs():
    for i in range(5):
        x = -3.92 + i * 1.22
        c = np.array((x, 1.02, -0.89 - 0.04 * x * x))
        for j in range(6):
            a = j * tau / 6 + 0.33
            f = radial(a)
            b = radial(a + pi / 2)
            stroke(
                "calyx",
                "rib",
                [
                    (*(c + f * r + Y * y + b * v), w, h)
                    for r, y, v, w, h in [
                        (0.58, -0.7, -0.11, 0.08, 0.07),
                        (0.55, -0.19, 0, 0.31, 0.16),
                        (0.49, 0.08, 0.04, 0.24, 0.15),
                        (0.396, 0.21, 0.073, 0.18, 0.097),
                        (0.34, 0.32 + 0.14 * cos(i + j), 0.087, 0, 0),
                    ]
                ],
                13,
                10,
                "base",
                False,
                b,
                "plate",
            )
        if i in (0, 3):
            for s in (-1, 1):
                stroke(
                    "egg hook",
                    "tooth",
                    [
                        (*(c + X * s * k + Y * y - Z * z), w, w * 0.64)
                        for k, y, z, w in [
                            (0.31, 0.41, 0.02, 0.092),
                            (0.38, 0.68, 0.16, 0.102),
                            (0.29, 1.045, 0.09, 0.052),
                            (0.16, 1.14, 0.01, 0),
                        ]
                    ],
                    16,
                    10,
                    "base",
                    False,
                    X,
                    "blade",
                )
    for i in range(7):
        x = -4.08 + i * 0.83
        stroke(
            "socket plate",
            "rib",
            [
                (x + 0.19 * sin(y * 3), y, z - 0.04 * x * x, w, h)
                for y, z, w, h in [
                    (-0.02, -1.54, 0, 0),
                    (0.31, -1.84, 0.51, 0.25),
                    (0.51, -1.94, 0.39, 0.26),
                    (0.73, -1.67, 0.26, 0.19),
                    (0.86, -1.5, 0, 0),
                ]
            ],
            14,
            12,
            "base",
            False,
            X,
            "plate",
        )
    for i in range(10):
        s = (-1) ** i
        y = 1.39 + i * 0.322
        z = 4.57 + 0.17 * (y - 2.9) ** 2
        stroke(
            "coronary",
            "crease" if i % 3 else "nerve",
            [
                (s * x, y + d, z + k, w, w * 0.77)
                for x, d, k, w in [
                    (1.94, -0.12, 2, 0.13),
                    (1.33, -0.32, 0.78, 0.26),
                    (1.04, -0.11, 0.42, 0.13),
                    (0.7, -0.09, 0.178, 0.084),
                    (0.47, 0.16, 0.136, 0.063),
                    (-0.02, 0.4, 0.21, 0),
                ]
            ],
            22,
            10,
            "pump",
            False,
            Y,
            "fold",
        )


def vents():
    # Skin descends in flutes from each ocellus to the field of mulch.
    for j in range(1, 8):
        f = radial(j * tau / 8)
        b = radial(j * tau / 8 + pi / 2)
        for s in (-1, 1):
            for k in range(3):
                gap = 0.37 + 0.75 * k

                def tendon(r, y, d):
                    return f * r + b * s * (d + 0.09 * sin(3 * y + j)) + Y * y

                rows = [
                    (*tendon(r, y, d), w, h)
                    for r, y, d, w, h in [
                        (7.2, 6.1, 1.61, 0, 0),
                        (8.61, 6.82, 1.09 + 0.31 * k, 0.32, 0.59),
                        (9.72, 6.17, 0.51 + gap, 0.49, 0.64),
                        (10.97, 5.02, gap, 0.42, 0.66),
                        (11.85, 3.72, gap - 0.11, 0.57, 0.56),
                        (12.72, 1.92, gap + 0.17, 0.49, 0.55),
                        (13.48, 0.8, gap + 0.61, 0.43, 0.41),
                        (14.75, -0.014, gap + 0.54, 0, 0),
                    ]
                ]
                stroke("gill", "lip" if k == 0 else "hide", rows, 32, 15, "lung", False, b, "fold")
            for i in range(3):
                y = 4.37 - i * 1.39
                r = 11.7 + i * 0.73
                d = 0.93 + 0.32 * cos(j + i)
                rows = [
                    (*(f * (r + u) + b * s * h + Y * (y + v)), w, w * 0.56)
                    for u, h, v, w in [
                        (-1.46, d + 0.41, 1.67, 0),
                        (-0.18, d, 0.59, 0.74),
                        (0.4, d - 0.07, -0.14, 0.97),
                        (0.71, d + 0.05, -0.48, 0.77),
                        (0.82, d + 0.23, -1.21, 0),
                    ]
                ]
                stroke("vent", "armour", rows, 18, 17, "lung", False, b, "plate")
        c = f * 9.07 + Y * 7.68
        loop("eyelid", "crease", c, b * 0.89, unit(Y - f) * 1.22, 0.176, 42, 11)
        for s in (-1, 1):
            stroke(
                "glow lid",
                "talon",
                [
                    (*(c + b * s * v + unit(Y - f) * d + unit(Y + f) * z), w, w * 0.71)
                    for v, d, z, w in [
                        (0, -1.38, -0.31, 0),
                        (0.72, -0.67, -0.12, 0.29),
                        (0.92, 0.04, 0.01, 0.28),
                        (0.66, 0.77, 0.14, 0.24),
                        (-0.12, 1.42, 0.02, 0),
                    ]
                ],
                19,
                11,
                "lung",
                False,
                unit(Y + f),
                "blade",
            )
    for j in range(2, 78):
        a = tau * j / 80
        f = radial(a)
        b = radial(a + pi / 2)
        k = rng.random()
        if cos(a) > 0.976:
            continue
        reach = 14.88 - 0.48 * k
        stroke(
            "mulch lobe",
            "mud" if j % 3 else "lip",
            [
                (*(f * (reach + r) + Y * h + b * d), w, y)
                for r, h, d, w, y in [
                    (-2.61, 0.83, 0.14, 0.32, 0.44),
                    (-1.71, 0.69, 0.41, 0.81, 0.72),
                    (-0.72, 0.28, -0.23, 0.87, 0.47),
                    (-0.38, 0.15, -0.26, 0.58, 0.21),
                    (0.12, 0.001, 0.18, 0, 0),
                ]
            ],
            15,
            11,
            "base",
            False,
            b,
            "fold",
        )
