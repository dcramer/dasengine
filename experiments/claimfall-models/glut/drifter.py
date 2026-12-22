"""Suspended gastric bladders on a bony keel. The head is a replaceable graft."""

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
    trace,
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
    local,
    luminous,
)

quality = 5
clips = [("hover", 99, 0), ("flight", 60, 6), ("feed", 69, 0), ("fall", 75, 0)]
local.update(meal="a2503c")
luminous.add("meal")


def head():
    skull = bone("head", (0, 4.13, -1.65))
    stroke(
        skull,
        "gut",
        [
            (0, 4.36, -1.22, 0.32, 0.39),
            (0, 4.0, -1.86, 0.94, 0.85),
            (0, 3.61, -2.49, 0.765, 0.72),
            (0, 3.42, -2.86, 0.61, 0.45),
            (0, 3.23, -2.98, 0.23, 0),
        ],
        52,
        49,
        style="muscle",
    )
    jaw = bone("mandible", (0, 3.29, -2.26))
    oval(jaw, "lip", (0, 3.04, -2.56), (0.58, 0.225, 0.49), "muscle", 31, 32)
    oval(skull, "socket", (0, 3.26, -2.76), (0.55, 0.25, 0.278))
    teeth(skull, (0, 3.46, -3.041), 0.461, 0.225, 16)
    teeth(jaw, (0, 3.09, -3.0), 0.442, 0.164, 13, False)
    for s in (-1, 1):
        eye(skull, (s * 0.44, 3.821, -2.87), 0.163, s)
        eye(skull, (s * 0.691, 3.85, -2.569), 0.087, s)
        p = cord(
            skull,
            "armour",
            [
                (V((s * x, y, z)), r)
                for x, y, z, r in [
                    (0.15, 4.41, -1.91, 0.35),
                    (0.42, 4.31, -2.52, 0.34),
                    (0.55, 4.055, -2.91, 0.171),
                    (0.21, 3.97, -3.08, 0.117),
                    (0.073, 3.74, -3.19, 0),
                ]
            ],
            Y,
            "scute",
            39,
            26,
        )
        welt(skull, p, 0.71, 0.035)
        pits(skull, p, 0.54, 0.23, 0.025)
        for j in range(3):
            c = V((s * (0.421 + j * 0.095), 3.659, -2.751 + j * 0.064))
            cord(
                skull,
                "lip",
                [
                    (c + V((-0.192 * s, 0.068, -0.12)), 0.024),
                    (c - Z * 0.146, 0.076),
                    (c + V((0.19 * s, 0.051, -0.09)), 0.059),
                    (c + V((0.242 * s, 0.195, -0.03)), 0),
                ],
                Y,
                "muscle",
            )
        spike(skull, (s * 0.614, 3.395, -2.76), (s * 0.09, -1.16, -0.37), 0.198, "tooth", -s * X)
        for i in range(4):
            a = V((s * (0.21 + i * 0.205), 3.2, -2.56 + i * 0.29))
            label = bone("palp" + str(i) + sign(s), a)
            length = 1.74 + 0.47 * cos(i * 3.4 + s)
            p = cord(
                label,
                "cord" if i % 2 else "gut",
                [
                    (a + V((s * x, -length * t, z)), w)
                    for x, t, z, w in [
                        (0.02, -0.124, 0, 0.115),
                        (0.11, 0.13, -0.21, 0.162),
                        (0.02, 0.44, -0.32, 0.088),
                        (0.18, 0.68, -0.14, 0.061),
                        (0.22, 0.89, 0.07, 0.035),
                        (0.17, 1, 0.28, 0),
                    ]
                ],
                X,
                "muscle",
                44,
                15,
            )
            if detail:
                for u in [0.24, 0.358, 0.46]:
                    welt(label, p, u, 0.023, "lip")


