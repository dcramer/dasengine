"""Wet, flexible tissue and accreted horn. Control points and brush sizes are mm."""

from pathlib import Path
import sys
import bpy
import numpy as np
from numpy import sin, cos, exp, pi

here = Path(__file__).resolve().parent
sys.path[:0] = [str(Path.cwd() / "tools/art/blender"), str(here.parent / "a")]
import das_art as art
from _patina import noise, read, unit, dot, mix

master = Path.home() / ".local/share/claimfall-models/nipper/nipper.blend"
palette = dict(
    hide="82382c",
    velvet="aa3349",
    lip="873329",
    heart="421425",
    resin="732451",
    shell="482731",
    fin="543135",
    horn="ebba7b",
    fang="ecd49e",
    thorn="744134",
    iris="ff7614",
    socket="21141b",
    crown="49212c",
    talon="be8b57",
)
mats = {}


def ramp(x, a=0, b=1):
    u = np.clip((x - a) / (b - a), 0, 1)
    return u * u * (3 - 2 * u)


def bell(u):
    return exp(-np.square(u))


def spline(keys, t):
    data = np.array([keys[0], *keys, keys[-1]], np.float32)
    u = t * (len(keys) - 1)
    i = np.minimum(u.astype(int), len(keys) - 2)
    k = (u - i)[:, None]
    a, b, c, d = [data[i + j] for j in range(4)]
    return b + 0.5 * k * (c - a + k * (2 * a - 5 * b + 4 * c - d + k * (3 * (b - c) + d - a)))


def colour(kind):
    return (np.array(list(bytes.fromhex(palette[kind]))) / 255.0) ** 2.2


def paint(part, rgb, rough, metal=0, glow=0):
    data = part.data
    for name, value in [("pigment", rgb), ("film", np.column_stack(np.broadcast_arrays(rough, metal, glow)))]:
        layer = data.attributes.new(name, "FLOAT_VECTOR", "POINT")
        layer.data.foreach_set("vector", np.ascontiguousarray(value, np.float32).ravel())


def swatch(kind):
    if kind not in mats:
        mat = bpy.data.materials.new(kind)
        mat.diffuse_color = (*colour(kind), 1)
        mats[kind] = mat
    return mats[kind]


def mesh(name, pts, faces, mat):
    data = bpy.data.meshes.new(name)
    data.from_pydata(pts * 0.001, [], faces)
    data.update()
    return art._new(data, swatch(mat), None, name)


def brush(p, path):
    """Tapered clay stroke. Only visit samples inside the bounding box of each segment."""
    result = np.zeros(len(p))
    for start, end in zip(path, path[1:]):
        a, b = np.array(start[:3]), np.array(end[:3])
        v = b - a
        lo = np.minimum(a, b) - max(start[3], end[3]) * 2
        hi = np.maximum(a, b) + max(start[3], end[3]) * 2
        x, y, z = p.T
        ix = np.flatnonzero((x > lo[0]) & (x < hi[0]) & (y > lo[1]) & (y < hi[1]) & (z > lo[2]) & (z < hi[2]))
        d = p[ix] - a
        t = ((d @ v) / v.dot(v)).clip(0, 1)
        delta = d - v * t[:, None]
        f = bell(np.sqrt(dot(delta, delta)) / (start[3] + (end[3] - start[3]) * t))
        result[ix] = np.maximum(result[ix], f * (start[4] + (end[4] - start[4]) * t))
    return result


