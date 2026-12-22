"""The Popper. The backs of the ribs form the rolling surface."""

from brood import (
    bone,
    detail,
    sign,
    cord,
    welt,
    oval,
    spike,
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
    pi,
    sin,
    cos,
    local,
    luminous,
    joints,
    Vector,
    np,
)
from hunger_rig import solve

quality = 6
clips = [
    ("idle", 54, 0),
    ("walk", 24, 0.94),
    ("curl", 15, 0),
    ("roll", 24, 12),
    ("uncurl", 15, 0),
    ("burst", 30, 0),
    ("fall", 27, 0),
]
local.update(fizz="a3d23b")
luminous.add("fizz")
radius = 3.2 / tau
centre = Y * radius
# The shell opens fore and aft. Store the displacements of each closed section.
offsets = [
    (0, 0.038, -0.14),
    (0, -0.027, -0.081),
    (0, -0.012, 0.011),
    (0, 0.126, 0.178),
    (0, 0.24, 0.195),
    (0, 0.202, 0.081),
    (0, 0.193, -0.046),
    (0, 0.114, -0.143),
]


def radial(a):
    return Y * cos(a) + Z * sin(a)


def angle(i):
    return (i - 1.55) * tau / 8


def rib(i):
    a = angle(i)
    c = centre + offsets[i]
    r = radial(a)
    b = bone("rib" + str(i), c + r * 0.29)
    w = [0.196, 0.295, 0.341, 0.285, 0.221, 0.204, 0.173, 0.159][i]
    # Two horny rails, grown in the same arcs as the gas septa.
    for s in [-1, 1]:
        p = cord(
            b,
            "armour",
            [
                (c + radial(a + t) * h + X * s * x * w, d)
                for t, x, h, d in [
                    (-0.566, 0.74, 0.317, 0.019),
                    (-0.423, 0.51, 0.453, 0.064),
                    (-0.273, 0.36, 0.468, 0.056),
                    (0.022, 0.3, 0.475, 0.051),
                    (0.283, 0.228, 0.466, 0.062),
                    (0.393, 0.19, 0.442, 0.076),
                    (0.52, 0.16, 0.313, 0.012),
                ]
            ],
            X,
            "scute",
            39,
            21,
        )
        if detail:
            welt(b, p, 0.332, 0.009)
            pits(b, p, 0.56, 0.178, 0.009, 4)
        if i < 5:
            bow = cord(
                b,
                "armour",
                [
                    (c + X * s * x * w + radial(a + t) * h, d)
                    for x, t, h, d in [
                        (0.03, 0.345, 0.431, 0.04),
                        (0.45, 0.304, 0.441, 0.069),
                        (1.22, 0.331, 0.411, 0.046),
                        (1.43, 0.264, 0.255, 0.056),
                        (1.38, -0.073, 0.154, 0.041),
                        (0.94, -0.47, 0.071, 0.011),
                    ]
                ],
                np.cross(X, r),
                "scute",
                36,
                22,
            )
            welt(b, bow, 0.54, 0.009)
            if detail:
                welt(b, bow, 0.631, 0.009, "flange")
                pits(b, bow, 0.381, 0.22, 0.011, 4)
                q = trace(bow, 0.232, 0.305)
                spike(b, q, r * 0.077 + np.cross(r, X) * 0.123, 0.039, "talon", -Z)
                for j in range(3):
                    q = trace(bow, 0.52 + 0.091 * j, 0.202)
                    spike(b, q, V((s * 0.077, -0.032, -0.07)) * (1 - 0.18 * j), 0.026, "horn", Z)
                cord(
                    b,
                    "cord",
                    [(trace(bow, t, 0.59), 0.012 + 0.007 * sin(t * 7)) for t in np.linspace(0.09, 0.93, 14)],
                    X,
                    "muscle",
                    35,
                    13,
                )
            q = c + X * s * w * 0.69 + r * 0.264
            oval(
                b,
                ["fizz", "side", "side", "fizz", "fizz"][i],
                q,
                (
                    w * (0.815 if i >= 3 else (0.855 if i > 0 else 0.748)),
                    [0.156, 0.216, 0.23, 0.241, 0.241][i],
                    0.198 if i < 3 else 0.248,
                ),
                "web",
                43,
                41,
            )
    if i < 5:
        if detail:
            q = c + r * 0.397
            p = cord(
                b,
                "talon",
                [
                    (q + np.cross(r, X) * t + r * h, d)
                    for t, h, d in [
                        (-0.168, -0.041, 0.021),
                        (-0.07, 0.036, 0.079),
                        (0.025, 0.056, 0.063),
                        (0.182, 0.092, 0.001),
                    ]
                ],
                X,
                "scute",
                27,
                21,
            )
            welt(b, p, 0.57, 0.011, "armour")
        oval(b, "flange", c + r * 0.235, (w, 0.198, 0.182), "muscle", 24, 28)
    else:
        oval(b, "lip", c + r * 0.291, (w * 1.38, 0.151, 0.181), "muscle", 25, 31)