def grow():
    b = bone("keel", (0, 5.72, 0.1))
    oval(b, "gut", (0, 5.72, 0.11), (2.456, 2.472, 2.41), "muscle", 59, 70)
    for i in range(6):
        t = i / 5
        z = -2.22 + 4.68 * t
        y = 5.67 + 2.39 * sin(t * 2.88)
        p = stroke(
            b,
            "armour",
            [
                (0, y - 0.65, z + 0.54, 0.21, 0.11),
                (0, y - 0.05, z + 0.37, 0.85, 0.49),
                (0, y + 0.096, z - 0.07, 1.06, 0.49),
                (0, y - 0.132, z - 0.53, 0.87, 0.288),
                (0, y - 0.56, z - 0.78, 0.39, 0),
            ],
            37,
            46,
            style="scute",
        )
        welt(b, p, 0.713, 0.049)
        if i in [1, 3, 5]:
            spike(b, (0, y + 0.387, z), (0.08, 0.605, 0.34), 0.261, "talon", Z)
    head()
    for s in [-1, 1]:
        suffix = sign(s)
        gas = bone("chamber" + suffix, (1.09 * s, 5.62, 0))
        p = oval(gas, "meal", (1.809 * s, 5.68, 0.13), (1.862, 2.189, 2.53), "web", 87, 103)
        if detail:
            for i in range(8):
                u = i / 8 + 0.022
                for j in [-1, 0, 1]:
                    start = 0.36 if j else 0.155
                    stop = 0.68 + 0.17 * sin(5 * i + j)
                    coords = []
                    for a in range(16):
                        t = a / 15
                        y = start + (stop - start) * t
                        v = u + 0.032 * sin(8 * y + i) + 0.031 * cos(y * 4) + j * t * 0.045
                        r = (0.047 if not j else 0.023) * (1 - t) ** 0.7
                        coords.append((trace(p, y, v), r))
                    cord(gas, "artery" if j else "gut", coords, X if i % 2 else Z, "", 33, 9, 0.7)
            for i in range(6):
                pits(gas, p, 0.341 + 0.054 * cos(i), i / 6, 0.063, 5)
        # A crown of buoyant gills, curling under the central carapace.
        stroke(
            gas,
            "side",
            [
                (s * 1.2, 6.03, -2.21, 0.08, 0.08),
                (s * 1.58, 6.843, -1.79, 0.78, 0.467),
                (s * 1.94, 7.252, -0.89, 1.077, 0.644),
                (s * 1.899, 7.38, 0.31, 1.164, 0.816),
                (s * 1.69, 7.1, 1.65, 1.023, 0.69),
                (s * 1.24, 6.38, 2.45, 0.72, 0.48),
                (s * 1.13, 5.42, 2.77, 0.076, 0.02),
            ],
            69,
            66,
            style="web",
        )
        for i in range(4):
            z = -1.87 + 1.17 * i
            y = 6.91 + 1.4 * sin((i + 0.26) * 0.92)
            p = stroke(
                gas,
                "armour",
                [
                    (s * 0.39, y - 0.47, z + 0.23, 0.21, 0.15),
                    (s * 1.07, y - 0.04, z, 0.382, 0.324),
                    (s * 1.94, y - 0.076, z - 0.17, 0.219, 0.254),
                    (s * 2.63, y - 0.45, z - 0.21, 0.146, 0.214),
                    (s * 2.86, y - 1.06, z - 0.07, 0, 0),
                ],
                40,
                23,
                Z,
                "scute",
            )
            welt(gas, p, 0.57, 0.037)
            pits(gas, p, 0.55, 0.66, 0.053)
            spike(gas, (s * 1.226, y + 0.12, z), (s * 0.283, 0.574, 0.092), 0.257, "horn", Z)
        for j in range(3):
            z = -1.57 + j * 1.92
            c = V((s * (2.36 + 0.65 * (j == 1)), 4.37, z))
            spike(gas, c, (s * (0.86 + 0.41 * j), 0.44 + j * 0.25, 0.49), 0.368, "horn", Y, axis=Z)
            oval(gas, "lip", c, (0.49, 0.391, 0.514), "muscle")
        if detail:
            for j in range(5):
                a = V((s * (0.5 + j * 0.16), 4.22, -1.32 + 0.32 * j))
                cord(
                    gas,
                    "gut",
                    [
                        (a, 0.246),
                        (a + V((s * 0.65, -0.71, 0.12)), 0.296),
                        (a + V((s * 1.08, -0.46, -0.024)), 0.184),
                        (a + V((s * 1.29, 0.43, 0.11)), 0),
                    ],
                    Z,
                    "muscle",
                    33,
                    19,
                )
        for j in range(2):
            a = V((s * (1.56 - j * 0.32), 4.22, -0.944 + 2.11 * j))
            leg = bone("leg" + str(j) + suffix, a)
            hand = bone("clasp" + str(j) + suffix, a + V((s * 0.28, -1.94, 0.34)))
            k = a + V((s * 0.28, -1.94, 0.34))
            p = cord(
                leg,
                "gut",
                [(a + Y * 0.09, 0.28), (a - Y * 0.63 + s * X * 0.46, 0.53), (k + Y * 0.53, 0.357), (k, 0.246)],
                X,
                "muscle",
                47,
                29,
            )
            for i in range(3):
                c = a + V((s * (0.31 + 0.1 * sin(i)), -0.52 - i * 0.494, 0.18))
                oval(leg, "armour", c, (0.529 - 0.064 * i, 0.56, 0.51 - 0.044 * i), "scute", 23, 25)
                spike(leg, c + s * X * 0.21, (s * 0.61, -0.235, 0.09), 0.247, "talon", -Y, Z)
            p = cord(
                hand,
                "armour",
                [
                    (k + Y * 0.36, 0.105),
                    (k, 0.322),
                    (k + V((s * 0.146, -0.52, 0.06)), 0.478),
                    (k + V((s * 0.11, -1.137, -0.176)), 0.434),
                    (k + V((-s * 0.23, -1.46, -0.61)), 0.216),
                    (k + V((-s * 0.371, -1.373, -0.777)), 0),
                ],
                X,
                "knuckle",
                47,
                31,
            )
            welt(hand, p, 0.365, 0.049)
            oval(hand, "gut", k + V((-s * 0.072, -1.132, -0.328)), (0.433, 0.376, 0.371), "muscle")
            for j2 in range(3):
                c = k + V((s * (0.25 - j2 * 0.21), -1.16, -0.57))
                cord(
                    hand,
                    "talon",
                    [
                        (c + Y * 0.36, 0.047),
                        (c + Y * 0.122, 0.13),
                        (c - Y * 0.146, 0.117),
                        (c - Y * 0.337 - Z * 0.162, 0),
                    ],
                    X,
                    "blade",
                )
            for i in range(2):
                spike(hand, k + V((s * (0.16 - i * 0.35), -1.17, -0.35)), (-s * 0.21, 0.32, -0.84), 0.249, "tooth", Y)
            if detail:
                pits(hand, p, 0.64, 0.22, 0.073, 10)
                for i in range(4):
                    spike(
                        hand, k + V((s * 0.38, -0.51 - i * 0.19, -0.34)), (0.055 * s, -0.067, -0.24), 0.092, "talon"
                    )


