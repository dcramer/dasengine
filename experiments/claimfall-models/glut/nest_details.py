"""Hooks, ventral scutes, vascular cords and the transition to mulch."""

from nest import X, Y, Z, tau, pi, unit, np, rng, sin, cos, radial, ramp, stroke, loop, spline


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
