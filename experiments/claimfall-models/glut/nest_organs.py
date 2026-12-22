"""Optical depth of vascular tissue and physical organ folds."""

from nest import np, sin, cos, tau, ramp, samples, Y, X, Z, patch, stroke, unit

lit = ("bladder", "heart", "egg", "roe")


def vessels(seed):
    # Grow each tree from an attachment. UVs wrap around the sac.
    rng = np.random.default_rng(seed)

    def branch(p, d, steps, r, depth):
        for i in range(steps):
            turn = rng.uniform(-0.39, 0.39)
            d = d * cos(turn) + np.array([-d[1], d[0]]) * sin(turn)
            q = p + d * rng.uniform(0.71, 1.21)
            yield p, q, r * (1 - 0.73 * i / steps)
            if depth and i % 4 == 2:
                k = 1 if rng.random() > 0.5 else -1
                yield from branch(q, 0.49 * d + k * 0.55 * np.array([-d[1], d[0]]), steps // 2, r * 0.44, depth - 1)
            p = q

    for i in range(11):
        direction = 1 if i % 2 else -1
        start = [(i + 0.3) / 11, 0.28 if direction == 1 else 0.96]
        yield from branch(
            np.array(start),
            np.array([rng.uniform(-0.011, 0.011), 0.022 * direction]),
            rng.integers(14, 29),
            rng.uniform(0.003, 0.009),
            2,
        )


def tree_map(seed):
    depth = np.zeros((1024, 1024), np.float32)
    for p, q, r in vessels(seed):
        p = p * 1024
        d = q * 1024 - p
        radius = 1024 * r
        lo = np.floor(p + np.minimum(d, 0) - 4 * radius - 4).astype(int)
        hi = np.ceil(p + np.maximum(d, 0) + 4 * radius + 4).astype(int)
        if lo[1] >= 1024 or hi[1] <= 0:
            continue
        j, i = np.mgrid[max(0, lo[1]) : max(0, min(1024, hi[1])), lo[0] : hi[0]]
        x, y = i - p[0], j - p[1]
        f = ((x * d[0] + y * d[1]) / (d @ d)).clip(0, 1)
        dist = (x - d[0] * f) ** 2 + (y - d[1] * f) ** 2
        value = 0.64 * np.exp(-dist / (radius**2 + 2)) + 0.36 * np.exp(-dist / (6 * radius**2 + 9))
        depth[j, i % 1024] = np.maximum(depth[j, i % 1024], value * min(radius * 0.48, 1))
    return depth.ravel()


def shell(key, u, v, c, g, s, d):
    # Attenuate the light through the vascular layer and the curled brood
    # deeper inside. The halo spreads farther than the vessel relief.
    egg = key in ("egg", "roe")
    heart = key == "heart"
    branches = tree_map(971 + lit.index(key) * 113)
    warp = sin(4 * u + 2 * c + v * 2) + 0.5 * cos(7 * u - v * 3 + g)
    rim = sin(v * 0.5) ** 1.3
    window = ramp(rim + 0.064 * warp + 0.09 * c, 0.33 if egg else 0.42, 0.64 if egg else 0.83)
    if egg:
        branches *= 0.56
    if heart:
        branches *= 0.77
    cap = 1 - 0.81 * branches
    streak = sin(12 * u + 1.6 * sin(2 * v) + 0.56 * warp + 1.6 * c + 0.16 * g)
    bumps = ramp(g + 0.31 * s, 0.21, 0.48)
    cleft = np.exp(-9 * (streak + 0.89) ** 2) * (1 - window * 0.87)
    wet = ramp(c + 0.45 * g, -0.16, 0.24)
    height = 0.31 * g + 0.15 * s + 0.045 * d + 1.56 * branches + 1.1 * bumps - 0.69 * cleft
    rough = 0.31 - 0.11 * wet - 0.064 * branches + 0.035 * g
    translucency = window * (0.73 + 0.33 * c + 0.12 * g - 0.23 * cleft) * cap
    if egg:
        x = cos(u) * (0.84 + 0.16 * rim) + 0.053 * c
        if key == "roe":
            x = -x
        y = (v / tau - 0.665) * 5.55 + 0.04 * g

        def mass(a, b, w, h):
            return ramp(((x - a) / w) ** 2 + ((y - b) / h) ** 2, 2.16, 0.34)

        shade = mass(-0.16, 0.18, 0.34, 0.23)
        for i in range(12):
            a = 1.34 - i * 0.36
            w = 0.183 - 0.008 * i
            shade = np.maximum(shade, mass(0.405 * cos(a), 0.365 * sin(a) - 0.146, w, w * 0.95))
        for k in range(3):
            shade = np.maximum(shade, mass(0.175 - k * 0.047, -0.055 - k * 0.096, 0.122, 0.035))
        shade = np.maximum(shade, mass(-0.407, 0.014, 0.072, 0.146))
        translucency *= 1 - 0.915 * shade
    hot, cool = (
        ([1, 0.49, 0.115], [0.40, 0.096, 0.039])
        if egg
        else ([0.99, 0.094, 0.026], [0.19, 0.012, 0.017])
        if heart
        else ([0.99, 0.116, 0.253], [0.187, 0.018, 0.046])
    )
    albedo = np.array(cool) * ((0.61 + 0.42 * rim + 0.3 * c + 0.28 * g + 0.1 * s + 0.09 * d) * cap)[:, None]
    albedo += np.array(hot) * translucency[:, None] * 0.58
    albedo += np.array([0.25, 0.031, 0.078]) * branches[:, None] * 0.22
    light = np.array(hot) * translucency[:, None] ** 1.53 * (0.98 if egg else 0.72 if heart else 0.93)
    if egg:
        albedo *= 1 - 0.76 * shade[:, None]
    if heart:
        # Wet pits on dark muscle beside taut, brighter tissue.
        folds = sin(u * 26 + 6 * c + 2 * g + 3 * sin(v * 5 + u * 2))
        hollows = ramp(folds - 0.31 * c, 0.41, 1) * ramp(g + c, -0.23, 0.35)
        pits = ramp(s + 0.64 * d, 0.23, 0.55)
        height += 1.68 * folds + 2.7 * bumps - 2.8 * pits + 1.8 * g + 0.42 * s
        light *= ((1 - 0.51 * hollows - 0.29 * pits) * (0.76 + 0.52 * c + 0.37 * g + 0.21 * s))[:, None]
        albedo *= ((1 - 0.44 * hollows - 0.46 * pits) * (1 + 0.32 * g + 0.42 * s))[:, None]
        rough -= 0.095 * hollows
    return albedo, light, height, rough


def egg(c, h, index):
    t = samples(52)[:, None]
    v = samples(53)[None, :] * tau
    r = sin(np.pi * t) ** 0.57 * (1.04 - 0.24 * (t - 0.5))
    fluting = cos(9 * v + 4 * t + 1.44 * sin(3 * v - 8 * t)) + 0.36 * sin(21 * v + 7 * t)
    r = r * (
        1 + 0.023 * cos(v * 3 + t * 4) + 0.048 * fluting * (1 - sin(np.pi * t) ** 2) + 0.006 * sin(7 * v + 31 * t)
    )
    angle = v + 0.047 * cos(index * 3)
    p = (
        c
        + Y * ((2 * t - 1) * h)[:, :, None]
        + X * (0.42 * r * cos(angle))[:, :, None]
        - Z * (0.4 * r * sin(angle))[:, :, None]
    )
    patch("brood", "egg" if index % 2 else "roe", p, "base")
    # Thickened membrane at the pole unravels into surface cords.
    for j in range(6):
        rows = []
        for k, u in enumerate(np.linspace(0.995, 0.78 + 0.054 * sin(j * 5), 8)):
            point = p[int(round(u * (len(p) - 1))), int((j + 0.13 * k) * 0.15 * (p.shape[1] - 1))]
            w = 0.013 * sin(k * np.pi / 7)
            rows.append((*point, w, w * 0.88))
        stroke("chalaza", "nerve", rows, 14, 8, "base", axis=X)


def pump():
    # A heavy hanging ventricle and branching arteries. Drive every attachment
    # with the same deformation as the underlying flesh.
    for side in [-1, 1]:
        stroke(
            "atrium",
            "heart",
            [
                (side * x, y, z, w, h)
                for x, y, z, w, h in [
                    (0.17, 0.61, 6.85, 0.04, 0.04),
                    (0.44, 1.15, 6.72, 0.73, 0.91),
                    (0.81, 2.33, 6.64, 1.25, 1.48),
                    (0.91, 3.37 + side * 0.32, 6.79, 1.43, 1.57),
                    (0.86, 4.21 + side * 0.29, 6.97, 1.18, 1.24),
                    (0.61, 4.83, 7.34, 0.51, 0.62),
                    (0.79, 5.25, 7.74, 0, 0),
                ]
            ],
            62,
            54,
            "pump",
            True,
            X,
        )
        for i in range(3):
            stroke(
                "aorta",
                ["gut", "cord", "lip"][i],
                [
                    (side * x, y, z + i * 0.29, w, w * 0.89)
                    for x, y, z, w in [
                        (0.11, 2.11, 6.66, 0.13),
                        (0.77, 3.21, 6.43, 0.36),
                        (1.19, 4.46, 6.57, 0.54),
                        (1.49 + i * 0.41, 4.83, 6.18, 0.41),
                        (2.4 + i * 0.52, 5.22, 6.49, 0.31),
                        (4.7, 5.31, 6.17, 0.16),
                    ]
                ],
                37,
                18,
                "pump",
                False,
                Z,
                "fold",
            )
    stroke(
        "septum",
        "gut",
        [
            (x, y, z, w, w * 0.94)
            for x, y, z, w in [
                (-0.48, 0.48, 6.91, 0.06),
                (-0.31, 0.88, 6.05, 0.34),
                (-0.18, 1.87, 5.59, 0.31),
                (0.02, 2.65, 5.48, 0.24),
                (-0.09, 3.61, 5.43, 0.21),
                (0.24, 4.36, 5.89, 0.42),
                (0.01, 5.07, 6.18, 0.48),
                (-0.63, 6.28, 6.35, 0.31),
            ]
        ],
        51,
        23,
        "pump",
        False,
        X,
        "fold",
    )


def coronaries(p):
    # Bilinear attachment in the atrium grid. Each main artery splits
    # into tapering branches whose roots follow the same skin weights.
    right = p[0, 0, 0] > 0

    def point(t, u):
        y, x = np.array([t, u % 1]) * (np.array(p.shape[:2]) - 1)
        i, j = int(y), int(x)
        r = p[i] * (i + 1 - y) + p[i + 1] * (y - i)
        return r[j] * (j + 1 - x) + r[j + 1] * (x - j)

    def artery(t, u, ds, du, width, order, phase):
        rows = []
        for i, f in enumerate(np.linspace(0, 1, 17)):
            a = t + ds * f + 0.011 * sin(9 * f + phase)
            b = u + du * f + 0.012 * sin(12 * f + phase) + 0.008 * cos(17 * f + phase)
            r = width * (1 - f) ** 0.66 * (1 + 0.19 * sin(f * 18)) * min(1, 10 * f + 0.15)
            c = point(a, b)
            inset = unit(c - np.array([0.77 if right else -0.77, 3.05, 6.79]))
            rows.append((*(c - inset * (r * 0.12 + 0.009 * cos(f * tau) - 0.006)), r, r))
            if not order and i in (3, 7, 9, 13):
                artery(a, b, -0.121 if i % 3 else 0.114, du * 0.29, r * 0.54, 1, i)
        stroke(
            "coronary", "artery" if order else "gut", rows, 29 if order else 46, 9 if order else 14, "pump", axis=Z
        )

    for i in range(3):
        artery(
            0.78 - 0.151 * i,
            0.88 if right else 0.58,
            -0.32 + 0.052 * i,
            0.49 if right else -0.46,
            0.093 - 0.012 * i,
            0,
            i,
        )
