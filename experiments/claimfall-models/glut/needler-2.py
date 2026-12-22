"""An ambulatory pitcher. Metres, +Y up, -Z hunting direction."""

from brood import (
    T,
    V,
    X,
    Y,
    Z,
    bone,
    cord,
    cos,
    joints,
    np,
    oval,
    patch,
    pi,
    pits,
    ramp,
    rot,
    samples,
    sin,
    spike,
    spline,
    stroke,
    tau,
    trace,
    turn,
    unit,
    welt,
)

quality = 5
clips = [("idle", 66, 0), ("slow", 36, 0.94), ("crawl", 18, 6.5), ("shoot", 60, 0), ("burp", 39, 0), ("fall", 47, 0)]
C = V((0, 1.525, -0.369))
A = unit(Y * 0.73 - Z * 0.68)
B = np.cross(X, A)
H = C + B * 0.467
D = unit(Z + Y * 0.224)
L = np.cross(D, X)
stations = 25
start = -0.975
pitch = 0.094
sensors = 14
blades = 7


def foot():
    for i in range(stations):
        bone("pad" + str(i), (0, 0, start + pitch * i))
    # A broad flattened sole with a fluted, rolled skirt. Keep a single
    # surface through the travelling wave, including the narrow trailing tip.
    t = samples(138)
    u = t[:, None]
    v = samples(78)[None, :] * tau
    width = 0.518 * np.sqrt(4 * u * (1 - u)) * (1.335 - 0.884 * u)
    h = 0.345 - 0.161 * u + 0.03 * sin(5 * u)
    flank = abs(cos(v)) ** 6
    r = 1 + 0.033 * sin(83 * u + sin(5 * v)) * flank + 0.027 * sin(12 * u + 3 * v)
    x = width * r * np.sign(cos(v)) * abs(cos(v)) ** 0.71 + 0.088 * sin(6 * u) - 0.071 * u**3
    y = np.maximum(0, h * (0.46 + 0.59 * sin(v)) - 0.011 * cos(v * 4 + 11 * u))
    y = 0.068 + (y - 0.068) * np.minimum(1, np.sqrt(23 * u * (1 - u)))
    z = start + pitch * (stations - 1) * u + v * 0
    p = np.stack((x, y, z), -1)
    patch("pedal sole", "lip", p, "pad0")
    for s in [-1, 1]:
        for j in range(2):
            rows = []
            for i in np.linspace(0.023, 0.987, 35):
                c = trace(p, i, (0.031 + j * 0.057 if s > 0 else 0.469 - j * 0.057))
                rows.append((c, (0.029 - 0.01 * j) * sin(i * pi) ** 0.57 * (0.94 + 0.17 * sin(66 * i))))
            cord("pad0", ["cord", "gut", "crease"][j], rows, Y, "muscle", 91, 18)
        for j in range(27):
            t = 0.084 + 0.031 * j
            c = trace(p, t, 0.066 if s > 0 else 0.434)
            a = trace(p, t + 0.017, 0.924 if s > 0 else 0.576)
            d = trace(p, t + 0.03, 0.036 if s > 0 else 0.464)
            cord(
                "pad0",
                "gut",
                [
                    (c, 0.006),
                    (0.33 * c + 0.67 * d + s * X * 0.021, 0.019),
                    (0.58 * d + 0.42 * a + s * X * 0.016, 0.014),
                    (a, 0.002),
                ],
                Z,
                "muscle",
                16,
                10,
            )
    # Three nested shields follow the body wave from the toe inwards.
    for j in range(3):
        c = V((0.033, 0.356 - 0.047 * j, -0.514 - 0.137 * j))
        w = 0.261 - 0.048 * j
        p = stroke(
            "pad0",
            "armour",
            [
                (*(c + Z * 0.185 - Y * 0.017), w * 0.81, 0.057),
                (*c, w, 0.095),
                (*(c - Z * 0.144 - Y * 0.066), w * 0.671, 0.049),
                (*(c - Z * 0.19 - Y * 0.127), w * 0.15, 0.009),
            ],
            29,
            34,
            style="scute",
        )
        welt("pad0", p, 0.697, 0.008)
        pits("pad0", p, 0.438, 0.12, 0.013)
    base = bone("bulb", (0, 0.26, 0.06))
    oval(base, "gut", (0, 0.362, 0.049), (0.435, 0.272, 0.652), "muscle", 42, 54)
    # A stretched crop bridges the gills at the leading edge. Its scutes
    # shingle forward above the foot, leaving the pumping centre exposed.
    stroke(
        base,
        "side",
        [
            (0, 0.513, -0.204, 0.16, 0.061),
            (0, 0.503, -0.342, 0.234, 0.078),
            (0.007, 0.471, -0.461, 0.24, 0.083),
            (0.022, 0.429, -0.558, 0.164, 0.047),
            (0.021, 0.381, -0.653, 0.059, 0.028),
        ],
        42,
        31,
        style="web",
    )
    for s in [-1, 1]:
        for j in range(3):
            c = V((s * (0.047 + 0.027 * j), 0.471 + 0.031 * j, -0.595 + 0.079 * j))
            cord(
                base,
                "armour",
                [
                    (c, 0.012),
                    (c + V((s * 0.097, 0.017, 0.032)), 0.039),
                    (c + V((s * 0.18, -0.014, 0.089)), 0.059),
                    (c + V((s * 0.219, -0.094, 0.148)), 0.024),
                ],
                Y,
                "scute",
                27,
                19,
            )
        # Wet mantle pulled over the hook roots. Tint the broad paired gills.
        p = cord(
            base,
            "side",
            [
                (V((s * x, y, z)), r)
                for x, y, z, r in [
                    (0.164, 0.333, -0.585, 0.049),
                    (0.26, 0.404, -0.394, 0.12),
                    (0.328, 0.419, -0.213, 0.134),
                    (0.372, 0.417, 0.014, 0.112),
                    (0.312, 0.365, 0.313, 0.115),
                    (0.111, 0.291, 0.584, 0.016),
                ]
            ],
            X,
            "web",
            51,
            28,
            0.91,
        )
        for i in range(5):
            q = trace(p, 0.216 + i * 0.116, 0.127 if s > 0 else 0.373)
            cord(
                base,
                "armour",
                [
                    (q - s * X * 0.121 + Y * 0.048, 0.043),
                    (q, 0.032),
                    (q + s * X * 0.074 - Y * 0.06, 0.027),
                    (q + s * X * 0.103 - Y * 0.149 - Z * 0.044, 0.003),
                ],
                Z,
                "blade",
                22,
                14,
            )
        for i in (-1, 1):
            a = V((s * 0.315, 0.363, 0.38 * i))
            m = a + V((s * 0.187, 0.049, 0.133 * i))
            k = bone("grip" + str(s) + str(i), a)
            p = cord(
                k,
                "armour",
                [(a - s * X * 0.089, 0.065), (a, 0.129), (m, 0.126), (m + s * X * 0.111 - Y * 0.073, 0.066)],
                Z,
                "scute",
                33,
                27,
            )
            welt(k, p, 0.669, 0.012)
            pits(k, p, 0.621, 0.2, 0.014)
            claw = cord(
                k,
                "tooth",
                [
                    (m, 0.057),
                    (m + V((s * 0.094, -0.036, 0.046 * i)), 0.096),
                    (m + V((s * 0.172, -0.131, 0.085 * i)), 0.069),
                    (m + V((s * 0.198, -0.219, 0.076 * i)), 0.037),
                    (m + V((s * 0.134, -0.317, 0.009 * i)), 0),
                ],
                Z,
                "blade",
                38,
                25,
            )
            welt(k, claw, 0.351, 0.009, "flange")
            for j in range(5):
                v = 0.118 + j * 0.154
                cord(
                    k,
                    "talon",
                    [
                        (trace(claw, t, v + 0.023 * sin(t * 14 + j)), 0.0065 * ramp(t, 0.628, 0.361))
                        for t in np.linspace(0.278, 0.628, 11)
                    ],
                    Y,
                    "blade",
                    23,
                    11,
                )

            welt(k, claw, 0.391, 0.008, "talon")
            for n in range(3):
                c = trace(claw, 0.45 + 0.083 * n, 0.47)
                spike(k, c, (-s * 0.053, -0.039, 0.022), 0.019 - 0.003 * n, "horn", Y, Z)
            for n in [-1, 1]:
                cord(
                    k,
                    "cord",
                    [
                        (a, 0.021),
                        (0.54 * a + 0.46 * m + Z * n * 0.121, 0.034),
                        (m + Z * n * 0.118 - Y * 0.012, 0.021),
                        (m + s * X * 0.091 + Z * n * 0.076 - Y * 0.043, 0.007),
                    ],
                    Y,
                    "muscle",
                    26,
                    14,
                )
            spike(k, m + V((s * 0.088, -0.074, -i * 0.052)), (s * 0.059, -0.183, -i * 0.085), 0.037, "talon", -X * s)


