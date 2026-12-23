"""The Absent Conductor. The entire instrument revolves on a pierced foot."""

from motifs import *

B = "still"
H = "concert"
C = V([-332, 7910, -155])


# Each string rises from a shoe on the sloping soundboard to its own pin.
def anchor(t):
    return V([-1180 + 3230 * t - 950 * t * t, 1860 + 7180 * t, -292])


def peg(t):
    return V([-1180 + 3230 * t - 950 * t * t, 11345 - 1542 * sin(pi * t * 0.86) ** 1.72 + 328 * t, -292])


def pedestal():
    def course(key, y, r, h):
        return coil(
            B,
            V([0, y, 0]),
            Y,
            r,
            [(-h, 0.911), (-h * 0.7, 0.964), (0, 1), (0.635 * h, 0.988), (h, 0.895)],
            key,
            n=92,
        )

    course("cast", 145, 1850, 145)
    course("satin", 340, 1720, 137)
    course("cast", 490, 1630, 63)
    course("inlay", 690, 1470, 175)
    course("reed", 896, 1330, 49)
    course("bisque", 1074, 1360, 147)
    course("oxide", 1230, 1150, 111)
    course("cast", 1356, 1161, 61)
    for y, r, w in [
        (255, 1760, 24),
        (440, 1650, 19),
        (537, 1516, 24),
        (834, 1355, 34),
        (1090, 1362, 13),
        (1275, 1177, 21),
    ]:
        band("braid", B, "wire", (0, y, 0), r, w, w * 0.81, axis=Y, steps=132)
    for j in range(12):
        a = j * pi / 6
        v = sin(a) * X + cos(a) * F
        x = cos(a) * X - sin(a) * F
        p = v * 1871 + Y * 96
        bend = v * 1391 + Y * 722
        for s in [-1, 1]:
            rod(
                B,
                "cast",
                [
                    (*p, 73),
                    (*(v * 1751 + x * 182 * s + Y * 319), 64),
                    (*(v * 1543 + x * 155 * s + Y * 582), 41),
                    (*bend, 25),
                ],
                44,
                front=x,
            )
        leaf(B, "satin", p, v * 1477 + Y * 785, x, 115, 75)
        stud(B, "reed", p, 93, 74, 85)
        for i in range(3):
            r = 35 - i * 7
            stud(B, "bisque", v * 1358 + Y * 1069 + x * (i - 1) * 108, r, r * 1.66, r)

    # Recessed mark on the rear of the fixed bearing. It stays put as the harp turns.
    p = Y * 1069 - F * 1389
    coil(B, p, -F, 81, [(-45, 1), (-16, 1.19), (12, 1.12), (22, 1)], "cast", Y)
    band("stamp", B, "wire", p - F * 23, 74, 5, 4, steps=44)
    curl(B, "reed", p - F * 27, X * 62, Y * 58, 8, 1.35)
    for j in range(9):
        a = j * 0.698
        r = cos(a) * X + sin(a) * Y
        s = cos(a) * Y - sin(a) * X
        rod(B, "reed", [p - F * 26 + r * 78, p - F * 22 + r * 89 + s * 11, p - F * 17 + r * 101 + s * 13], 3, m=12)
        stud(B, "bisque", p - F * 20 + r * 95 + s * 9, 5)
    for j in range(11):
        a = j * 0.485 + 0.143
        d = X * cos(a) + Y * sin(a)
        r = 36 + a * 4.2
        stud(B, "wire", p - F * 28 + d * r, 5.3, 5.3, 4)
        rod(B, "oxide", [p - F * 23 + d * (r - 3), p - F * 24 + d * 70], 2, m=7)
        c = p - F * 28 + d * r
        rod(B, "cast", [c - F * 4 - X * 3, c - F * 4 + X * 3], 1, m=5)
    flower(B, p - F * 41, "oxide", 16)


