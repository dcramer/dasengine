"""The Matron. Eight two-link legs, a nursery and two throwing bows."""

from brood import (
    bone,
    detail,
    sign,
    stroke,
    cord,
    welt,
    oval,
    spike,
    teeth,
    eye,
    pits,
    turn,
    rot,
    T,
    V,
    X,
    Y,
    Z,
    ramp,
    tau,
    pi,
    sin,
    cos,
    local,
    luminous,
    joints,
    Vector,
    unit,
    np,
)
from hunger_rig import solve

quality = 5
clips = [("idle", 69, 0), ("walk", 44, 1.15), ("run", 18, 4), ("strike", 30, 0), ("nurse", 48, 0), ("fall", 45, 0)]
local.update(ichor="93c236")
luminous.add("ichor")


def limb(s, i):
    label = str(i) + sign(s)
    a, k, t = V(
        [
            [s * 0.391, 1.087, 0.14 + (i - 1.5) * 0.217],
            [s * [0.92, 1.29, 1.27, 0.955][i], 1.47 + 0.096 * cos(i * 1.7), [-0.984, -0.192, 0.615, 1.36][i]],
            [s * [1.221, 1.739, 1.67, 1.204][i], 0.204, [-1.49, -0.327, 0.822, 1.833][i]],
        ]
    )
    femur = bone("thigh" + label, a)
    shin = bone("shin" + label, k)
    toe = bone("toe" + label, t)
    ax = unit(np.cross(Y, k - a))
    p = cord(
        femur,
        "gut",
        [
            (a - (k - a) * 0.21, 0.098),
            (a, 0.221),
            (a + (k - a) * 0.481 + Y * 0.039, 0.181),
            (k - Y * 0.06, 0.103),
            (k, 0.044),
        ],
        ax,
        "muscle",
        33,
        21,
    )
    p = cord(
        femur,
        "side",
        [
            (a + Y * 0.056, 0.131),
            (a + (k - a) * 0.296 + Y * 0.101, 0.196),
            (a + (k - a) * 0.669 + Y * 0.092, 0.188),
            (k, 0.109),
        ],
        ax,
        "web",
        38,
        26,
        0.83,
    )
    p = cord(
        shin,
        "armour",
        [
            (k + Y * 0.156, 0.018),
            (k, 0.224),
            (k + (t - k) * 0.19 + s * X * 0.063, 0.16),
            (k + (t - k) * 0.506 + s * X * 0.081, 0.086),
            (t + Y * 0.181, 0.063),
            (t, 0.075),
        ],
        ax,
        "knuckle",
        49,
        25,
        0.86,
    )
    welt(shin, p, 0.37, 0.014)
    spike(shin, k + X * s * 0.038, (s * 0.149, 0.259, 0.045), 0.116, "talon", Z, ax)
    c = t + V([s * 0.057, -0.152, -0.055])
    cord(
        toe,
        "talon",
        [
            (t + Y * 0.107, 0.033),
            (t, 0.092),
            (t + V([s * 0.034, -0.077, -0.027]), 0.107),
            (c, 0.048),
            (c + X * s * 0.038 - Z * 0.123 - Y * 0.034, 0.016),
            (c + X * s * 0.064 - Z * 0.201 - Y * 0.052, 0),
        ],
        X,
        "blade",
        26,
        17,
    )
    oval(toe, "flange", t - Y * 0.135, (0.092, 0.065, 0.107), "knuckle", 16, 17)
    if not detail:
        return
    cord(
        toe,
        "armour",
        [
            (t + Y * 0.053, 0.052),
            (t + Y * 0.015 - X * s * 0.012, 0.105),
            (t + Z * 0.031 - Y * 0.056, 0.101),
            (c + Y * 0.035 - X * s * 0.033, 0.038),
        ],
        X,
        "scute",
        31,
        25,
    )
    for j in [-1, 1]:
        q = t + X * j * 0.077 + Z * 0.028 - Y * 0.071
        spike(toe, q, (j * 0.084, -0.109, 0.094), 0.044, "talon", Z)
        spike(toe, q, (j * 0.101, -0.124, -0.104), 0.043, "tooth", -Z)
    pits(shin, p, 0.284, 0.14, 0.023)
    for j in [-1, 1]:
        spike(toe, t + X * j * 0.057 - Y * 0.093, (j * 0.04, -0.074, -0.11), 0.035, "tooth", -Y * 0.41)
        cord(
            shin,
            "cord",
            [
                (k + ax * 0.081 * j, 0.017),
                (0.82 * k + 0.18 * t + ax * 0.089 * j, 0.034),
                (0.39 * k + 0.61 * t + ax * 0.061 * j, 0.024),
                (t, 0.006),
            ],
            X,
            "muscle",
            27,
            11,
        )
        cord(
            femur,
            "armour",
            [
                (a + ax * j * 0.126, 0.067),
                (0.61 * a + 0.39 * k + ax * j * 0.173 + Y * 0.071, 0.042),
                (0.21 * a + 0.79 * k + ax * j * 0.111 + Y * 0.124, 0.041),
                (k + ax * j * 0.114, 0.069),
            ],
            Y,
            "blade",
        )
    for j in range(3):
        u = 0.23 + 0.127 * j
        spike(shin, k * (1 - u) + t * u + X * s * 0.106, (s * 0.135, -0.149, 0.01), 0.064 - j * 0.011, "horn", -Y, ax)