def skin(part, kind, strokes=(), vessels=()):
    data = part.data
    at = read(data.vertices, "co", 3) * 1000
    normal = read(data.vertices, "normal", 3)
    x, y, z = at.T
    X = abs(x)
    mirrored = np.column_stack([X, y, z])
    muscle = sum(brush(mirrored, line) for line in strokes)
    vein = sum((brush(at, line) for line in vessels), np.zeros_like(x))
    stain, grain, speck = [noise(at, size, i) for i, size in enumerate([38, 8.2, 1.95])]
    warp = 2.6 * grain + stain * 6
    if kind == "hide":
        # The inside of a flexure bunches up, the stretched side flattens.
        f = np.sign(x) * 85
        front = ramp(z, -90, 120)
        high = ramp(y, 300, 460)
        knees = bell((y - 290) / 56) * ramp(X, 120, 205)
        hock = bell((y - 116) / 55)
        knee_line = y + (z - f + 122) * 0.38 * (1 - front) - (z + f - 219) * front * 0.41
        across = (1 - high) * knee_line + high * (z - 0.32 * y + X * 0.48)
        joint = knees + 0.8 * hock + high * bell((z + 330) / 88)
        # Compression over ribs follows their changing rake.
        belly = ramp(y, 501, 343) * bell((z - 34) / 155) * ramp(X, 178, 123)
        ribs = sin(0.153 * (z + 0.26 * y + 0.09 * X) + 0.41 * stain)
        muscle += belly * (ribs * 3 - 3 * bell((X - 19) / 9))
        joint += belly * 0.36
        tone = ramp(y + 0.15 * X + stain * 36, 375, 596)
    else:
        joint = 0.6 + 0.75 * bell((z + 489) / 40)
        across = z + X * 0.42 - y * 0.26
        tone = 0.35
    crease = sin(0.49 * across + warp + 1.3 * sin(y * 0.083)) * 0.5 + 0.5
    wrinkle = joint * (0.35 + grain) * (0.5 - crease**3)
    pore = ramp(speck, 0.66, 0.92)
    relief = muscle + vein + wrinkle * 1.85 + (grain - 0.5) * 1.38 + (speck - 0.5) * 0.43 - pore * 0.31
    # Nasal pits bulge around the wet edge. Each is a depression in the same skin.
    nose = (((X - 43) + 0.49 * (y - 394)) / 9) ** 2 + ((y - 394) / 14) ** 2
    nostril = np.exp(-nose) * ramp(z, -635, -669) if kind == "hide" else np.zeros_like(X)
    relief += -14 * nostril + 3.7 * bell((nostril - 0.18) / 0.105)
    if kind in ("lip", "velvet"):
        along = X - 0.68 * z + 0.28 * y + stain * 8 + grain * 2
        grooves = ramp(sin(along * 0.74 + sin(y * 0.4) + sin(z * 0.3) + grain * 3), 0.36, 0.99)
        grooves *= ramp(stain + 0.48 * grain, 0.31, 0.91) * (0.24 + grain)
        scar = bell((X - 56 + 0.49 * (y - 321) + grain * 4) / 2.4) * ramp(z, -630, -672)
        relief -= 0.95 * scar
        relief += 0.42 * speck - 0.62 * grooves + 1.4 * (stain - 0.4)
    pos = at + normal * relief[:, None]
    data.vertices.foreach_set("co", np.ascontiguousarray(pos * 0.001, np.float32).ravel())
    data.update()
    rgb = colour(kind) * (0.52 + 0.62 * stain + 0.6 * grain + 0.16 * speck + 0.36 * wrinkle - 0.26 * pore)[:, None]
    if kind == "hide":
        rgb = mix(rgb, (0.103, 0.008, 0.061), tone * (0.31 + 0.39 * grain))
        rgb = mix(rgb, (0.025, 0.009, 0.008), ramp(y, 75, 12) * 0.65)
    # Dark follicles and secondary capillaries bunch under thinner skin.
    cluster = ramp(noise(at, 15, 21) + 0.42 * grain, 0.61, 1.13)
    pores = ramp(speck, 0.66, 0.87) * cluster
    branch = noise(at + grain[:, None] * 2, [6, 24, 11], 8)
    capillary = ramp(branch, 0.69, 0.85) * cluster
    if kind == "hide":
        # Branching vessels and pigment along the flanks of the spine.
        channel = z + 0.22 * y + 3 * grain + 9 * stain
        cross = sin(0.078 * channel + 1.3 * sin(X * 0.078))
        flank = ramp(y, 478, 680) * ramp(X, 28, 96) * ramp(X, 322, 215)
        pulse = flank * ramp(cross, 0.31, 0.96)
        rgb = mix(rgb, (0.334, 0.011, 0.137), pulse * ramp(branch, 0.15, 0.66))
    rgb = mix(rgb, (0.017, 0.002, 0.007), 0.71 * pores + 0.42 * capillary)
    rgb = mix(rgb, (0.28, 0.009, 0.021), ramp(vein, 0, 1.6) * 0.7)
    wet = 0.22 + 0.21 * grain + 0.14 * stain + 0.13 * wrinkle + 0.084 * capillary
    if kind in ("lip", "velvet", "heart"):
        wet *= 0.63
    if kind in ("lip", "velvet"):
        rgb = mix(rgb, (0.041, 0.002, 0.007), grooves * 0.46 + grain * 0.46)
        rgb = mix(rgb, (0.51, 0.129, 0.095), ramp(speck, 0.51, 0.98) * 0.28)
        blood = ramp(noise(at + 2 * grain[:, None], [19, 8, 22], 44) + 0.15 * speck, 0.26, 0.87)
        rgb = mix(rgb, (0.106, 0.003, 0.021), blood * 0.66)
        rgb = mix(rgb, (0.45, 0.162, 0.076), scar * 0.35)
        wet += 0.13 * grain + 0.05 * stain
    rgb = mix(rgb, (0.005, 0.001, 0.003), ramp(nostril, 0.08, 0.48))
    paint(part, rgb, wet)