def instrument():
    coil(H, V([0, 1410, 0]), Y, 921, [(-39, 1), (93, 1.17), (176, 1.13), (283, 0.86)], "cast", n=79)
    arch = [
        (-1512, 1616, 0, 215, 285),
        (-1326, 2760, 0, 286, 256),
        (-1449, 5220, 0, 158, 163),
        (-1455, 7840, 0, 202, 188),
        (-1357, 10240, 0, 235, 225),
        (-1548, 11670, 0, 353, 344),
        (-1358, 12170, 0, 337, 294),
        (-961, 12189, 0, 272, 243),
        (-167, 11134, 0, 241, 265),
        (421, 10768, 0, 217, 228),
        (978, 10926, 0, 196, 237),
        (1532, 11619, 0, 178, 229),
        (1352, 12057, 0, 87, 111),
        (1156, 11900, 0, 13, 16),
    ]
    post = sweep("pillar", H, "cast", arch, F, lip=24, res=(62, 129))
    for s in [-1, 1]:
        hem(post, "wire", s * 0.82, 0.013, 0.937, 11)
    for a in [0, pi]:
        chase(
            post,
            "bisque",
            [(t, a, 67 + 34 * sin(5 * t)) for t in np.linspace(0.064, 0.886, 21)],
            offset=-2,
            res=(26, 122),
        )
    for i in range(3):
        t = 0.244 + i * 0.016
        p = trace(post, t, 0, 87)
        stud(H, "cast", p, 57, 88, 37)
        stud(H, "bisque", p + F * 29, 28, 48, 21)
    # A curved resonating box with an ivory rim and a book-matched veneer lid.
    path = [
        (-1430, 1242, 0, 231, 416),
        (-951, 1889, 0, 557, 616),
        (-320, 3078, 65, 578, 606),
        (309, 4593, 61, 534, 553),
        (879, 6253, 61, 436, 512),
        (1308, 8318, 49, 363, 409),
        (1502, 10140, 18, 277, 314),
        (1519, 11570, 35, 171, 216),
    ]
    post2 = sweep("resonator", H, "satin", path, F, lip=84, res=(54, 71))
    for a in (0, pi):
        # Pair the timbers across a narrow strip of porcelain under the studs.
        for sign in [-1, 1]:
            centre = lambda t: a + sign * (0.301 + 0.047 * sin(t * 11))
            half = lambda t: 0.126 * sin(pi * t) ** 0.41
            panel(post2, centre, half, 0.062, 0.938)
            for bank in [-1, 1]:
                row = [
                    (*trace(post2, t, centre(t) + bank * half(t), 18), 10, 10)
                    for t in np.linspace(0.062, 0.938, 62)
                ]
                rod(H, "wire" if bank < 0 else "cast", row, n=10, m=84, front=F)
        for s in [-1, 1]:
            chase(
                post2,
                "cast",
                [(t, a + 0.618 * s, 58 * (1 - 0.3 * t)) for t in np.linspace(0.037, 0.989, 17)],
                offset=21,
                res=(18, 84),
            )
    for t in [0.113, 0.163]:
        path = [trace(post2, t, a, 36) for a in np.linspace(0, 2 * pi, 59)]
        rod(H, "cast", path, w=36, n=16, m=72, front=Y)
        rod(H, "reed", [p + Y * 25 for p in path], w=16, n=12, m=72, front=Y)
    for i in range(8):
        t = 0.24 + i * 0.071
        p = trace(post2, t, 0, 61)
        stud(H, "cast", p - F * 38, 59, 109, 72)
        lens("rose", H, "cast", p, (89, 157, 63))
        stud(H, "bisque", p + F * 48, 42, 86, 39)
    # The post and the soundboard meet in a deep brass shoe on the turntable.
    sweep(
        "shoe",
        H,
        "cast",
        [
            (-1653, 1322, 0, 273, 199),
            (-1362, 1498, 0, 418, 267),
            (-828, 1658, 0, 581, 310),
            (-205, 1624, 0, 409, 226),
            (903, 1572, 0, 244, 128),
        ],
        Y,
        axis=X,
        lip=52,
        res=(48, 43),
    )
    for i in range(7):
        a = (i - 3) * pi / 6 + pi / 12
        v = sin(a) * X + cos(a) * F
        foot = Y * (314 + 47 * (i % 2)) + v * 1877
        lever = Y * 620 + v * 1418
        rod(B, "cast", [lever, foot + Y * 173 - v * 60, foot], 42, front=Y)
        lens("pedal", B, "reed", foot, (131, 27, 121), res=(32, 15))
        lens("key", B, "inlay", foot + Y * 26, (96, 19, 92), res=(32, 13))
    # Cast braces between tuning pins. The empty spaces are deliberate.
    for j in range(8):
        t = 0.046 + 0.116 * j
        p = peg(t)
        q = peg(t + 0.112)
        u = (p + q) * 0.5 + Y * (516 - 211 * t)
        rod(H, "reed", [p, u, q], 39, front=F)
        curl(H, "cast", (p + q) * 0.5 + Y * 193, Y * 159, X * 82, 24, 1.05)
    rod(H, "cast", [peg(t) for t in np.linspace(0, 1, 24)], 86, m=74, front=F)
    rod(H, "wire", [peg(t) + F * 88 for t in np.linspace(0, 1, 24)], 13, m=74, front=F)
    for side in [-1, 1]:
        # The two cheeks of a cast volute lock over the bent neck.
        centre = V([-1548, 11670, side * 346])
        curl(H, "reed", centre, X * 307, Y * 325, 53, 1.61)
        coil(H, centre, F, 112, [(-99, 1), (10, 0.9), (39, 1.23), (85, 1), (118, 0.83)], "cast", Y)
        stud(H, "bisque", centre + F * 116, 79, 79, 36)
    for face in (F, -F):
        p = V([-1548, 11670, 0]) + face * 477
        band("frame", H, "reed", p, 85, 11, 9, steps=39)
        band("lip", H, "wire", p + face * 12, 64, 3, 4, steps=36)
        for k in range(9):
            a = k * pi * 2 / 9
            stem = X * sin(a) + Y * cos(a)
            side = X * cos(a) - Y * sin(a)
            rod(
                H,
                "cast",
                [p + stem * 71, p + stem * 51 + side * 12 + face * 17, p + stem * 21 + face * 26],
                4,
                m=11,
                front=face,
            )
            stud(H, "reed", p + stem * 72 + face * 8, 6)
            u = p + stem * 45 + face * 20
            rod(
                H,
                "wire",
                [
                    u - side * 4,
                    u + side * 8 + stem * 6,
                    u + side * 19 + stem * 2,
                    u + side * 20 - stem * 4,
                    u + side * 16 - stem * 7,
                ],
                1.84,
                m=15,
                front=face,
            )
            stud(H, "reed", u + side * 16 - stem * 7, 2.7)
            stud(H, "wire", p + stem * 20 + face * 36, 2.1)
        stud(H, "oxide", p + face * 26, 28, 28, 11)
        stud(H, "shell", p + face * 36, 14, 14, 6)
    tip = V([-1309, 12999, 0])
    for side in [-1, 1]:
        rod(
            H,
            "cast",
            [
                (-1456, 12212, 0, 76),
                (-1303 + side * 282, 12563, 0, 64),
                (-1308 + side * 148, 12876, 0, 26),
                (*tip, 1),
            ],
            front=F,
        )
    leaf(H, "inlay", V([-1418, 12437, 0]), tip - Y * 83, X, 120, 52)
    for j in range(5):
        t = j * 0.208
        rod(H, "cast", [peg(t), peg(t) + Y * 314 - F * 105, peg(t) + Y * (791 - 180 * t) - F * 292], 57, front=X)
    return post, post2