def stem():
    b = bone("crop", (0, 0.385, 0.061))
    stroke(
        b,
        "gut",
        [
            (0, 0.283, 0, 0.311, 0.407),
            (0, 0.488, 0.053, 0.371, 0.354),
            (0, 0.728, 0.128, 0.236, 0.271),
            (0, 1.023, 0.103, 0.253, 0.251),
            (0, 1.263, -0.059, 0.293, 0.296),
        ],
        58,
        55,
        style="muscle",
    )
    for j in range(5):
        t = j / 4
        y = 0.509 + 0.142 * j
        c = V((0.013 * sin(t * 5), y, 0.045 + 0.083 * sin(t * pi)))
        a = unit(Y + Z * (0.18 - 0.419 * t))
        h = 0.359 - 0.081 * sin(t * 2.3)

        def ring(k, lift, rs, style, c=c, a=a, h=h):
            return stroke(
                b,
                k,
                [(*(c + a * off), h * size, h * size * 1.05) for off, size in zip(lift, rs)],
                26,
                55,
                style=style,
            )

        p = ring("armour", [-0.074, -0.031, 0.039, 0.084], [0.874, 1.091, 1.076, 0.924], "knuckle")
        welt(b, p, 0.671, 0.017, "flange")
        pits(b, p, 0.54, 0.22 + j * 0.183, 0.011, 5)
        ring("lip", [0.039, 0.083, 0.124], [0.88, 1.042, 0.898], "muscle")
        for s in [-1, 1]:
            d = unit(s * X * 0.92 + Z * 0.41)
            spike(b, c + d * h, d * 0.087 + Z * 0.091, 0.052 * (1.1 - t * 0.42), "talon", Y, Z)


