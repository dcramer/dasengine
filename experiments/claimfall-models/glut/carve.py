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
    hide="6e2a26",
    taut="9c6455",
    velvet="641923",
    lip="46201d",
    heart="380e15",
    membrane="d9d9d9",
    shell="482731",
    fin="543135",
    horn="ebba7b",
    fang="d7c399",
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


def bundle(cross, reach, width, mask, grain, warp):
    """A fan from the bony origin to a common tendon. Coordinates are local to each limb."""
    span = ramp(reach, -0.09, 0.24) * ramp(reach, 1.06, 0.74) * mask
    arch = np.clip(reach, 0, 1)
    swell = sin(pi * arch).clip(0, 1) ** 1.4
    radius = width * (0.34 + 0.66 * swell)
    d = cross + warp * 0.59
    bulk = np.zeros_like(d)
    taut = np.zeros_like(d)
    for centre, arc, size, height in [
        (-0.86, 0.21, 0.29, 8),
        (-0.32, -0.08, 0.38, 12),
        (0.34, 0.205, 0.47, 16),
        (0.93, 0.39, 0.21, 6),
    ]:
        offset = d - (centre + arc * (arch - 0.47)) * radius
        band = size * radius
        bulk += height * bell(offset / band) * (0.52 + 0.48 * swell)
        groove = offset - band * 0.86
        bulk -= 4.6 * bell(groove / (4 + 0.13 * band))
        taut += bell((groove + 6) / (2.8 + 0.24 * band))
    line = d + radius * (0.42 - 0.21 * arch) + 2.6 * grain
    split = line - 77 * np.maximum(0, arch - 0.38)
    vessel = (bell(line / 3.1) + 0.69 * bell(split / 2.3) * ramp(arch, 0.39, 0.46)) * span
    return bulk * span, taut * span * (1 - 0.57 * swell), vessel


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
        knees = bell((y - 306) / 34) * ramp(X, 122, 206)
        hock = bell((y - 116) / 23)
        joint = knees + 0.86 * hock + 0.7 * bell((y - 551) / 31) * bell((z + 213) / 79) * ramp(X, 138, 205)
        # Work in the frame of the moving skeleton. Avoid blending unrelated
        # stroke phases across the abdomen and shoulder.
        across = y + (z - f + 122) * 0.26 * (1 - front) - (z + f - 219) * front * 0.21
        stretch = np.zeros_like(x)
        for d, t, w, mask in [
            (z + 220 + 0.76 * (y - 485) - 0.27 * (X - 254) - 0.29 * f, (y - 295) / 255, 94, ramp(X, 141, 205)),
            (
                z - 298 - 1.12 * (y - 417) + f * (0.19 + 0.003 * (444 - y)) + 0.31 * (X - 240),
                (y - 268) / 247,
                117,
                ramp(X, 127, 191),
            ),
            (z + 234 - 0.43 * (y - 634) + 0.48 * (X - 249) + 0.19 * f, (y - 490) / 365, 72, ramp(X, 140, 221)),
            (
                X - 235 - 0.46 * (y - 645) + 0.32 * (z + 238),
                (y - 515) / 366,
                54,
                bell((z + 233 - 0.38 * (y - 635)) / 84),
            ),
            # Over the front, the exposed fan twists from the breastbone
            # towards the elbow as the humerus turns out from the ribs.
            (
                X - 195 + 0.33 * (y - 470) - 0.24 * (z + 304),
                (y - 324) / 242,
                83,
                bell((z + 324 - 0.61 * (486 - y) - 0.19 * f) / 79) * ramp(X, 83, 135),
            ),
            (
                X - 201 - 0.15 * (y - 412) + 0.42 * (z - 174),
                (y - 284) / 223,
                73,
                bell((z - 163 - 0.83 * (y - 421) + 0.34 * f) / 84) * ramp(X, 126, 169),
            ),
            (X - 278 + 0.15 * (y - 102), (y - 78) / 204, 30, ramp(z, -110, -198)),
        ]:
            add, taut, blood = bundle(d, t, w, mask, grain, warp)
            muscle += add
            stretch += taut
            vein += 1.78 * blood
        # The ridges over the toes run from the wrist to the separate
        # claws. Compression grooves deepen towards the inner knuckle.
        foot_z = np.where(z < 0, z + 349 - f, z - 350 + f)
        foot_x = X - np.where(z < 0, 279, 254)
        active = ramp(y, 46, 75) * ramp(y, 123, 88) * ramp(foot_z, 42, 25) * ramp(foot_z, -95, -67)
        fork = np.clip((30 - foot_z) / 94, 0, 1)
        for toe in [-1, 0, 1]:
            d = foot_x - toe * (11 + 43 * fork) + 2.7 * (grain - 0.5)
            crest = bell(d / (7 + 3 * fork))
            muscle += active * (4.1 * crest - 1.85 * bell((d - 10) / 4))
            stretch += active * crest
            vein += active * bell((d + 6 + 3 * sin(foot_z * 0.13)) / 2.5)
        # The two arms have different rotations at the thorax.
        arm = ramp(y, 730, 810) * ramp(y, 1012, 969) * ramp(X, 215, 259)
        arm_axis = X - 302 - 0.268 * (y - 800) + np.where(x < 0, 0.29 * (y - 708), -11.0)
        cord = arm_axis + 0.35 * (z + 125 - 0.6 * (y - 815)) + warp
        along = bell((cord - 12) / 7) + 0.58 * bell((cord + 11) / 9)
        muscle += arm * (6 * along - 3 * bell(cord / 5))
        stretch += arm * along
        vein += arm * 1.61 * bell((cord + 2 * grain) / 2.3)
        # Nasal fascia tightens over the upper teeth. A healed cut interrupts
        # the transition at the near corner of the muzzle.
        cheek = ramp(z, -538, -644) * bell((y - 385) / 23)
        seam = X + 0.96 * (y - 369) + 0.32 * (z + 674) + 2.1 * grain - 68
        cut = cheek * bell(seam / 2.2) * ramp(x, 0, 23)
        muscle += cheek * (0.71 * bell((seam - 4) / 2.8) - 1.7 * bell((y - 367 + warp) / 3.4)) - 2.4 * cut
        # Pebbled keratin breaks up where the mobile cheek meets the
        # hard ridge. Keep the lower skin at the tooth margin tight.
        scales = ramp(y, 370, 407) * ramp(y, 466, 419) * ramp(z, -484, -629)
        plates = ramp(noise(at + warp[:, None] * 0.29, [6, 4.1, 7.9], 23), 0.43, 0.71)
        muscle += scales * (plates * 0.68 - 1.14 * bell((plates - 0.23) / 0.24))
        # Compression over ribs follows their changing rake.
        belly = ramp(y, 501, 343) * bell((z - 34) / 155) * ramp(X, 178, 123)
        ribs = sin(0.153 * (z + 0.26 * y + 0.09 * X) + 0.41 * stain)
        muscle += belly * (ribs * 3 - 3 * bell((X - 19) / 9))
        # Creases stop at the stretched side of each joint.
        across += 3.3 * warp + 5 * sin(z * 0.04 + X * 0.03)
        fold = sum(
            bell((across - level) / size)
            for level, size in [
                (102, 1.8),
                (113, 3.2),
                (129, 2),
                (141, 1.5),
                (288, 2.6),
                (307, 2),
                (319, 3.3),
                (328, 1.8),
                (342, 2),
                (544, 2),
                (561, 2.3),
                (574, 3.1),
            ]
        )
        wrinkle = -joint * fold * ramp(stain + 0.48 * grain, 0.31, 0.74)
    else:
        wrinkle = -0.36 * bell((z + 489) / 40) * ramp(grain, 0.44, 0.79)
    pore = ramp(speck, 0.66, 0.92)
    relief = muscle + vein + wrinkle * 1.85 + (grain - 0.5) * 1.02 + (speck - 0.5) * 0.43 - pore * 0.31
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
    if not np.isfinite(relief).all():
        raise ValueError("Non-finite relief. Check stroke widths and endpoints before saving.")
    pos = at + normal * relief[:, None]
    data.vertices.foreach_set("co", np.ascontiguousarray(pos * 0.001, np.float32).ravel())
    data.update()
    rgb = colour(kind) * (0.52 + 0.62 * stain + 0.6 * grain + 0.16 * speck + 0.36 * wrinkle - 0.26 * pore)[:, None]
    if kind == "hide":
        # Fat, fascia and old dried mud desaturate the blood colour.
        # Stretch whitens only the cords. Oil collects between them.
        hollow = ramp(-muscle - 3 * wrinkle + 3 * grain, -1.4, 4.3)
        cord = ramp(stretch + 0.021 * muscle, 0.32, 1.49)
        earth = noise(at + warp[:, None], [44, 27, 36], 51)
        dirt = ramp(y + 52 * earth + 24 * grain, 241, 99)
        rgb = colour("hide") * (0.57 + 0.31 * stain + 0.19 * grain + 0.10 * speck)[:, None]
        rgb = mix(rgb, (0.094, 0.043, 0.023), 0.16 + 0.56 * ramp(earth + 0.18 * grain, 0.32, 0.91))
        dry = ramp(stain + 0.32 * earth - 0.23 * joint, 0.49, 0.95)
        rgb = mix(rgb, (0.094, 0.076, 0.063), dry * (0.21 + 0.37 * grain))
        rgb = mix(rgb, colour("taut"), cord * (0.41 + 0.28 * grain))
        rgb = mix(rgb, (0.085, 0.009, 0.009), joint * (0.31 + 0.32 * stain))
        rgb = mix(rgb, (0.022, 0.005, 0.007), hollow * 0.64)
        rgb = mix(rgb, (0.031, 0.022, 0.016), dirt * (0.54 + 0.39 * earth))
        rgb = mix(rgb, (0.32, 0.11, 0.07), cut * 0.58)
        rgb = mix(rgb, (0.054, 0.014, 0.011), scales * plates * ramp(stain, 0.17, 0.83) * 0.66)
        mouth = ramp(z, -480, -585) * ramp(y, 397, 365)
        rgb = mix(rgb, (0.018, 0.004, 0.004), mouth * 0.88)
    # Dark follicles and secondary capillaries bunch under thinner skin.
    cluster = ramp(noise(at, 15, 21) + 0.42 * grain, 0.61, 1.13)
    pores = ramp(speck, 0.66, 0.87) * cluster
    branch = noise(at + grain[:, None] * 2, [6, 24, 11], 8)
    capillary = ramp(branch, 0.69, 0.85) * cluster
    rgb = mix(rgb, (0.017, 0.002, 0.007), 0.71 * pores + 0.42 * capillary)
    rgb = mix(rgb, (0.048, 0.005, 0.012), ramp(vein, 0, 1.6) * 0.7)
    wet = 0.21 + 0.18 * grain + 0.11 * stain + 0.13 * wrinkle + 0.084 * capillary
    if kind == "hide":
        wet = (
            0.305 + 0.084 * grain + 0.069 * dry + 0.083 * dirt - 0.148 * hollow - 0.064 * joint - 0.09 * nostril
        ).clip(0.17, 0.5)
    if kind in ("lip", "velvet", "heart"):
        wet *= 0.63
    if kind in ("lip", "velvet"):
        rgb = mix(rgb, (0.041, 0.002, 0.007), grooves * 0.46 + grain * 0.46)
        rgb = mix(rgb, (0.19, 0.04, 0.024), ramp(speck, 0.51, 0.98) * 0.28)
        blood = ramp(noise(at + 2 * grain[:, None], [19, 8, 22], 44) + 0.15 * speck, 0.26, 0.87)
        rgb = mix(rgb, (0.061, 0.003, 0.008), blood * 0.66)
        rgb = mix(rgb, (0.45, 0.162, 0.076), scar * 0.35)
        # The outer margin dries to scuffed brown hide. Only the surface
        # turned back towards the tongue keeps its vascular film.
        facing = normal[:, 0] * np.sign(x) - normal[:, 2] * 0.79
        rim = ramp(facing + 0.26 * grain, -0.44, 0.27)
        bark = mix((0.024, 0.009, 0.006), (0.092, 0.039, 0.018), grain * stain + 0.18 * speck)
        rgb = mix(rgb, bark * (1 - 0.52 * grooves[:, None]), rim)
        wet = 0.166 + 0.049 * grain + rim * (0.215 + 0.076 * stain + 0.034 * grooves)
    rgb = mix(rgb, (0.005, 0.001, 0.003), ramp(nostril, 0.08, 0.48))
    paint(part, rgb, wet)


