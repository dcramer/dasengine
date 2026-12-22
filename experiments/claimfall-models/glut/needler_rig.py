"""Centreline of the planted coil and the independent hinges of the hood and magazines."""

from carve import np, ramp, spline, unit

# x, y, z, transverse and vertical radii, millimetres
coil = [
    (0, 210, -63, 209, 221),
    (24, 193, 193, 230, 207),
    (143, 165, 434, 199, 176),
    (234, 143, 707, 172, 151),
    (104, 126, 927, 155, 133),
    (-175, 107, 970, 132, 114),
    (-427, 92, 806, 117, 98),
    (-557, 79, 557, 98, 87),
    (-600, 67, 244, 80, 74),
    (-540, 57, -62, 69, 63),
    (-423, 48, -309, 57, 52),
    (-225, 44, -465, 44, 42),
    (35, 68, -515, 25, 26),
    (172, 155, -456, 1, 1),
]
sides = (-1, 1)


def suffix(s):
    return ".l" if s < 0 else ".r"


def station(t):
    section = spline(coil, np.array([t - 0.001, t, t + 0.001]).clip(0, 1))
    tangent = unit((section[2:, :3] - section[:1, :3]))[0]
    right = unit(np.cross([[0, 1.0, 0]], tangent))[0]
    top = np.cross(tangent, right)
    return section[1], np.stack((right, top, tangent))


def reach(p):
    """Turn the advanced arm out and down about its elbow, coordinates in metres."""
    pivot = np.array([0.458, 1.083, 0.024])
    x, y, z = (p - pivot).T
    pitch, yaw = np.radians([-8, -11])
    c, s = np.cos(pitch), np.sin(pitch)
    y, z = c * y - s * z, s * y + c * z
    c, s = np.cos(yaw), np.sin(yaw)
    return np.column_stack((c * x + s * z, y, c * z - s * x)) + pivot


def low_guard(p):
    """Drop the second wrist, retaining the curl of the cutter."""
    follow = ramp(p[:, 2], 0.154, -0.279)
    return p + follow[:, None] * np.array([-0.052, -0.189, -0.035])


def skeleton():
    chain = [
        ("stage", "", (0, 44, 0)),
        ("base", "stage", (0, 0, 0)),
        ("root", "base", (0, 211, 0)),
        ("lumbar", "root", (0, 408, -89)),
        ("chest", "lumbar", (0, 917, 36)),
        ("neck", "chest", (0, 1460, 43)),
        ("head", "neck", (0, 1552, -365)),
        ("jaw", "head", (0, 1395, -494)),
    ]
    for i, row in enumerate(coil[:-1]):
        chain.append((f"coil{i}", "root" if not i else f"coil{i - 1}", row[:3]))
    for s in sides:
        k = suffix(s)
        chain.extend(
            [
                ("hood" + k, "head", (s * 78, 1574, -560)),
                ("gate" + k, "chest", (s * 218, 1485, 52)),
                ("barbs" + k, "chest", (s * 297, 1404, 189)),
                ("upper" + k, "chest", (s * 244, 1412, -44)),
                ("fore" + k, "upper" + k, (s * 458, 1030 + 53 * s, 88 - 64 * s)),
                ("hook" + k, "fore" + k, (s * 562, 1115 + 152 * s, -418 - 102 * s)),
            ]
        )
    for i, (name, parent, at) in enumerate(chain):
        turn = {"hook.r": reach, "hook.l": low_guard}.get(name)
        if turn:
            chain[i] = name, parent, (1000 * turn(np.array([at]) / 1000)[0]).tolist()
    return chain


def coil_parameter(x, z):
    # Project onto the curved centreline in the floor plane. The free end
    # turns back towards the throat, so Z alone cannot select the joints.
    line = spline(coil, np.linspace(0, 1, 53))[:, [0, 2]] * 0.001
    distance = np.full(len(x), np.inf)
    result = np.zeros_like(x)
    for i, ((a, b), (c, d)) in enumerate(zip(line, line[1:])):
        u, v = c - a, d - b
        t = np.clip(((x - a) * u + (z - b) * v) / (u * u + v * v), 0, 1)
        e = (x - a - u * t) ** 2 + (z - b - v * t) ** 2
        nearer = e < distance
        result[nearer] = (i + t[nearer]) / 4
        distance = np.minimum(e, distance)
    return result


def weights(x, y, z):
    t = coil_parameter(x, z)
    arm = ramp(abs(x), 0.229, 0.38) * ramp(y, 0.65, 0.93)
    snake = (1 - arm) * ramp(y, 0.43, 0.255)
    body = 1 - snake - arm
    chest = ramp(y, 0.737, 1.118)
    neck = ramp(y - 0.38 * z, 1.33, 1.615)
    head = ramp(z, -0.275, -0.466)
    root = ramp(y, 0.55, 0.287)
    shares = {
        "root": body * root,
        "lumbar": body * (1 - root) * (1 - chest),
        "chest": body * chest * (1 - neck) * (1 - head),
        "neck": body * chest * neck * (1 - head),
        "head": body * chest * head,
    }
    for i in range(len(coil) - 1):
        shares[f"coil{i}"] = (
            snake * ramp(t, i - 0.69, i + 0.12) * (ramp(t, i + 1.12, i + 0.31) if i < len(coil) - 2 else 1)
        )
    shares["root"] += snake * (1 - ramp(t, -0.69, 0.12))
    for s in sides:
        k = suffix(s)
        use = arm * (x * s > 0)
        swing = ramp(z + 0.64 * (y - 1.04) + s * 0.063, 0.088, -0.119)
        shares["upper" + k] = use * (1 - swing)
        shares["fore" + k] = use * swing
    # Keep the four most influential joints identical across UV cuts.
    values = np.stack(list(shares.values()))
    chosen = np.argpartition(values, -4, axis=0)[-4:]
    kept = np.zeros_like(values)
    np.put_along_axis(kept, chosen, np.take_along_axis(values, chosen, axis=0), axis=0)
    kept[kept <= 0.004] = 0
    return dict(zip(shares, kept / kept.sum(0)))


def atlas(p):
    x, y, z = p.T
    return np.select(
        [y < 0.45, abs(x) > 0.322, z < -0.46, y < 1.08], ["underside", "sinews", "face", "waist"], "thorax"
    )