def strings():
    for j in range(15):
        t = j / 14
        p, q = anchor(t), peg(t)
        b = bone("note" + str(j), H, p)
        for end in [p, q]:
            coil(H, end, F, 61, [(-120, 1.24), (-43, 1.04), (52, 0.93), (81, 1.1), (116, 0.87)], "reed", Y, n=23)
            stud(H, "bisque", end + F * 122, 47, 47, 26)
        ring = q + F * 137
        band("gear", H, "cast", ring, 45, 6, 7, steps=32)
        for j2 in [0, 1, 2]:
            a = 2 * pi * j2 / 3
            r = sin(a) * X + cos(a) * Y
            stud(H, "wire", ring + r * 41 + F * 6, 5.2)
        coil(H, ring, F, 17, [(-5, 1.2), (8, 1.0), (16, 0.81), (22, 1)], "oxide", Y, n=12)
        rod(H, "wire", [ring + F * 22 - X * 11, ring + F * 22 + X * 11], 2.5, m=6)
        if 4 <= j <= 9:
            band("drum", H, "reed", ring + F * 14, 18, 2.88, 4, steps=24)
            for k in range(6):
                a = pi * (k + 0.5) / 3
                d = sin(a) * X + cos(a) * Y
                side = cos(a) * X - sin(a) * Y
                pos = ring + d * 27 + F * 11
                rod(
                    H,
                    "cast",
                    [pos - d * 9, pos + side * 7, pos + d * 13, pos - side * 7, pos - d * 9],
                    1.92,
                    m=17,
                    front=F,
                )
                stud(H, "reed", pos, 3.53)
        for i in range(3):
            band("winding", H, "wire", p + Y * (89 + i * 26), 23, 11, 10, axis=Y, steps=19)
        hot = bone("hot" + str(j), "beam", p)
        for body, key, w in [(b, "reed", 7), (hot, "flame", 16)]:
            rod(
                body,
                key,
                [(*(p + (q - p) * t), w * (1 + 0.581 * bell((t - 0.5) / 0.227))) for t in np.linspace(0, 1, 13)],
                w,
                n=16,
                m=48,
            )
    rod(H, "cast", [*(anchor(t) for t in np.linspace(0, 1, 18))], 83, front=F, m=53)


