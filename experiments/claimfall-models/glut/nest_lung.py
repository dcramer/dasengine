"""Load-bearing mantle, six hollow branchial arms and the outer tusks."""

from nest import np, Y, tau, sin, cos, radial, spline, samples, stroke, patch, bud

arms = [-156, -105, -52, 53, 102, 157]


def trumpet(index, degrees):
    side = 1 if degrees > 0 else -1
    a = np.radians(degrees)
    f, b = radial(a), radial(a + tau / 4)
    # The tube crests the rim, widens, then rolls back inside itself.
    knots = [
        (2.21, 10.73, 0.15, 0.34, 0.71),
        (3.32, 10.04, 0.62, 0.64, 0.94),
        (4.86, 8.09, 0.35, 0.87, 0.65),
        (7.34, 6.30, -0.14, 1.28, 0.53),
        (9.54, 5.06, -0.41, 1.59, 0.73),
        (11.41, 3.46, -0.32, 1.71, 0.91),
        (12.86, 2.17, -0.09, 1.87, 0.61),
        (14.04, 1.80, 0.0, 1.78, -0.09),
        (14.53, 1.91, 0.07, 1.83, -0.21),
        (14.68, 1.96, 0.07, 1.58, -0.24),
        (14.23, 1.82, 0.02, 1.25, -0.16),
        (13.04, 2.08, -0.08, 1.07, 0.45),
        (11.91, 3.16, -0.22, 0.43, 0.85),
        (11.64, 3.44, -0.21, 0, 0.9),
    ]

    def tube(name, key, start, end, bulge, n):
        t = start + (end - start) * samples(n)[:, None]
        r, y, d, w, angle = spline(knots, t.ravel() / 13).T
        up = cos(angle[:, None]) * Y + sin(angle[:, None]) * f
        centre = f * r[:, None] + Y * y[:, None] + b * side * d[:, None]
        v = samples(36)[None, :] * tau

        u = (t - start) / (end - start)
        flutes = 0.039 * sin(6 * v + 2 * t) + 0.02 * sin(11 * v + 0.9 * t + index)
        ring = 0.056 * cos(9 * t + 0.68 * sin(4 * v + index) + 0.39 * sin(7 * v - t))
        rise = bulge * np.maximum(0, sin(u * np.pi)) ** 0.66
        thickness = w[:, None] * (1 + flutes + ring + rise + 0.018 * sin(v * 3 + t * 3))
        p = centre[:, None] + thickness[:, :, None] * (cos(v)[:, :, None] * b - sin(v)[:, :, None] * up[:, None, :])
        if name == "growth cuff":
            edge = 0.26 * cos(3 * v + t * 6) + 0.11 * cos(7 * v) + 0.12 * sin(10 * v + 2 * t)
            p += (edge * (0.32 + 0.89 * u) + 0.13 * sin(t * 7 + v * 3))[:, :, None] * (f - Y * 0.69)
        patch(name, key, p)

    tube("spire", "gut", 0, 1.64, 0, 13)
    tube("gill", "side", 1.60, 6.84, 0.079, 74)
    tube("barrel", "armour", 6.80, 9.53, 0.09, 25)
    tube("throat", "socket", 9.49, 13, 0, 30)
    # The dark muscular sphincter sits ahead of the fold that closes the duct.
    stroke(
        "diaphragm",
        "socket",
        [
            (*(f * r + Y * y + b * 0.04), w, w)
            for r, y, w in [
                (13.01, 2.18, 1.25),
                (13.82, 1.91, 1.36),
                (13.71, 1.94, 1.06),
                (13.48, 2.01, 0.81),
                (13.25, 2.12, 0.42),
                (13.17, 2.16, 0),
            ]
        ],
        24,
        29,
        axis=b,
        form="fold",
    )
    for k, t in enumerate([1.53, 2.42, 3.53, 4.54, 5.43, 6.39, 7.43]):
        t += 0.19 * sin(index * 4 + k * 3)
        tube("growth cuff", "armour" if k % 3 else "talon", t - 0.15, t + 0.19, 0.21, 13)


