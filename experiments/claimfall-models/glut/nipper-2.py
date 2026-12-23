"""The stray. Sculpt in metres over the master and its baked Nipper reduction."""

import sys
from pathlib import Path

import numpy as np
from glb import Model
from graft import (
    V,
    X,
    Y,
    Z,
    bones,
    cloth,
    cord,
    loft,
    mix,
    oval,
    ring,
    rng,
    save,
    steps,
    tau,
    unit,
)
from numpy import cos, pi, sin
from stray_body import edit, remove
from stray_body import wounds as healed_mask
from stray_rig import rig
from wear import binding, fray, notch
from wear_maps import transfer, weather


def plate(b, k, p, q, w, h, axis=X, detail=18):
    loft(
        b,
        k,
        [
            (*(p + (q - p) * t), r * w, r * h)
            for t, r in [
                (0, 0.05),
                (0.012, 0.79),
                (0.043, 1),
                (0.215, 1),
                (0.52, 1),
                (0.79, 1),
                (0.957, 1),
                (0.988, 0.79),
                (1, 0.05),
            ]
        ],
        detail,
        24,
        axis,
        0.36,
        0.004,
    )


def peg(b, c, d, r=0.009):
    d = unit(d)
    a = unit(np.cross(d, Y if abs(d[1]) < 0.87 else X))
    h = np.cross(d, a)
    oval(b, "iron", c, (1.25 * r, 1.25 * r, r * 0.34), 8, 15, 0.63, basis=[a, h, d])
    oval(b, "rivets", c + d * 0.22 * r, (r, r, 0.55 * r), 9, 17, 0.71, basis=[a, h, d])
    cord(
        b,
        "black",
        [
            c - a * r * 0.63 + d * 0.69 * r,
            c + d * 0.763 * r,
            c + a * r * 0.63 + d * 0.69 * r,
        ],
        0.082 * r,
        6,
        6,
    )


