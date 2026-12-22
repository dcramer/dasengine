"""A shell suspended on two gill fans. The ore crop distends either cheek."""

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
    rng,
    turn,
    rot,
    T,
    V,
    X,
    Y,
    Z,
    ramp,
    tau,
    sin,
    cos,
)

quality = 6
clips = [("idle", 54, 0), ("float", 24, 6), ("gnaw", 30, 0), ("build", 63, 0), ("fall", 30, 0)]


def grow():
    b = bone("crop", (0, 0.57, 0))
    oval(b, "gut", (0, 0.512, 0.024), (0.415, 0.232, 0.503), "muscle", 40, 48)
    stroke(
        b,
        "armour",
        [
            (0, 0.57, -0.48, 0, 0),
            (0, 0.644, -0.315, 0.37, 0.105),
            (0, 0.64, 0.003, 0.502, 0.18),
            (0, 0.61, 0.32, 0.363, 0.161),
            (0, 0.55, 0.542, 0.17, 0.075),
            (0, 0.53, 0.605, 0, 0),
        ],
        48,
        60,
        style="hull",
    )
    for s in [-1, 1]:
        bud = bone("seed" + sign(s), (s * 0.11, 0.53, 0.04))
        oval(bud, "gut", (s * 0.094, 0.524, 0.055), (0.301, 0.227, 0.34), "muscle", 40, 39)
    skull = bone("skull", (0, 0.54, -0.32))
    stroke(
        skull,
        "lip",
        [
            (0, 0.556, -0.236, 0.08, 0.1),
            (0, 0.57, -0.413, 0.233, 0.177),
            (0, 0.513, -0.552, 0.161, 0.107),
            (0, 0.458, -0.64, 0.098, 0.054),
            (0, 0.43, -0.66, 0, 0),
        ],
        46,
        39,
        style="muscle",
    )
    jaw = bone("mandible", (0, 0.411, -0.45))
    oval(jaw, "lining", (0, 0.392, -0.539), (0.155, 0.072, 0.119), "muscle")
    teeth(skull, (0, 0.425, -0.637), 0.112, 0.046, 10)
    teeth(jaw, (0, 0.388, -0.635), 0.106, 0.037, 8, False)
    for j in range(5):
        z = 0.46 - j * 0.182
        y = 0.619 + 0.145 * sin((j + 1) * 0.59)
        w = 0.157 + 0.071 * sin(j * 0.86)
        p = stroke(
            b,
            "armour" if j != 4 else "flange",
            [
                (0, y - 0.049, z + 0.15, 0.04, 0.018),
                (0, y, z + 0.106, w * 0.8, 0.072),
                (0, y + 0.006, z - 0.045, w, 0.094),
                (0, y - 0.043, z - 0.164, w * 0.8, 0.053),
                (0, y - 0.072, z - 0.229, 0.02, 0),
            ],
            32,
            37,
            style="scute",
        )
        welt(b, p, 0.74, 0.011)
        if j < 3:
            spike(b, (0, y + 0.057, z), (0.009, 0.097 - 0.015 * j, 0.118), 0.054, "talon", Z)
        if detail:
            pits(b, p, 0.41, 0.21, 0.011)
            oval(b, "crease", (0, 0.366, z - 0.105), (0.29 - 0.025 * abs(j - 2), 0.067, 0.143), "muscle")
    for s in [-1, 1]:
        suffix = sign(s)
        branch = bone("fan" + suffix, (s * 0.176, 0.661, 0.03))
        p = stroke(
            branch,
            "side",
            [
                (s * 0.201, 0.643, -0.474, 0, 0),
                (s * 0.311, 0.641, -0.398, 0.14, 0.109),
                (s * 0.421, 0.592, -0.196, 0.231, 0.181),
                (s * 0.434, 0.584, 0.09, 0.25, 0.185),
                (s * 0.396, 0.561, 0.287, 0.218, 0.156),
                (s * 0.315, 0.499, 0.427, 0.135, 0.072),
                (s * 0.28, 0.46, 0.505, 0, 0),
            ],
            59,
            62,
            style="web",
        )
        for j in range(4):
            z = -0.372 + j * 0.226
            y = 0.765 - 0.019 * abs(j - 1)
            end = 0.727 - 0.025 * abs(j - 1)
            p = stroke(
                branch,
                "armour",
                [
                    (s * 0.086, y - 0.067, z + 0.03, 0.025, 0.032),
                    (s * 0.214, y + 0.006, z, 0.066, 0.067),
                    (s * 0.394, y + 0.01, z - 0.054, 0.049, 0.048),
                    (s * (end - 0.115), y - 0.086, z - 0.075, 0.039, 0.051),
                    (s * (end - 0.034), y - 0.182, z - 0.119, 0.044, 0.046),
                    (s * end, y - 0.346, z - 0.173, 0, 0),
                ],
                43,
                23,
                Z,
                "scute",
            )
            welt(branch, p, 0.721, 0.009)
            if detail:
                pits(branch, p, 0.54, 0.25 if s < 0 else 0.75, 0.01)
                cord(
                    branch,
                    "talon",
                    [
                        (V((s * 0.14, y, z)), 0.01),
                        (V((s * 0.305, y + 0.078, z - 0.013)), 0.022),
                        (V((s * 0.494, y + 0.01, z - 0.075)), 0.014),
                        (V((s * (end - 0.038), y - 0.171, z - 0.137)), 0),
                    ],
                    Z,
                    "blade",
                )
        for j in range(3):
            a = V((s * (0.289 + 0.039 * j), 0.462, 0.241 - j * 0.155))
            leg = bone(f"feeler{j}" + suffix, a)
            k = a + V((s * (0.222 - j * 0.041), -0.091, 0.134 - j * 0.061))
            foot = k + V((s * 0.041, -0.211 - j * 0.02, 0.117 - j * 0.079))
            cord(
                leg,
                "gut",
                [(a, 0.018), ((a + k) / 2, 0.069), (k, 0.043), (foot, 0.016), (foot + Z * 0.045 - Y * 0.024, 0)],
                Z,
                "muscle",
                34,
                17,
            )
            spike(leg, k, (s * 0.055, -0.229 - j * 0.021, 0.094 - j * 0.046), 0.032, "talon", Z, axis=X)
        cheek = V((s * 0.187, 0.475, -0.488))
        oval(skull, "gut", cheek, (0.139, 0.136, 0.138), "muscle", 34, 38)
        eye(skull, (s * 0.134, 0.598, -0.542), 0.048, s)
        spike(skull, (s * 0.14, 0.412, -0.532), (-s * 0.035, -0.114, -0.109), 0.048, "tooth", X * -s)
        cord(
            skull,
            "armour",
            [
                (V((s * 0.104, 0.76, -0.267)), 0.041),
                (V((s * 0.187, 0.702, -0.428)), 0.075),
                (V((s * 0.17, 0.654, -0.551)), 0.046),
                (V((s * 0.055, 0.581, -0.646)), 0),
            ],
            X,
            "scute",
            36,
            19,
        )
        for j in range(10 if detail else 3):
            a = j * 2.38
            c = cheek + V((s * (0.043 + 0.066 * cos(a)), 0.076 * sin(a), -0.106 - 0.025 * cos(a)))
            r = rng.uniform(0.019, 0.047)
            oval(skull, "ore", c, (r, r * rng.uniform(0.89, 1.51), r * 0.78), "gem", 7, 7)
        if detail:
            for j in range(3):
                cord(
                    skull,
                    "cord",
                    [
                        (
                            cheek
                            + V(
                                (s * (0.065 + 0.078 * t), -0.073 + 0.043 * j + 0.038 * t * t, -0.128 + 0.035 * t * t)
                            ),
                            0.019 * (1 - 0.83 * abs(t)),
                        )
                        for t in [-1, -0.62, 0.11, 0.64, 1]
                    ],
                    Y,
                    "muscle",
                )
        a = V((s * 0.332, 0.472, -0.182))
        arm = bone("arm" + suffix, a)
        k = V((s * 0.432, 0.247, -0.463))
        hand = bone("hand" + suffix, k)
        cord(
            arm,
            "gut",
            [(a, 0.05), (a + V((s * 0.081, -0.043, -0.101)), 0.104), (k, 0.091), (k - Z * 0.05, 0.04)],
            X,
            "muscle",
            40,
            26,
        )
        for j in range(3):
            c = a + (k - a) * (0.33 + 0.24 * j)
            spike(arm, c, (s * (0.18 - 0.032 * j), -0.071, 0.052), 0.068, "armour", Z)
        p = stroke(
            hand,
            "armour",
            [
                (*(k + V((s * x, y, z))), w, h)
                for x, y, z, w, h in [
                    (0.02, 0.01, 0.06, 0.03, 0.02),
                    (0.034, 0.02, -0.088, 0.115, 0.115),
                    (-0.014, 0.026, -0.218, 0.154, 0.113),
                    (-0.081, 0.048, -0.309, 0.115, 0.084),
                    (-0.117, 0.057, -0.339, 0.045, 0),
                ]
            ],
            43,
            32,
            style="hull",
        )
        welt(hand, p, 0.69, 0.013)
        cord(
            hand,
            "tooth",
            [
                (k + V((s * x, y, z)), r)
                for x, y, z, r in [
                    (0.03, 0.013, -0.207, 0.067),
                    (-0.044, 0.039, -0.296, 0.113),
                    (-0.154, 0.067, -0.381, 0.075),
                    (-0.264, 0.051, -0.426, 0.041),
                    (-0.343, 0.065, -0.411, 0),
                ]
            ],
            Y,
            "blade",
            40,
            26,
            0.82,
        )
        finger = bone("finger" + suffix, k + V((-s * 0.05, 0.064, -0.199)))
        cord(
            finger,
            "talon",
            [
                (k + V((s * x, y, z)), r)
                for x, y, z, r in [
                    (0, 0.033, -0.135, 0.056),
                    (-0.09, 0.055, -0.19, 0.081),
                    (-0.175, 0.111, -0.205, 0.046),
                    (-0.286, 0.172, -0.268, 0),
                ]
            ],
            Y,
            "blade",
            29,
            21,
        )
        if detail:
            pits(hand, p, 0.5, 0.25, 0.015, 10)
            for j in range(4):
                spike(
                    hand,
                    k + V((-s * (0.134 + j * 0.042), 0.082, -0.287 - 0.014 * j)),
                    (0, 0.019, 0.046 - j * 0.004),
                    0.014,
                    "tooth",
                    Y,
                )
            for j in range(4):
                spike(
                    branch,
                    (s * (0.292 + j * 0.07), 0.648, -0.392),
                    (0.03 * s, 0.012, -0.164 + 0.016 * j),
                    0.039,
                    "talon",
                )