def lung():
    for i, a in enumerate(arms):
        trumpet(i, a)
    rng = np.random.default_rng(1947)
    for deg in [-128, -31, 32, 131]:
        f, b = radial(np.radians(deg)), radial(np.radians(deg) + tau / 4)
        s = np.sign(deg)

        def row(r, y, d, w, h):
            return (*(f * r + Y * y + b * d * s), w, h)

        height = rng.uniform(8.64, 10.16)
        stroke(
            "tusk bed",
            "gut",
            [
                row(*p)
                for p in [
                    (9.4, 3.3, -0.37, 0, 0),
                    (11.2, 3.18, -0.14, 1.28, 1.46),
                    (12.43, 2.54, 0, 1.68, 1.94),
                    (12.83, 1.24, 0.27, 1.47, 1.23),
                    (13.56, -0.12, -0.1, 1, 0.74),
                ]
            ],
            27,
            24,
            axis=b,
            form="fold",
        )
        stroke(
            "outrigger",
            "horn",
            [
                row(*p)
                for p in [
                    (11.61, 1.56, -0.03, 0.3, 0.32),
                    (12.54, 2.94, 0.04, 1.21, 1.31),
                    (13.28, 4.46, 0.18, 1.14, 1.09),
                    (13.89, 6.21, 0.07, 0.85, 0.88),
                    (13.83, height - 1.17, -0.38, 0.48, 0.52),
                    (13.44, height - 0.32, -0.69, 0.22, 0.28),
                    (13.04, height, -0.85, 0, 0),
                ]
            ],
            54,
            29,
            solid=True,
            axis=b,
            form="blade",
        )
        for j in range(3):
            stroke(
                "husk",
                "flange" if j != 2 else "rib",
                [
                    row(11.9 + 0.34 * j + 0.38 * t, 1.6 + 0.64 * j + t, 0.1, w, h)
                    for t, w, h in [(0, 0.83, 0.78), (0.88, 1.42, 1.5), (1.23, 1.52, 1.56), (1.49, 1.0, 1.0)]
                ],
                14,
                23,
                axis=b,
                form="plate",
            )
    for deg, r, y, size in [
        (-177, 7.75, 6.32, 1.14),
        (-135, 6.64, 6.86, 1.63),
        (-81, 8.76, 5.48, 1.91),
        (-69, 9.68, 4.92, 0.76),
        (-27, 6.12, 6.88, 1.33),
        (22, 7.7, 6.25, 1.52),
        (74, 7.28, 6.13, 1.8),
        (85, 9.72, 5.07, 1.04),
        (133, 8.7, 5.6, 1.62),
        (172, 6.7, 6.5, 0.67),
    ]:
        a = np.radians(deg)
        bud(
            "light sac",
            "bladder",
            radial(a) * r + Y * y,
            size,
            size * 1.01,
            size * 1.12,
            axis=radial(a + tau / 4),
            n=27,
            m=29,
        )
    for j in range(31):
        a = (j + rng.uniform(-0.32, 0.32)) * tau / 31
        f, b = radial(a), radial(a + tau / 4)
        if cos(a) > 0.86:
            continue
        sweep = rng.uniform(-0.59, 0.69)
        width = rng.uniform(0.6, 1.07)
        for k in range(rng.integers(2, 5)):
            offset = [0, 0.66, -0.7, 1.13][k] * width
            w = width * [1, 0.32, 0.26, 0.18][k]
            lift = 0.27 if k else 0
            rows = [
                (
                    *(f * (r + lift) + Y * (y + lift) + b * (d * sweep + offset * fan)),
                    w * h,
                    w * h * (1.14 if not k else 1),
                )
                for r, y, d, fan, h in [
                    (1.99, 10.36, 0.1, 0.17, 0.04),
                    (2.76, 10.02, 0.33, 0.26, 0.41),
                    (3.42, 9.27, 0.71, 0.48, 0.58),
                    (4.35, 8.41, 0.22, 0.77, 0.62),
                    (5.87, 7.04, -0.48, 0.92, 0.82),
                    (8.28, 5.66, -1, 1, 1.06),
                    (10.19, 4.9, 0.21, 0.9, 1.12),
                    (11.58, 3.4, 0.63, 1.4, 1.18),
                    (12.26, 1.61, 0.87, 1.62, 0.88),
                    (13.51, 0.29, 0.3, 1.39, 0.41),
                    (14.58, -0.09, 0.16, 1.14, 0),
                ]
            ]
            stroke(
                "suspensor",
                ["mantle", "cord", "gut", "gristle"][k],
                rows,
                48 if not k else 32,
                16 if not k else 10,
                axis=b,
                form="fold" if k == 0 else "round",
            )