def pick():
    b = "hook.r"
    base = bones[b]
    tip = V([0.768, 1.168, -0.748])
    d = unit(tip - base)
    x = unit(np.cross(Y, d))
    h = np.cross(d, x)

    def p(t):
        return base + d * t

    loft(
        b,
        "ash",
        [
            (*p(t), w, w * 1.21)
            for t, w in [
                (-0.081, 0.002),
                (-0.054, 0.048),
                (0.025, 0.052),
                (0.184, 0.044),
                (0.378, 0.038),
                (0.604, 0.041),
                (0.726, 0.048),
                (0.869, 0.047),
                (0.88, 0.008),
            ]
        ],
        56,
        28,
        x,
        0.825,
        0.013,
    )
    # A longitudinal split arrested with wire. The grain peels towards the socket.
    for i in [-1, 1]:
        out = i * x
        for j in range(3 if i < 0 else 1):
            a = p(0.27 + 0.041 * j) + out * 0.041 + h * (0.016 * j - 0.012)
            cord(
                b,
                "horn",
                [
                    a - 0.008 * out,
                    a + 0.083 * d,
                    a + 0.152 * d - 0.004 * out,
                    a + 0.187 * d - 0.014 * out,
                ],
                [0.001, 0.004, 0.002, 0.0003],
                21,
                6,
                h,
            )
            loft(
                b,
                "brand" if j == 0 else "ash",
                [
                    (*(a + d * t + out * r), w, w * 0.42)
                    for t, r, w in [
                        (0, -0.012, 0.001),
                        (0.066, 0.001, 0.005),
                        (0.128, 0.008, 0.004),
                        (0.155 + 0.013 * j, 0.017 + 0.006 * j, 0.0006),
                    ]
                ],
                19,
                8,
                h,
                0.6,
                0.053,
            )
    binding(cord, b, p(0.292), 0.011 * d, x * 0.044, h * 0.051, 5, 0.0049)
    binding(cord, b, p(0.479), 0.014 * d, x * 0.043, h * 0.053, 4, 0.0054)
    for j in range(3):
        t = 0.62 + 0.032 * j
        ring(b, "hide", p(t), x * 0.044, h * 0.053, 0.009, 34, 8)
    for t in [0.72, 0.874]:
        ring(b, "rivets", p(t), x * 0.048, h * 0.054, 0.006, 36, 7)
    # The poll and the cutting head have one tapered eye around the haft.
    center = p(0.818)

    def point(v):
        return center + h * v - d * (0.77 * v * v + 0.058 * v) + x * 0.031 * v

    def blade(k, rows):
        steel = loft(
            b, k, [(*point(t), a, r) for t, a, r in rows], 42, 45, x, 0.625, 0.011
        )
        q = steel - center
        u, v = q @ x, q @ h
        if rows[-1][0] > 0.24:
            # Adze end battered against rock. Rounded corners and two lost chips.
            dent = (
                0.031 * mix(abs(u), 0.054, 0.095)
                + notch(u + 0.023, 0.024, 0.027)
                + notch(u + 0.052, 0.01, 0.016)
            )
            steel -= h * (dent * mix(v, 0.212, 0.262))[:, :, None]
        elif rows[0][0] < -0.3:
            steel += (
                h * (notch(v + 0.295, 0.022, 0.016) * mix(u, 0.0, 0.015))[:, :, None]
            )

    blade(
        "iron",
        [
            (-0.412, 0.014, 0.016),
            (-0.343, 0.019, 0.02),
            (-0.278, 0.026, 0.029),
            (-0.144, 0.034, 0.043),
            (-0.076, 0.063, 0.066),
            (0, 0.078, 0.088),
            (0.072, 0.064, 0.062),
            (0.145, 0.047, 0.036),
            (0.23, 0.082, 0.021),
        ],
    )
    blade(
        "edge",
        [
            (-0.50, 0.0007, 0.0009),
            (-0.467, 0.006, 0.007),
            (-0.408, 0.015, 0.017),
        ],
    )
    blade(
        "iron",
        [
            (0.205, 0.073, 0.028),
            (0.24, 0.089, 0.017),
            (0.265, 0.097, 0.006),
            (0.268, 0.092, 0.001),
        ],
    )
    for side in [-1, 1]:
        # Hammer-polished flats and grind marks at the toe.
        path = [
            point(t) + x * side * r
            for t, r in [
                (-0.491, 0.002),
                (-0.444, 0.011),
                (-0.394, 0.016),
                (-0.382, 0.015),
            ]
        ]
        cord(b, "brand", path, [0.0004, 0.0028, 0.0021, 0.0003], 24, 7, d)
        for j in range(6):
            t = -0.46 + 0.0081 * j
            q = point(t) + x * side * (0.01 + 0.00131 * j)
            cord(
                b,
                "edge",
                [q + 0.009 * d, q, q - 0.009 * d + 0.004 * h],
                [0.00017, 0.00086, 0.00023],
                5,
                6,
                x,
            )
    for s in [-1, 1]:
        peg(b, center + x * s * 0.077, x * s, 0.017)
        cord(
            b,
            "rivets",
            [
                point(t) + x * s * a
                for t, a in [
                    (-0.313, 0.023),
                    (-0.183, 0.029),
                    (-0.105, 0.047),
                    (-0.047, 0.067),
                ]
            ],
            [0.001, 0.004, 0.005, 0.001],
            17,
            8,
        )
    # The old tendon tunnel constricts into a pair of hooked calluses.
    loft(
        b,
        "flesh",
        [
            (*p(t), a, r)
            for t, a, r in [
                (-0.113, 0.007, 0.012),
                (-0.043, 0.068, 0.079),
                (0.022, 0.09, 0.092),
                (0.114, 0.066, 0.077),
                (0.204, 0.061, 0.063),
                (0.252, 0.038, 0.046),
            ]
        ],
        36,
        38,
        x,
        0.878,
        0.068,
    )
    for j in range(9):
        v = tau * (j + 0.172 * sin(4 * j)) / 9
        out = cos(v) * x + sin(v) * h
        end = 0.221 + 0.081 * sin(4 * v + 0.6)
        cord(
            b,
            "horn" if j % 3 else "healed",
            [
                p(-0.046) + out * 0.044,
                p(0.036) + out * 0.076,
                p(0.107) + out * 0.069,
                p(end - 0.038) + out * 0.056,
                p(end) + out * 0.036,
            ],
            [0.021, 0.03, 0.026, 0.011, 0.0004],
            22,
            12,
            d,
            0.078,
        )
    for j in range(6):
        t = 0.078 + 0.024 * j
        v = np.linspace(0, tau, 47)
        seam = np.array(
            [
                p(t + 0.014 * sin(4 * a + j * 0.72) + 0.006 * sin(11 * a))
                + (x * cos(a) + h * sin(a))
                * (0.089 - 0.0053 * j + 0.0031 * cos(3 * a + j))
                for a in v
            ]
        )
        cord(
            b,
            "healed" if j % 3 == 1 else "horn",
            seam,
            0.006 + 0.002 * sin(j),
            67,
            9,
            d,
            0.124,
        )
    for j in range(3):
        t = 0.163 + 0.026 * j
        ring(b, "healed", p(t), 0.056 * x, 0.064 * h, 0.011, 41, 10)
    # Hard remnants of the snapped horn behind the overgrowth.
    for j in range(4):
        a = (
            p([0.058, 0.025, 0.076, 0.04][j])
            + (0.062 + j * 0.007) * h
            + x * (j - 1.5) * 0.031
        )
        cord(
            b,
            "bone",
            [
                a - 0.04 * h,
                a,
                a + 0.036 * d + (0.037 + 0.011 * cos(j * 4)) * h,
                a
                + d * (0.091 + 0.046 * cos(j * 3))
                + (0.022 + 0.014 * sin(j * 4)) * h
                + x * 0.017 * cos(j * 2),
            ],
            [0.019, 0.024, 0.014, 0.008 if j == 3 else 0.002],
            16,
            13,
            x,
            0.097,
        )


