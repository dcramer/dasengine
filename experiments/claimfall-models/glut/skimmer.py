"""Skimmer, millimetres in the engine frame. A vault with a trailing whip and two hands."""

import json
import os
from pathlib import Path
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from carve import (
    art,
    bpy,
    mesh,
    np,
    read,
    colour,
    paint,
    noise,
    ramp,
    mix,
    bell,
    swatch,
    sweep,
    spline,
    skin,
    tooth,
    sin,
    cos,
    pi,
)
from flight import tail, elbows, sides, skeleton
from orbit import eye

grade = float(os.getenv("SKIMMER_SCALE", "1"))
folder = Path("target/glut/skimmer")
master = Path.home() / ".local/share/claimfall-models/skimmer/skimmer.blend" if grade == 1 else folder / "study.blend"


def horn(name, rows, s, bone, atlas, kind="shell", shape="fin", step=1.56):
    path = np.array(rows)
    m = int(min(1050, np.linalg.norm(np.diff(path[:, :3], axis=0), axis=1).sum() / step) * grade)
    n = int(min(580, 4.94 * path[:, 3:].max() / step) * grade)
    return sweep(name, rows, kind, s, bone, atlas, shape, (max(22, m), max(n, 23)))


def flesh(name, lumps, bone, atlas, voxel):
    obj = art.merge(lumps, voxel=voxel * 0.001 / grade, soft=voxel * 0.0036, stuff=swatch("hide"))
    obj.name = name
    obj["skin"], obj["bone"] = atlas, bone
    data = obj.data
    points = read(data.vertices, "co", 3) * 1000
    normals = read(data.vertices, "normal", 3)
    rgb = np.empty_like(points)
    film = np.empty(len(points), np.float32)
    for start in range(0, len(points), 192000):
        sl = slice(start, start + 192000)
        p = points[sl]
        x, y, z = p.T
        stain, grain, pore = [noise(p, w, j + 9) for j, w in enumerate((69, 13, 2.48))]
        bend = y + 0.27 * z if bone == "spine" else z + 0.29 * y
        line = bend + 29 * sin(0.009 * x) + 12 * stain + 3 * grain
        gather = ramp(stain + 0.51 * grain, 0.48, 1.01)
        cord = bell((abs(x) - 183 + 63 * sin(0.009 * z) + 0.29 * (y - 2173) + 16 * stain) / 38)
        fold = bell(sin(0.031 * line + 0.42 * sin(line * 0.014)) * 6) * gather
        artery = bell((sin(0.034 * x + 0.81 * sin(0.012 * bend) + 2 * stain + 0.29 * grain)) * 11)
        scale = bell((noise(p, [13, 24, 17], 87) - 0.52) * 17) * ramp(stain, 0.54, 0.74)
        pit = ramp(pore, 0.67, 0.83)
        relief = 13 * cord - 7 * fold + 3 * artery + 2.7 * grain - 0.91 * scale + 0.95 * pore - 0.76 * pit
        shade = mix((0.032, 0.006, 0.005), colour("hide"), 0.54 * stain + 0.32 * grain)
        # Paired airways slanted back under the brow.
        if bone == "body":
            d = np.hypot((abs(x) - 105 - 0.39 * (y - 2115)) / 24, (y - 2115) / 37)
            nose = ramp(z, -1051, -1102)
            relief += nose * (9 * bell((d - 1.15) / 0.3) - 19 * bell(d / 0.83))
            shade = mix(shade, (0.003, 0.001, 0.001), ramp(d, 1.21, 0.58) * nose)
        shade = mix(shade, colour("taut"), 0.42 * cord + 0.12 * pore)
        shade = mix(shade, (0.017, 0.003, 0.007), 0.67 * fold + 0.39 * artery + 0.37 * scale + 0.32 * pit)
        rgb[sl] = shade
        film[sl] = 0.337 + 0.14 * grain - 0.11 * fold + 0.05 * cord
        if bone == "body":
            film[sl] += 0.097 * ramp(abs(x), 280, 455) * ramp(z, -605, -217)
        p += normals[sl] * relief[:, None]
    data.vertices.foreach_set("co", np.ascontiguousarray(points * 0.001).ravel())
    data.update()
    paint(obj, rgb, film)