def crown():
    b = bone("head", (0, 2.106, -0.68))
    p = stroke(
        b,
        "lip",
        [
            (0, 2.331, -0.442, 0.083, 0.089),
            (0, 2.324, -0.723, 0.307, 0.27),
            (0, 2.238, -0.933, 0.336, 0.281),
            (0, 2.159, -1.12, 0.236, 0.173),
            (0, 2.069, -1.19, 0.106, 0),
        ],
        55,
        43,
        style="muscle",
    )
    jaw = bone("jaw", (0, 2.021, -0.881))
    oval(jaw, "gut", (0, 1.973, -1.045), (0.241, 0.126, 0.181), "muscle", 31, 28)
    oval(b, "socket", (0, 2.058, -1.084), (0.244, 0.127, 0.152))
    if detail:
        for j in [-1, 1]:
            q = V((j * 0.059, 2.175, -1.227))
            oval(b, "socket", q, (0.017, 0.026, 0.012), "", 15, 14)
            for groove in range(3):
                a = V((j * (0.114 + 0.041 * groove), 2.216, -1.18 + 0.018 * groove))
                cord(
                    b,
                    "lip",
                    [(a, 0.003), (a - Y * 0.037, 0.008), (a - Y * 0.086 - Z * 0.016, 0.002)],
                    X,
                    "muscle",
                    16,
                    10,
                )
        cord(
            b,
            "crease",
            [
                (V((x, 2.109 + 0.007 * cos(x * 87), -1.208 + 1.327 * x * x)), 0.015 * (1 - 0.37 * cos(x * 87)))
                for x in np.linspace(-0.225, 0.225, 27)
            ],
            Y,
            "muscle",
            38,
            18,
        )
    teeth(b, (0, 2.11, -1.223), 0.2, 0.109, 15)
    teeth(jaw, (0, 1.999, -1.195), 0.177, 0.062, 11, False)
    for i in range(-3, 4):
        s = 1 if i >= 0 else -1
        c = V((i * 0.081, 2.437 - 0.026 * abs(i), -0.826 + 0.031 * abs(i)))
        d = V((i * 0.129, 0.576 - 0.072 * abs(i), 0.448 + 0.061 * abs(i)))
        p = cord(
            b,
            "armour",
            [
                (c - Y * 0.237, 0.053),
                (c, 0.126),
                (c + d * 0.31 - Z * 0.088, 0.118),
                (c + d * 0.62 - Z * 0.136, 0.072),
                (c + d * 0.86 - Z * 0.061, 0.041),
                (c + d, 0),
            ],
            X,
            "scute",
            39,
            21,
            0.86,
        )
        welt(b, p, 0.516, 0.012)
        if detail:
            spike(b, c + d * 0.55 - Z * 0.108, d * 0.494, 0.069, "horn", Z)
            pits(b, p, 0.42, 0.29, 0.009)
    for s in [-1, 1]:
        eye(b, (s * 0.167, 2.274, -1.109), 0.064, s)
        eye(b, (s * 0.283, 2.293, -0.998), 0.039, s)
        cord(
            b,
            "armour",
            [
                (V((s * x, y, z)), r)
                for x, y, z, r in [
                    (0.008, 2.281, -1.226, 0.021),
                    (0.091, 2.35, -1.167, 0.069),
                    (0.226, 2.383, -1.069, 0.079),
                    (0.341, 2.411, -0.85, 0.091),
                    (0.465, 2.57, -0.58, 0),
                ]
            ],
            Y,
            "scute",
            33,
            23,
        )
        spike(b, (s * 0.211, 2.059, -1.097), (s * 0.079, -0.241, -0.185), 0.082, "tooth", -s * X)
        if detail:
            for i in range(4):
                c = V((s * (0.236 + 0.024 * i), 2.158 - i * 0.022, -1.024 + 0.076 * i))
                spike(b, c, (s * 0.103, -0.084, 0.153), 0.061, "talon", Z, Y)
                cord(
                    b,
                    "cord",
                    [
                        (c, 0.034),
                        (c + V((s * 0.074, -0.175, 0.11)), 0.041),
                        (c + V((s * 0.182, -0.32, 0.2)), 0.015),
                        (c + V((s * 0.193, -0.43, 0.21)), 0),
                    ],
                    X,
                    "muscle",
                )