def head():
    b = "head"
    # Narrow stop and long muzzle. The lower mandible closes inside the cheek arch.
    loft(
        b,
        "chin",
        [
            (0, 0.455, -0.321, 0.061, 0.047),
            (0, 0.461, -0.4, 0.138, 0.131),
            (0, 0.46, -0.516, 0.166, 0.139),
            (0, 0.433, -0.612, 0.113, 0.102),
            (0, 0.394, -0.712, 0.091, 0.068),
            (0, 0.388, -0.802, 0.079, 0.058),
            (0, 0.387, -0.853, 0.057, 0.04),
            (0, 0.38, -0.884, 0.005, 0.003),
        ],
        86,
        57,
        X,
        0.88,
        0.029,
    )
    loft(
        b,
        "socket",
        [
            (0, 0.36, -0.48, 0.082, 0.026),
            (0, 0.325, -0.573, 0.112, 0.071),
            (0, 0.312, -0.68, 0.084, 0.059),
            (0, 0.306, -0.795, 0.062, 0.042),
            (0, 0.317, -0.841, 0.003, 0.007),
        ],
        42,
        34,
    )
    jaw = "jaw.l"
    loft(
        jaw,
        "horn",
        [
            (0, 0.383, -0.431, 0.048, 0.026),
            (0, 0.335, -0.521, 0.112, 0.071),
            (0, 0.279, -0.617, 0.094, 0.045),
            (0, 0.257, -0.735, 0.071, 0.047),
            (0, 0.267, -0.81, 0.065, 0.035),
            (0, 0.286, -0.845, 0.003, 0.003),
        ],
        48,
        37,
        X,
        0.828,
        0.064,
    )
    oval(b, "nose", (0, 0.398, -0.853), (0.066, 0.041, 0.05), 33, 47, 0.832, 0.029)
    for s in [-1, 1]:
        a = V([0.037 * s, 0.404, -0.888])
        oval(b, "socket", a, (0.023, 0.014, 0.015), 15, 23)
        cord(
            b,
            "chin",
            [
                a - X * 0.022 * s,
                a + 0.019 * Y - 0.007 * Z,
                a + 0.028 * s * X + 0.002 * Y + 0.004 * Z,
                a + 0.015 * s * X - 0.011 * Y,
            ],
            [0.005, 0.009, 0.008, 0.001],
            22,
            10,
            Z,
        )
        for i in range(4):
            a = V([s * 0.127, 0.373 + i * 0.026, -0.469])
            cord(
                b,
                "horn" if i < 3 else "flesh",
                [
                    a + 0.086 * Z,
                    a + 0.024 * s * X + 0.015 * Y,
                    a + 0.01 * s * X - 0.101 * Z,
                    a - 0.026 * s * X - 0.192 * Z - 0.035 * Y,
                ],
                [0.024, 0.035, 0.026, 0.004],
                29,
                14,
                Y,
                0.097,
            )
        for upper in [True, False]:
            p = b if upper else jaw

            def row(t, s=s, upper=upper):
                return V(
                    [
                        s * (0.107 - 0.055 * t),
                        (
                            0.372 - 0.03 * t + 0.009 * sin(1.44 * pi * t)
                            if upper
                            else 0.303 - 0.018 * sin(t * pi)
                        ),
                        -0.552 - 0.277 * t,
                    ]
                )

            cord(
                p,
                "gum",
                [row(t) for t in np.linspace(0, 1, 10)],
                np.linspace(0.019, 0.011, 10),
                41,
                18,
                Y,
                0.053,
            )
            cord(
                p,
                "chin",
                [
                    row(t) + (0.016 * Y if upper else -0.012 * Y) + 0.007 * s * X
                    for t in np.linspace(0, 1, 11)
                ],
                np.linspace(0.019, 0.008, 11),
                40,
                14,
                Y,
                0.073,
            )
            for i in range(12):
                if (i + s * 2) % 11 == 4:
                    continue
                t = (i + 0.12 + 0.39 * upper) / 12
                c = row(t)
                fang = i == (8 if upper else 10)
                length = 0.075 if fang else rng.uniform(0.023, 0.052) * (1 - 0.21 * t)
                h = Y * length * (-1 if upper else 1)
                r = 0.016 if fang else rng.uniform(0.0067, 0.012)
                d = 0.013 * Z + 0.004 * s * X
                cord(
                    p,
                    "bone",
                    [c - 0.084 * h, c + 0.193 * h, c + 0.647 * h + 0.28 * d, c + h + d],
                    [r * 0.77, r, r * 0.48, 0.00037],
                    16,
                    12,
                    X,
                    0.036,
                )
        eye(s)
        for j in range(3):
            start = V([0.077 * s, 0.405 + 0.01 * j, -0.748 + 0.011 * j])
            cord(
                b,
                "healed",
                [
                    start - 0.013 * s * X,
                    start,
                    start + 0.015 * s * X + 0.021 * Y + 0.04 * Z,
                    start + 0.008 * s * X + 0.049 * Y + 0.086 * Z,
                ],
                [0.0006, 0.002, 0.003, 0.0006],
                17,
                8,
                Y,
            )
        for j in range(5):
            t = 0.011 * j
            c = V([s * (0.063 + t * 0.49), 0.442 + t * 0.3, -0.743 + t * 2])
            cord(
                b,
                "flesh",
                [
                    c - 0.018 * s * X - 0.031 * Y,
                    c - 0.01 * s * X,
                    c + 0.003 * s * X + 0.02 * Y + 0.056 * Z,
                ],
                [0.001, 0.004, 0.0005],
                13,
                7,
                Z,
            )
        for j in range(11):
            c = V(
                [
                    s * (0.076 + 0.008 * cos(j * 1.52)),
                    0.367 + 0.027 * (j % 3) / 3,
                    -0.805 + j * 0.009,
                ]
            )
            oval(b, "nose", c, (0.0033, 0.0039, 0.0037), 6, 8)
    for j in [-1, 1]:
        for i in range(4):
            a = V([j * (0.008 + 0.013 * i), 0.348, -0.85 + i * 0.004])
            depth = 0.033 + 0.009 * sin(3.47 * i + j * 2)
            cord(
                b,
                "bone",
                [
                    a,
                    a - 0.019 * Y - 0.008 * Z,
                    a - depth * Y - 0.003 * Z + j * 0.003 * X,
                ],
                [0.008, 0.007, 0.0011],
                13,
                10,
                X,
                0.073,
            )
    for key, h, y in [("chin", b, 0.358), ("gum", jaw, 0.291)]:
        cord(
            h,
            key,
            [
                (x, y, -0.85 + 0.026 * (x / 0.056) ** 2)
                for x in np.linspace(-0.06, 0.06, 12)
            ],
            0.013,
            26,
            13,
            Y,
            0.047,
        )
    helmet()