def pose(clip, f, n, speed):
    u = f * tau
    rush = clip == "flight"
    eat = ramp(f, 0.056, 0.51) * ramp(f, 0.94, 0.684) if clip == "feed" else 0
    fall = ramp(f, 0.01, 0.927) if clip == "fall" else 0
    base = T((0, 0.16 * sin(u) - 0.31 * eat - 2.48 * fall, 0)) @ turn(
        "keel", rot(-0.14 * rush - 0.09 * eat, 0.041 * sin(u), 0.064 * cos(u) + 1.29 * fall)
    )
    m = {"keel": base}
    m["head"] = turn("head", rot(0.532 * eat + 0.075 * cos(u), 0.048 * sin(u)), base)
    m["mandible"] = turn("mandible", rot(-0.216 * (1 + sin(u)) - 0.52 * eat), m["head"])
    for s in (-1, 1):
        suffix = sign(s)
        m["chamber" + suffix] = (
            base
            @ T((s * 0.104 * sin(u - 0.34), 0.098 * sin(u), 0))
            @ turn("chamber" + suffix, rot(0, 0.055 * sin(u), s * 0.043 * sin(u + 0.4)))
        )
        for i in range(4):
            label = "palp" + str(i) + suffix
            m[label] = turn(
                label, rot(-0.91 * rush + 0.214 * cos(u + i + s) + 0.61 * eat, 0, s * 0.15 * sin(u + i)), m["head"]
            )
        for i in range(2):
            leg = "leg" + str(i) + suffix
            hand = "clasp" + str(i) + suffix
            m[leg] = turn(
                leg,
                rot(
                    0.19 * cos(u + i * 3 + s) - 0.563 * rush + 0.666 * eat + 0.72 * fall, 0, s * 0.11 * sin(u + i * 3)
                ),
                base,
            )
            m[hand] = turn(
                hand,
                rot(0.185 * sin(u + i * 3 + s) - 0.361 * rush + 0.32 * eat, -s * (0.18 * cos(u) + 0.66 * eat)),
                m[leg],
            )
    return m