def ray(v):
    return X * cos(v) - B * sin(v)


def sensor_angle(i):
    # Leave the hinge sector free when the lid rises.
    return (-0.176 + 1.352 * (i + 0.08 * sin(i * 5)) / (sensors - 1)) * pi


def cup():
    b = bone("bell", C - A * 0.58)

    # The cross-section turns back into the throat. The peristome and
    # muscular lining have distinct growth directions and roughness.
    def wall(k, rows, n):
        u = samples(n)[:, None]
        v = samples(264 if k == "talon" else 169)[None, :] * tau
        height, r = spline(rows, u[:, 0]).T
        r = r[:, None] * (
            1 + 0.032 * sin(3 * v + 0.61) + 0.027 * sin(13 * v + u) + 0.009 * sin(35 * v + 2 * sin(7 * v))
        )
        h = height[:, None] + 0.021 * cos(5 * v) + 0.03 * sin(2 * v) * u
        if k == "talon":
            r += 0.0031 * cos(39 * v + u * 0.48 + sin(9 * v))
            h += 0.003 * cos(39 * v + sin(9 * v))
        q = C + A * h[:, :, None] + X * (cos(v) * r * 1.14)[:, :, None] - B * (sin(v) * r)[:, :, None]
        patch("pitcher " + k, k, q, b)
        return q

    body = wall(
        "side",
        [
            [-0.836, 0.154],
            [-0.704, 0.267],
            [-0.521, 0.346],
            [-0.332, 0.406],
            [-0.19, 0.419],
            [-0.065, 0.494],
            [0, 0.473],
        ],
        48,
    )
    rim = wall(
        "talon",
        [
            [-0.117, 0.443],
            [-0.064, 0.493],
            [-0.013, 0.504],
            [0.039, 0.482],
            [0.048, 0.439],
            [0.019, 0.404],
            [-0.076, 0.386],
        ],
        24,
    )
    wall("lip", [[0.004, 0.399], [-0.096, 0.378], [-0.246, 0.315], [-0.423, 0.215], [-0.538, 0.113], [-0.61, 0]], 42)
    for i in range(63):
        v = i / 63
        q = ray(v * tau)
        rows = []
        for u, w in [(0.23, 0.001), (0.367, 0.009), (0.49, 0.014), (0.64, 0.013), (0.79, 0.008), (0.91, 0.001)]:
            rows.append((trace(rim, u, v + 0.003 * cos(5 * u + i * 4)), w * (0.76 + 0.23 * sin(i * 4.51))))
        cord(b, "cord" if i % 4 else "lip", rows, np.cross(q, A), "muscle", 16, 10)
    for i in range(13):
        v = (i + 0.21) * tau / 13
        d = ray(v)
        rows = []
        for u, w in [(0, 0.043), (0.19, 0.069), (0.48, 0.048), (0.74, 0.032), (0.892, 0.048), (0.93, 0.026)]:
            rows.append((trace(body, u, v / tau - 0.031 * (1 - u)) + d * 0.016, w))
        p = cord(b, "armour", rows, np.cross(d, A), "scute", 37, 20, 0.71)
        welt(b, p, 0.741, 0.009)
        a = C + d * 0.378
        cord(
            b,
            "gut",
            [
                (C - A * 0.53 + d * 0.132, 0.016),
                (C - A * 0.351 + d * 0.233, 0.039),
                (a - A * 0.118 - d * 0.026, 0.027),
                (a, 0.005),
            ],
            np.cross(d, A),
            "muscle",
            26,
            16,
        )
    for i in range(sensors):
        v = sensor_angle(i)
        d = ray(v)
        c = C + d * 0.479 + X * 0.065 * cos(v) - A * 0.04
        q = bone("cilia" + str(i), c)
        tangent = np.cross(d, A)
        f = 0.743 + 0.259 * sin(i * 4.2) + 0.16 * cos(i * 1.9)
        p = cord(
            q,
            "cord",
            [
                (c - A * 0.075, 0.018),
                (c, 0.046),
                (c + f * (d * 0.12 + A * 0.078), 0.029),
                (c + f * (d * 0.192 + A * 0.18 + tangent * 0.036), 0.018),
                (c + f * (d * 0.241 + A * 0.224 + tangent * 0.096), 0.011),
                (c + f * (d * 0.279 + A * 0.188 + tangent * 0.139), 0),
            ],
            tangent,
            "muscle",
            43,
            17,
        )
        welt(q, p, 0.31, 0.007, "lip")
        if i % 3 != 1:
            c = trace(p, 0.723, 0.23)
            cord(
                q,
                "lip",
                [
                    (c, 0.014),
                    (c + tangent * 0.029 + d * 0.032, 0.011),
                    (c + tangent * 0.037 + d * 0.055 - A * 0.021, 0),
                ],
                A,
                "muscle",
                19,
                11,
            )
        for j in range(3):
            c = trace(p, 0.281 + j * 0.077, 0.202)
            oval(q, "flange", c, (0.006, 0.009, 0.006), "muscle", 8, 9)

    oval(b, "socket", C - A * 0.478, (0.21, 0.162, 0.171), "muscle")
    # Contractile inner teeth let the darts rise through the centre.
    for j in range(9):
        a = tau * (j + 0.22) / 9
        d = ray(a)
        t = np.cross(A, d)
        c = C - A * 0.269 + d * 0.246
        valve = bone("valve" + str(j), c)
        p = cord(
            valve,
            "lip",
            [
                (c - A * 0.112, 0.061),
                (c, 0.088),
                (c + A * 0.059 - d * 0.084, 0.049),
                (c + A * 0.086 - d * 0.153, 0.011),
            ],
            t,
            "muscle",
            26,
            18,
        )
        welt(valve, p, 0.59, 0.009, "gut")
        for s in [-1, 1]:
            spike(valve, c + A * 0.052 - d * 0.088 + t * 0.021 * s, A * 0.119 - d * 0.043, 0.019, "talon", d, t)

    for j in range(16):
        v = tau * j / 16
        c = C + ray(v) * 0.344 - A * 0.122
        t = np.cross(A, ray(v))
        cord(
            b,
            "crease",
            [
                (c - A * 0.131 - ray(v) * 0.067, 0.006),
                (c - A * 0.054 - ray(v) * 0.043, 0.023),
                (c, 0.011),
                (c + A * 0.078, 0.002),
            ],
            t,
            "muscle",
            19,
            11,
        )
    for i in range(blades):
        v = pi + (i + 0.49) * pi / blades
        d = ray(v)
        c = C - A * 0.31 + d * 0.226
        label = bone("lance" + str(i), c)
        h = 0.443 + 0.178 * sin(-v) + 0.053 * sin(i * 4)
        quill(label, c, d, h)
        reserve = bone("reserve" + str(i), c - A * 0.372 - d * 0.102)
        quill(reserve, c - A * 0.372 - d * 0.102, d, h * 0.957)
    for j in range(11):
        a = (j + 0.49) * pi / 11
        d = ray(a)
        c = C + d * 0.344 - A * 0.089
        spike(b, c, A * (0.114 + 0.05 * sin(3 * j)) - d * 0.065, 0.033, "tooth", A, np.cross(d, A))