def enamel(part, kind, p, t, a, length, width, impact=False, tread=False):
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
    if impact:
        # Only the outer knuckle and the lip above the socket take direct
        # blows. Leave the protected shaft and the underside largely intact.
        side = np.sign(p[:, 0].mean())
        contact = bell((t - 0.68 - 0.052 * side - 0.048 * u) / 0.103) * ramp(side * u, -0.12, 0.61)
        contact += bell((t - 0.82 + 0.035 * side) / 0.059) * bell((v + 0.23) / 0.42)
        contact += 0.47 * bell((t - 0.4 + 0.03 * side) / 0.054) * ramp(v, 0.19, 0.72)
        contact = contact.clip(0, 1)
        nick *= 0.17 + 0.83 * contact
        chip *= 0.11 + 1.05 * contact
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
        rgb = mix((0.012, 0.006, 0.009), (0.158, 0.069, 0.035), edge)
        rgb = mix(rgb, (0.035, 0.012, 0.028), track * 0.89 + (0.82 - stripe) * 0.81 + 0.64 * fault)
        rgb = mix(rgb, (0.53, 0.254, 0.101), ramp(edge + 0.2 * grain, 0.75, 1.29))
        rim = ramp(layer + 0.038 * scuff, 0.805, 0.87) * bell((layer - 0.89) / 0.067)
        pits = ramp(scuff + 0.29 * grain + 0.24 * flutes, 0.946, 1.12)
        if impact:
            pits = contact * ramp(scuff + 0.25 * grain + 0.21 * flutes, 0.79, 1.044)
            relief -= 1.43 * pits
        # A few isolated, golden mineral deposits under a translucent lip.
        spots = ramp(flutes + 0.26 * grain, 0.79, 1.12) * ramp(layer, 0.41, 0.56) * ramp(layer, 0.96, 0.69)
        rgb = mix(rgb, (0.51, 0.255, 0.078), spots * ramp(scuff, 0.32, 0.73))
        relief += 0.52 * spots
        relief += 0.53 * (grain - 0.5) - 1.42 * pits - 2.55 * scar + 0.72 * rim
        rgb = mix(rgb, (0.32, 0.12, 0.046), 0.46 * rim + 0.64 * abs(scar))
        rgb = mix(rgb, (0.009, 0.003, 0.009), 0.86 * pits + 0.32 * scar)
        rough = 0.27 + 0.12 * scuff - 0.084 * rib + 0.05 * grain + 0.09 * track - 0.07 * margin
        if tread:
            # Flakes lift where the outside of the bend drags through grit.
            # The deepest paired scores run in the direction of travel.
            height = p[:, 1]
            contact = ramp(height, 173, 47) * ramp(abs(u), 0.49, 0.98)
            drag = contact * ramp(0.48 * big + scuff, 0.51, 0.96)
            lip = t + 0.13 * v + 0.031 * flutes + 0.045 * big
            seam = bell((lip - 0.59) * 32) + 0.53 * bell((lip - 0.654) * 54)
            notch = v + 0.19 * t + 0.023 * scuff
            score = (bell((notch - 0.28) * 34) + 0.61 * bell((notch - 0.39) * 45)) * drag
            relief += contact * (2.6 * seam - 3 * chip) - 2.1 * score
            rgb = mix(rgb, (0.19, 0.083, 0.035), 0.69 * drag * (grain + seam))
            rgb = mix(rgb, (0.016, 0.009, 0.007), 0.91 * score + 0.64 * ramp(height, 74, 23))
            rough += 0.097 * contact - 0.11 * drag
    elif kind == "heart":
        # A central sulcus with gathered mucosa fanning back to the throat.
        middle = bell(u * 9) * ramp(v, 0.2, 0.86)
        folds = abs(u) + 0.35 * sin(3 * t) - 0.14 * big
        fan = sum(bell((folds - k) / 0.042) for k in [0.41, 0.57, 0.71, 0.84, 1.02])
        relief += 0.74 * grain + 2.56 * fan - 5.6 * middle + 0.76 * growth
        rgb = mix(base, (0.104, 0.009, 0.012), (0.25 * fan + 0.27 * big) * ramp(v, -0.22, 0.64))
        rgb *= (1 - 0.65 * middle)[:, None]
        rough = 0.19 + 0.06 * grain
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
        if kind == "fang":
            old = ramp(0.5 + 0.5 * sin(p[:, 2] * 0.117 + p[:, 0] * 0.084) + 0.33 * big, 0.24, 1.13)
            rgb = mix(rgb, (0.225, 0.104, 0.032), old * ramp(t, 0.97, 0.23) * 0.76)
            rgb = mix(rgb, (0.041, 0.012, 0.006), ramp(t + 0.10 * flutes, 0.61, 0.29) * 0.94)
            rough = 0.295 + 0.132 * grain - 0.076 * end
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
    if width > 126 and bpy.context.scene.get("aged") and kind in ("shell", "thorn", "horn", "talon"):
        from weather import age

        rgb, rough, relief = age(part, kind, p, t, a, length, width, rgb, rough, relief)
    paint(part, rgb, rough, metal, glow)
    return relief * amount * ramp(t, 0, 0.12) * ramp(t, 1, 0.77)