def enamel(part, kind, p, t, a, length, width):
    """Ring direction follows growth. Tension splits the rim along the fibre."""
    u, v = sin(a), cos(a)
    big, scuff, grain = [noise(p, size, j + 7) for j, size in enumerate([44, 11, 2.1])]
    flutes = noise(np.column_stack([u, v, t]), [0.059, 0.059, 0.19], 13)
    stripe = 0.52 * big + 0.26 * scuff + 0.22 * flutes
    end = ramp(t, 0.58, 1)
    angle = a + 0.18 * sin(t * 6 + u * 4) + 0.065 * scuff + 0.14 * (big - 0.5)
    phase = (
        length * (t + 0.07 * u * u * sin(4 * t) + 0.12 * v + 0.035 * sin(a * 3 + 3 * t))
        + 11 * big
        + 2 * scuff
        + 2.6 * sin(5 * a + t * 10)
    )
    growth = sin(phase * 0.39) * 0.5 + 0.5
    fine = sin(phase * 1.8 + grain)
    chip = ramp(scuff + 0.22 * grain, 0.79, 1.04)
    nick = ramp(flutes, 0.69, 0.93) * ramp(grain + 0.4 * big, 0.52, 0.94)
    scratch = bell((sin(u * 11 + v * 4 + t * 47 + big * 3) + 0.08 * scuff) * 13) * ramp(scuff, 0.55, 0.78)
    crack = bell((sin(angle * 7 + sin(t * 27) * 0.28 + scuff * 0.19) + 0.15) * 21) * ramp(
        big + scuff * 0.34, 0.65, 0.88
    )
    amount = min(1, width / 31)
    relief = (
        0.28 * grain + 0.13 * fine + 0.39 * scuff + 0.38 * flutes - 0.32 * nick - 0.47 * scratch - 0.52 * crack - 0.54
    )
    rough = 0.32 + 0.15 * scuff - 0.13 * stripe + 0.07 * grain
    metal, glow = 0, 0
    base = colour(kind)
    # Localised abrasion and older healed cuts interrupt the growth rather
    # than continuing around the opposite side of the same plate.
    scar = 0.0
    for k in (0.38, 0.44, 0.53):
        slash = t - k - 0.23 * u + 0.02 * big + 0.008 * scuff
        taper = bell((v - 0.57 + 3 * (k - 0.43)) / 0.39) * ramp(u, 0.05, 0.46)
        scar += (bell(slash / 0.006) - 0.46 * bell((slash - 0.009) / 0.004)) * taper
    if kind in ("shell", "fin", "thorn", "crown"):
        # Peripheral fluting with a recessed trough and old amber growth at each keel.
        # Eroded longitudinal buttresses wrap a recessed wine-coloured field.
        # Coupled bends turn each line as it feeds into the hard leading rib.
        wave = angle + 0.18 * sin(3 * angle + 6 * t) + 0.026 * sin(a * 6 + t * 29)
        keel = bell(u * 8) * ramp(v, 0, 1)
        rib = (0.5 + 0.5 * cos(wave * 6 + sin(a * 3))) ** 5
        track = bell((abs(u) - 0.55 + 0.19 * sin(t * 4) + 0.065 * big) * 24)
        layer = t + 0.128 * abs(u) + 0.082 * v + 0.113 * cos(2 * angle) + 0.03 * big
        margin = sum(bell((layer - x) / r) for x, r in [(0.383, 0.023), (0.669, 0.033), (0.837, 0.02)])
        fault = sum(bell((layer - x) / 0.009) for x in [0.408, 0.706, 0.861])
        margin *= ramp(stripe, 0.16, 0.68)
        growth *= ramp(stripe, 0.38, 0.73)
        relief += 4.9 * rib + 3.6 * keel - 2.5 * track + 0.64 * growth**4 - 2 * chip - 1.6 * nick
        relief += margin * (5 - 4 * chip) - 2 * fault
        edge = (
            0.28 * stripe
            + (0.27 + 0.73 * end) * (0.63 * rib + 0.54 * stripe)
            + 0.35 * margin
            + 0.15 * keel
            + 0.37 * chip
        )
        rgb = mix((0.018, 0.004, 0.016), (0.228, 0.074, 0.033), edge)
        rgb = mix(rgb, (0.024, 0.003, 0.021), track * 0.89 + (0.82 - stripe) * 0.81 + 0.64 * fault)
        rgb = mix(rgb, (0.53, 0.254, 0.101), ramp(edge + 0.2 * grain, 0.75, 1.29))
        rim = ramp(layer + 0.038 * scuff, 0.805, 0.87) * bell((layer - 0.89) / 0.067)
        pits = ramp(scuff + 0.29 * grain + 0.24 * flutes, 0.946, 1.12)
        # A few isolated, golden mineral deposits under a translucent lip.
        spots = ramp(flutes + 0.26 * grain, 0.79, 1.12) * ramp(layer, 0.41, 0.56) * ramp(layer, 0.96, 0.69)
        rgb = mix(rgb, (0.51, 0.255, 0.078), spots * ramp(scuff, 0.32, 0.73))
        relief += 0.52 * spots
        relief += 0.53 * (grain - 0.5) - 1.42 * pits - 2.55 * scar + 0.72 * rim
        rgb = mix(rgb, (0.32, 0.12, 0.046), 0.46 * rim + 0.64 * abs(scar))
        rgb = mix(rgb, (0.009, 0.003, 0.009), 0.86 * pits + 0.32 * scar)
        rough = 0.27 + 0.12 * scuff - 0.084 * rib + 0.05 * grain + 0.09 * track - 0.07 * margin
        if kind in ("fin", "crown"):
            field = abs(u) - 0.76 + 0.1 * sin(t * 10 + u * 4) + 0.22 * (stripe - 0.5)
            seam = ramp(field, -0.032, 0.068) * ramp(t, 0.05, 0.32) * ramp(t, 0.79, 0.49)
            seam *= 1 - ramp(rib + 0.22 * margin, 0.12, 0.56)
            membrane = mix((0.081, 0.003, 0.053), (0.344, 0.012, 0.149), ramp(stripe, 0.31, 0.74))
            rgb = mix(rgb, membrane, seam)
            relief -= seam * 3.2
    elif kind in ("horn", "fang", "talon"):
        sharp = ramp(v, 0.46, 0.94)
        splits = (
            bell((sin(12 * a + big * 1.2 + 0.42 * scuff) + 0.17) * 17) * ramp(t, 0.28, 0.54) * ramp(t, 0.86, 0.67)
        )
        relief -= splits * 0.82
        fibres = (0.5 + 0.5 * sin(angle * 11 + 3 * big + t * 4)) ** 4
        relief += amount * (1.7 * fibres + 0.37 * growth**3 - 1.2 * chip - 0.67 * nick)
        root = ramp(t + 0.22 * flutes + 0.11 * big, 0.83, 0.23)
        if kind == "fang":
            root += 0.35 * (0.5 + 0.5 * sin(5 * p[:, 0] + 3.4 * p[:, 2])) * ramp(t, 0.41, 0.16)
        rgb = mix(base, (0.138, 0.035, 0.016), root)
        rgb = mix(rgb, (0.99, 0.78, 0.42), sharp * 0.53 + end * 0.56)
        line = bell((v - 0.78 + 0.06 * sin(11 * t) + 0.056 * big) * 28)
        relief -= line * 1.25
        rgb = mix(rgb, (0.113, 0.049, 0.021), 0.55 * line)
        rgb = mix(rgb, (0.251, 0.092, 0.025), ramp(fibres + 0.34 * flutes + 0.25 * root, 0.84, 1.26) * 0.52)
        rgb = mix(rgb, (0.122, 0.045, 0.018), 0.55 * nick + 0.66 * crack)
        rgb = mix(rgb, (0.081, 0.017, 0.006), 0.81 * splits + 0.39 * scar)
        rgb = mix(rgb, (0.96, 0.72, 0.39), ramp(v + 0.08 * scuff, 0.88, 0.98) * 0.82)
        growth_ring = bell((t + 0.039 * u + 0.022 * big - 0.57) * 52)
        relief -= growth_ring * 0.63
        rgb = mix(rgb, (0.202, 0.085, 0.027), growth_ring * 0.37 + 0.24 * nick)
        rough -= 0.09 * sharp
    elif kind in ("iris", "socket"):
        relief *= 0
        rough = 0.115 + grain * 0.04
        rgb = base * (0.65 + 0.55 * flutes)[:, None]
        if kind == "iris":
            pupil = bell((t - 0.46 + 0.09 * v) / 0.055)
            rgb = mix(rgb, (0.045, 0.009, 0.002), pupil)
            glow = (0.38 + 0.52 * flutes) * (1 - pupil)
    else:
        relief += growth**4 * 0.7
        rgb = base * (0.57 + stripe)[:, None]
        rough *= 0.58
    rgb *= (
        0.49
        + 0.43 * scuff
        + 0.29 * grain
        + 0.36 * flutes
        + 0.07 * growth
        + 0.09 * big
        - 0.52 * scratch
        - 0.45 * crack
    )[:, None]
    paint(part, rgb, rough, metal, glow)
    return relief * amount * ramp(t, 0, 0.12) * ramp(t, 1, 0.77)