def bow(s):
    suffix = sign(s)
    a = V((s * 0.356, 1.79, -0.222))
    k = V((s * 1.14, 2.778 + 0.083 * s, 0.34 + 0.253 * s))
    w = V((s * 1.339, 2.721 + 0.137 * s, -1.416 - 0.24 * s))
    b = bone("bow" + suffix, a)
    arm = bone("wrist" + suffix, k)
    blade = bone("blade" + suffix, w)
    cord(
        b,
        "gut",
        [(a, 0.195), (a + (k - a) * 0.28, 0.213), (a + (k - a) * 0.659, 0.106), (k, 0.103)],
        Z,
        "muscle",
        46,
        29,
    )
    p = cord(
        b,
        "side",
        [
            (a, 0.11),
            (a + V((s * 0.158, 0.317, 0.084)), 0.245),
            (k + V((-s * 0.226, -0.175, 0.069)), 0.155),
            (k, 0.108),
        ],
        Z,
        "web",
        39,
        31,
    )
    for j in [-1, 1]:
        cord(
            b,
            "armour",
            [
                (a + Z * j * 0.151, 0.09),
                (a + V((s * 0.276, 0.427, 0.221 * j)), 0.071),
                (k + V((-s * 0.25, -0.183, 0.168 * j)), 0.075),
                (k + Z * j * 0.073, 0.1),
            ],
            X,
            "blade",
        )
    p = stroke(
        arm,
        "armour",
        [
            (*(k + (w - k) * u + Y * lift), x, y)
            for u, lift, x, y in [
                (-0.097, 0.008, 0.02, 0.05),
                (0, 0.021, 0.16, 0.178),
                (0.281, 0.027, 0.128, 0.114),
                (0.614, 0.053, 0.066, 0.079),
                (0.86, 0.039, 0.064, 0.083),
                (1, 0, 0.138, 0.118),
                (1.09, -0.044, 0, 0),
            ]
        ],
        59,
        36,
        style="scute",
    )
    welt(arm, p, 0.251, 0.017)
    welt(arm, p, 0.812, 0.019)
    pits(arm, p, 0.246, 0.21, 0.019)
    cord(
        arm,
        "cord",
        [
            (k - Y * 0.101, 0.079),
            (k * 0.73 + w * 0.27 - Y * 0.136, 0.051),
            (k * 0.31 + w * 0.69 - Y * 0.111, 0.037),
            (w, 0.061),
        ],
        X,
        "muscle",
        46,
        14,
    )
    p = cord(
        blade,
        "talon",
        [
            (w + Z * 0.079, 0.076),
            (w, 0.148),
            (w + V((s * 0.06, -0.271, -0.148)), 0.133),
            (w + V((s * 0.075, -0.554, -0.188)), 0.079),
            (w + V((s * 0.043, -0.752, -0.146)), 0.036),
            (w + V((-s * 0.061, -0.89, -0.009)), 0),
        ],
        X,
        "blade",
        54,
        27,
        1.34,
    )
    welt(blade, p, 0.343, 0.019)
    spike(blade, w + V((s * 0.048, -0.456, -0.196)), (-s * 0.06, -0.55, 0.105), 0.082, "tooth", Z)
    spike(blade, w + V((-s * 0.068, -0.11, -0.023)), (-s * 0.19, -0.513, 0.063), 0.092, "horn", X * s)
    if detail:
        for i in range(5):
            t = 0.1 + i * 0.122
            spike(
                arm,
                k * (1 - t) + w * t + Y * (0.127 - 0.082 * t),
                (s * 0.053, 0.169 - 0.119 * t, 0.148),
                0.064 - 0.033 * t,
                "talon",
                Z,
            )
            spike(
                blade,
                w + V((s * 0.056, -0.163 - i * 0.092, -0.052)),
                (-s * 0.035, -0.102, 0.076),
                0.038 - 0.004 * i,
                "horn",
                Y,
            )


