"""Alterations for the last Duelist."""

from wear import *


def retain(shape, name, b):
    if b == "chest" and (name in {f"wire.{i:03}" for i in range(4, 10)} or name == "scapular.001"):
        return False
    if b == "thigh.l" and shape != "haunch":
        return False
    if name == "hip wing.001" or shape == "knee":
        return False
    if b == "thigh.r" and shape in ("collet", "table"):
        return False
    if b == "outer.r" and shape != "toe":
        return False
    if shape in ("fray", "selvedge"):
        return False
    return True


def distort(shape, name, b, p, key):
    if shape == "looking glass":
        # The original backing remains inside the shell.
        key = "oxide"
    if shape in ("poleyn", "greave", "toe"):
        key = "old"
    if shape == "poleyn":
        key = "oxide"
    if b == "outer.r":
        p = p[13:].copy()
        p[:, :, 0] = 390 + (p[:, :, 0] - 390) * 0.76
        p[:, :, 1] *= 0.81
        p[:, :, 2] = -212 + (p[:, :, 2] + 212) * 0.812
        key = "quilting"
    if name == "pennant.003":
        key = "oxide"
    if name == "pennant.004":
        key = "enamel"
    if shape in ("knuckle", "ring rim", "phalanx", "thumbnail"):
        key = "rubbed"
    if shape in ("flexure", "ring"):
        key = "oxide"
    if b.startswith("hand") or b.startswith("finger"):
        if key == "cord":
            key = "stocking"
    if shape in ("hip wing", "vambrace", "cuff", "vow", "knuckle") and key in ("reed", "oxide", "cast"):
        key = "rubbed"
    if shape == "train":
        x = np.linspace(-pi, pi, p.shape[1], endpoint=False)
        u = sin(x)
        tears = (
            37
            + 44 * sin(4 * u)
            + 21 * sin(16 * u)
            + 83 * bell((u - 0.14) / 0.094)
            + 48 * bell((u + 0.51) / 0.08)
            + 8 * sin(51 * u)
        )
        p[:, :, 1] += ramp(np.linspace(0, 1, len(p)), 0.39, 0)[:, None] * tears
    return p, key


def breast(host):
    s = Surface(host)
    p = s.points.copy()
    p[:, :, 2] = p[:, :, 2] * 0.702 + 4
    p[:, :, 0] *= 0.943
    host.data.vertices.foreach_set("co", np.ascontiguousarray(p * 0.001, "f").ravel())
    # A missing bite above the right ribs. Two differently pitched bars interlock underneath.
    line_t = [0, 0.216, 0.245, 0.297, 0.326, 0.357, 0.421, 0.463, 0.534, 0.579, 0.634, 0.682, 0.733, 1]
    line_a = [1.57, 1.56, 1.23, 1.09, 0.71, 0.755, 0.375, 0.414, 0.298, 0.542, 0.597, 1.06, 1.55, 1.56]
    edge = lambda t: np.interp(t, line_t, line_a)
    s.sheet("breast shell", "bisque", lambda t, u: (t, -1.57 + u * (1.57 + edge(t))), 0, 16, (112, 92))
    t = np.linspace(0.211, 0.765, 88)
    s.path("wire", t, edge(t), -4, 4.2, guide=F)
    for j in [-1, 1]:
        for i in range(-4, 6):
            q = np.linspace(0.183, 0.786, 54)
            a = 0.7 + 0.201 * i + j * (q - 0.49) * 2.39
            ok = (a > 0.17) & (a < 1.39)
            if ok.sum() < 6:
                continue
            s.path("rubbed" if j > 0 else "reed", q[ok], a[ok], -19 + j * 2.5, 5.8, guide=F)
    # Small pins key the two crossed banks.
    for v, u in [(0.49, 0.7), (0.49, 0.901), (0.532, 0.6), (0.448, 0.8), (0.573, 0.702)]:
        s.pin(v, u, -15, 4.8)
    for a in [1.38, 1.47]:
        s.path("cast", t, a, -24, 10, guide=F)
    for t0 in [0.33, 0.455, 0.59, 0.67]:
        s.pin(t0, 1.39, -19, 6)