def leg(i, s):
    label = str(i) + sign(s)
    d = i * 2 - 1
    a, k, t = V([(s * 0.193, 0.416, 0.149 * d), (s * 0.453, 0.502, 0.334 * d), (s * 0.579, 0.147, d * 0.413)])
    b = bone("upper" + label, a)
    shin = bone("spur" + label, k)
    foot = bone("toe" + label, t)
    cord(
        b,
        "gut",
        [(a - X * s * 0.052, 0.053), (a, 0.115), (0.43 * a + 0.57 * k, 0.104), (k, 0.077)],
        Z,
        "muscle",
        32,
        23,
    )
    p = cord(
        shin,
        "armour",
        [
            (k + Y * 0.103, 0.013),
            (k, 0.136),
            (0.78 * k + 0.22 * t + X * s * 0.043, 0.128),
            (0.49 * k + 0.51 * t + X * s * 0.042, 0.084),
            (t, 0.046),
        ],
        Z,
        "scute",
        38,
        24,
    )
    welt(shin, p, 0.488, 0.011)
    if detail:
        welt(shin, p, 0.693, 0.009, "flange")
        pits(shin, p, 0.37, 0.716, 0.012)
        p = cord(
            b,
            "side",
            [(a, 0.054), (a * 0.58 + k * 0.42 + Y * 0.059, 0.088), (k + Y * 0.036, 0.069)],
            Z,
            "web",
            24,
            19,
        )
        spike(shin, k + Y * 0.034, X * s * 0.091 + Y * 0.128, 0.066, "talon", Z)
        for j in [-1, 1]:
            q = t + Z * 0.049 * j
            spike(foot, q, V((s * 0.054, -0.122, j * 0.069)), 0.025, "talon", X * s)
            cord(
                shin,
                "cord",
                [
                    (k, 0.029),
                    (k * 0.69 + t * 0.31 + Z * j * 0.101, 0.023),
                    (k * 0.27 + t * 0.73 + Z * j * 0.062, 0.014),
                    (t, 0.01),
                ],
                X,
                "muscle",
            )
            spike(
                shin,
                k + X * s * 0.098 - Y * 0.036 + Z * j * 0.06,
                V((s * 0.081, -0.07, j * 0.038)),
                0.041,
                "horn",
                -Y,
            )
    cord(
        foot,
        "tooth",
        [
            (t + Y * 0.095, 0.026),
            (t + Y * 0.038, 0.076),
            (t + X * s * 0.041 - Y * 0.047, 0.063),
            (t + V((s * 0.077, -0.113, 0.024 * d)), 0.029),
            (t + V((s * 0.12, -0.147, 0.063 * d)), 0),
        ],
        Z,
        "blade",
        36,
        25,
    )