def membrane(p, radial, m, n, relief, bone, atlas, centre, spread, start, stop):
    """A flexible web following a horn section. Edges roll back underneath the hard carapace."""
    rows = np.arange(int(m * start), int(m * stop))
    steps = round(n * spread / (2 * pi))
    columns = np.arange(-steps, steps + 1) + round(n * centre / (2 * pi))
    at = (rows[:, None] * n + columns[None, :] % n).ravel()
    k = len(columns)
    t = np.repeat(np.linspace(0, 1, len(rows)), k)
    a = np.tile(np.linspace(-1, 1, k), len(rows))
    tissue = p[at]
    mottling = noise(tissue, 23, 37)
    grain = noise(tissue, 6, 23)
    flow = a + 0.085 * sin(t * 7 + centre) + 0.18 * (mottling - 0.5)
    # Branches taper away from a single feeder under the centre of each field.
    vessel = bell(flow * (11 + 8 * t)) * ramp(t, 0.83, 0.34)
    for j, h in enumerate([0.15, 0.31, 0.49]):
        branch = flow - (-1) ** j * (t - h) * (1.8 + sin(11 * h))
        vessel += bell(branch * (28 - 18 * abs(a))) * ramp(t, h, h + 0.06) * ramp(t, h + 0.38, h + 0.18)
    edge = (2 * t - 1) ** 2 + (flow + 0.19 * (t - 0.5)) ** 2 + 0.054 * (grain - 0.46)
    full = ramp(edge, 1.13, 0.46) * ramp(abs(a), 1, 0.85) * ramp(t, 0, 0.1) * ramp(t, 1, 0.87)
    # Cut a trough in the shell and roll the edge back into a soft ridge.
    # A single growth coordinate drives the matching relief on both sides
    # of the seam. The web stretches straight over the bed of the trough.
    outward = unit(radial[at])
    rim = bell((full - 0.32) / 0.17)
    trough = ramp(full, 0.26, 0.8)
    offset = 3.8 * rim - (5.9 + relief[at] * 0.81) * trough
    if atlas.startswith(("hood", "dome")):
        # The web is draped over the buttresses of the palate. Each fan
        # tightens where it joins the seam, then falls away towards the rim.
        across = a * np.sign(centre)
        chord = t - 0.16 * across + 0.045 * across**2 + 0.015 * (mottling - 0.5)
        vessel *= 0.15
        rib = np.zeros_like(t)
        shade = np.zeros_like(t)
        for root, span, width in [(0.21, 0.66, 0.037), (0.39, 0.92, 0.057), (0.59, 0.81, 0.048), (0.76, 0.59, 0.035)]:
            gather = ramp(across, -0.9, -0.37) * ramp(across, span, 0.08)
            d = (chord - root) / width
            rib += gather * (13.5 * bell(d) - 4.8 * bell((d + 1.2) * 1.9))
            shade += gather * bell((d + 1.08) * 1.6)
            # Narrow roots travel alongside the struts and divide twice
            # as they cross the elastic skin towards the outside.
            run = (across + 0.8) / (span + 0.8)
            reach = ramp(run, -0.03, 0.16) * ramp(run, 1, 0.7)
            trunk = chord - root + 0.041 + 0.006 * sin(16 * run + root * 23)
            vessel += reach * bell(trunk / (0.009 - 0.006 * run).clip(0.0028))
            for fork, delta in [(0.26, -0.19), (0.43, 0.28), (0.65, -0.33)]:
                advance = run - fork
                taper = ramp(advance, 0, 0.04) * ramp(advance, 0.36, 0.19)
                branch = trunk + delta * advance + 0.0025 * sin(47 * advance)
                vessel += 0.85 * taper * bell(branch / (0.005 - 0.008 * advance).clip(0.002))
                vessel += 0.57 * taper * ramp(advance, 0.1, 0.12) * bell((branch - 0.24 * (advance - 0.1)) / 0.0028)
            pleat = bell((d + 1.42) * 1.1) * gather
            rib += 3.9 * pleat * sin(73 * chord + 8 * d + 3 * across) + 1.32 * reach * bell(trunk / 0.009)
        tissue = tissue + outward * (rib * full)[:, None]
    dome = atlas.startswith("dome")
    if dome:
        # Broad and thick near the midline. The leading edge of each
        # overlapping fold stands proud of a recess in the preceding one.
        seam = chord + 0.044 * across**2 + 0.009 * sin(13 * across)
        lap = sum(ramp(seam, h - 0.121, h) * ramp(seam, h + 0.027, h) for h in [0.26, 0.49, 0.68, 0.80])
        tissue += outward * (full * (5.5 * rib + 39 * lap))[:, None]
        offset = 22 * rim - (54 + 0.91 * relief[at]) * trough
    p[at] = tissue + outward * offset[:, None]
    stretch = -6.2 + 7.6 * ramp(full, 0.05, 0.76) + 0.68 * vessel + 0.82 * (grain - 0.5) - 0.78 * relief[at] * trough
    if dome:
        stretch = -42 + 62 * ramp(full, 0.07, 0.71) + 5 * vessel + 3 * grain - 0.89 * relief[at] * trough
    pos = tissue + outward * stretch[:, None]
    i = np.arange(len(at) - k)
    i = i[i % k < k - 1]
    part = mesh("web", pos, np.column_stack([i, i + k, i + k + 1, i + 1]), "membrane")
    vein = vessel.clip(0, 1)
    value = (
        (0.43 + 0.24 * mottling + 0.17 * grain + 0.15 * bell((flow - 0.22) * 3))
        * (1 - 0.33 * vein)
        * ramp(full, 0.37, 0.98)
    )
    if atlas.startswith(("hood", "dome")):
        value = 0.62 + 0.076 * grain + 0.021 * rib - 0.2 * shade + 0.1 * abs(across)
        value *= (1 - 0.62 * vein) * ramp(full, 0.38, 0.86)
    film = 0.128 + 0.065 * grain + 0.069 * vessel
    if dome:
        value *= 0.89 + 0.19 * lap - 0.25 * shade
        film += 0.12 * shade + 0.062 * (1 - lap)
    paint(part, colour("membrane") * value[:, None], film)
    part["skin"], part["bone"] = "web" + atlas, bone