def eye(s):
    b = "head"
    d = unit(V([s * 0.71, 0.091, -0.7]))
    a = unit(np.cross(Y, d))
    h = np.cross(d, a)
    p = V([0.113 * s, 0.489, -0.598])
    basis = [a, h, d]
    oval(b, "socket", p, (0.052, 0.033, 0.027), 19, 33, basis=basis)
    oval(b, "amber", p + 0.018 * d, (0.027, 0.019, 0.014), 20, 34, basis=basis)
    oval(b, "socket", p + 0.029 * d, (0.0065, 0.021, 0.005), 18, 26, basis=basis)
    oval(
        b, "glint", p + 0.033 * d + 0.01 * h - 0.009 * a, (0.0036, 0.0037, 0.002), 9, 12
    )
    for j in [1, -1]:
        pts = [
            p
            + a * (0.063 * t)
            + h * (j * 0.029 * (1 - t * t) - s * 0.024 * t)
            + d * (0.016 - 0.015 * t**2)
            for t in np.linspace(-1, 1, 11)
        ]
        cord(
            b,
            "flesh",
            pts,
            [
                0.004,
                0.009,
                0.011,
                0.01,
                0.012,
                0.012,
                0.012,
                0.011,
                0.012,
                0.009,
                0.003,
            ],
            30,
            12,
            d,
            0.052,
        )
        if j == 1:
            cord(
                b,
                "horn",
                [q + 0.026 * h for q in pts],
                [
                    0.005,
                    0.029,
                    0.028,
                    0.032,
                    0.029,
                    0.022,
                    0.023,
                    0.019,
                    0.015,
                    0.009,
                    0.003,
                ],
                31,
                17,
                d,
                0.077,
            )