def pose(clip, f, n, speed):
    u = f * tau
    rush = clip == "float"
    eat = (1 - cos(2 * u)) * 0.5 if clip == "gnaw" else 0
    fold = ramp(f, 0.01, 0.68) if clip == "build" else 0
    swell = ramp(f, 0.48, 1) if clip == "build" else 0
    fall = ramp(f, 0.04, 0.82) if clip == "fall" else 0
    base = T((0, 0.038 * sin(u) - 0.162 * fold - 0.171 * fall, 0)) @ turn(
        "crop", rot(-0.16 * rush - 0.12 * eat, 0.034 * sin(u), 0.052 * cos(u) + fall * 2.67)
    )
    m = {"crop": base}
    m["skull"] = turn("skull", rot(-0.25 * eat - 0.86 * fold + 0.045 * sin(2 * u)), base)
    m["mandible"] = turn("mandible", rot(-0.69 * eat - 0.088 * (1 + sin(3 * u))), m["skull"])
    for s in [-1, 1]:
        suffix = sign(s)
        m["seed" + suffix] = base @ T((s * 0.059 * swell, (0.404+s*.027) * swell, s*0.123 * swell))
        m["fan" + suffix] = (
            base
            @ T((s * 0.087 * swell, 0.09 * swell, 0))
            @ turn("fan" + suffix, rot(0.046 * cos(u), 0, s * (0.084 * sin(u) + 0.49 * fold - 0.34 * swell)))
        )
        m["arm" + suffix] = turn(
            "arm" + suffix,
            rot(-0.18 * eat - 0.26 * fold + 0.065 * sin(2 * u + s), s * (-0.57 * fold + 0.06 * cos(u))),
            base,
        )
        m["hand" + suffix] = turn(
            "hand" + suffix, rot(0.35 * eat + 0.07 * sin(u), s * (0.21 * eat + 1.42 * fold)), m["arm" + suffix]
        )
        m["finger" + suffix] = turn("finger" + suffix, rot(0, s * (-0.53 * eat + 0.1 * sin(u * 3))), m["hand" + suffix])
        for j in range(3):
            b = f"feeler{j}" + suffix
            m[b] = turn(
                b, rot(-0.21 * sin(u + j + s) - 0.88 * rush, -0.12 * s, s * (-1.24 * fold + 0.16 * cos(u + j))), base
            )
    return m