def pendant():
    # The pearl stands forward of the sounding plane.
    centre = C + F * 1018
    lens("drop", "soul", "satin", centre, (805, 972, 782), res=(84, 61))
    lens("drop", "fire", "nacre", centre, (825, 994, 797), res=(94, 69))
    for s in (-1, 1):
        path = [
            centre + V([s * x, y, z])
            for x, y, z in [(0, -1320, 191), (719, -709, 164), (896, 210, 161), (620, 875, 141), (0, 1198, 53)]
        ]
        rod("soul", "cast", path, 41, front=F, m=42)
        rod("soul", "wire", [v + F * 44 for v in path], 9, front=F, m=42)
        for i in range(4):
            a = 0.26 + i * 0.233
            leaf(
                "soul",
                "satin",
                centre + V([0, 1032, 0]),
                centre + V([s * 718 * sin(a), 680 + 184 * cos(a), -636 * sin(a)]),
                unit(X * cos(a) - s * Y * sin(a)),
                96,
                52,
            )
    rod("soul", "reed", [centre + Y * 950, centre + Y * 1410, peg(0.325)], 44, front=X)
    stud("soul", "cast", centre - Y * 1320, 99, 165, 77)
    stud("fire", "flame", centre - Y * 1510, 53, 123, 49)


def make(edition):
    bone(B, None, (0, 0, 0))
    bone(H, B, (0, 1408, 0))
    bone("soul", H, peg(0.325))
    bone("beam", H, (0, 1408, 0))
    bone("fire", "soul", C)
    pedestal()
    post, box = instrument()
    strings()
    pendant()
    gallery(post, box)
    orchestra(post, box)