def cabinet():
    # A curved chair splat with a pierced centre, foot scrolls and turned finials.
    b = "hips"
    for j in [-1, 1]:
        pts = [
            (-244 + j * 12, 1004, -212, 12),
            (-244 + j * 85, 1089, -204, 19),
            (-236 + j * 108, 1144, -187, 21),
            (-217 + j * 62, 1206, -152, 14),
            (-205 + j * 95, 1269, -116, 18),
        ]
        o = rod(b, "walnut", pts, 18, 20, 36, F)
        for side in [-1, 1]:
            hem(o, "rubbed", side * 0.79, w=2.7)
        for y in (1029, 1190):
            p = V([-238 + j * (39 if y < 1100 else 67), y, -216 if y < 1100 else -166])
            curl(b, "walnut", p, 35 * X * j, Y * 34, 9)
        stud(b, "rubbed", pts[-1][:3], 20, 29, 20)
        leaf(b, "rubbed", V([-244, 1018, -219]), V([-219 + j * 59, 1177, -174]), X * j, 19, 11)
    for y, z, w in [(1216, -151, 77), (1241, -135, 87), (1254, -125, 94)]:
        rod(
            b,
            "walnut" if y != 1241 else "rubbed",
            [(-209 - w, y, z), (-209, y + 8, z - 10), (-209 + w, y, z)],
            11,
            16,
            18,
            F,
        )
    stud(b, "wire", [-209, 1246, -155], 11)
    # A ferrule clamps the sawn bottom ends together.
    coil(
        b,
        V([-244, 1016, -213]),
        Y,
        27,
        [(-21, 0.51), (-18, 0.97), (-14, 1), (-10, 0.94), (3, 1.05), (7, 1.15), (12, 1.13)],
        "rubbed",
        n=28,
    )
    stud(b, "oxide", [-244, 1011, -238], 11)
    stud(b, "wire", [-244, 1011, -244], 7)
    for j in [-1, 1]:
        leaf(b, "walnut", V([-244, 1024, -224]), V([-242 + j * 87, 1157, -209]), X * j, 17, 9)
        stud(b, "rubbed", [-244 + j * 82, 1106, -219], 7)
    for j in [-1, 1]:
        rod(b, "cast", [(-212 + j * 92, 1244, -125), (-199 + j * 90, 1216, -71), (-154 + j * 73, 1175, 4)], 12)


def skirt():
    b = "thigh.l"

    # The hem was pinned diagonally under the borrowed chair back.
    def tuck(p, t, a):
        u = sin(a)
        p[:, :, 1] += (89 * u + 18 * sin(7 * u) + 9 * sin(24 * u)) * ramp(t, 0.34, 0)
        p[:, :, 2] += (19 * sin(13 * u + t * 2) + 6 * sin(23 * u - t * 2)) * ramp(t, 1, 0.7)

    o = sweep(
        "wrap",
        b,
        "pile",
        [
            (-256, 719, -242, 153, 6),
            (-238, 826, -202, 177, 9),
            (-225, 986, -202, 194, 10),
            (-203, 1125, -167, 173, 9),
            (-180, 1210, -111, 131, 7),
        ],
        axis=Y,
        bow=0.74,
        detail=tuck,
        res=(120, 66),
    )
    for a in [-1.43, 1.43]:
        hem(o, "cord", a, w=4)
    for t in [0.029, 0.052]:
        rim(o, "reed", t, 2, -1.57, 1.57, 68)
    s = Surface(o)
    for a in np.linspace(-1.29, 1.28, 13):
        tuft(b, s.at(0, a), -Y, "pile", 3, 0.96)
    for j in range(7):
        u = -0.788 + 0.249 * j
        t = 0.29 - 0.04 * cos(3 * j)
        s.path("old", np.linspace(t - 0.042, t + 0.042, 11), np.linspace(u - 0.066, u + 0.064, 11), 2, 1.64)
        s.path("cord", np.linspace(t + 0.042, t - 0.042, 11), np.linspace(u - 0.068, u + 0.063, 11), 2, 2)