def helmet():
    b = "head"

    # The torn lower margin disappears under the temple, beside the old lamp shoe.
    def form(u, v):
        q = tau * v
        tear = mix(cos(q), 0.12, 0.65) * mix(sin(q), -0.875, -0.392)
        arc = u * (
            1.408
            - 0.684 * tear
            - 0.045 * tear * sin(q * 49)
            + 0.152 * sin(q)
            - 0.247 * cos(q)
            + 0.039 * sin(11 * q)
            + 0.023 * sin(23 * q)
        )
        return np.stack(
            np.broadcast_arrays(
                0.182 * cos(q) * sin(arc),
                0.504 + 0.161 * cos(arc),
                -0.48 + 0.186 * sin(q) * sin(arc),
            ),
            -1,
        )

    u, v = steps(42)[:, None], steps(96)[None, :]
    cloth(b, "ochre", form(u, v))
    angles = np.linspace(0, 1, 90)
    cord(b, "iron", form(1, angles), 0.008, 135, 9, Y, 0.026)
    for j in range(8):
        a = form(1, 0.88 + j * 0.014)
        cord(
            b,
            "horn",
            [a - Y * 0.069, a + 0.003 * X, a + 0.009 * Y - 0.009 * X + 0.013 * Z],
            [0.017, 0.009, 0.0011],
            13,
            8,
            Z,
            0.074,
        )
    # A pressed brim, rolled bead and a folded bracket with an empty recess.
    brim = oval(
        b, "ochre", (0, 0.537, -0.601), (0.169, 0.013, 0.116), 36, 103, 0.766, 0.023
    )
    x, y, z = brim.transpose(2, 0, 1)
    cut = notch(x - 0.117, 0.07, 0.113, 0.175) + notch(x - 0.079, 0.017, 0.048)
    # Clip the corner back towards the temple without doubling the underside.
    z += np.maximum(0, -z - 0.554) * np.minimum(0.88, cut / 0.128)
    x -= np.maximum(0, x - 0.105) * 0.71 * mix(-z, 0.552, 0.637)
    y -= 0.021 * mix(x, 0.103, 0.159) * mix(-z, 0.595, 0.649)
    # Exposed dark laminate along the split where the brim was torn away.
    cord(
        b,
        "iron",
        [
            (0.058, 0.536, -0.691),
            (0.069, 0.536, -0.672),
            (0.075, 0.54, -0.638),
            (0.089, 0.536, -0.618),
            (0.118, 0.534, -0.582),
        ],
        [0.001, 0.003, 0.005, 0.004, 0.0006],
        24,
        10,
        X,
        0.143,
    )
    # Split bends up from the broken brim and heals against the crown.
    line = V(
        [
            [0.072, 0.539, -0.683],
            [0.086, 0.546, -0.656],
            [0.083, 0.553, -0.636],
            [0.098, 0.564, -0.622],
            [0.087, 0.591, -0.607],
            [0.066, 0.611, -0.604],
            [0.078, 0.629, -0.566],
            [0.042, 0.65, -0.536],
        ]
    )
    cord(
        b,
        "black",
        line,
        [0.005, 0.009, 0.009, 0.014, 0.01, 0.007, 0.005, 0.0005],
        50,
        11,
        X,
        0.087,
    )
    cord(
        b,
        "horn",
        line + V([0.005, 0.002, -0.003]),
        [0.001, 0.006, 0.011, 0.018, 0.014, 0.008, 0.004, 0.0004],
        47,
        15,
        X,
        0.132,
    )
    for j in [2, 4, 5]:
        q = line[j]
        cord(
            b,
            "horn",
            [
                q + 0.018 * Z - 0.042 * Y,
                q,
                q + 0.012 * Y - 0.011 * Z,
                q + 0.019 * Y - 0.032 * X - 0.013 * Z,
            ],
            [0.007, 0.013, 0.008, 0.0006],
            16,
            11,
            X,
            0.101,
        )
    for s in [-1, 1]:
        cord(
            b,
            "ochre",
            [
                (0.05 * s, 0.543, -0.659),
                (0.052 * s, 0.635, -0.581),
                (0.054 * s, 0.656, -0.481),
                (0.055 * s, 0.639, -0.39),
                (0.053 * s, 0.541, -0.309),
            ],
            [0.014, 0.015, 0.017, 0.014, 0.009],
            34,
            13,
        )
        for j in range(4):
            q = (0.132 + j * 0.124) if s == 1 else (0.423 - j * 0.105)
            a = form(0.978, q)
            d = unit(a - [0, 0.49, -0.48])
            peg(b, a, d, 0.007)
        for j in range(6):
            c = V([0.156 * s, 0.47 + j * 0.006, -0.513 + 0.029 * j])
            cord(
                b,
                "healed" if j % 3 == 1 else "horn",
                [
                    c - 0.07 * Y,
                    c + 0.016 * s * X,
                    c + 0.013 * s * X + 0.057 * Y,
                    c - 0.01 * s * X + Y * (0.086 + 0.03 * cos(j * 5)),
                ],
                [0.012, 0.021, 0.015, 0.001],
                16,
                12,
                Z,
                0.099,
            )
        plate(
            b,
            "rivets",
            V([s * 0.038, 0.548, -0.683]),
            V([s * 0.038, 0.633, -0.665]),
            0.01,
            0.014,
        )
        peg(b, V([s * 0.038, 0.567, -0.697]), -Z, 0.006)
    plate(b, "iron", V([0, 0.542, -0.669]), V([0, 0.624, -0.654]), 0.055, 0.009)
    plate(
        b,
        "edge",
        V([-0.052, 0.557, -0.689]),
        V([0.052, 0.557, -0.689]),
        0.007,
        0.006,
        Y,
    )
    for j in range(4):
        cord(
            b,
            "edge",
            [
                form(t, 0.631 + j * 0.009 + t * 0.039) + Y * 0.001
                for t in np.linspace(0.218, 0.61, 10)
            ],
            0.0012,
            18,
            6,
            X,
        )