def grow():
    b = bone("core", centre)
    oval(b, "gut", centre, (0.324, 0.306, 0.437), "muscle", 41, 46)
    b = bone("head", (0, 0.392, -0.301))
    oval(b, "lip", (0, 0.386, -0.483), (0.215, 0.148, 0.183), "muscle", 41, 38)
    oval(b, "socket", (0, 0.331, -0.567), (0.181, 0.102, 0.096))
    jaw = bone("jaw", (0, 0.33, -0.411))
    oval(jaw, "armour", (0, 0.222, -0.541), (0.15, 0.084, 0.144), "knuckle", 27, 33)
    if detail:
        for j, x in enumerate(
            [-0.129, -0.103, -0.088, -0.067, -0.046, -0.021, 0.014, 0.031, 0.049, 0.078, 0.11, 0.134]
        ):
            root = V((x, 0.331, -0.662 + 1.53 * x * x))
            length = [0.051, 0.109, 0.063, 0.058, 0.031, 0.078, 0.116, 0.058, 0.047, 0.038, 0.091, 0.039][j]
            spike(b, root, (0.011 * sin(j * 4), -length, -0.025), 0.006 + length * 0.033, "tooth", Z, n=18)
            if j in (1, 4, 5, 8, 9):
                spike(
                    jaw,
                    (x + 0.011, 0.254, -0.674 + x * x),
                    (-0.007, 0.038 + 0.015 * sin(j), -0.021),
                    0.008,
                    "tooth",
                    Z,
                    n=16,
                )
    for s in [-1, 1]:
        if detail:
            p = cord(
                b,
                "armour",
                [
                    (V((s * x, y, z)), d)
                    for x, y, z, d in [
                        (0.004, 0.424, -0.674, 0.007),
                        (0.092, 0.455, -0.653, 0.053),
                        (0.171, 0.49, -0.581, 0.064),
                        (0.237, 0.474, -0.416, 0.049),
                        (0.209, 0.527, -0.281, 0.012),
                    ]
                ],
                Y,
                "scute",
                33,
                18,
            )
            welt(b, p, 0.553, 0.007)
            pits(b, p, 0.46, 0.137, 0.008)
            for j in range(4):
                q = V((s * (0.16 + 0.012 * j), 0.366, -0.553 + 0.045 * j))
                spike(b, q, V((0.086 * s, -0.085, 0.057)), 0.042, "talon", -Z)
                cord(
                    jaw,
                    "cord",
                    [
                        (q, 0.024),
                        (q - X * s * 0.023 - Y * 0.081, 0.017),
                        (q + V((s * 0.018, -0.144, -0.069)), 0.008),
                        (q + V((s * 0.019, -0.17, -0.102)), 0),
                    ],
                    X,
                    "muscle",
                    19,
                    11,
                )
            spike(jaw, (s * 0.068, 0.236, -0.624), (s * 0.042, -0.107, -0.023), 0.036, "horn", Z)
        eye(b, (s * 0.115, 0.406, -0.616), 0.041, s)
        spike(jaw, (s * 0.119, 0.251, -0.61), (s * 0.044, 0.117, -0.049), 0.039, "tooth", Z)
        for i in range(2):
            leg(i, s)
    for i in range(8):
        rib(i)
    if detail:
        for j in range(19):
            d = bone("spray" + str(j), centre)
            h = 0.013 + 0.025 * (0.5 + 0.5 * cos(j))
            oval(d, "fizz", centre, (h, h * 2.42, h), "smooth", 18, 14)
            for i in range(2):
                oval(
                    d,
                    "fizz",
                    centre + Y * (0.123 + 0.073 * i) + X * h * (0.5 - i),
                    (h * 0.59, h * 0.78, h * 0.59),
                    "smooth",
                    10,
                    10,
                )
    radius_fit()