def apron():
    b = bone("apron", (0, 1.49, -0.58))
    stroke(
        b,
        "mantle",
        [
            (0, 1.638, -0.522, 0.274, 0.128),
            (0, 1.477, -0.66, 0.516, 0.172),
            (0, 1.185, -0.763, 0.573, 0.119),
            (0, 0.916, -0.737, 0.481, 0.117),
            (0, 0.706, -0.661, 0.272, 0.072),
            (0, 0.623, -0.559, 0, 0),
        ],
        58,
        53,
        style="muscle",
    )
    for i in [-2, -1, 0, 1, 2]:
        size = [1.15, 0.81, 1, 0.84, 0.67][i + 2]
        c = V((i * 0.173, 1.112 + 0.076 * abs(i) + 0.041 * sin(i * 2), -0.883 + 0.028 * abs(i)))
        oval(b, "crease", c, (0.126, 0.242, 0.073), "muscle")
        oval(b, "larva", c - Z * 0.067, (0.089 * size, 0.179 * size, 0.083 * size), "grub", 42, 22)
        oval(b, "flange", c + V((0.023 * sin(3 * i), 0.131 * size, -0.107)), (0.059 * size, 0.051, 0.049), "hull")
        if detail:
            for j in [-1, 1]:
                cord(
                    b,
                    "cord",
                    [
                        (c + V((j * 0.04, 0.254, 0)), 0.019),
                        (c + V((j * 0.119, 0.089, -0.052)), 0.035),
                        (c + V((j * 0.073, -0.11, -0.111)), 0.049),
                        (c + V((j * 0.014, -0.241, -0.032)), 0.029),
                        (c + V((j * 0.052, -0.38, 0.139)), 0),
                    ],
                    Z,
                    "muscle",
                    26,
                    13,
                )
                oval(
                    b,
                    "lens",
                    c + V((j * 0.031 * size + 0.023 * sin(3 * i), 0.138 * size, -0.148)),
                    (0.009, 0.011, 0.01),
                    "smooth",
                    10,
                    11,
                )
                for a in range(3):
                    spike(
                        b,
                        c + V((j * 0.041, 0.077 - 0.052 * a, -0.123)),
                        (j * 0.038, -0.066, -0.014),
                        0.016,
                        "talon",
                        X * -j,
                        Z,
                    )