def quill(b, c, d, h):
    axis = np.cross(A, d)
    p = cord(
        b,
        "tooth",
        [
            (c - A * 0.126, 0.013),
            (c, 0.044),
            (c + A * 0.17 + d * 0.021, 0.035),
            (c + A * h * 0.59 + d * 0.039, 0.033),
            (c + A * h * 0.86 + d * 0.068, 0.021),
            (c + A * h + d * 0.067, 0),
        ],
        axis,
        "blade",
        41,
        22,
        0.69,
    )
    welt(b, p, 0.32, 0.009, "talon")
    for t in [0.53, 0.69]:
        spike(b, c + A * t * h + d * 0.044, d * 0.027 - A * 0.064, 0.016, "horn", d, axis)


def lid():
    b = bone("lid", H)
    # A cupped feeding plate, wider at its distal end than its hinge.
    for k, dh, w, thick in [("armour", 0, 1, 0.088), ("side", 0.064, 0.941, 0.055)]:
        pad = stroke(
            b,
            k,
            [
                (*(H + D * t + L * (dh + 0.083 * t * t)), r * w, thick * g)
                for t, r, g in [
                    (-0.09, 0.108, 0.61),
                    (0.061, 0.192, 1),
                    (0.252, 0.37, 0.87),
                    (0.529, 0.486, 0.77),
                    (0.769, 0.426, 0.69),
                    (0.94, 0.287, 0.57),
                    (1.061, 0.126, 0.53),
                    (1.112, 0.003, 0),
                ]
            ],
            57,
            49,
            style="web",
        )
    for s in [-1, 1]:
        for j in range(4):
            t = 0.135 + 0.136 * j + 0.029 * s

            # Fork the smaller vessels from the same points as their parents.
            def branch(g, t=t, j=j, s=s):
                return np.array(
                    [t + 0.176 * g + 0.018 * sin(5 * g + j), 0.25 - s * (0.182 * g + 0.006 * sin(11 * g))]
                )

            for scale, diverge in [(1.0, 0.0), (0.58, 0.27), (0.37, 0.64)]:
                rows = []
                for h in np.linspace(0, 1, 19):
                    g = diverge + h * (1 - diverge)
                    u, v = branch(g)
                    if diverge:
                        u += h * (0.066 if diverge == 0.27 else -0.058)
                        v += s * 0.043 * h * h
                    q = trace(pad, u, v)
                    r = 0.011 * scale * (1 - h**1.2)
                    rows.append((q - L * r * (0.52 + 0.31 * cos(g * 9 + j)), r))
                cord(b, "lip" if j == 2 else "cord", rows, L, "muscle", 32, 12)
        # The lid is a dinner plate. Traces of the last meal in its hollow.
        if s > 0:
            for j in range(6):
                c = trace(pad, 0.475 + j * 0.037, 0.324 + 0.018 * cos(j * 3))
                oval(b, "crease", c, (0.037, 0.008, 0.032), "muscle", 12, 12)
                spike(
                    b,
                    c + L * 0.011,
                    X * (0.079 - 0.006 * j) + D * (0.016 + 0.02 * sin(j * 2.31)),
                    0.011,
                    "tooth",
                    D,
                    Y,
                )
            cord(
                b,
                "larva",
                [
                    (trace(pad, t, 0.321 + 0.009 * sin(t * 34)) + L * 0.014, 0.012)
                    for t in np.linspace(0.438, 0.667, 8)
                ],
                X,
                "grub",
                32,
                15,
            )
        for j in range(4):
            c = H + D * (0.131 + j * 0.113) - L * 0.016
            spike(b, c + X * s * (0.19 + j * 0.074), D * 0.206 + s * X * 0.084 - L * 0.078, 0.054, "armour", L, Y)
        cord(
            b,
            "talon",
            [
                (H + X * s * x + D * t + L * h, w)
                for t, x, h, w in [
                    (-0.08, 0.098, 0, 0.047),
                    (0.137, 0.25, 0.044, 0.052),
                    (0.45, 0.457, 0.066, 0.046),
                    (0.697, 0.441, 0.087, 0.04),
                    (0.947, 0.281, 0.119, 0.044),
                    (1.114, 0.022, 0.158, 0.013),
                ]
            ],
            Y,
            "blade",
            53,
            18,
        )
        p = cord(
            b,
            "flange",
            [
                (H + s * X * 0.051 - D * 0.148, 0.04),
                (H + s * X * 0.142 - D * 0.073, 0.086),
                (H + s * X * 0.146 + D * 0.023, 0.082),
                (H + s * X * 0.219 + D * 0.21, 0.035),
            ],
            L,
            "scute",
            28,
            21,
        )
        welt(b, p, 0.43, 0.009, "talon")
    cord(
        b,
        "lip",
        [(trace(pad, t, 0.25) - L * 0.009, 0.027 * sin(t * pi) ** 0.55) for t in np.linspace(0, 1, 39)],
        X,
        "muscle",
        65,
        19,
    )
    # Pools in the hollows with small pale scraps trapped at the meniscus.
    for j in range(4):
        q = trace(pad, 0.413 + 0.047 * j, 0.339)
        oval(b, "crease", q, (0.049, 0.01, 0.036), "muscle", 21, 15)
        for i in range(4):
            c = trace(pad, 0.413 + 0.047 * j + 0.012 * cos(i * 3), 0.357 + 0.021 * sin(j + i))
            oval(b, "spit", c, (0.006, 0.004, 0.007), "smooth", 13, 12)
    for i in range(6):
        c = C - A * 0.451 + ray(tau * i / 6) * 0.04
        q = bone("froth" + str(i), c)
        r = 0.024 + 0.013 * cos(i * 3)
        oval(q, "spit", c, (r, r * 1.7, r), "smooth", 20, 19)
        oval(q, "spit", c - Y * r * 2, (r * 0.46, r * 0.66, r * 0.45), "smooth", 15, 12)


