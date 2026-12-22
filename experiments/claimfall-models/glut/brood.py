"""Sculpt a Glut in metres. Y up, hunting towards -Z. Use portion.zsh."""

import sys
import importlib
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).parent))
if __name__ == "__main__":
    sys.modules["brood"] = sys.modules[__name__]
import nest
import nest_bake as bake
from nest import X, Y, Z, tau, pi, np, unit, ramp, sin, cos, spline, samples, patch
from mathutils import Matrix, Vector, Euler
import bpy

out = Path("target/glut")
name, stage, goal = sys.argv[sys.argv.index("--") + 1 :]
goal = int(goal)
master = Path.home() / ".local/share/claimfall-models" / name / (name + ".blend")
detail = stage != "outline"
final = stage in ("master", "reduce")
rng = np.random.default_rng(918)
V = np.array
T = Matrix.Translation


def rot(x=0, y=0, z=0):
    return Euler((x, y, z)).to_matrix().to_4x4()


joints = {"stage": V((0.0, 0.0, 0.0)), "anchor": V((0.0, -2.0, 0.0))}


def bone(label, c):
    joints[label] = V(c, dtype=float)
    return label


def turn(label, r, parent=None):
    c = Vector(joints[label])
    return (parent if parent is not None else Matrix.Identity(4)) @ T(c) @ r @ T(-c)


def sign(s):
    return ".l" if s < 0 else ".r"