def grow():
    b = bone("pelvis", (0, 1.184, 0.166))
    oval(b, "lip", (0, 1.198, 0.136), (0.633, 0.367, 0.91), "muscle", 44, 53)
    neck = bone("neck", (0, 1.336, -0.312))
    p = stroke(
        neck,
        "gut",
        [
            (0, 1.071, -0.199, 0.339, 0.268),
            (0, 1.466, -0.385, 0.49, 0.414),
            (0, 1.732, -0.41, 0.514, 0.408),
            (0, 1.979, -0.55, 0.333, 0.286),
            (0, 2.279, -0.762, 0.283, 0.214),
        ],
        61,
        52,
        style="muscle",
    )
    belly = bone("abdomen", (0, 1.241, 0.439))
    oval(belly, "ichor", (0, 1.42, 1.256), (0.811, 0.662, 1.165), "web", 53, 72)
    for s in [-1, 1]:
        p = stroke(
            belly,
            "side",
            [
                (s * 0.24, 1.62, 0.27, 0.045, 0.061),
                (s * 0.38, 1.728, 0.61, 0.274, 0.187),
                (s * 0.43, 1.841, 1.081, 0.298, 0.201),
                (s * 0.441, 1.806, 1.535, 0.241, 0.187),
                (s * 0.39, 1.699, 1.983, 0.178, 0.116),
                (s * 0.29, 1.577, 2.149, 0.015, 0.019),
            ],
            51,
            32,
            style="web",
        )
        if detail:
            for j in range(3):
                c = V((s * (0.681 + 0.06 * sin(j * 1.36)), 1.524 - 0.047 * j, 0.78 + 0.469 * j))
                oval(belly, "crease", c, (0.125, 0.199, 0.204), "muscle")
                oval(belly, "ichor", c + s * X * 0.036, (0.141, 0.177, 0.201), "web", 32, 27)
            cord(
                belly,
                "cord",
                [
                    (V((s * x, y, z)), r)
                    for x, y, z, r in [
                        (0.31, 1.143, 0.233, 0.03),
                        (0.52, 1.082, 0.81, 0.079),
                        (0.663, 1.12, 1.25, 0.056),
                        (0.52, 1.17, 2.02, 0.031),
                        (0.12, 1.376, 2.401, 0),
                    ]
                ],
                Y,
                "muscle",
                48,
                17,
            )
    for i in range(4):
        z = 0.461 + 0.48 * i
        y = 1.56 + 0.367 * sin(i * 0.82 + 0.2)
        p = stroke(
            belly,
            "armour",
            [
                (0, y - 0.054, z + 0.21, 0.056, 0.065),
                (0, y + 0.07, z + 0.083, 0.284, 0.123),
                (0, y + 0.049, z - 0.144, 0.345, 0.101),
                (0, y - 0.15, z - 0.337, 0.184, 0),
            ],
            31,
            31,
            style="scute",
        )
        spike(belly, (0, y + 0.145, z), (0.01, 0.18, 0.236), 0.081, "horn", Z)
        for s in [-1, 1]:
            cord(
                belly,
                "armour",
                [
                    (V((x * s, y + h, z + off)), r)
                    for x, h, off, r in [
                        (0.079, 0.124, 0, 0.085),
                        (0.44, 0.031, 0.051, 0.077),
                        (0.768, -0.26, 0.094, 0.067),
                        (0.798, -0.626, 0.014, 0.041),
                        (0.611, -0.881, -0.192, 0.013),
                    ]
                ],
                Z,
                "scute",
                36,
                18,
            )
    for s in [-1, 1]:
        for i in range(4):
            limb(s, i)
        bow(s)
        for j in range(4):
            c = V((s * 0.103, 1.51 + j * 0.154, -0.779 - 0.044 * j))
            p = cord(
                neck,
                "armour",
                [
                    (c, 0.034),
                    (c + V((0.207 * s, 0.07, 0.056)), 0.113),
                    (c + V((0.33 * s, 0.053, 0.26)), 0.106),
                    (c + V((0.392 * s, 0.168, 0.521)), 0),
                ],
                Y,
                "scute",
                31,
                17,
            )
            welt(neck, p, 0.61, 0.012)
        # Smaller tending hands below the bows.
        a = V((s * 0.368, 1.755, -0.489))
        label = bone("hand" + sign(s), a)
        c = V((s * 0.709, 1.594, -1.135))
        cord(label, "gut", [(a, 0.094), (a + V((0.279 * s, -0.272, -0.151)), 0.113), (c, 0.082)], X, "muscle")
        for j in [-1, 1]:
            spike(label, c, (j * 0.06, 0.161, -0.241), 0.059, "talon", -j * X)
    crown()
    apron()