def gallery(post, box):
    # The sounding holes are intervals between cast, bowed ribs, widest at the bottom.
    for face in [-1, 1]:
        direction = F * face
        rail = [
            (-1379, 1989, -face * 187, 83),
            (-1233, 2635, -face * 686, 97),
            (-1272, 4237, -face * 801, 64),
            (-1461, 5811, -face * 572, 49),
            (-1451, 8414, -face * 287, 34),
            (-1406, 9631, -face * 119, 18),
        ]
        rod(H, "cast", rail, 58, m=67, n=22, front=X)
        rod(H, "wire", [V(p[:3]) + direction * p[3] for p in rail], 11, m=64, front=X)
        for j in range(4):
            t = 0.123 + j * 0.0187
            p = trace(post, t, 0 if face == 1 else pi, 12)
            h = 490 - 70 * j
            d = direction * (501 - 100 * j)
            rod(
                H,
                "reed",
                [p - Y * h * 0.82, p + d * 0.73 - Y * h * 0.4, p + d, p + d * 0.52 + Y * 0.67 * h, p + Y * h],
                32,
                m=33,
                front=X,
            )
            curl(H, "cast", p + 0.298 * d, Y * h * 0.604, d * 0.5, 32, 1.25)
        leaf(H, "inlay", V([-1309, 2220, 0]) + direction * 288, V([-1322, 5500, 0]) + direction * 597, X, 198, 86)
        leaf(H, "satin", V([-1271, 2229, 0]) + direction * 288, V([-1218, 3751, 0]) + direction * 766, X, 109, 54)
        # Pin block to the shepherd's crook across the top.
        rod(H, "cast", [peg(1), V([1314, 11467, -face * 84]), V([1490, 11650, 0])], 110, m=23, front=Y)
        # The pendant hangs off a bifurcated bridge.
        rod(
            H,
            "reed",
            [peg(0.325 + 0.193 * face), V([-332 + face * 390, 9669, -1072]), C + F * 1018 + Y * 1340],
            29,
            m=32,
            front=Y,
        )
    for side in [-1, 1]:
        a = side * 1.59

        def spine(t):
            return a + 0.106 * sin(t * 9)

        def width(t):
            return 0.365 * sin(pi * t) ** 1.5 + 0.019

        panel(box, spine, width)
        for d in [-1, 1]:
            for key, off, w in [("cast", 0.02, 20), ("wire", -0.032, 7)]:
                path = [
                    (*trace(box, t, spine(t) + d * (width(t) + off), 20), w, w)
                    for t in np.linspace(0.05, 0.964, 78)
                ]
                rod(H, key, path, m=104, n=13, front=X)
        for j in range(6):
            t = 0.28 + j * 0.102
            p = trace(box, t, spine(t), 51)
            stud(H, "cast", p, 49, 134, 78)
            stud(H, "satin", p + X * side * 46, 31, 99, 45)
            stud(H, "wire", p + X * side * 69, 11, 38, 14)
    for a in [0, pi]:
        for s in [-1, 1]:

            def centre(t):
                return a + s * (0.91 + 0.18 * sin(6 * pi * t))

            def half(t):
                return 0.491 * sin(pi * (t - 0.279) / 0.50) ** 0.54 + 0.048

            panel(post, centre, half, 0.282, 0.777)
            for bank in [-1, 1]:
                path = [
                    (*trace(post, t, centre(t) + bank * half(t), 16), 12, 12)
                    for t in np.linspace(0.282, 0.777, 93)
                ]
                rod(H, "reed", path, n=12, m=107, front=F)
    # Open lattice over the bearing race instead of a solid skirt.
    for j in range(15):
        a = j * 2 * pi / 15
        v = sin(a) * X + cos(a) * F
        tangent = cos(a) * X - sin(a) * F
        p = Y * 924 + v * 1321
        for s in [-1, 1]:
            rod(
                B,
                "cast",
                [
                    p,
                    p + v * 106 + tangent * 134 * s + Y * 121,
                    p + v * 86 + tangent * 95 * s + Y * 242,
                    p + Y * 324 - v * 96,
                ],
                18,
                m=21,
                front=v,
            )
        stud(B, "inlay", p + v * 86 + Y * 143, 69, 133, 64)