def sweep(name, rows, kind="hide", side=1, bone="", group="", shape="", resolution=None, turn=None, webs=()):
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
    pole = (1.0, 0, 0) if shape not in ("coil", "cross") else (0, 1.0, 0)
    if name == "tusk":
        # The edge follows the inside of the hook. A transverse frame
        # would flip as the returning point crosses the transverse axis.
        pole = (0.27, -side, 0.42 * side)
    up = unit(np.cross(tangent, pole))
    right = np.cross(up, tangent)
    t = np.repeat(line, n)
    a = np.tile(np.arange(n) * 2 * pi / n, m)
    u, v = sin(a), cos(a)
    w, h = np.repeat(data[:, 3:5].clip(0.12), n, axis=0).T
    origin = path
    if shape == "coil":
        # With the vertical pole the first section axis is height.
        w, h = h, w
    if shape == "valve":
        # Each half of a hood keeps a straight biting edge and sweeps the
        # outer margin back. The inner ridge rises above the stretched field.
        up[:] = (0, 1, 0)
        right[:] = (1, 0, 0)
        outer = (1 + side * u) * 0.5
        origin = np.repeat(path, n, axis=0)
        origin[:, 2] += w * (0.83 * outer**2 - 0.17 * v)
        origin[:, 1] += w * (0.42 * outer**2 + 0.095 * sin(4.7 * outer))
        v = np.where(v > 0, v * (0.68 + 0.45 * bell((outer - 0.11) * 9)), v * 0.76)
    if shape == "scute":
        # Across the breast, each leading corner wraps back round a rib.
        up[:] = (0, 0, -1)
        right[:] = (1, 0, 0)
        origin = np.repeat(path, n, axis=0)
        origin[:, 2] += w * 0.49 * u * u
        origin[:, 1] += w * 0.35 * abs(u) ** 1.7
        v = np.where(v > 0, v * (0.84 + 0.16 * bell(u * 5)), v * 0.64)
    if shape in ("gripping", "pad"):
        # Edges curl towards adjoining belly treads and trail the spine.
        origin = np.repeat(path, n, axis=0)
        origin[:, 1] += (-0.48 if shape == "gripping" else 0.37) * w * u**2
        origin[:, 2] += w * (0.43 * abs(u) ** 2 - 0.14 * v)
        u = u * (1 - 0.14 * v) if shape == "gripping" else u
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
        relief = enamel(part, kind, p, t, a, length, width, bone.startswith("hook."), shape in ("gripping", "pad"))
        if bpy.context.scene.get("aged") and width > 126 and not webs:
            from weather import receiver

            receiver(part, relief, radial, m, n, length, width)
        p += unit(radial) * relief[:, None]
        for web in webs:
            membrane(p, radial, m, n, relief, bone, *web)
        part.data.vertices.foreach_set("co", np.ascontiguousarray(p * 0.001, np.float32).ravel())
        part.data.update()
        part["skin"], part["bone"] = group, bone
    return part


def tooth(at, s, up, bone, group, length, radius, bend, age, tip=0.3, rake=0):
    """Grow one recurved tooth. Return its socket to fuse with the rest of the gum."""
    x, y, z = at
    r = radius
    socket = sweep(
        "root",
        [
            (x, y - 5 * up, z, r, 8),
            (x, y + 2 * up, z, r * 1.12, 9),
            (x, y + (5 + 3 * age) * up, z, r * 0.85, 7),
        ],
        side=s,
    )
    # A fractured stump exposes a broad, oblique break.
    edge = max(0.34 * r, tip * 1.13)
    sweep(
        "incisor",
        [
            (x, y - 4 * up, z, r * 0.68, r * 0.9),
            (x, y + up * min(8, length * 0.27), z - 1, r, r * 1.08),
            (x - 0.21 * bend, y + up * length * 0.49, z - 1 + 0.37 * rake, r * 0.71, r * 0.64),
            (x - 0.64 * bend, y + up * length * 0.78, z + 2 + 0.69 * rake, edge, edge * 0.87),
            (x - 1.7 * bend, y + up * length, z + 5 + 4 * age + rake, tip, tip),
        ],
        "fang",
        s,
        bone,
        group,
    )
    return socket