def stroke(b, k, rows, n=32, m=24, axis=X, style="", label=None):
    """A tapered loft around the anatomical axis, with rings and shell delamination."""
    if not detail:
        n, m = max(8, n // 3), max(8, m // 3)
    t = samples(n)
    h = spline(rows, t)
    d = unit(np.gradient(h[:, :3], axis=0))
    side = unit(np.cross(d, axis))
    along = np.cross(side, d)
    u = t[:, None]
    v = samples(m)[None, :] * tau
    phase = rng.uniform(0, tau)
    ca, sa = cos(v), sin(v)
    r = 1 + 0.027 * cos(3 * v + u * 5 + phase) + 0.017 * sin(5 * v + 2 * u + phase)
    if style in ("scute", "hull", "knuckle"):
        power = 0.69 if style == "scute" else 0.82
        ca, sa = [np.sign(x) * abs(x) ** power for x in (ca, sa)]
        rim = 0.76 + 0.047 * sin(3 * v + phase) + 0.026 * sin(7 * v)
        r += 0.038 * sin(5 * v - 3 * u) + 0.095 * np.exp(-(((u - rim) / 0.061) ** 2))
    if detail:
        w = 3 * v + phase + 3 * sin(u * 4)
        if style in ("scute", "hull", "knuckle", "blade"):
            age = u + 0.024 * sin(3 * v + phase) + 0.009 * cos(7 * v - 3 * u)
            r += 0.025 * cos(9 * v + u * 2) + 0.018 * cos(15 * v - 5 * u)
            r += 0.031 * cos(47 * age) * (1 - u) + 0.013 * cos(111 * age + 2 * sin(w))
            r -= 0.048 * np.exp(-(((age - 0.73) / 0.018) ** 2)) * ramp(sin(5 * v + phase), -0.7, 0.6)
        elif style == "muscle":
            r += (
                0.065 * cos(4 * v + u * 3)
                + 0.026 * sin(9 * v - u * 5)
                + 0.044 * cos(43 * u + sin(w)) * abs(2 * u - 1) ** 2
            )
        elif style == "web":
            r += 0.018 * sin(15 * v + 3 * u + sin(4 * v)) + 0.024 * sin(34 * u + sin(v * 3)) * abs(2 * u - 1)
        elif style == "grub":
            r += 0.11 * cos(47 * u + sin(w) * 0.6)
        elif style == "gem":
            r += 0.14 * cos(5 * v + phase) + 0.07 * cos(7 * v + u * 3)
        if style != "smooth":
            r += 0.008 * sin(23 * v + u * 18 + sin(w)) + 0.006 * cos(87 * u + 2 * cos(6 * v))
    p = (
        h[:, None, :3]
        + (r * ca * h[:, None, 3])[:, :, None] * along[:, None]
        + (r * sa * h[:, None, 4])[:, :, None] * side[:, None]
    )
    if style == "gem":
        # Quantise the fragment into bands of freshly cleaved crystal.
        p = np.round(p * 225) / 225
    patch(label or b + " " + k, k, p, b)
    if style == "gem":
        part = bpy.context.collection.objects[-1]
        part["facets"] = True
    return p


def oval(b, k, c, size, style="", n=23, m=30, label=None):
    x, y, z = size
    c = V(c)
    return stroke(
        b,
        k,
        [
            (*(c + Y * y * t), x * w, z * w)
            for t, w in [
                (-1, 0),
                (-0.95, 0.31),
                (-0.72, 0.71),
                (-0.35, 0.94),
                (0.05, 1),
                (0.47, 0.89),
                (0.82, 0.56),
                (0.973, 0.22),
                (1, 0),
            ]
        ],
        n,
        m,
        X,
        style,
        label,
    )


def cord(b, k, coords, axis=X, style="", n=21, m=13, flat=1):
    return stroke(b, k, [(*p, r, r * flat) for p, r in coords], n, m, axis, style)


def spike(b, c, d, r, k="tooth", hook=-Z, axis=X, n=25):
    c, d = V(c), V(d)
    cord(
        b,
        k,
        [
            (c + d * t + hook * r * a, r * w)
            for t, w, a in [
                (-0.22, 0.09, 0),
                (0, 0.82, 0),
                (0.17, 1, 0),
                (0.46, 0.72, 0.12),
                (0.77, 0.37, 0.54),
                (1, 0, 1.33),
            ]
        ],
        axis,
        "blade",
        n,
        17,
        0.84,
    )


def trace(p, u, v):
    i, j = np.minimum(V(p.shape[:2]) - 2, np.floor([u * (len(p) - 1), v % 1 * (p.shape[1] - 1)])).astype(int)
    x, y = u * (len(p) - 1) - i, v % 1 * (p.shape[1] - 1) - j
    return (p[i, j] * (1 - x) + p[i + 1, j] * x) * (1 - y) + (p[i, j + 1] * (1 - x) + p[i + 1, j + 1] * x) * y


def welt(b, p, u, width, material="talon", v0=0, extent=1):
    if not detail:
        return
    # A turned edge follows the actual underlying plate.
    vs = samples(45) * extent + v0
    centres = V([trace(p, u + 0.016 * sin(4 * pi * v), v) for v in vs])
    a = unit(V([trace(p, u + 0.04, v) - trace(p, u - 0.04, v) for v in vs]))
    h = unit(np.cross(a, np.gradient(centres, axis=0)))
    theta = samples(10)[None, :] * tau
    thick = width * (1 + 0.13 * sin(vs * 43) + 0.12 * cos(vs * 19))
    if extent < 1:
        thick *= ramp(vs, v0, v0 + 0.08) * ramp(vs, v0 + extent, v0 + extent - 0.08)
    patch(
        "rolled " + b,
        material,
        centres[:, None]
        + thick[:, None, None] * (cos(theta)[:, :, None] * a[:, None] - sin(theta)[:, :, None] * h[:, None]),
        b,
    )


def pits(b, p, u, v, size, count=6):
    if not detail:
        return
    for j in range(count):
        h = trace(p, u + rng.uniform(-0.07, 0.07), v + rng.uniform(-0.04, 0.04))
        r = size * rng.uniform(0.34, 1)
        oval(b, "flange" if j % 3 else "talon", h, (r, r * 0.86, r * 0.9), n=8, m=10)


def eye(b, c, r, s):
    c = V(c)
    f = unit(s * X * 0.52 - Z)
    x = unit(X + s * Z * 0.52)
    oval(b, "socket", c, (1.53 * r, 1.27 * r, 1.34 * r), "", 20, 22)
    c = c + f * 0.68 * r
    if name == "nibbler":
        oval(b, "lens", c, (r, r * 0.87, r), "smooth")
        for k, w, h, dep in [("ember", 0.75, 0.65, 0.83), ("socket", 0.165, 0.57, 1.425)]:
            oval(b, k, c + f * r * dep, (r * w, r * h, r * w * 0.68), "smooth", 24, 24)
        if not detail:
            return
        oval(
            b,
            "lens",
            c + f * r * 1.49 + Y * r * 0.24 + x * r * 0.16,
            (r * 0.102, r * 0.115, r * 0.09),
            "smooth",
            11,
            10,
        )
    else:
        # A single continuous cornea. The iris, limbus and pupil lie below its reflection.
        u = samples(54)[None, :] * tau
        v = samples(38)[:, None] * pi
        p = c + r * (
            (sin(v) * cos(u))[:, :, None] * x + (sin(v) * sin(u))[:, :, None] * f - Y * (cos(v) * 0.85)[:, :, None]
        )
        patch("cornea", "cornea", p, b)
    for j in [-1, 1]:
        cord(
            b,
            "lip" if j < 0 else "talon",
            [
                (
                    c
                    + r * (x * t + Y * (j * 0.76 * w + t * s * 0.17) + f * (0.37 if name == "nibbler" else 0.58) * w),
                    r * (0.08 + 0.21 * w),
                )
                for t, w in [(-1.4, 0), (-0.86, 0.66), (-0.15, 1), (0.56, 0.91), (1.04, 0.51), (1.46, 0)]
            ],
            Z,
            "muscle",
            26,
            15,
        )


def teeth(b, c, w, h, count, down=True):
    if not detail:
        return
    for j in range(count):
        t = (j / (count - 1) - 0.5) * 2
        length = h * rng.uniform(0.43, 1.14)
        if j % 4 == 0:
            length *= 1.39
        pos = V(c) + X * w * t + Z * 0.31 * w * t * t
        spike(
            b,
            pos,
            (w * 0.05 * sin(j * 4), length * (-1 if down else 1), -length * 0.21),
            w / count * 0.72,
            hook=Z,
            n=15,
        )


def motion(model):
    data = model.data
    labels = list(joints)
    flip = Matrix.Diagonal((-1.0, 1.0, -1.0, 1.0))
    points = V(list(joints.values())) * bake.flip
    if hasattr(creature, "centres"):
        points[2:] = creature.centres(labels[2:]) * bake.flip
    inv = np.tile(np.eye(4), (len(labels), 1, 1))
    inv[:, 3, :3] = -points
    for label, p in zip(labels, points):
        data["nodes"].append(dict(name=label, translation=p.tolist()))
    ids = list(range(1, len(labels) + 1))
    data["nodes"][1]["children"] = ids[1:]
    data["nodes"][0]["skin"] = 0
    data["scenes"][0]["nodes"].append(1)
    data["skins"] = [dict(joints=ids, inverseBindMatrices=model.channel(inv, "MAT4"))]
    data["animations"] = []
    for clip, frames, speed in creature.clips:
        t = np.linspace(0, 1, frames + 1)
        times = model.channel(t * frames / 30, "SCALAR")
        samplers, channels = [], []

        def add(i, kind, values):
            channels.append(dict(sampler=len(samplers), target=dict(node=i + 1, path=kind)))
            samplers.append(
                dict(input=times, output=model.channel(values, "VEC3" if kind == "translation" else "VEC4"))
            )

        poses = [creature.pose(clip, f, frames, speed) for f in t]
        add(0, "translation", np.outer(t, [0, 0, speed * frames / 30]))
        for i, label in enumerate(labels):
            if i < 2:
                continue
            mat = [flip @ p[label] @ flip @ T(points[i]) for p in poses]
            add(i, "translation", [list(m.translation) for m in mat])
            turns = []
            for m in mat:
                q = m.to_quaternion()
                if turns and turns[-1].dot(q) < 0:
                    q.negate()
                turns.append(q)
            add(i, "rotation", [[q.x, q.y, q.z, q.w] for q in turns])
        data["animations"].append(dict(name=clip, samplers=samplers, channels=channels))


def sample(part, rate, proxy):
    key, attrs, f = bake.sample(part, rate, proxy)
    p, n, uv, j, w = attrs
    if hasattr(creature, "weights"):
        creature.weights(part["moves"], p * bake.flip, j, w)
    if part.get("facets"):
        attrs = [a[f.ravel()] for a in attrs]
        f = np.arange(len(f) * 3).reshape(-1, 3)
        tri = attrs[0].reshape(-1, 3, 3)
        attrs[1][:] = np.repeat(unit(np.cross(tri[:, 1] - tri[:, 0], tri[:, 2] - tri[:, 0])), 3, axis=0)
        uv = attrs[2]
    if key in local or key == "side":
        uv[:] = uv / np.maximum(uv.max(axis=0), 1e-8)
        uv[:, 1] = 0.006 + 0.988 * uv[:, 1]
    return key, attrs, f


def material(model, key):
    if not detail:
        color = (V(list(bytes.fromhex(nest.palette[key]))) / 255) ** 2.2
        return dict(
            name=key,
            pbrMetallicRoughness=dict(baseColorFactor=[*color.tolist(), 1], metallicFactor=0, roughnessFactor=0.56),
            extras=dict(keeps=1),
        )
    if key not in local:
        return bake.material(model, key)
    from sap import maps

    cache = out / "portion" / "maps"
    cache.mkdir(exist_ok=True, parents=True)
    files = [cache / (key + str(i)) for i in range(4 if key in luminous else 3)]
    if any(
        not file.exists() or file.stat().st_mtime < Path(__file__).with_name("sap.py").stat().st_mtime
        for file in files
    ):
        for file, stream in zip(files, maps(key)):
            file.write_bytes(stream)
    data = model.data
    ids = []
    for file in files:
        ids.append(dict(index=len(data["textures"])))
        data["textures"].append(dict(source=len(data["images"])))
        data["images"].append(dict(bufferView=model.view(file.read_bytes()), mimeType="image/png"))
    mat = dict(
        name=key,
        pbrMetallicRoughness=dict(baseColorTexture=ids[0], metallicRoughnessTexture=ids[2]),
        normalTexture=ids[1],
        extras=dict(keeps=1),
    )
    if key in luminous:
        mat.update(emissiveTexture=ids[3], emissiveFactor=[1, 1, 1])
    return mat


local = dict(cornea="e78122", ember="f58d22", ore="5f999c")
luminous = {"ember", "cornea"}
creature = importlib.import_module(name)
nest.palette.update(local)
bpy.context.preferences.edit.use_global_undo = False
nest.quality = creature.quality if stage == "master" else 1
if stage != "reduce":
    if __name__ == "__main__":
        bpy.ops.wm.read_factory_settings(use_empty=True)
    elif bpy.context.scene.objects:
        raise RuntimeError("Build in a new empty Blender scene.")
    creature.grow()
    parts = list(bpy.context.scene.objects)
    if stage == "master":
        master.parent.mkdir(parents=True, exist_ok=True)
        bpy.context.scene["bind"] = {k: list(map(float, c)) for k, c in joints.items()}
        bpy.context.scene["joint_order"] = list(joints)
        bpy.ops.wm.save_as_mainfile(filepath=str(master), compress=True)
else:
    parts = list(bpy.context.scene.objects)
    joints.clear()
    for k in bpy.context.scene["joint_order"]:
        bone(k, bpy.context.scene["bind"][k])
print("Sculpt", sum(len(o.data.polygons) * 2 for o in parts), "triangles", len(parts), "parts", flush=True)
bake.pivot = joints
bake.export(sorted(parts, key=lambda o: o.name), goal, name, motion, sample, material)
