"""Socket races, curved spring leaves and heels, fitted around each leg's radial plane."""

from form import *


def bearing(j, loc, r, axle):
    # Convex races sit inside flared cheeks. The three little oil holes
    # stay with the moving part whilst the sleeve turns within it.
    for sign in (1, -1):
        axis = sign * axle
        p = loc + axis * r * (0.87 if j.startswith("knee") else 0.76 if j.startswith("elbow") else 0.68)
        sweep(
            "ferrule",
            j,
            "pewter",
            [
                (*(p + axis * r * z), r * w, r * w)
                for z, w in [(-0.25, 0.73), (-0.09, 0.86), (0.055, 0.86), (0.133, 0.69), (0.16, 0.52)]
            ],
            front=Y,
            axis=axis,
            res=(36, 12),
        )
        circlet("race", j, "onyx", p + axis * r * 0.129, axis, 0.58 * r, 0.116 * r, Y)
        circlet("fillet", j, "frame", p + axis * r * 0.191, axis, 0.69 * r, 0.051 * r, Y)
        lens("gimbal", j, "steel", p + axis * r * 0.184, (r * 0.506, r * 0.139, r * 0.506), axis, Y, (32, 14))
        lens("axle", j, "silver", p + axis * r * 0.303, (0.211 * r, 0.061 * r, 0.211 * r), axis, Y, (22, 10))
        for n in (-1, 0, 1):
            q = p + axis * r * 0.277 + 0.368 * r * (Y * cos(0.47 * n) + np.cross(axis, Y) * sin(0.47 * n))
            lens("oil", j, "onyx", q, (0.051 * r, 0.039 * r, 0.061 * r), axis, Y, (12, 6))


def gait(b, c, e, hip, elbow, knee, toe, radial, axle, tip, cap):
    # External springs with a soft inner section. End sockets attach to
    # the same link as the leaves, so nothing stretches across the bearing.
    for link, start, end, outer in [(b, hip, elbow, -Y), (c, elbow, knee, -radial)]:
        path = end - start
        for scale, mat, offset in [(1, "onyx", 0), (0.81, "pewter", 11)]:
            sweep(
                "leaf",
                link,
                mat,
                [
                    (*(start + path * t + outer * (h + offset)), w * scale, d * scale)
                    for t, h, w, d in [
                        (0.07, 75, 6, 3),
                        (0.23, 84, 86, 26),
                        (0.41, 98, 67, 21),
                        (0.71, 77, 73, 21),
                        (0.93, 68, 6, 5),
                    ]
                ],
                outer,
                axis=path,
                lip=6,
                bow=0.47,
                res=(28, 21),
            )
        for sign in (-1, 1):
            a = axle * sign
            line(
                "return",
                link,
                "silver",
                [
                    (*(start + path * t + a * o + outer * d), w)
                    for t, o, d, w in [
                        (0.15, 87, 6, 3),
                        (0.31, 102, 9, 13),
                        (0.54, 97, 9, 11),
                        (0.72, 101, 14, 13),
                        (0.86, 88, 0, 3),
                    ]
                ],
                9,
                outer,
                res=(12, 18),
            )
        for t in (0.334, 0.393, 0.452):
            circlet("hinge", link, "seal", start + path * t + outer * 22, path, 69, 8, axle)
    # Hardened contact faces run from a fine tip to a high inward point.
    axis = knee - toe
    for sign in (1, -1):
        face = sign * radial
        blade = sweep(
            "heel",
            e,
            "temper",
            [
                (*(toe + axis * t + radial * bow + face * d), w, h)
                for t, bow, d, w, h in [
                    (0.003, 0, 0, 3, 2),
                    (0.094, 18, 46, 47, 19),
                    (0.255, 46, 75, 88, 34),
                    (0.36, 59, 81, 56, 24),
                    (0.537, 63, 85, 18, 12),
                    (0.669, 67, 88, 1, 1),
                ]
            ],
            face,
            axis=axis,
            bow=0.42,
            lip=12,
            res=(44, 34),
        )
        for side in (1, -1):
            chase(
                blade,
                "silver",
                [
                    (0.029, 0, 0.4),
                    (0.19, side * 0.39, 3.8),
                    (0.41, side * 0.82, 5),
                    (0.60, side * 0.74, 4),
                    (0.78, side * 0.27, 2),
                    (0.906, 0, 0.3),
                ],
                offset=1,
                res=(12, 29),
            )
        # Fine scalloped scars, longer on the leading contact face.
        if sign == 1:
            phase = 0.07 if e.endswith(".r") else -0.18
            for i in range(4):
                t = 0.127 + 0.019 * i
                a = phase + 0.34 * sin(4.7 * i)
                chase(
                    blade,
                    "onyx",
                    [(t - 0.054, a - 0.43, 0.15), (t, a, 1.37), (t + 0.051, a + 0.24, 0.21)],
                    offset=0.25,
                    res=(8, 11),
                )
                chase(
                    blade,
                    "silver",
                    [(t - 0.038, a - 0.38, 0.19), (t + 0.006, a, 1.03), (t + 0.04, a + 0.21, 0.11)],
                    offset=0.61,
                    res=(8, 11),
                )
        # Two rails pass inside the fork and vanish under the knee.
        chase(
            tip,
            "pewter",
            [
                (0.19, sign * 1.41, 0.6),
                (0.35, sign * 1.54, 8),
                (0.64, sign * 1.89, 17),
                (0.769, sign * 1.81, 15),
                (0.84, sign * 1.45, 3),
            ],
            res=(14, 25),
        )
        chase(
            cap,
            "silver",
            [
                (0.04, sign * 0.07, 1),
                (0.27, sign * 1.07, 8),
                (0.49, sign * 1.35, 13),
                (0.689, sign * 1.19, 9),
                (0.94, sign * 0.19, 0.6),
            ],
            offset=2,
            res=(14, 28),
        )
    sweep(
        "counterhook",
        e,
        "steel",
        [
            (*(knee + Y * y + radial * k), w, h)
            for y, k, w, h in [
                (-117, -69, 2, 2),
                (54, -60, 149, 81),
                (176, -85, 102, 82),
                (274, -135, 61, 49),
                (361, -92, 1, 1),
            ]
        ],
        -radial,
        axis=Y,
        lip=12,
        bow=0.38,
        res=(40, 26),
    )