def neckband():
    b = "neck"

    def neck(t, u=0, extra=0):
        q = tau * t
        return np.stack(
            np.broadcast_arrays(
                (0.188 + extra) * cos(q),
                0.438 + (0.157 + extra) * sin(q) + 0.253 * u,
                -0.439 - 0.044 * sin(q) + u,
            ),
            -1,
        )

    u = (steps(24)[:, None] - 0.5) * 0.092
    v = steps(83)[None, :]
    cloth(b, "hide", neck(v, u))
    cloth(b, "side", neck(v, u * 0.398, 0.0025))
    for s in [-1, 1]:
        cord(b, "hide", neck(np.linspace(0, 1, 68), s * 0.045), 0.0063, 94, 9, Z)
        for j in range(48):
            if (s < 0 and j in [45, 46]) or (s > 0 and j in [42, 43]):
                continue
            c = np.linspace(j / 48, (j + 0.62) / 48, 3)
            cord(b, "brand", neck(c, s * 0.034, 0.0017), 0.0015, 4, 6, Z)
    for j in range(6):
        t = 0.91 - 0.022 * j
        c = neck(t, 0, 0.003)
        d = unit(V([cos(t * tau), sin(t * tau), 0]))
        a = unit(np.cross(d, Z))
        oval(b, "black", c, (0.006, 0.008, 0.003), 7, 12, basis=[a, Z, d])
        ring(b, "rivets", c + d * 0.001, 0.006 * a, 0.008 * Z, 0.001, 16, 5)
    p = neck(0.964, 0, 0.013)
    for s in [-1, 1]:
        cord(
            b,
            "rivets",
            [
                p + 0.033 * s * Y - 0.047 * Z,
                p + 0.033 * s * Y + 0.045 * Z,
                p - 0.031 * s * Y + 0.045 * Z,
            ],
            0.006,
            17,
            9,
            X,
        )
    c = neck(0.838, -0.021, 0.012)
    ring(b, "rivets", c, 0.027 * Y, 0.019 * X, 0.004, 30, 8)
    a = c - Y * 0.056
    d = unit(X - Z)
    h = unit(X + Z)
    oval(b, "rivets", a, (0.039, 0.047, 0.0047), 17, 36, 0.816, basis=[h, Y, d])
    ring(b, "edge", a + d * 0.004, 0.037 * h, 0.044 * Y, 0.0026)
    for j in range(8):
        x = (j - 3.5) * 0.006
        cord(
            b,
            "iron",
            [
                a + h * (x + rng.uniform(-0.003, 0.003)) + Y * y + d * 0.0048
                for y in [-0.009, 0.001, rng.uniform(0.002, 0.012)]
            ],
            0.0013,
            6,
            6,
            d,
        )
    # Round replacement buckle over the old line of punctures.
    a = neck(0.897, 0.002, 0.019)
    up = unit(0.64 * X + 0.77 * Y)
    out = unit(0.77 * X - 0.64 * Y)
    ring(b, "repair", a, up * 0.028, 0.047 * Z, 0.0085, 39, 10)
    cord(b, "iron", [a - 0.034 * up, a + 0.032 * up], 0.005, 10, 9, Z)
    cord(
        b,
        "repair",
        [a, a + 0.021 * Z + 0.009 * out, a + 0.048 * Z + 0.004 * out],
        0.0045,
        12,
        9,
        up,
    )
    fray(
        cord,
        b,
        lambda t: neck(0.938 + 0.057 * t, -0.044, 0.008),
        -0.051 * Z - 0.027 * Y + 0.024 * X,
        X,
        0.012,
        12,
    )
    fray(
        cord,
        b,
        lambda t: neck(0.877 + 0.041 * t, 0.042, 0.005),
        0.047 * Z - 0.034 * Y + 0.022 * X,
        out,
        0.009,
        9,
    )
    # Slack at the unused end of the band.
    cord(b, "rivets", [p - 0.04 * Z, p + 0.018 * Z, p + 0.024 * Y], 0.003, 9, 6, X)


