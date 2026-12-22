"""Attachment-scale detail, scavengers and the remains of a meal."""

from nest import np, samples, tau, sin, cos, ramp, unit, X, Y, Z, stroke, loop, bud, patch


def thread(c, length, w, bone):
    stroke(
        "slaver",
        "spit",
        [
            (*(c - Y * t * length + X * sin(t * 2.3) * w), r * w, r * w)
            for t, r in [
                (-0.07, 0),
                (0, 1.7),
                (0.09, 0.61),
                (0.44, 0.26),
                (0.84, 0.19),
                (0.951, 0.59),
                (0.985, 0.62),
                (1, 0),
            ]
        ],
        24,
        8,
        bone,
        axis=X,
    )


def grub(c, v, n, size, bone):
    b = unit(np.cross(n, v))
    v = unit(np.cross(b, n))

    def segment(t):
        return c + size * (v * t + b * (t * t * 0.23 + 0.09 * sin(4 * t)) + n * (0.08 + 0.095 * cos(t * 3)))

    stroke(
        "borer",
        "larva",
        [
            (*segment(t), w * size, w * size * 0.99)
            for t, w in [(-1, 0), (-0.79, 0.16), (-0.44, 0.21), (0.26, 0.25), (0.68, 0.19), (0.91, 0.17), (0.99, 0)]
        ],
        48,
        13,
        bone,
        axis=b,
        form="grub",
    )
    stroke(
        "beak",
        "flange",
        [(*segment(t), w * size, w * size) for t, w in [(0.65, 0), (0.83, 0.173), (0.96, 0.15), (1.07, 0)]],
        9,
        9,
        bone,
        axis=b,
    )
    for s in [-1, 1]:
        for t in [-0.21, 0.17, 0.53]:
            stroke(
                "leg",
                "talon",
                [
                    (*(segment(t) + size * (s * b * x + n * y + v * d)), w * size, w * size)
                    for x, y, d, w in [
                        (0.11, 0.03, 0, 0.061),
                        (0.29, 0.033, 0.03, 0.048),
                        (0.36, -0.11, -0.05, 0.032),
                        (0.27, -0.24, -0.09, 0),
                    ]
                ],
                6,
                6,
                bone,
                axis=v,
            )


def colony(name, p, bone):
    rng = np.random.default_rng(149 + int(p[0, 0, 0] > 0))

    def on(t, u):
        i, j = np.rint(np.array([t, u]) * (np.array(p.shape[:2]) - 1)).astype(int)
        return p[i, j]

    if name == "jaw":
        for t, u in [(0.38, 0.29), (0.26, 0.23), (0.59, 0.24), (0.71, 0.16)]:
            for i in range(10):
                c = on(t + rng.normal(0, 0.025), u + rng.normal(0, 0.018))
                size = rng.uniform(0.019, 0.064)
                bud(
                    "wart",
                    "pock" if i % 4 else "gut",
                    c + Z * size * 0.24,
                    size,
                    size * 0.89,
                    size * 0.87,
                    bone,
                    n=10,
                    m=12,
                )
                if i % 3 == 0:
                    bud("scab", "gut", c + Z * size * 0.57, size * 1.27, size * 1.3, size * 0.68, bone, n=9, m=12)
        for t, u in [(0.17, 0.264), (0.362, 0.209), (0.54, 0.269), (0.66, 0.25)]:
            c = on(t, u) - 0.036 * Z
            grub(c, Y - X * rng.uniform(-0.73, 0.34), -Z, rng.uniform(0.102, 0.19), bone)
        if bone == "valve1":
            grub(np.array([4.17, 2.13, -12.077]), Y - 0.33 * X, -Z, 0.158, bone)
    if name == "barrel":
        for t, u in [(0.56, 0.76), (0.44, 0.93), (0.47, 0.59)]:
            c = on(t, u)
            thread(c, rng.uniform(0.61, 1.83), rng.uniform(0.025, 0.057), bone)