def pose(clip, f, n, speed):
    u = f * tau
    curl = {"roll": 1, "curl": ramp(f), "uncurl": ramp(1 - f), "burst": 1}.get(clip, 0)
    if clip == "fall":
        # Fold the feet as the body tips, rock back once on the shoulder.
        collapse = ramp(f, 0.015, 0.59)
        m = pose("curl", collapse * 0.76, 15, 0)
        tip = turn("core", rot(0, 0, 2.35 * ramp(f, 0.05, 0.7) - 0.35 * ramp(f, 0.7, 0.92)))
        m = {key: tip @ matrix for key, matrix in m.items()}
        return settle(m)
    breath = sin(u) * (1 - curl)
    hiccup = (0.5 - 0.5 * cos(2 * u)) ** 17 if clip == "idle" else 0
    base = T((0, 0.018 * breath + 0.076 * hiccup, 0)) @ turn("core", rot(0.049 * breath - 0.116 * hiccup))
    m = {"core": base}
    m["head"] = T((0, 0.041 * curl, 0.199 * curl)) @ turn("head", rot(-0.244 * curl + 0.156 * hiccup), base)
    m["jaw"] = turn("jaw", rot(-0.347 * hiccup - 0.068 * breath + 0.23 * curl), m["head"])
    for i in range(8):
        key = "rib" + str(i)
        m[key] = T(-V(offsets[i]) * curl + radial(angle(i)) * (0.012 * breath + 0.024 * hiccup)) @ base
    for i in range(2):
        for s in [-1, 1]:
            label = str(i) + sign(s)
            names = [k + label for k in ("upper", "spur", "toe")]
            a, k, t = [Vector(joints[key]) for key in names]
            foot = t.copy()
            if clip == "walk":
                frame = (n * f + n // 2 * ((i + (s > 0)) % 2)) % n
                step = frame - 7
                if frame > 14:
                    h = (frame - 14) / 10
                    step -= n * ramp(h)
                    foot.y += 0.131 * sin(pi * h) ** 2
                foot.z += step * speed / 30
            foot.x += s * (-0.204 * curl)
            foot.z *= 1 - 0.713 * curl
            foot.y += 0.152 * curl
            mats = solve((a, k, t), base @ a, foot, Vector((s * 0.87, 0.57, (i - 0.5) * 0.29)))
            m.update(zip(names, mats))
            m[names[2]] = turn(names[2], rot(0, 0, -s * curl * 1.28), m[names[2]])
    for label in joints:
        if label.startswith("spray"):
            m[label] = base
    if clip == "roll":
        roll = turn("core", rot(-u * n / 8))
        m = {key: roll @ matrix for key, matrix in m.items()}
    if clip == "burst":
        for i, key in enumerate(m):
            a = i * 2.4
            h = max(0, f - 0.052 - 0.013 * (i % 4))
            distance = (2.94 if key.startswith("spray") else 1.85 + 0.67 * cos(5 * i)) * h * (2 - h)
            offset = V(
                [
                    sin(a) * distance,
                    ((7.68 if key.startswith("spray") else 4.7) + 2.11 * sin(i)) * h - 11 * h * h,
                    cos(a) * distance,
                ]
            )
            m[key] = T(offset) @ turn(key, rot(7 * h, a * h, 9 * h * sin(i)), m[key])
    return m


def centres(labels):
    # Use one rolling axis even between imported samples. A separate translation
    # chord per rib would squash the whole body at the halfway frames.
    folded = pose("roll", 0, 24, 12)
    return V([folded[key].inverted() @ Vector(centre) for key in labels])


def radius_fit():
    # Wear down the outer face of each tread. Work in the closed
    # pose and bring the change back to each grid in the standing master.
    import bpy
    from carve import art

    folded = pose("roll", 0, 24, 12)
    for o in bpy.context.scene.objects:
        m = V(folded[o["moves"]])
        verts = o.data.vertices
        p = np.empty(len(verts) * 3, dtype=np.float32)
        verts.foreach_get("co", p)
        src = p.reshape(-1, 3) @ V(art.ACROSS.inverted())[:3, :3].T
        q = src @ m[:3, :3].T + m[:3, 3] - centre
        r = np.linalg.norm(q[:, 1:], axis=1)
        soft = np.logaddexp(0, (r - radius) * 240) / 240
        q[:, 1:] *= (1 - soft / np.maximum(r, 0.00001))[:, None]
        src = (q + centre - m[:3, 3]) @ m[:3, :3]
        verts.foreach_set("co", np.asarray(src @ V(art.ACROSS)[:3, :3].T, dtype=np.float32).ravel())
        o.data.update()


support = {}


def settle(m):
    # Test the height of a coarse sample of each surface in this pose.
    if not support:
        import bpy
        from carve import art

        for part in bpy.context.scene.objects:
            verts = part.data.vertices
            p = np.empty(len(verts) * 3, dtype=np.float32)
            verts.foreach_get("co", p)
            support.setdefault(part["moves"], []).append(p.reshape(-1, 3)[::7] @ V(art.ACROSS.inverted())[:3, :3].T)
        for key in support:
            support[key] = np.concatenate(support[key])
    y = min((p @ V(m[k])[1, :3]).min() + m[k][1][3] for k, p in support.items())
    return {k: T(-Y * y) @ v for k, v in m.items()}