def body():
    lumps = [
        sweep(
            "back",
            [
                (0, 2126, -1148, 125, 63),
                (0, 2144, -956, 283, 147),
                (0, 2179, -696, 339, 219),
                (0, 2238, -357, 366, 301),
                (0, 2228, 3, 427, 395),
                (0, 2272, 386, 399, 349),
                (0, 2167, 654, 255, 235),
                (0, 2011, 839, 104, 99),
            ],
        )
    ]
    for s, k in sides:
        lumps.append(
            sweep(
                "breast",
                [
                    (99, 2172, -484, 134, 129),
                    (187, 2060, -191, 288, 234),
                    (253, 2073, 82, 259, 235),
                    (128, 2046, 459, 97, 87),
                ],
                side=s,
            )
        )
        lumps.append(
            sweep(
                "socket",
                [(176, 2261, -96, 223, 159), (359, 2215, -43, 227, 221), (573, 2323, 57, 147, 142)],
                side=s,
                shape="cross",
            )
        )
        for j in range(3):
            lumps.append(
                sweep(
                    "pectoral tendon",
                    [
                        (247, 1948, -217 + 72 * j, 88, 74),
                        (397, 2056 + 21 * j, -246 + 92 * j, 99, 78),
                        (513, 2160 + 34 * j, -185 + 82 * j, 89, 62),
                        (594, 2255 + 36 * j, -116 + 73 * j, 58, 45),
                        (712, 2376 + 25 * j, -21 + 43 * j, 31, 27),
                    ],
                    side=s,
                    shape="cross",
                )
            )
    flesh("thorax", lumps, "body", "breast", 1.48)
    for s, k in sides:
        for i in range(3):
            d = 94 * i
            horn(
                "pectoral lip",
                [
                    (284, 1990, -305 + d, 56, 42),
                    (399, 2058, -311 + d, 92, 71),
                    (502, 2155 + i * 25, -254 + d, 83, 54),
                    (558, 2242 + i * 28, -237 + d, 62, 44),
                    (592, 2328 + i * 31, -283 + d, 21, 27),
                    (591, 2366 + i * 31, -338 + d, 1, 1),
                ],
                s,
                "chest",
                "mantle" + k,
                "thorn",
                "blade",
            )
    for i in range(5):
        z = -635 + i * 284
        h = [2359, 2478, 2550, 2576, 2481][i]
        bone = "head" if not i else "neck" if i == 1 else "chest"
        horn(
            "dorsal hood",
            [
                (0, h - 195, z - 299, 53, 84),
                (0, h - 49, z - 132, 278, 173),
                (0, h + 14, z + 51, 334, 149),
                (0, h + 117, z + 278, 226, 99),
                (0, h + 250, z + 402, 3, 5),
            ],
            1,
            bone,
            "dorsum",
            "thorn",
            "mantle",
        )
        for s, k in sides:
            horn(
                "ventral hook",
                [
                    (33, 1997, z, 71, 64),
                    (139, 1901, z - 57, 108, 113),
                    (289, 1967, z - 86, 111, 104),
                    (398, 2078, z - 201, 49, 55),
                    (379, 2139, z - 332, 1, 3),
                ],
                s,
                bone,
                "keel" + k,
                shape="cross",
            )
    for s, k in sides:
        for j in range(3):
            z = -329 + j * 255
            horn(
                "shoulder shield",
                [
                    (186, 2186, z - 211, 89, 113),
                    (315, 2365, z - 45, 171, 157),
                    (397, 2529, z + 66, 119, 111),
                    (531, 2701 - j * 75, z + 166, 54, 61),
                    (526, 2788 - j * 76, z + 66, 2, 2),
                ],
                s,
                "chest",
                "mantle" + k,
                "thorn",
            )
    for s, k in sides:
        for j in range(5):
            z = -92 + 97 * j
            horn(
                "pleural lip",
                [
                    (313, 1981, z - 57, 41, 25),
                    (427, 2117, z - 54, 68, 45),
                    (451, 2213, z - 5, 58, 37),
                    (439, 2296, z + 70, 29, 18),
                    (425, 2305, z + 153, 1, 1),
                ],
                s,
                "chest",
                "mantle" + k,
                "shell",
                "fin",
            )
    for s, k in sides:
        # Small plates ride over the flight muscles between the root and keel.
        for i in range(5):
            for j in range(2):
                z = -225 + 119 * i + 51 * j
                x = 363 - j * 53 + (54 if i in (1, 2, 3) else 0)
                y = 2077 - j * 92
                horn(
                    "axillary scute",
                    [
                        (x - 87, y - 63, z - 76, 32, 32),
                        (x, y - 37, z - 46, 69, 48),
                        (x + 41, y + 4, z + 5, 71, 39),
                        (x + 53, y + 35, z + 76, 42, 26),
                        (x + 82, y + 57, z + 122 + i * 9, 1, 1),
                    ],
                    s,
                    "chest",
                    "keel" + k,
                    "shell",
                    "fin",
                )
    horn(
        "flag",
        [(0, 2481, 14, 98, 78), (0, 2672, 113, 127, 118), (0, 2841, 242, 56, 84), (0, 2986, 182, 1, 2)],
        1,
        "chest",
        "dorsum",
        "thorn",
        "blade",
    )