def spoil():
    rng = np.random.default_rng(711)
    for i in range(16):
        x = rng.uniform(-3.33, 3.33)
        thread(np.array([x, 5.65 - 0.05 * x * x, -11.88]), rng.uniform(0.54, 2.18), rng.uniform(0.024, 0.061), "lung")
    for i in range(5):
        thread(
            np.array([-3.88 + i * 1.23, 1.064, -1.46 - 0.04 * (-3.88 + i * 1.23) ** 2]),
            rng.uniform(0.21, 0.56),
            0.017,
            "base",
        )
    # The rim of a caved-in work helmet, 32 cm across, with lamp and harness.
    c = np.array([3.13, 0.194, -13.44])
    bud("feeding bed", "mud", c + X * 0.27 - Y * 0.17 - Z * 0.03, 0.82, 0.16, 0.39, "base", n=12, m=25)
    t = samples(26)[:, None]
    a = samples(47)[None, :] * tau
    r = 0.147 * cos(t * 1.53) * (0.94 + 0.12 * cos(t * 9)) + 0.025 * ramp(t, 0.11, 0)
    crush = np.exp(-5 * (1 - cos(a - 2.18))) * ramp(t, 0.08, 0.61)
    p = c + (r * cos(a))[:, :, None] * X - (r * sin(a) * 1.14)[:, :, None] * Z
    p += Y * (0.174 * sin(t * 1.48) - 0.081 * crush + 0.017 * cos(a * 3) * cos(4 * t) - 0.031 * sin(a))[:, :, None]
    patch("wreck", "ochre", p, "base")
    loop("safety band", "iron", c + Y * 0.026, X * 0.152, Z * 0.172 + Y * 0.031, 0.012, 37, 9, "base")
    for key, z, radius in [("iron", 0.175, 0.049), ("lens", 0.204, 0.033)]:
        stroke(
            "dead lamp",
            key,
            [
                (*(c + Y * 0.051 - Z * (z + d)), radius * w, radius * w)
                for d, w in [(-0.034, 0.3), (0, 1), (0.022, 1), (0.027, 0)]
            ],
            11,
            21,
            "base",
            axis=X,
        )
    stroke(
        "harness",
        "socket",
        [
            (*(c + X * x + Y * y - Z * z), 0.013, 0.009)
            for x, y, z in [
                (-0.13, 0.04, 0.02),
                (-0.15, -0.051, 0.07),
                (-0.05, -0.15, 0.12),
                (0.12, -0.093, 0.09),
                (0.141, 0, 0.02),
            ]
        ],
        26,
        8,
        "base",
        axis=Z,
    )
    for i in range(5):
        x = 3.39 + 0.105 * i
        stroke(
            "rib fragment",
            "tooth",
            [
                (x + 0.071 * t, y + 0.038 * sin(i), -13.33 - 0.38 * t + 0.043 * i, w, w * 0.67)
                for t, y, w in [
                    (0, 0.2, 0.05),
                    (0.17, 0.37, 0.047),
                    (0.52, 0.46 - 0.032 * i, 0.039),
                    (0.8, 0.39 - 0.036 * i, 0.027),
                    (1, 0.22, 0.013),
                ]
            ],
            15,
            9,
            "base",
            axis=X,
            form="blade",
        )
    for x, z in [(2.79, -13.79), (3.24, -13.88), (-3.91, -12.94)]:
        stroke(
            "long bone",
            "tooth",
            [
                (x + t, 0.105 + 0.041 * cos(t * 13), z + t * 0.52, w, w * 0.94)
                for t, w in [
                    (-0.23, 0.011),
                    (-0.21, 0.071),
                    (-0.16, 0.058),
                    (-0.12, 0.038),
                    (0.11, 0.025),
                    (0.19, 0.048),
                    (0.21, 0.047),
                    (0.23, 0.018),
                ]
            ],
            22,
            11,
            "base",
            axis=Y,
        )
    grub(np.array([3.61, 0.4, -13.51]), X, Y, 0.16, "base")