def lower(saved):
    get = lambda n: saved["duelist", n]
    Surface(get("pennant.003")).mend("enamel", 0.01, 0.998, 1.435, 12, 15, 7.5)
    Surface(get("poleyn")).mend("old", 0.07, 0.943, 1.63, 9, 16, 6)
    form.side = -1
    o = get("poleyn.001")
    for t in [0.371, 0.535, 0.699]:
        s = Surface(o)
        s.sheet(
            "knee scales",
            "cast" if t != 0.535 else "rubbed",
            lambda v, u: (t + 0.167 * (v - 0.5) + 0.083 * (2 * u - 1) ** 2, (2 * u - 1) * 1.48),
            12,
            15,
            (60, 14),
        )
        for a in [-0.944, 0.944]:
            s.pin(t + 0.036, a, 12, 7)
    form.side = 1
    o = get("toe.001")
    # The iron under the bare toe ends in a turned leather welt.
    s = Surface(o)
    for a in [-0.89, -0.35, 0.35, 0.89]:
        s.pin(0.281, a, 3, 4)
    for t in [0.049, 0.235, 0.356, 0.464, 0.716]:
        rim(o, "cord", t, 7, -1.49, 1.49, 38)
    for a in [-0.85, 0.85]:
        hem(o, "rubbed", a, 0.194, 0.762, 3)
    for sign, name in [(1, "toe"), (-1, "toe.002"), (-1, "toe.003")]:
        form.side = sign
        shoe = get(name)
        toe = Surface(shoe)
        # A broken porcelain lip above the sole, with the verdigris
        # showing between the lining and the worn raised edge.
        theta = 1.04 if name != "toe" else -1.04
        direction = np.sign(theta)

        def cut(t):
            return theta + direction * (
                0.093 * sin(24 * t) - 0.338 * bell((t - 0.433) / 0.057) - 0.196 * bell((t - 0.58) / 0.039)
            )

        toe.sheet(
            "worn sole",
            "oxide",
            lambda v, u: (0.16 + 0.625 * v, cut(0.16 + 0.625 * v) + 0.424 * (u if direction > 0 else u - 1)),
            6,
            9,
            (20, 42),
        )
        t = np.linspace(0.156, 0.786, 50)
        toe.path("rubbed", t, cut(t), 6, 2.8, guide=Y)
        for q in [0.293, 0.524, 0.684]:
            toe.pin(q, cut(q) + direction * 0.194, 6, 3.8)
    form.side = 1
    skirt()
    cabinet()
    Surface(saved["strider", "shield.003"]).plug(0.682, 0.575, 0.156, 0.234)


def upholstery(saved):
    for side, name in [(1, "haunch"), (-1, "haunch.001")]:
        form.side = side
        padded(Surface(saved["duelist", name]))
    form.side = 1
    # The back of the waistband rises over the hip straps.
    b = "hips"
    o = sweep(
        "seat",
        b,
        "quilting",
        [(0, 963, 82, 115, 33), (0, 1042, 111, 209, 77), (0, 1112, 93, 195, 71), (0, 1192, 74, 158, 54)],
        -F,
        Y,
        bow=0.49,
        res=(68, 32),
    )
    s = Surface(o)
    for i in range(1):
        t = 0.562
        s.sheet("girdle", "cord", lambda v, u: (t + 0.176 * (v - 0.5), 3.44 * (u - 0.5)), 10, 10, (60, 12))
        for a in [-1, -0.62, -0.279, 0.28, 0.62, 1]:
            s.pin(t, a, 11, 5)
        for j in [-1, 1]:
            q = np.linspace(t - 0.084, t + 0.084, 11)
            s.path("rubbed", q, j * 0.167, 14, 5)
            s.path("rubbed", q[0 if j < 0 else -1], np.linspace(-0.174, 0.174, 10), 14, 5)
    for j in range(9):
        u = -1.28 + j * 0.321
        s.path("rubbed", np.linspace(0.08, 0.439, 16), u, 3, 2.34)
    s = Surface(saved["duelist", "train"])
    for a in np.linspace(-1.45, 1.45, 15):
        tuft("sash2", s.at(0, a), -Y, "cord", 3, 1.53)
