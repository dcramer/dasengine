"""Resample the sculpt's grids, retaining their growth directions and common finishes."""

import sys
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).parent))
import nest
from nest import bpy, np, ramp, unit, radial, tau, cos, sin, Y
from carve import noise, bell, read
from shared import png
from nest_organs import lit, shell
from glb import Model
from mathutils import Vector, Quaternion
from collections import defaultdict

out = Path("target/glut")
flip = np.array([-1.0, 1.0, -1.0])
pivot = dict(base=(0, 0, 0), lung=(0, 0, 0), pump=(0, 5.3, 7), left=(-1, 3, 7), right=(1, 3, 7))
stations = 16
for s in (-1, 1):
    pivot[f"valve{s}"] = (s * 5, 2.8, -10)
    for i in range(1, stations + 1):
        pivot[f"hinge{i}.{s}"] = (s * (4.11 + i * 4.89 / stations), 2.8, -10 + i * 3.31 / stations)
for i in range(8):
    pivot["crown" + str(i)] = radial((i + 0.5) * tau / 8) * 2.63 + 10.32 * Y


def motion(model):
    data = model.data
    names = list(pivot)
    points = np.array(list(pivot.values())) * flip
    nodes = data["nodes"]
    ids = list(range(1, len(names) + 1))
    matrices = np.tile(np.eye(4), (len(names), 1, 1))
    matrices[:, 3, :3] = -points
    for name, p in zip(names, points):
        nodes.append(dict(name=name, translation=p.tolist()))
    nodes[1]["children"] = ids[1:]
    nodes[0]["skin"] = 0
    data["scenes"][0]["nodes"].append(1)
    data["skins"] = [dict(joints=ids, inverseBindMatrices=model.channel(matrices, "MAT4"))]
    data["animations"] = []
    for clip, duration in (("breathe", 6), ("chew", 4), ("gate", 8)):
        samples = int(duration * 30) + 1
        t = np.linspace(0, 1, samples)
        times = model.channel(t * duration, "SCALAR")
        samplers, channels = [], []

        def add(j, kind, values):
            channels.append(dict(sampler=len(samplers), target=dict(node=j + 1, path=kind)))
            samplers.append(
                dict(input=times, output=model.channel(values, "VEC3" if kind == "translation" else "VEC4"))
            )

        rise = (1 - cos(t * tau)) * 0.5
        for j, (name, p) in enumerate(zip(names, points)):
            if name == "base":
                continue
            v = np.zeros((samples, 3))
            if name == "lung":
                v[:, 1] = 0.265 * rise
            elif name in ("pump", "left", "right"):
                phase = t * tau * (duration // 2)
                beat = (0.5 - 0.5 * cos(phase)) ** 7 + 0.32 * (0.5 - 0.5 * cos(phase - 1.64)) ** 13
                v[:, 1] = 0.15 * rise + 0.29 * beat
                v[:, 2] = -0.19 * beat
                if name != "pump":
                    v[:, 0] = (0.29 if name == "left" else -0.29) * beat
                    v[:, 1] += 0.19 * beat
                    v[:, 2] += 0.32 * beat
            elif name.startswith(("valve", "hinge")):
                s = 1 if name.endswith("-1") else -1
                if clip == "gate":
                    v[:, 0] = s * 3.79 * ramp(t, 0.05, 0.381) * ramp(t, 0.953, 0.596)
                if clip == "chew":
                    v[:, 0] = s * 0.408 * (1 - cos(t * tau * 2)) * 0.5
                    v[:, 1] = 0.175 * s * sin(t * tau * 2)
                v[:, 2] = 0.17 * rise
                if name.startswith("hinge"):
                    v[:, 2] -= int(name[5:].split(".")[0]) / stations * 3.31 * abs(v[:, 0]) / 3.79
            else:
                i = int(name[-1])
                v[:, 1] = 0.27 * rise
                axis = Vector(radial((i + 0.5) * tau / 8 + tau / 4) * flip)
                angles = (1 - cos(t * tau * (2 if clip == "chew" else 1))) * (0.175 if clip == "chew" else 0.047)
                turns = [Quaternion(axis, float(a * (1 + 0.21 * (i % 2)))) for a in angles]
                add(j, "rotation", [[q.x, q.y, q.z, q.w] for q in turns])
            add(j, "translation", p + v * flip)
        data["animations"].append(dict(name=clip, samplers=samplers, channels=channels))


def surface(key):
    # Periodic sampling on a torus keeps the normal and roughness continuous.
    v, u = np.indices((1024, 1024), dtype=np.float32).reshape(2, -1) * (tau / 1024)
    p = np.column_stack(((1.8 + 0.78 * cos(v)) * cos(u), (1.8 + 0.78 * cos(v)) * sin(u), 0.78 * sin(v)))
    c, g, s, d = (noise(p, scale, 63 + i) - 0.5 for i, scale in enumerate([0.72, 0.19, 0.043, 0.012]))
    base = (np.array(list(bytes.fromhex(nest.palette[key]))) / 255.0) ** 2.2
    vein = bell(12 * sin(3 * u + 1.3 * sin(v * 2) + 3.1 * c + 0.76 * g)) * (0.48 + 0.63 * ramp(c, -0.26, 0.27))
    fracture = bell(13 * sin(v * 8 + 1.6 * cos(4 * u) + 2.7 * c + 0.47 * g + 0.19 * s)) * ramp(g, -0.21, 0.22)
    pores = ramp(s + 0.7 * d, 0.36, 0.64)
    shade = 1 + 0.47 * c + 0.32 * g + 0.21 * s + 0.19 * d
    height = 0.58 * s + 0.47 * d + 0.78 * g
    film = 0.47 + 0.09 * g + 0.14 * c + 0.07 * s
    if key in ("armour", "rib", "floor", "flange", "talon", "horn", "tooth", "mud"):
        chip = ramp(s + 0.8 * g + 0.48 * c, 0.31, 0.69)
        ring = bell(3.7 * sin(v * 4 + cos(3 * u) + 1.1 * c + 0.42 * g))
        shade += 0.49 * ring + 0.59 * chip - 0.79 * fracture - 0.64 * pores
        height += 0.61 * ring - 0.84 * fracture - 0.53 * chip - 0.46 * pores
        film += 0.046 - 0.11 * ring - 0.05 * chip
        if key in ("horn", "tooth", "talon"):
            if key != "talon":
                shade *= 0.27 + 0.89 * ramp(v, 0.24, 4.6)
            shade *= 1 + 0.13 * cos(v * 11 + 1.8 * cos(4 * u) + 1.6 * c) + 0.31 * c
            height += 0.87 * bell(2.6 * sin(17 * v + 1.8 * cos(3 * u) + 1.8 * c))
            film -= 0.12
        elif key in ("floor", "mud"):
            film += 0.1
    else:
        fibres = bell(3.6 * sin(17 * u + 2 * sin(4 * v) + 5 * c + 1.2 * g + 0.31 * s))
        shade += 0.32 * fibres - 0.61 * vein - 0.66 * pores
        height += 0.29 * fibres + 0.68 * vein - 0.56 * pores
        film -= 0.157 + 0.12 * vein - 0.053 * fibres
        if key == "side":
            ring_shadow = bell(2.7 * sin(5 * v + sin(4 * u) + c))
            shade *= 0.09 + 0.71 * ramp(sin(v * 0.5), 0.08, 0.87)
            shade *= 1 + 0.24 * cos(7 * u + 1.7 * c) + 0.22 * g - 0.38 * ring_shadow
            film += 0.053
    if key in ("armour", "rib", "flange"):
        # Worn edges appear in broken groups between deep growth furrows.
        ridges = bell(5 * sin(4 * v + 1.9 * c + 0.36 * g))
        raised = ridges * ramp(c + g + 0.48 * s, -0.11, 0.47)
        shade *= 0.75 + 0.25 * g + 1.84 * raised
        film += 0.08 - 0.23 * raised
        height += 0.57 * ridges
    if key == "horn":
        check = bell(14 * sin(22 * v + 4 * c + 1.1 * g + 0.43 * s)) * ramp(g + c, -0.13, 0.36)
        shade *= 1 - 0.62 * check
        height -= 1.21 * check
    metal = g * 0
    if key in ("iron", "ochre", "lens"):
        wear = ramp(s + g * 0.62 + c * 0.53, 0.16, 0.33)
        metal = wear if key == "ochre" else np.full_like(g, 0.86 if key == "iron" else 0.07)
        film = 0.39 + 0.13 * c - 0.17 * wear if key != "lens" else 0.135 + g * 0.07
        height *= 0.47 if key != "lens" else 0.09
        shade *= 0.98 - 0.51 * wear
    if key == "palate":
        # Mounds of papillae on the gripping face of the tongue.
        pits = ramp(0.87 * s + 0.47 * d + 0.5 * g, 0.23, 0.51)
        hills = ramp(g + 0.39 * s, 0.04, 0.38)
        shade = 0.94 + 0.33 * c + 0.27 * g + 0.24 * s - 0.41 * pits + 0.41 * hills - 0.39 * vein
        height = 0.75 * g + 0.23 * s + 1.9 * hills - 1.35 * pits + 0.67 * vein
        film = 0.39 + 0.08 * g - 0.16 * vein - 0.12 * pits
    if key == "spit":
        film = 0.103 + 0.086 * g
        height *= 0.23
    if key in ("pock", "mantle", "gut", "lip", "cord", "gristle", "artery"):
        boils = ramp(s * 0.36 + g + 0.18 * c, 0.14, 0.33)
        pit = ramp(s + 0.68 * d, 0.31, 0.54)
        height += 1.85 * boils - 1.95 * pit + 1.3 * g
        shade *= 0.93 + 0.45 * boils - 0.73 * pit + 0.39 * c
        film -= 0.14 * boils + 0.069 * pit
    albedo = shade[:, None].clip(0.12, 2.2) * base
    if key in lit:
        albedo, light, height, film = shell(key, u, v, c, g, s, d)
    h = height.reshape(1024, 1024)
    y, x = np.gradient(h)
    n = unit(np.stack((-x, -y, np.full_like(x, 0.68)), -1))
    maps = [png(albedo ** (1 / 2.2)), png(n * 0.5 + 0.5), png(np.column_stack((np.ones_like(g), film, metal)))]
    if key in lit:
        maps.append(png(light ** (1 / 2.2)))
    return maps


def material(model, key):
    data = model.data
    cache = out / "nest" / "maps"
    cache.mkdir(exist_ok=True, parents=True)
    if not (cache / (key + "0")).exists() or (cache / (key + "0")).stat().st_mtime < max(
        Path(__file__).stat().st_mtime, Path(__file__).with_name("nest_organs.py").stat().st_mtime
    ):
        for i, b in enumerate(surface(key)):
            (cache / (key + str(i))).write_bytes(b)
    textures = []
    for i in range(4 if key in lit else 3):
        textures.append(dict(index=len(data["textures"])))
        data["textures"].append(dict(source=len(data["images"])))
        data["images"].append(
            dict(bufferView=model.view((cache / (key + str(i))).read_bytes()), mimeType="image/png")
        )
    mat = dict(
        name=key,
        pbrMetallicRoughness=dict(baseColorTexture=textures[0], metallicRoughnessTexture=textures[2]),
        normalTexture=textures[1],
        extras=dict(close="flesh") if key == "side" else dict(keeps=1),
    )
    if key in lit:
        mat.update(emissiveTexture=textures[3], emissiveFactor=[1, 1, 1])
    return mat


def cardiac_weights(weights, points, faces):
    # Fine branches have sub-millimetre edges. A single weight step can move
    # an endpoint 2 mm. Unify only the weights across edges that would see
    # too much relative motion, keeping the vessel geometry intact.
    p = points.reshape(-1, 3)
    w = weights.reshape(-1, 4)[:, :3]
    a, b = faces.ravel(), np.roll(faces, 1, axis=1).ravel()
    lengths = np.linalg.norm(p[a] - p[b], axis=1)
    group = np.arange(len(p))
    # Differential travel at peak contraction, relative to the common lift.
    travel = np.array([[0, 0, 0], [0.29, 0.19, 0.32], [-0.29, 0.19, 0.32]])
    while True:
        quantized = np.rint(w * 255)
        quantized[np.arange(len(p)), w.argmax(1)] += 255 - quantized.sum(1)
        delta = quantized @ travel / 255
        excess = np.linalg.norm(delta[a] - delta[b], axis=1) > 0.83 * lengths
        if not np.any(excess):
            w[:] = quantized / 255
            return
        for i, j in zip(a[excess], b[excess]):
            if group[i] != group[j]:
                cluster = (group == group[i]) | (group == group[j])
                group[cluster] = group[i]
                w[cluster] = w[cluster].mean(0)


def sample(part, rate, proxy):
    n, m = part["grid"]
    a, b = max(3, round(n * rate)), max(6, round(m * rate))
    if proxy:
        a, b = (24, 64) if part.name == "mantle" else ((4, 40) if part.name == "sole" else (7, 10))
    p = read(part.data.vertices, "co", 3).reshape(n + 1, m + 1, 3)
    p = p[np.rint(np.linspace(0, n, a + 1)).astype(int)][:, np.rint(np.linspace(0, m, b + 1)).astype(int)]
    p = p[:, :, [0, 2, 1]] * np.array([-1.0, 1.0, 1.0])
    key = part.data.materials[0].name
    d, e = np.gradient(p, axis=(0, 1))
    norm = np.cross(e, d)
    norm[:, 0] = norm[:, -1] = norm[:, 0] + norm[:, -1]
    norm = unit(norm)
    tiny = (norm**2).sum(2) < 0.5
    norm[tiny] = np.where(np.indices(tiny.shape)[0][:, :, None] < a / 2, norm[1], norm[-2])[tiny]
    f = nest.grid(a, b)[:, [0, 1, 2, 2, 3, 0]].reshape(-1, 3)
    if part.name == "mantle":
        norm = -norm
        f = f[:, ::-1]
    name = part["moves"]
    weight = ramp(p[:, :, 1], 0.18, 8.1) if name == "lung" else np.ones_like(tiny, float)
    if name.startswith("valve") and part.name.split(".")[0] in ("valve", "hinge", "jaw"):
        weight = 1 - ramp(abs(p[:, :, 0]), 4.11, 9.0)
    if name == "lung" and np.ptp(p[:, :, 1]) < 1.25:
        weight[:] = ramp(np.mean(p[:, :, 1]), 0.18, 8.1)
    wt = np.stack((weight, 1 - weight, weight * 0, weight * 0), -1)
    j = np.zeros_like(wt, dtype=np.uint8)
    j[:, :, 0] = list(pivot).index(name)
    if name == "pump":
        side = ramp(p[:, :, 0], -1.9, 1.9)
        pulse = ramp(p[:, :, 1], 0.25, 2.1) * ramp(p[:, :, 1], 5.3, 3.69)
        wt[:, :, :3] = np.stack([1 - pulse, (1 - side) * pulse, side * pulse], -1)
        if part.name.startswith("coronary"):
            cardiac_weights(wt, p, f)
        j[:, :, 1] = list(pivot).index("left")
        j[:, :, 2] = list(pivot).index("right")
    if name.startswith("valve"):
        # Byte weights over the full travel would jump by 13 mm. Interpolate
        # only within the two adjacent stations of the retracting fold.
        station = (1 - weight) * stations
        lo = np.minimum(stations - 1, station.astype(int))
        j[:, :, 0] += lo.astype(np.uint8)
        j[:, :, 1] = j[:, :, 0] + 1
        wt[:, :, 1] = station - lo
        wt[:, :, 0] = 1 - wt[:, :, 1]
    # U winds around, V follows the growth rings. Count repeats by actual length.
    along = np.linalg.norm(np.diff(p, axis=0), axis=2).sum(0).mean()
    around = np.linalg.norm(np.diff(p, axis=1), axis=2).sum(1).max()
    if key in ("tooth", "horn", "side"):
        along = 1
    if key == "side":
        around = 6.1
    if part.name == "sole":
        uv = p[:, :, [0, 2]] / 0.82
    else:
        v, u = np.indices(p.shape[:2], dtype=float)
        uv = np.stack((u / b * max(1, round(around / 1.18)), v / a * max(1, round(along / 1.12))), -1)
    if key in lit:
        uv = np.stack((u / b, 0.006 + 0.988 * v / a), -1)
    if key in ("horn", "tooth"):
        uv[:, :, 1] = 0.006 + 0.987 * uv[:, :, 1]
    attrs = [arr.reshape(-1, arr.shape[-1]) for arr in [p * flip, norm * flip, uv, j, wt]]
    tri = attrs[0][f]
    cross = np.cross(tri[:, 1] - tri[:, 0], tri[:, 2] - tri[:, 0])
    f = f[(cross**2).sum(1) > 1e-16]
    return key, attrs, f


def export(parts, goal, kind, rig=motion, resample=sample, finish=material):
    proxy = kind == "nest-hull"
    model = Model.__new__(Model)
    model.binary = bytearray()
    prim = []
    data = model.data = dict(
        asset=dict(version="2.0"),
        buffers=[{}],
        bufferViews=[],
        accessors=[],
        nodes=[dict(mesh=0, name=kind)],
        meshes=[dict(primitives=prim)],
        scenes=[dict(nodes=[0])],
        scene=0,
        materials=[],
        images=[],
        textures=[],
    )
    rig(model)
    groups = defaultdict(list)
    total = sum(len(part.data.polygons) * 2 for part in parts)
    scale = min(1, np.sqrt(goal / total))
    for part in parts:
        if proxy and not (part["solid"] or part.name.startswith(("valve", "jaw", "brow."))):
            continue
        key, attrs, f = resample(part, scale, proxy)
        groups["proxy" if proxy else key].append((attrs, f))
    count = 0

    def accessor(arr, tag, code):
        vals = dict(
            bufferView=model.view(arr.astype({5126: "<f4", 5125: "<u4", 5121: "u1"}[code]).tobytes()),
            componentType=code,
            count=len(arr),
            type=tag,
        )
        if tag == "VEC3":
            vals.update(min=arr.min(0).tolist(), max=arr.max(0).tolist())
        data["accessors"].append(vals)
        return len(data["accessors"]) - 1

    for key, group in groups.items():
        at = len(data["materials"])
        data["materials"].append(dict(name="proxy") if proxy else finish(model, key))
        p, n, uv, j, w = [np.concatenate(h) for h in zip(*(a for a, f in group))]
        offset = np.cumsum([0] + [len(a[0]) for a, f in group])
        f = np.vstack([faces + i for (_, faces), i in zip(group, offset)])
        count += len(f)
        attr = dict(POSITION=accessor(p, "VEC3", 5126), NORMAL=accessor(n, "VEC3", 5126))
        if not proxy:
            attr.update(TEXCOORD_0=accessor(uv, "VEC2", 5126))
        attr.update(JOINTS_0=accessor(j, "VEC4", 5121), WEIGHTS_0=accessor(w, "VEC4", 5126))
        prim.append(dict(attributes=attr, indices=accessor(f.ravel(), "SCALAR", 5125), material=at))
    print(kind, count, "triangles", len(groups), "materials", flush=True)
    model.save(out / (kind + ".glb"))


if __name__ == "__main__":
    goal = int(sys.argv[-1])
    parts = nest.grow(1) if not bpy.data.filepath else sorted(bpy.context.scene.objects, key=lambda o: o.name)
    for name in ("nest-hull", "nest"):
        export(parts, goal, name)