def grow():
    foot()
    stem()
    cup()
    lid()


def weights(label, p, j, w):
    if label != "pad0":
        return
    pos = np.clip((p[:, 2] - start) / pitch, 0, stations - 1)
    low = np.minimum(stations - 2, pos.astype(int))
    j[:, 0] = list(joints).index("pad0") + low
    j[:, 1] = j[:, 0] + 1
    w[:, 1] = pos - low
    w[:, 0] = 1 - w[:, 1]


def pose(clip, f, n, speed):
    u = tau * f
    moving = speed > 0
    shoot = clip in ("shoot", "aim")
    belch = ramp(f, 0.314, 0.463) * ramp(f, 0.77, 0.54) if clip == "burp" else 0
    gulp = ramp(f, 0.021, 0.265) * ramp(f, 0.424, 0.32) if clip == "burp" else 0
    fall = ramp(f, 0.052, 0.84) if clip == "fall" else 0
    brace = ramp(f, 0, 0.19) * ramp(f, 1, 0.79) if shoot else 0
    kick = ramp(f, 0.134, 0.25) * ramp(f, 0.832, 0.67) if shoot else 0
    m = {}
    for i in range(stations):
        period = 6 if clip == "crawl" else 18
        phase = (n * f - i * period / stations) % period
        stance = period * 0.40
        step = phase - stance * 0.5
        y = 0.0
        if phase > stance:
            h = (phase - stance) / (period - stance)
            step = stance * 0.5 * cos(pi * h)
            y = (0.123 if clip == "crawl" else 0.064) * sin(pi * h)
        m["pad" + str(i)] = T((0, y if moving else 0, speed * step / 30))
    # The stalk braces before the first volley. A contraction displaces
    # the throat, opening the valves and snapping the feeding plate.
    wind = (ramp(f, 0.018, 0.125) * ramp(f, 0.231, 0.152)) if shoot else 0
    recoil = kick * 0.037 * cos(15 * u)
    base = T(
        (
            0.022 * sin(u),
            0.018 * cos(u * 2)
            + (0.021 * sin(3 * u) if clip == "crawl" else 0)
            - 0.074 * brace
            + 0.028 * wind
            - 0.046 * gulp
            + 0.053 * belch,
            recoil,
        )
    ) @ turn("bulb", rot(0.034 * sin(u), 0, 0.049 * cos(u)))
    m["bulb"] = base
    for s in [-1, 1]:
        for i in [-1, 1]:
            key = "grip" + str(s) + str(i)
            m[key] = T((0, -0.095 * brace + 0.039 * int(moving), 0)) @ turn(
                key, rot(0.053 * sin(u + i * s) * (1 - brace), 0, -s * 0.11 * fall)
            )
    stalk = turn(
        "crop",
        rot(
            0.07 * sin(u) + 0.29 * belch - 0.285 * gulp + 0.156 * wind - 0.153 * kick + 0.46 * recoil,
            0,
            0.07 * cos(u) + 1.31 * fall,
        ),
        base,
    )
    m["crop"] = stalk
    head = turn(
        "bell",
        rot(
            0.053 * sin(u) - 0.665 * kick + 0.31 * belch - 0.195 * gulp + 0.077 * wind - 0.36 * recoil, 0.069 * cos(u)
        ),
        stalk,
    )
    m["bell"] = head
    clap = ramp(f, 0.694, 0.785) * ramp(f, 0.964, 0.808) if shoot else 0
    m["lid"] = turn(
        "lid", rot(0.108 * cos(2 * u) - 0.317 * belch + 1.245 * gulp - 0.2 * wind + 2.394 * clap + 1.72 * fall), head
    )
    spread = kick + belch * 0.89 + 0.77 * wind
    for i in range(6):
        key = "froth" + str(i)
        t = ramp(f, 0.367 + i * 0.012, 0.846 + 0.014 * i) if clip == "burp" else 0.0
        h = sin(pi * t)
        m[key] = head @ T(
            h * ((1.188 + 0.111 * cos(i * 4)) * A + X * 0.35 * sin(i * 3.91) + B * 0.265 * cos(i * 2.26))
        )

    for i in range(9):
        v = tau * (i + 0.22) / 9
        m["valve" + str(i)] = head @ T((ray(v) * 0.089 - A * 0.086) * spread)
    for i in range(sensors):
        key = "cilia" + str(i)
        v = sensor_angle(i)
        m[key] = turn(
            key, rot(0.276 * sin(u * 2 + i) + 0.37 * cos(v) * spread, 0.32 * cos(u + i), 0.232 * sin(u + i)), head
        )
    for i in range(blades):
        delay = (15 + i * 4) / n
        key = "lance" + str(i)
        spare = "reserve" + str(i)
        d = ray(pi + (i + 0.49) * pi / blades)
        retract = 0.388 * clap + 0.254 * fall + 0.305 * gulp
        m[key] = head @ T(-A * retract)
        m[spare] = head
        if clip == "shoot" and f >= delay:
            # Freeze aim on the launch frame. Subsequent movement of the
            # stalk cannot steer a spine in flight.
            launched = pose("aim", delay, n, speed)["bell"]
            m[key] = launched @ T(A * ((f - delay) * n * 0.74))
            feed = ramp(f, delay + 0.014, delay + 0.16)
            m[spare] = head @ T((A * 0.372 + d * 0.102) * feed - A * retract)
    return m