def span(u, v, s):
    # A continuous chord from the thumb to the scalloped free edge.
    lead = spline(elbows, u)
    back = spline(
        [
            (324, 2115, 217),
            (782, 2048, 1032),
            (1347, 2131, 1383),
            (1827, 2178, 1480),
            (2318, 2116, 1517),
            (2769, 2396, 1517),
            (3027, 2979, 950),
        ],
        u,
    )
    t = u * 6
    scallop = np.power(abs(sin(pi * t)), 0.58)
    back[:, 2] -= scallop * (232 - 84 * u)
    p = (1 - v[:, None]) * lead + v[:, None] * back
    p[:, 1] += (sin(v * pi) * (137 + 66 * scallop - 68 * u) - 0.13 * v * scallop * 143) * ramp(u, 1, 0.82)
    p[:, 0] += (125 * sin(v * pi * 0.85) + 54 * v) * sin(u * pi) + 92 * v * sin(u * 4) * ramp(u, 1, 0.82)
    p[:, 1] -= v * (150 + 94 * sin(pi * u)) * ramp(u, 1, 0.84)
    p[:, 0] *= s
    return p


def wing(s, k):
    m, n = int(1537 * grade), int(791 * grade)
    u = np.repeat(np.linspace(0, 0.997, m), n)
    v = np.tile(np.linspace(0.005, 1, n), m)
    # Shape the colour change along the mesh, with a gathered hem.
    field = v.copy()
    v = v - 0.135 * sin(5 * u + 1.2) * sin(pi * v) + 0.04 * sin(pi * u * 6) * sin(pi * v)
    p = span(u, v, s)
    stain, grain, dust = [noise(p, w, j + 62) for j, w in enumerate((119, 22, 4.2))]
    # Eaten into from the exposed edge, with a different pattern of
    # old bites on each wing. The lip doubles back on itself at a break.
    bites = sum(
        bell((u - c - 0.012 * s) / w) * depth
        for c, w, depth in [
            (0.268, 0.011, 256 if s > 0 else 97),
            (0.314, 0.003, 86),
            (0.462, 0.017, 73 if s > 0 else 214),
            (0.719, 0.009, 231),
            (0.749, 0.008, 78),
            (0.796, 0.004, 82),
            (0.92, 0.003, 41),
        ]
    )
    margin = ramp(v, 0.69, 1) * ramp(u, 0.994, 0.92)
    p[:, 2] -= margin * (bites + 26 * grain + 11 * dust)
    split = sum(
        bell((u - c) / width) * d
        for c, width, d in [
            (0.599 + 0.02 * s, 0.0047, 144),
            (0.58 + 0.02 * s, 0.006, 64),
            (0.244 + 0.024 * s, 0.008, 125),
        ]
    )
    p[:, 2] -= split * ramp(v, 0.78, 1)
    p[:, 1] += 0.25 * split * margin
    flow = u + 0.053 * sin(4 * v + u * 4) + 0.011 * (stain - 0.5) + 0.003 * grain
    rib = bell(13 * sin(pi * 6 * u))
    pleat = sin(161 * u + 19 * v + 0.13 * grain) * ramp(abs(sin(pi * 6 * u)), 0.55, 0.06)
    veins = np.zeros_like(v)
    for j in range(1, 6):
        x = flow - j / 6
        veins += bell(x / (0.0065 - 0.004 * v))
        for i, start in enumerate([0.19, 0.38, 0.49, 0.69]):
            sign = (-1) ** (i + j)
            d = v - start
            run = ramp(d, 0, 0.044) * ramp(d, 0.38, 0.18)
            branch = x + sign * ((0.197 + 0.06 * sin(2 * j + i)) * d + 0.006 * sin(19 * d) + 0.003 * grain)
            veins += run * bell(branch / (0.0027 - 0.002 * d).clip(0.00083))
            veins += 0.77 * run * ramp(d, 0.081, 0.125) * bell((branch - sign * 0.19 * (d - 0.099)) / 0.0015)
            veinlet = branch + sign * (0.315 * (d - 0.068) + 0.005 * sin(26 * d))
            veins += 0.69 * run * ramp(d, 0.064, 0.089) * bell(veinlet / 0.00112)
    edge = bell((v - 0.98) / 0.027)
    light = (0.5 - 0.5 * cos(12 * pi * u)) * ramp(v, 0.08, 0.47)
    stress = sin(145 * u - 32 * v + 1.8 * stain + 0.31 * grain) * ramp(v, 0.48, 0.91)
    p[:, 1] += 4.3 * stress
    p[:, 1] += rib * 17 + pleat * 4.8 + veins * 4.6 + edge * 7 + 5 * grain + 1.55 * dust + 21 * margin * sin(119 * u)
    band = field
    inside = ramp(band, 0.158, 0.265) * ramp(band, 0.712, 0.581) * ramp(u, 0.080, 0.21) * ramp(u, 0.95, 0.83)
    join = np.minimum(np.minimum(abs(band - 0.196), abs(band - 0.654)), np.minimum(abs(u - 0.125), abs(u - 0.896)))
    hem = bell(join / 0.042)
    p[:, 1] += 9 * hem + 4 * hem * sin(join * 203 + grain)
    inlay = (band >= 0.196) & (band <= 0.654) & (u >= 0.125) & (u <= 0.896)
    tonal = 0.53 + 0.21 * stain + 0.19 * grain + 0.08 * dust + 0.16 * pleat
    tonal *= 0.82 + 0.42 * light + 0.064 * stress + 0.15 * ramp(v, 0.53, 0.9)
    shade = (1 - 0.79 * veins.clip(0, 1) - 0.17 * rib - 0.51 * edge) * tonal * (1 - 0.77 * hem)
    red = mix((0.073, 0.011, 0.012), (0.367, 0.089, 0.052), 0.37 + 0.44 * stain + 0.19 * grain) * shade[:, None]
    grey = colour("membrane") * shade[:, None] * (0.58 + 0.53 * inside[:, None])
    pigment = np.where(inlay[:, None], grey, red)
    # Two faces joined at the perimeter. Both sides have the same bones.
    thickness = 2.95 + 3 * veins + 4 * edge + 11 * brane(u, v)
    top = p.copy()
    bottom = p.copy()
    top[:, 1] += thickness
    bottom[:, 1] -= thickness
    rows = np.arange((m - 1) * n)
    i = rows[rows % n != n - 1]
    upper = np.stack([i, i + 1, i + 1 + n, i + n], 1)
    a = np.arange(m * n).reshape(m, n)
    edge_ids = np.r_[a[0, :-1], a[:-1, -1], a[-1, :0:-1], a[:0:-1, 0]]
    j = np.roll(edge_ids, -1)
    rim = np.stack([j, edge_ids, edge_ids + m * n, j + m * n], 1)
    faces = np.vstack((upper, upper[:, ::-1] + m * n, rim))
    part = mesh("patagium", np.vstack((top, bottom)), faces[:, ::s], "membrane")
    part["skin"], part["bone"] = "sail" + k, "wingline" + k
    part["samples"] = [m, n, s]
    paint(
        part,
        np.vstack((pigment, pigment * (0.77 + 0.77 * light[:, None]))),
        np.tile(0.104 + 0.139 * grain + 0.125 * edge + 0.073 * veins, 2),
    )
    for i in range(1, 6):
        u0 = i / 6
        vv = np.linspace(0.002, 1, 14)
        path = span(np.full(len(vv), u0), vv, s)
        rows = [(x * s, y + 16, z, w, w * 0.86) for (x, y, z), w in zip(path, (68 - i * 6) * (1 - vv) ** 0.77 + 13)]
        x, y, z, *_ = rows[-1]
        rows.extend([(x + 38, y - 28, z + 85, 12, 16), (x + 53, y - 95, z + 116, 1, 2)])
        horn("digit", rows, s, "wingline" + k, "fingers" + k, "thorn", "blade")
    for i in range(1, 5):
        # The hand is armoured on the windward side of the wrist.
        a = i / 6
        for j in range(3):
            u = a + (j - 1) * 0.032
            rows = []
            for v, dx, dy, dz, w in [
                (0, -64, -34, 21, 27),
                (0.01, 2, 24, -33, 67),
                (0.043, 67, 54, -28, 54),
                (0.084, 104, 61, -54, 27),
                (0.121, 148, 48, -103, 1),
            ]:
                x, y, z = span(np.array([u]), np.array([v]), s)[0]
                rows.append((s * x + dx, y + dy, z + dz, w, w * 0.72))
            horn("wrist scale", rows, s, "wingline" + k, "arm" + k, "thorn", "cross")
    # One continuous shaft under windward plates. The tapered plates
    # cross each knuckle and disappear into the following segment.
    rows = [(*p, r, r * 0.83) for p, r in zip(elbows, [169, 144, 124, 106, 84, 54, 8])]
    sweep("spar", rows, "shell", s, "wingline" + k, "arm" + k, "cross", (int(2128 * grade), int(454 * grade)))
    for i in (1, 2, 3, 4):
        for j in range(2):
            cover = []
            for offset, side, under, w in [
                (-0.061, 0.24, 0.36, 0.23),
                (-0.026, 0.69, 0.58, 0.48),
                (0.015, 0.77, 0.61, 0.47),
                (0.052, 0.85, 0.55, 0.27),
                (0.091, 1.05, 0.41, 0.01),
            ]:
                x, y, z, r, h = spline(rows, np.array([i / 6 + offset + j * 0.022]))[0]
                cover.append((x, y - h * (under - 0.49 * j), z - r * (side + 0.13 * j), r * w, h * w * 0.76))
            horn("leading scale", cover, s, "wingline" + k, "arm" + k, "thorn", "cross")

    horn(
        "wing spur",
        [
            (2774, 2796, 473, 31, 46),
            (2920, 2889, 714, 55, 54),
            (3015, 2963, 924, 35, 44),
            (3084, 3061, 1102, 18, 27),
            (3058, 3134, 1136, 1, 1),
        ],
        s,
        "wingline" + k,
        "fingers" + k,
        "thorn",
        "blade",
    )
    horn(
        "thumb",
        [
            (1178, 2608, -391, 63, 62),
            (1264, 2644, -551, 83, 79),
            (1311, 2591, -733, 49, 51),
            (1306, 2468, -811, 24, 41),
            (1274, 2399, -768, 1, 1),
        ],
        s,
        "wingline" + k,
        "talons",
        "talon",
        "blade",
    )
    for i in range(4):
        x, y, z = elbows[i + 1]
        horn(
            "knuckle",
            [
                (x - 151, y - 61, z, 56, 84),
                (x - 42, y + 24, z, 113 - i * 12, 119 - i * 9),
                (x + 43, y + 96, z + 26, 77, 68),
                (x + 146, y + 148, z + 114, 2, 3),
            ],
            s,
            "wingline" + k,
            "arm" + k,
            "thorn",
            shape="cross",
        )