def shell():
    b = "thorax"
    # Short overlapping scapulae flatten the exposed shoulder.
    for s in [-1, 1]:
        for j in [0, 1, 2] if s < 0 else [0, 1.47]:
            c = V([s * (0.227 + 0.014 * j), 0.406 + 0.049 * j, -0.172 - 0.037 * j])
            loft(
                "upper" + (".l" if s < 0 else ".r"),
                "horn",
                [
                    (*(c + V([s * x, y, z])), r, w)
                    for x, y, z, r, w in [
                        (-0.044, 0.057, -0.091, 0.006, 0.012),
                        (0.014, 0.022, -0.04, 0.047, 0.073),
                        (0.036, 0.016, 0.023, 0.038, 0.061),
                        (0.042, 0.041, 0.093 if s < 0 else 0.065, 0.019, 0.032),
                        (0.047, 0.064, 0.144 if s < 0 else 0.094, 0.001, 0.001),
                    ]
                ],
                24,
                21,
                X,
                0.69,
                0.091,
            )
        k = "lift" + (".l" if s < 0 else ".r")
        c = V([s * 0.277, 0.678, -0.161])
        loft(
            k,
            "horn",
            [
                (*(c + V([s * x, y, z])), r, w)
                for x, y, z, r, w in [
                    (-0.06, -0.158, -0.133, 0.017, 0.046),
                    (0.012, -0.07, -0.071, 0.053, 0.087),
                    (0.039, 0.003, -0.008, 0.044, 0.082),
                    (0.067, 0.089, 0.043, 0.035, 0.048),
                    (0.072, 0.172, 0.028, 0.004, 0.003),
                ]
            ],
            32,
            29,
            X,
            0.674,
            0.039,
        )
        cord(
            k,
            "side",
            [
                c - 0.113 * Y - 0.055 * Z,
                c + 0.021 * s * X + 0.017 * Y,
                c + 0.035 * s * X + 0.141 * Y + 0.046 * Z,
            ],
            [0.067, 0.096, 0.029],
            27,
            31,
            X,
            0.047,
        )
        # Stagger the hard flutes on either side of the flexible lift muscle.
        for j in (-1, 1):
            foot = c + 0.053 * s * X + 0.066 * j * Z - 0.084 * Y
            cord(
                k,
                "horn",
                [
                    foot - 0.066 * Y - 0.047 * s * X,
                    foot,
                    foot + 0.037 * s * X + 0.09 * Y + 0.02 * Z,
                    foot + 0.024 * s * X + 0.142 * Y + 0.046 * Z,
                    foot + 0.011 * s * X + 0.217 * Y + 0.075 * Z,
                ],
                [0.004, 0.026, 0.024, 0.018, 0.0007],
                29,
                15,
                X,
                0.079,
            )
        # Thin, exposed tissue between the broken bases of the dorsal vanes.
        d = V([0.105 * s, 0.72, -0.029])
        loft(
            b,
            "side",
            [
                (*(d + V([s * x, y, z])), r, w)
                for x, y, z, r, w in [
                    (-0.041, -0.11, -0.121, 0.006, 0.01),
                    (0.012, -0.031, -0.062, 0.046, 0.054),
                    (0.024, -0.02, -0.016, 0.048, 0.061),
                    (0.041, 0.016, 0.057, 0.037, 0.041),
                    (0.051, 0.046, 0.099, 0.008, 0.005),
                ]
            ],
            30,
            27,
            X,
            0.864,
            0.053,
        )
        cord(
            b,
            "horn",
            [
                d - 0.074 * Y - 0.113 * Z,
                d - 0.016 * X * s + 0.005 * Y - 0.045 * Z,
                d + 0.005 * X * s + 0.024 * Y + 0.014 * Z,
                d + 0.04 * X * s + 0.071 * Y + 0.088 * Z,
            ],
            [0.021, 0.017, 0.01, 0.001],
            25,
            11,
            X,
            0.096,
        )

    # Salvaged dorsal plate on the exposed saddle.
    def vault(u, v):
        x = v * (0.119 + 0.012 * sin(u * pi)) * (1 - 0.19 * mix(u, 0.77, 1))
        z = 0.057 + 0.169 * u + 0.021 * (1 - v**2)
        y = 0.786 - 0.081 * u - 0.122 * v**2 + 0.006 * cos(v * 14) + 0.009 * sin(9 * u)
        return np.stack(np.broadcast_arrays(x, y, z), -1)

    u, v = steps(41)[:, None], steps(52)[None, :] * 2 - 1
    cloth(b, "repair", vault(u, -v), loop=False)
    cloth(b, "black", vault(u, v) - Y * 0.016, loop=False)
    for s in [-1, 1]:
        z = np.linspace(0, 1, 23)
        cord(b, "iron", vault(z, s) - Y * 0.008, 0.014, 45, 10, X)
        cord(b, "rivets", vault((s + 1) / 2, z * 2 - 1) - Y * 0.007, 0.009, 43, 10, Z)
        cord(b, "iron", vault(z, s * 0.19), 0.007, 25, 10, X)
        for j in range(4):
            q = (j + 0.45) / 4
            c = vault(q, s * 0.753)
            peg(b, c, unit(Y + s * X), 0.008)
            p = vault(q, s)
            cord(
                b,
                "healed",
                [
                    p + 0.028 * s * X - 0.094 * Y,
                    p + 0.011 * s * X - 0.033 * Y,
                    p + Y * 0.007,
                    p - 0.024 * s * X + 0.047 * Y,
                    p - 0.052 * s * X + 0.047 * Y,
                ],
                [0.014, 0.024, 0.018, 0.009, 0.0006],
                19,
                11,
                Z,
                0.087,
            )
            cord(
                b,
                "horn",
                [
                    p + 0.015 * s * X - 0.064 * Y + 0.015 * Z,
                    p + 0.018 * s * X + 0.008 * Z,
                    p - 0.036 * s * X + 0.047 * Y + 0.015 * Z,
                ],
                [0.02, 0.014, 0.001],
                19,
                11,
                Z,
                0.07,
            )