def pose(clip, f, n, speed):
    u = f * tau
    strike = (1 - cos(u * 2)) ** 3 / 8 if clip == "strike" else 0
    nurse = (1 - cos(u)) * 0.5 if clip == "nurse" else 0
    fall = ramp(f, 0.07, 0.84) if clip == "fall" else 0
    rock = 0.061 if speed else 0.026
    base = T((rock * sin(u), 0.039 * cos(u * 2) - 0.102 * strike - 0.781 * fall, 0)) @ turn(
        "pelvis", rot(0.031 * sin(u) + 0.41 * fall, 0.033 * sin(u), rock * cos(u))
    )
    m = {"pelvis": base}
    m["neck"] = turn("neck", rot(0.043 * sin(u) - 0.24 * strike - 0.43 * nurse - 0.82 * fall), base)
    m["head"] = turn("head", rot(0.071 * sin(u - 0.5) - 0.16 * nurse - 0.273 * strike, 0.145 * sin(u)), m["neck"])
    m["jaw"] = turn("jaw", rot(-0.091 * (1 + cos(u * 3)) - 0.479 * strike), m["head"])
    m["apron"] = turn("apron", rot(0.09 * sin(u - 0.54) + 0.31 * nurse), base)
    m["abdomen"] = turn("abdomen", rot(0.053 * cos(u - 0.72) - 0.16 * nurse - 0.26 * fall, 0.071 * sin(u)), base)
    for s in [-1, 1]:
        suffix = sign(s)
        m["hand" + suffix] = turn(
            "hand" + suffix, rot(-0.27 * nurse + 0.16 * cos(2 * u + s), 0.19 * s * nurse), m["neck"]
        )
        m["bow" + suffix] = turn(
            "bow" + suffix,
            rot(-0.095 * cos(u + s) - 0.26 * strike, 0, -s * (0.063 * sin(u) + 0.48 * fall)),
            m["neck"],
        )
        m["wrist" + suffix] = turn(
            "wrist" + suffix, rot(0.1 * sin(u + s) - 0.49 * strike, s * 0.118 * cos(u)), m["bow" + suffix]
        )
        m["blade" + suffix] = turn("blade" + suffix, rot(0.191 * sin(u + s) + 0.91 * strike), m["wrist" + suffix])
        for i in range(4):
            b = str(i) + suffix
            labels = ["thigh" + b, "shin" + b, "toe" + b]
            a, k, t = [Vector(joints[key]) for key in labels]
            foot = t.copy()
            if speed:
                contact = 28 if clip == "walk" else 8
                frame = (n * f + n // 2 * ((i + (s > 0)) % 2)) % n
                step = frame - contact * 0.5
                if frame > contact:
                    h = (frame - contact) / (n - contact)
                    step -= n * ramp(h)
                    foot.y += (0.211 if clip == "walk" else 0.316) * sin(pi * h) ** 2
                foot.z += step * speed / 30
            foot.x += s * fall * 0.434
            matrices = solve((a, k, t), base @ a, foot, Vector((s * 0.76, 1.0, (i - 1.5) * 0.51)))
            m.update(zip(labels, matrices))
    return m