def orchestra(post, box):
    # Raking buttress from the rotating shoe to the back of the soundboard.
    for d in [-1, 1]:
        path = [
            (-1177, 1509, 443 * d, 132),
            (-368, 1749, 702 * d, 116),
            (779, 1877, 685 * d, 81),
            (1162, 2438, 498 * d, 75),
            (1003, 3179, 446 * d, 67),
            (578, 3810, 323 * d, 92),
            (301, 4349, 249 * d, 83),
        ]
        rod(H, "cast", path, m=64, n=24, front=F)
        rod(H, "wire", [V(p[:3]) - F * d * p[3] for p in path], 13, m=64, front=F)
        curl(H, "reed", V([589, 2581, d * 503]), X * 559, Y * 614, 67, 1.22)
        leaf(H, "bisque", V([-967, 1530, d * 452]), V([1033, 2124, d * 633]), Y, 98, 91)
        for i in range(3):
            p = V([441, 2565, d * 498])
            a = 2.095 * i
            leaf(H, "inlay", p, p + 231 * (X * cos(a) + Y * sin(a)), Y * cos(a) - X * sin(a), 66, 49)
        stud(H, "satin", p, 97, 97, 112)
        # Side galleries leave open air between the pierced rib and the belly.
        rails = [
            (714, 3989, 169 * d, 37),
            (843, 4881, 791 * d, 55),
            (989, 6238, 928 * d, 68),
            (1227, 7941, 682 * d, 44),
            (1384, 9257, 641 * d, 38),
            (1483, 10509, 157 * d, 22),
        ]
        rod(H, "cast", rails, 51, m=64, front=X, n=22)
        for j in range(3):
            start = V(rails[j + 1][:3])
            end = V(rails[j + 2][:3])
            root = (start + end) * 0.5 + F * d * (334 - 49 * j)
            rod(H, "reed", [start, root, end], 37, front=X, m=35)
            curl(H, "cast", root - F * d * 109, F * d * 228, Y * 363, 28, 1.21)
            stud(H, "bisque", root, 67, 115, 91)
        # Pierced basket of alternating slender spoons around the lower hemisphere.
        centre = C + F * 1018
        for j in range(5):
            ang = d * (0.21 + 0.417 * j)
            key = "cast" if j % 2 else "reed"
            reach = 1.03 + 0.36 * sin(j * 1.87)

            def at(t, a):
                r = sin(a) * X + cos(a) * F
                return centre + 853 * sin(t) * r - Y * 1054 * cos(t)

            ribbon = []
            for t in np.linspace(0.04, 1, 13):
                a = ang + d * 0.23 * sin(1.42 * pi * t)
                w = 12 + 42 * sin(t * pi) ** 2
                ribbon.append((*at(t * reach, a), w))
            rod("soul", key, ribbon, front=Y, m=37, n=14)
            tip = V(ribbon[-1][:3])
            stud("soul", "bisque", tip, 31, 48, 32)
            if j % 2:
                branch = []
                for t in np.linspace(0.36, 0.98, 9):
                    a = ang + d * (0.23 * sin(1.42 * pi * t) + 0.21 * sin((t - 0.36) * pi / 0.62))
                    branch.append(at(t * reach, a))
                rod("soul", "wire", branch, 14, m=21, front=Y)
        # Connection from the tip to the last tuning key.
        rod(H, "reed", [peg(0.928), V([985, 11452, d * 222]), V([1156, 11900, 0])], 46, m=24, front=X)
        for j in range(4):
            t = 0.316 + 0.021 * j
            a = 0.883 * d
            start = trace(post, t, a)
            p = trace(post, t, a, 49)
            rod(H, "cast", [start, p, p + F * 93], 38, m=12, front=Y)
            leaf(H, "cast", p - Y * 193, p + Y * 210, X, 61, 44)
            stud(H, "bisque", p + F * 96, 38, 63, 41)
    coil(
        "soul",
        centre - Y * 1132,
        Y,
        182,
        [(-196, 0.38), (-45, 0.903), (17, 1.1), (54, 0.989), (138, 1.44), (205, 1.51)],
        "cast",
    )
    for y, r in [(1090, 183), (1190, 161)]:
        band("thread", "soul", "wire", centre - Y * y, r, 14, 16, axis=Y, steps=46)
    # Cut small scallops into the arched white ridge above the pins.
    for j in range(10):
        t = 0.482 + 0.0271 * j
        p = trace(post, t, 0, 75)
        stud(H, "cast", p - F * 55, 42, 49, 67)
        flower(H, p, "oxide", 57 - 16 * j / 10)


def panel(body, spine, width, low=0.05, high=0.964):
    """Lay a closed, thick veneer directly about the outside of the curved belly."""
    rows, cols, *_ = body["grid"]
    coords = np.empty(3 * rows * cols, "f")
    body.data.vertices.foreach_get("co", coords)
    field = coords.reshape(rows, cols, 3) * 1000
    n, m = 24, 104
    t = np.linspace(low, high, m * form.density + 1)[:, None]
    u = np.linspace(-pi, pi, n * form.density, endpoint=False)[None, :]
    theta = spine(t) + width(t) * sin(u)

    def follow(t, a):
        x = t * (rows - 1)
        y = cols * (a / (pi * 2) + 0.5)
        i, j = x.astype(int), y.astype(int)

        def blend(i):
            return field[i, j % cols] * (1 - y % 1)[..., None] + field[i, (j + 1) % cols] * (y % 1)[..., None]

        return blend(i) * (1 - x % 1)[..., None] + blend(i + 1) * (x % 1)[..., None]

    normal = unit(
        np.cross(
            follow(t + 0.001, theta) - follow(t - 0.001, theta),
            follow(t, theta + 0.017) - follow(t, theta - 0.017),
        )
    )
    relief = 13 + cos(u) * (18 + 9 * bell(u / 0.29))
    grid("veneer", H, "inlay", follow(t, theta) + normal * relief[..., None], n, m)