def brane(u, v):
    return ramp(v, 0.32, 0.03) * ramp(u, 0.61, 0.23)


def launcher():
    flesh("whip", [sweep("sinew", tail)], "spine", "lash", 1.44)
    for j in range(1, 11):
        c = np.array(tail[j][:3])
        t = np.array(tail[j + 1][:3]) - np.array(tail[j - 1][:3])
        t = t / np.linalg.norm(t)
        out = np.cross(t, [1.0, 0.0, 0.0])
        r = tail[j][3]

        def at(u, h, w):
            return (*(c + t * u + out * r * h), r * w, r * w * 0.48)

        horn(
            "dorsal crescent",
            [at(-159, 0.51, 0.39), at(-82, 0.81, 0.91), at(37, 0.93, 0.86), at(135, 1.16, 0.53), at(229, 1.44, 0.01)],
            1,
            "spine",
            "rings" + str(j // 6),
            "shell",
        )
        for s, k in sides:
            rows = []
            for u, h, lateral, w in [
                (-102, -0.51, 0.39, 0.23),
                (-38, -0.41, 0.83, 0.36),
                (55, -0.12, 1.01, 0.29),
                (139, 0.19, 1.04, 0.16),
                (189, 0.42, 0.91, 0.007),
            ]:
                x, y, z = c + t * u + out * r * h
                rows.append((x + s * r * lateral, y, z, w * r * 0.72, w * r))
            horn("spiracle", rows, 1, "spine", "flank" + k, "thorn")
            if 3 <= j <= 9:
                # Smaller overlapping hooks break up the bare inside of the curl.
                rows = []
                for along, height, across, w in [
                    (-92, -0.58, 0.17, 0.12),
                    (-29, -0.84, 0.45, 0.26),
                    (39, -0.87, 0.59, 0.22),
                    (127, -0.73, 0.86, 0.13),
                    (161, -0.39, 1.16, 0.01),
                ]:
                    x, y, z = c + t * along + out * r * height
                    rows.append((x + s * r * across, y, z, w * r, w * r * 0.65))
                horn("belly spur", rows, 1, "spine", "flank" + k, "shell", "fin")
    for s, k in sides:
        horn(
            "launch valve",
            [
                (71 - 51 * s, 419, -139, 74, 99),
                (131 - 51 * s, 457, -387, 117, 136),
                (179 - 51 * s, 547, -626, 82, 97),
                (124 - 51 * s, 642, -797, 44, 55),
                (53 - 51 * s, 778, -854, 1, 2),
            ],
            s,
            "fork" + k,
            "launcher" + k,
            "thorn",
        )
        horn(
            "catch",
            [
                (129 - 51 * s, 491, -428, 66, 84),
                (186 - 51 * s, 364, -571, 69, 77),
                (179 - 51 * s, 221, -713, 35, 47),
                (132 - 51 * s, 219, -857, 1, 2),
            ],
            s,
            "fork" + k,
            "talons",
            "talon",
            "blade",
        )
    for s, k in sides:
        for i in range(4):
            z = -162 - 97 * i
            x = 89 - 51 * s + 23 * i
            y = 430 + 37 * i
            horn(
                "throwing barb",
                [
                    (x, y, z + 77, 41, 49),
                    (x + 78, y + 49, z + 10, 52, 57),
                    (x + 112, y + 80, z - 72, 42, 32),
                    (x + 122, y + 96, z - 147, 17, 20),
                    (x + 96, y + 84, z - 238, 1, 1),
                ],
                s,
                "fork" + k,
                "launcher" + k,
                "thorn",
                "blade",
            )
        horn(
            "inner hook",
            [
                (101 - 51 * s, 487, -487, 46, 41),
                (123 - 51 * s, 553, -681, 47, 64),
                (132 - 51 * s, 631, -822, 27, 39),
                (91 - 51 * s, 767, -963, 1, 1),
            ],
            s,
            "fork" + k,
            "talons",
            "horn",
            "blade",
        )
    horn(
        "payload",
        [
            (-51, 489, -468, 51, 63),
            (-51, 538, -594, 107, 97),
            (-51, 589, -717, 93, 71),
            (-51, 646, -793, 35, 36),
            (-51, 666, -835, 4, 7),
        ],
        1,
        "dart",
        "launcher.l",
        "heart",
        "",
    )
    for i in range(4):
        a = i * pi / 2
        blade = horn(
            "barb",
            [
                (x + sin(a) * r, y + cos(a) * r, z, w, w * 1.25)
                for x, y, z, r, w in [
                    (-51, 537, -577, 74, 42),
                    (-51, 611, -721, 89, 38),
                    (-51, 678, -811, 72, 42),
                    (-51, 746, -966, 37, 24),
                    (-51, 786, -1075, 1, 1),
                ]
            ],
            1,
            "dart",
            "dart",
            "horn",
            "blade",
            step=0.76,
        )
        p = read(blade.data.vertices, "co", 3) * 1000
        pigment = blade.data.attributes["pigment"].data
        rgb = read(pigment, "vector", 3)
        crack = noise(p, 7.2, i)
        old = ramp(p[:, 2] + 32 * crack, -921, -639)
        ridge = bell((p[:, 2] + 784 - 37 * crack + 31 * i) / 3.4)
        rgb = mix(rgb, (0.063, 0.025, 0.012), 0.84 * old + 0.54 * ridge)
        pigment.foreach_set("vector", rgb.astype("f").ravel())


def face():
    lumps = [
        sweep(
            "floor",
            [
                (0, 1768, -1161, 94, 52),
                (0, 1764, -1073, 232, 71),
                (0, 1817, -841, 254, 87),
                (0, 1912, -649, 169, 129),
                (0, 2013, -446, 87, 83),
            ],
        )
    ]
    for s, k in sides:
        lumps.append(
            sweep(
                "hinge",
                [
                    (172, 1767, -1064, 54, 39),
                    (213, 1791, -874, 71, 74),
                    (247, 1910, -714, 107, 109),
                    (226, 2068, -581, 112, 113),
                ],
                side=s,
            )
        )
    flesh("jaw", lumps, "jaw", "floor", 1.19)
    horn(
        "gullet",
        [(0, 1933, -567, 156, 123), (0, 1952, -674, 219, 151), (0, 1946, -811, 196, 128), (0, 1921, -852, 106, 79)],
        1,
        "head",
        "throat",
        "heart",
        "",
    )
    for s, k in sides:
        eye(s, (249, 2161, -976), 2.16)
        horn(
            "orbital arch",
            [
                (75, 2178, -1165, 12, 19),
                (176, 2235, -1071, 51, 44),
                (268, 2271, -953, 69, 54),
                (335, 2318, -786, 74, 69),
                (341, 2449, -621, 2, 2),
            ],
            s,
            "head",
            "mask" + k,
            "shell",
            step=1.12,
        )
        horn(
            "cheek",
            [
                (179, 2082, -1056, 15, 44),
                (287, 2075, -954, 47, 52),
                (348, 2107, -749, 87, 121),
                (426, 2206, -492, 1, 2),
            ],
            s,
            "head",
            "mask" + k,
            "thorn",
        )
        horn(
            "fang",
            [
                (296, 2056, -736, 31, 46),
                (341, 1993, -938, 67, 68),
                (343, 1871, -1154, 43, 58),
                (296, 1811, -1323, 26, 37),
                (241, 1812, -1427, 1, 1),
            ],
            s,
            "head",
            "talons",
            "horn",
            "blade",
            step=1.06,
        )
        horn(
            "chin hook",
            [
                (67, 1789, -1132, 27, 42),
                (184, 1735, -1018, 66, 73),
                (263, 1753, -819, 67, 81),
                (282, 1858, -678, 39, 47),
                (353, 2022, -516, 1, 3),
            ],
            s,
            "jaw",
            "floor",
            "thorn",
        )
        for j in range(3):
            horn(
                "beard",
                [
                    (98 + j * 52, 1753, -1011 + j * 74, 31, 32),
                    (132 + j * 56, 1663, -974 + j * 93, 43, 44),
                    (152 + j * 59, 1567 + j * 31, -873 + j * 101, 1, 2),
                ],
                s,
                "jaw",
                "floor",
                "thorn",
            )
    horn(
        "brow keel",
        [
            (0, 2118, -1242, 12, 24),
            (0, 2228, -1108, 139, 82),
            (0, 2327, -892, 177, 116),
            (0, 2461, -734, 92, 96),
            (0, 2586, -813, 2, 3),
        ],
        1,
        "head",
        "brow",
    )
    for up, bone in [(-1, "head"), (1, "jaw")]:
        line = (
            [(0, 2059, -1161), (126, 2052, -1114), (205, 2047, -1031), (247, 2024, -917), (233, 1996, -763)]
            if up < 0
            else [(0, 1812, -1148), (123, 1817, -1114), (195, 1830, -1041), (221, 1861, -911), (215, 1912, -743)]
        )
        bed = [
            sweep(
                "gum",
                [
                    (x * side, y - 3 * up, z + 11, 16, 14)
                    for side, points in [(-1, line[:0:-1]), (1, line)]
                    for x, y, z in points
                ],
            )
        ]
        for s, k in sides:
            for j, p in enumerate(spline(line, np.linspace(0.037, 0.93, 15))):
                if (s, j, up) in [(1, 6, 1), (-1, 8, -1)]:
                    continue
                age = 0.5 + 0.5 * sin(j * 2.71 + s * 0.77 + up)
                length = 37 + 69 * age + 45 * (j in (4, 10))
                p[2] += 11
                bed.append(
                    tooth(
                        p,
                        s,
                        up,
                        bone,
                        "teeth",
                        length,
                        11 + 6 * age,
                        5 + 3 * sin(j),
                        age,
                        tip=5 if j == 3 else 0.55,
                        rake=13,
                    )
                )
        obj = art.merge(bed, voxel=0.00103 / grade, soft=0.003, stuff=swatch("velvet"))
        obj["skin"], obj["bone"] = "gum", bone
        skin(obj, "velvet")
    horn(
        "tongue",
        [(0, 1893, -688, 68, 41), (0, 1861, -822, 131, 66), (0, 1841, -1003, 124, 43), (0, 1861, -1132, 28, 8)],
        1,
        "jaw",
        "throat",
        "heart",
        "",
    )
    # A few bent flight feathers caught between the teeth.
    for j in range(3):
        rows = [
            (81, 1851, -1048, 4, 5),
            (86 + j * 9, 1912, -1184, 10, 5),
            (29 + j * 55, 1870 - j * 21, -1322, 32, 3),
            (-7 + j * 78, 1781 - j * 34, -1466 + j * 26, 32, 3),
            (-59 + j * 96, 1676 - j * 38, -1502 + j * 34, 1, 1),
        ]
        # The vane splits along the barbs. A pale shaft runs down
        # the middle of each convex face and disappears inside the jaw.
        m, n = int(501 * grade), int(119 * grade)
        part = sweep("feather", rows, "fang", -1, "jaw", "feathers", "", (m, n))
        t = np.repeat(np.linspace(0, 1, m), n)
        a = np.tile(np.arange(n) * 2 * pi / n, m)
        p = read(part.data.vertices, "co", 3) * 1000
        center = spline(rows, t)[:, :3]
        center[:, 0] *= -1
        u = sin(a)
        fibre = noise(p, [2.4, 3.2, 2.6], j)
        along = t - 0.062 * abs(u) + fibre * 0.0014
        cut = sum(bell((along - c - 0.019 * j) / 0.0056) for c in (0.495, 0.606, 0.643, 0.723, 0.839))
        p -= (p - center) * (ramp(abs(u), 0.22, 0.91) * 0.73 * cut)[:, None]
        part.data.vertices.foreach_set("co", (p * 0.001).astype("f").ravel())
        part.data.update()
        bars = ramp(sin(along * 31 + 2 * j), -0.59, 0.14)
        down = 0.73 + 0.16 * fibre + 0.11 * cos(along * 448)
        quill = bell(u / 0.093)
        rgb = mix((0.018, 0.012, 0.009), (0.78, 0.696, 0.523), down * (0.53 * bars + 0.69 * quill + 0.14))
        rgb = mix(rgb, (0.064, 0.009, 0.006), ramp(t, 0.56, 0.25))
        part.data.attributes["pigment"].data.foreach_set("vector", rgb.astype("f").ravel())
        part.data.attributes["film"].data.foreach_set(
            "vector", np.column_stack([0.61 - 0.14 * quill, 0 * t, 0 * t]).astype("f").ravel()
        )


def save():
    parts = art._all()
    for part in parts:
        part.data.shade_smooth()
        part.data.transform(art.ACROSS)
    scene = bpy.context.scene
    scene["creature"] = "skimmer"
    scene["skeleton"] = json.dumps(skeleton())
    scene.render.threads_mode = "FIXED"
    scene.render.threads = 8
    print(
        "Sculpt",
        sum(len(o.data.loops) - 2 * len(o.data.polygons) for o in parts),
        "triangles",
        len(parts),
        "parts",
        flush=True,
    )
    master.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.outliner.orphans_purge(do_recursive=True)
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=str(master), compress=True)


if __name__ == "__main__":
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.preferences.edit.use_global_undo = False
    body()
    launcher()
    face()
    for s, k in sides:
        wing(s, k)
    save()