def wounds():
    # Pull the broken scutes towards the diagonal furrow on the thigh.
    for i, c in enumerate(
        [V([0.291, 0.474, 0.201]), V([0.306, 0.424, 0.283]), V([0.285, 0.39, 0.345])]
    ):
        across = Y + 0.5 * Z
        cord(
            "femur.r",
            "healed",
            [
                c - 0.028 * X - 0.051 * across,
                c + 0.005 * X - 0.018 * across,
                c,
                c + 0.009 * X + 0.016 * across,
                c - 0.034 * X + 0.049 * across,
            ],
            [0.001, 0.006, 0.003, 0.006, 0.0004],
            19,
            10,
            Z,
            0.113,
        )
        if i == 1:
            continue
        cord(
            "femur.r",
            "horn",
            [
                c - 0.069 * X + 0.077 * Y,
                c - 0.009 * X + 0.043 * Y,
                c + 0.009 * X + 0.023 * Y,
                c - 0.031 * X + 0.014 * Y - 0.025 * Z,
            ],
            [0.005, 0.017, 0.012, 0.001],
            17,
            11,
            Z,
            0.087,
        )
    # Narrowed trunk, tendons pulled across the four ribs that show between the legs.
    for s in [-1, 1]:
        for j, z in enumerate([-0.038, 0.013, 0.06, 0.098]):
            x = 0.241 - 0.012 * abs(j - 1.4)
            y = 0.468 - 0.018 * j
            q = V([s * x, y, z])
            loft(
                "thorax",
                "horn" if j == 0 else "chin",
                [
                    (*(q + V([s * u, v, w])), a, r)
                    for u, v, w, a, r in [
                        (-0.056, 0.136, -0.062, 0.005, 0.01),
                        (0.001, 0.054, -0.033, 0.032, 0.022),
                        (0.028, 0.009, 0, 0.03, 0.024),
                        (0.024, -0.047, 0.028, 0.024, 0.017),
                        (-0.033, -0.099, 0.042, 0.017, 0.011),
                        (-0.112, -0.134, 0.077, 0.002, 0.004),
                    ]
                ],
                26,
                16,
                Z,
                0.882,
                0.049,
            )
            if j != 0:
                cord(
                    "thorax",
                    "side",
                    [
                        q - 0.023 * s * X + 0.102 * Y - 0.068 * Z,
                        q + 0.045 * Y - 0.046 * Z,
                        q + 0.018 * s * X - 0.028 * Z,
                        q + 0.01 * s * X - 0.054 * Y + 0.005 * Z,
                        q - 0.06 * s * X - 0.117 * Y + 0.021 * Z,
                    ],
                    [0.006, 0.026, 0.024, 0.017, 0.001],
                    21,
                    12,
                    X,
                    0.031,
                )
    # The split at the elbow follows the grain, with a shorter new plate curling over it.
    c = V([-0.293, 0.424, -0.218])
    for i in [-1, 1]:
        a = c + Z * 0.015 * i
        cord(
            "upper.l",
            "healed",
            [
                a + 0.034 * X + 0.055 * Y,
                a,
                a - 0.014 * X - 0.052 * Y + 0.042 * Z,
                a - 0.019 * X - 0.064 * Y + 0.058 * Z,
            ],
            [0.001, 0.007, 0.01, 0.0005],
            24,
            9,
            Z,
            0.094,
        )
    oval(
        "palm.r",
        "healed",
        (0.337, 0.052, -0.343),
        (0.022, 0.023, 0.014),
        13,
        19,
        0.78,
        0.086,
    )


def body(model):
    data = model.data
    materials = data["materials"]
    keep = []
    prim = []
    for p in data["meshes"][0]["primitives"]:
        mat = materials[p["material"]]
        k = mat["name"]
        if k in remove:
            continue
        pos = model.array(p["attributes"]["POSITION"])
        v = pos * [-1, 1, -1]
        del pos
        if healed_mask(k, v) is not None:
            transfer(
                model,
                p,
                v,
                lambda q, key=k: healed_mask(key, q),
                (71, 65, 57) if k.startswith("web") else (193, 119, 83),
            )
        edit(k, v)
        pos = model.array(p["attributes"]["POSITION"])
        pos[:] = v * [-1, 1, -1]
        a = data["accessors"][p["attributes"]["POSITION"]]
        a.update(min=pos.min(0).tolist(), max=pos.max(0).tolist())
        p["material"] = len(keep)
        keep.append(mat)
        prim.append(p)
    data["meshes"][0]["primitives"] = prim
    data["materials"] = keep
    for obj in data["nodes"]:
        if "mesh" in obj:
            obj["name"] = "nipper-2"


if __name__ == "__main__":
    model = Model(Path("target/glut/nipper.glb"))
    body(model)
    weather(
        model,
        [
            ("flange.l", "flange.r", "skirt.l", "skirt.r"),
            ("lever.r", "lever.l", "collar", "rump"),
        ],
        sheltered={"muzzle"},
    )
    rig(model)
    head()
    neckband()
    pick()
    shell()
    wounds()
    save(
        model,
        int(sys.argv[1]),
        [
            ("nose", "socket", "amber", "glint"),
            ("brand", "rivets", "edge", "black"),
            ("bone", "gum", "healed", "flesh"),
        ],
    )