def sweep(name, rows, kind="hide", side=1, bone="", group="", shape="", resolution=None, turn=None):
    """Sections follow the spine. Positive cosine points up for a spine running aft."""
    xyz = np.array(rows)[:, :3]
    length = np.linalg.norm(np.diff(xyz, axis=0), axis=1).sum()
    width = np.max(np.abs(np.array(rows)[:, 3:5]))
    if resolution:
        m, n = resolution
    elif group:
        m = max(23, int(length / 1.12))
        n = max(24, int(width * 4.35))
    else:
        m, n = 6 * len(rows), 36
    line = np.linspace(0, 1, m)
    data = spline(rows, line)
    path = data[:, :3]
    path[:, 0] *= side
    tangent = unit(np.gradient(path, axis=0))
    pole = (1.0, 0, 0) if shape != "cross" else (0, 1.0, 0)
    up = unit(np.cross(tangent, pole))
    right = np.cross(up, tangent)
    t = np.repeat(line, n)
    a = np.tile(np.arange(n) * 2 * pi / n, m)
    u, v = sin(a), cos(a)
    w, h = np.repeat(data[:, 3:5].clip(0.12), n, axis=0).T
    origin = path
    if shape == "mantle":
        # Broad, swept cheeks, a sharp median ridge, and a cupped underside.
        up[:] = (0, 1, 0)
        right[:] = (1, 0, 0)
        origin = np.repeat(path, n, axis=0)
        origin[:, 2] += (0.29 * length * u * u + 0.12 * length * abs(u)) * w / width
        v = np.where(v > 0, v * (0.70 + 0.30 * bell(u * 5.5)), v * 0.34)
    if shape in ("blade", "fin"):
        u = u * (1 - 0.62 * v)
        if kind in ("talon", "horn"):
            u *= 0.82 + 0.18 * cos(a * 4 + 0.33 * sin(t * 6))
        if shape == "fin":
            u *= 0.81 + 0.19 * cos(a * 5 + sin(5 * t))
    if shape == "scale":
        u *= 0.68 + 0.32 * (side * u)
    if origin.shape == path.shape:
        origin = np.repeat(path, n, axis=0)
    radial = np.repeat(right, n, axis=0) * (w * u)[:, None] + np.repeat(up, n, axis=0) * (h * v)[:, None]
    p = origin + radial
    if turn is not None:
        p, radial = turn(p, radial)
    idx = np.arange((m - 1) * n)
    nxt = idx + 1 - (idx % n == n - 1) * n
    # d/da cross d/dt points inward.
    quads = np.stack([idx, idx + n, nxt + n, nxt], 1)
    faces = quads.tolist() + [list(range(n)), list(range(m * n - 1, (m - 1) * n - 1, -1))]
    part = mesh(name, p, faces, kind)
    if group:
        relief = enamel(part, kind, p, t, a, length, width)
        p += unit(radial) * relief[:, None]
        part.data.vertices.foreach_set("co", np.ascontiguousarray(p * 0.001, np.float32).ravel())
        part.data.update()
        part["skin"], part["bone"] = group, bone
    return part
