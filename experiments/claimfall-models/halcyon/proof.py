"""Geometric proofs of tint coverage. Run after sampling, in Blender's Python.
Only the GLB's actual 'keeps' flags decide what takes colour. This is a value
study with flat pigments and a single light, independent of the engine pictures."""

import json
import struct
import sys
import subprocess
from pathlib import Path
import numpy as np

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from form import palette, out

walker = "strider" in sys.argv
heavy = "bulwark" in sys.argv
air = "kite" in sys.argv
hall = "threshold" in sys.argv
if hall:
    import chapel
model = "threshold" if hall else "kite" if air else "bulwark" if heavy else "strider" if walker else "duelist"
theatre = sys.argv[-2] in ("duelist-3", "tubes", "duelist-2", "spindle-2")
portion = theatre or sys.argv[-2] in ("votive", "sanctum", "spindle", "still")
if portion:
    import chapel

    model = sys.argv[-2]
    if theatre:
        sys.path.insert(0, str(Path(__file__).parent / "opera"))
        if model == "duelist-3":
            sys.path.insert(0, str(Path(__file__).parent / "remnant"))
            import defence as kiln
        elif model == "tubes":
            sys.path.insert(0, str(Path(__file__).parent / "attic"))
            import stock as kiln
        else:
            import kiln
    height, span = {
        "tubes": (1.10, 2.72),
        "duelist-3": (1.1, 2.95),
        "duelist-2": (1.25, 2.8),
        "spindle-2": (6.5, 13),
        "votive": (0.93, 1.2),
        "sanctum": (10, 37),
        "spindle": (6.5, 13),
        "still": (5.5, 15),
    }[model]
root = out / model / sys.argv[-1]
root.mkdir(exist_ok=True, parents=True)
with (out / f"{model}.glb").open("rb") as f:
    f.seek(12)
    length, kind = struct.unpack("<II", f.read(8))
    meta = json.loads(f.read(length))
    f.seek(8, 1)
    buf = f.read()


def read(id):
    a = meta["accessors"][id]
    v = meta["bufferViews"][a["bufferView"]]
    w = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}[a["type"]]
    dtype = {5121: "u1", 5123: "<u2", 5125: "<u4", 5126: "<f"}[a["componentType"]]
    return np.frombuffer(
        buf, dtype, count=w * a["count"], offset=v.get("byteOffset", 0) + a.get("byteOffset", 0)
    ).reshape(-1, w)


def projection(az, el, distance, size):
    a, e = np.deg2rad([az, el])
    c, s = np.cos(a), np.sin(a)
    r, h = np.cos(e), np.sin(e)
    basis = np.array([[c, 0, s], [s * h, -r, -c * h], [s * r, h, -c * r]])
    depth = np.full(size * size, -np.inf)
    paper = np.zeros((size * size, 4))
    for prim in meta["meshes"][0]["primitives"]:
        mat = meta["materials"][prim["material"]]
        key = mat["name"].split()[-1].split(".")[0]
        tint = not mat.get("extras", {}).get("keeps")
        if sys.argv[-1] != "outline":
            assert tint == (key in kiln.tint if theatre else key == "side"), (
                f"Unexpected tint for {key}. Check art.keeps before export."
            )
        ink = np.array(list(bytes.fromhex(palette[key]))) / 255.0
        idx = read(prim["indices"]).reshape(-1, 3)
        p = read(prim["attributes"]["POSITION"]) * [-1, 1, -1] - [
            0,
            height if portion else 6.7 if hall else 0 if air else 2 if heavy else 1.5 if walker else 1.1,
            0 if portion else -0.12,
        ]
        q = p @ basis.T
        px = size * 0.5 + (q[:, :2] * 1440 / (2 * np.tan(0.45))) / (distance - q[:, 2:])
        tri = px[idx]
        lo = np.maximum(np.ceil(tri.min(1)).astype(int), 0)
        hi = np.minimum(np.floor(tri.max(1)).astype(int), size - 1)
        dx, dy = np.maximum(hi + 1 - lo, 0).T
        lengths = dx * dy
        face = np.repeat(np.arange(len(idx)), lengths)
        if not len(face):
            continue
        offset = np.arange(len(face)) - (np.cumsum(lengths) - lengths)[face]
        ix = lo[face, 0] + offset % dx[face]
        iy = lo[face, 1] + offset // dx[face]
        a, b, c = tri[face].transpose(1, 0, 2)
        x, y = (b - a).T
        u, v = (c - a).T
        det = x * v - y * u
        s, t = ix - a[:, 0], iy - a[:, 1]
        w1, w2 = (s * v - t * u) / np.where(det == 0, 1, det), (x * t - y * s) / np.where(det == 0, 1, det)
        ok = (det != 0) & (w1 >= 0) & (w2 >= 0) & (w1 + w2 <= 1)
        weights = np.stack([1 - w1 - w2, w1, w2], axis=1)[ok]
        ids = idx[face[ok]]
        z = (weights * q[ids, 2]).sum(1)
        pixel = (iy * size + ix)[ok]
        np.maximum.at(depth, pixel, z)
        wins = depth[pixel] == z
        normal = read(prim["attributes"]["NORMAL"]) * [-1, 1, -1]
        lit = 0.54 + 0.54 * np.maximum(0, normal @ np.array([0.41, 0.65, -0.64]))
        shade = (lit[ids] * weights).sum(1)[wins]
        paper[pixel[wins], :3] = shade[:, None] * ink
        paper[pixel[wins], 3] = tint
    print(
        "At", distance, "m side fields occupy", round(100 * paper[:, 3].sum() / np.isfinite(depth).sum(), 1), "%"
    )
    return paper.reshape(size, size, 4), np.isfinite(depth).reshape(size, size, 1)


def save(name, buf):
    h, w = buf.shape[:2]
    subprocess.run(
        ["convert", "-size", f"{w}x{h}", "-depth", "8", "rgb:-", str(root / name)],
        check=True,
        input=(np.clip(buf, 0, 1) * 255).astype("u1").tobytes(),
    )


p, seen = projection(
    18,
    48,
    60,
    1024
    if portion and model == "sanctum"
    else 530
    if portion
    else 660
    if hall
    else 320
    if air
    else 176
    if heavy
    else 112
    if walker
    else 84,
)


def side(rgb):
    return np.where(seen, p[:, :, :3] * np.where(p[:, :, 3:] > 0, rgb, 1), 0.15)


save(
    "60m.png",
    np.hstack([side(c) for c in ((0.19, 0.46, 1), (1, 0.14, 0.13), (0.11, 0.86, 0.78), (1, 0.91, 0.11))]),
)
p, seen = (
    projection(25, 28, span * 3, 768)
    if portion
    else projection(25, 28, 51, 804)
    if hall
    else projection(22, -57, 41, 440)
    if air
    else projection(25, 14, 24 if heavy else 15 if walker else 11, 440)
)
grey = (p[:, :, :3] @ [0.213, 0.715, 0.072])[:, :, None]
save("values.png", np.repeat(np.hstack([1.0 - seen, np.where(seen, grey, 0.93)]), 3, axis=2))


def check_pose():
    """Evaluate the exported lunge or step from its first GLB sample."""
    from mathutils import Matrix, Quaternion

    nodes = meta["nodes"]
    rig = meta["skins"][0]
    names = [nodes[i]["name"] for i in rig["joints"]]
    bind = read(rig["inverseBindMatrices"]).reshape(-1, 4, 4).transpose(0, 2, 1)
    take = next(a for a in meta["animations"] if a["name"] == ("step" if walker else "lunge"))
    pose = [node.copy() for node in nodes]
    for ch in take["channels"]:
        target = ch["target"]
        pose[target["node"]][target["path"]] = read(take["samplers"][ch["sampler"]]["output"])[0]
    parent = {child: i for i, node in enumerate(nodes) for child in node.get("children", [])}

    def world(i):
        node = pose[i]
        x, y, z, w = node.get("rotation", (0, 0, 0, 1))
        local = (
            Matrix.Translation(node.get("translation", (0, 0, 0))) @ Quaternion((w, x, y, z)).to_matrix().to_4x4()
        )
        return world(parent[i]) @ local if i in parent else local

    flip = np.diag([-1, 1, -1, 1])
    m = flip @ np.array([world(i) for i in rig["joints"]]) @ bind @ flip
    floor = {}
    used = set()
    for prim in meta["meshes"][0]["primitives"]:
        a = prim["attributes"]
        p = read(a["POSITION"]) * [-1, 1, -1]
        joints = read(a["JOINTS_0"])
        weights = read(a["WEIGHTS_0"])
        assert np.max(abs(weights.sum(1) - 1)) < 1.0e-5
        active = {names[j] for j in np.unique(joints[weights > 0])}
        used.update(active)
        key = meta["materials"][prim["material"]]["name"].split()[-1].split(".")[0]
        if not walker and key in ("rim", "blade"):
            assert active == {"blade.l", "blade.r"}, f"Split the light from the bracer on {key}."
        else:
            assert all(not name.startswith("blade.") for name in active), f"Hardware attached to blade on {key}."
        transformed = np.einsum(
            "nij,nj->ni", np.einsum("nqij,nq->nij", m[joints], weights), np.c_[p, np.ones(len(p))]
        )
        for i in np.unique(joints[weights > 0]):
            ys = transformed[(joints == i).any(1), 1]
            floor[names[i]] = min(floor.get(names[i], 10.0), ys.min())
    print("Weighted joints", len(used), "parents without direct bindings", sorted(set(names) - used))
    if walker:
        assert set(names) - used == {"base", "stage"}, "Check the attachment of all moving parts."
        for name in ("knee.fore.l", "knee.aft.r"):
            assert abs(floor[name]) < 0.001, f"Seat {name} on the ground."
        for name in ("knee.fore.r", "knee.aft.l"):
            assert floor[name] > 0.2, f"Lift {name} clear in the step."
        take = next(a for a in meta["animations"] if a["name"] == "straighten")
        animated = set()
        for channel in take["channels"]:
            target = channel["target"]
            name = nodes[target["node"]]["name"]
            sampler = take["samplers"][channel["sampler"]]
            samples = read(sampler["output"])
            if np.max(abs(samples - samples[0])) < 1.0e-4:
                continue
            assert np.max(abs(samples[-1] - samples[0])) < 1.0e-4, f"Return {name} to rest."
            animated.add((name, target["path"]))
        print("After blink", sorted(animated))
        assert animated == {("eye", "translation"), ("plume", "rotation"), ("pennon", "rotation")}, (
            "Check animation channels."
        )
    for name in sorted(floor):
        if name.startswith(("inner", "outer", "foot", "blade", "sash", "knee", "pennon")):
            print("Step" if walker else "Lunge", name, "lowest point", round(floor[name] * 1000, 2), "mm")


if not (heavy or air or hall or portion):
    check_pose()


def density():
    """Measure individual pieces too. Tiny fittings share the whole UV square
    and can make a material average much higher than the largest part gets.
    """
    for prim in meta["meshes"][0]["primitives"]:
        key = meta["materials"][prim["material"]]["name"].split()[-1].split(".")[0]
        coords = prim["attributes"]
        pos = read(coords["POSITION"])
        uv = read(coords["TEXCOORD_0"])
        assert np.max(np.abs(uv)) <= 4.0, f"Centre {key} repeats within DAS1 UV reach before shipping."
        index = read(prim["indices"]).reshape(-1, 3)
        # Join vertices split at a UV seam before finding connected pieces.
        _, group = np.unique(pos, axis=0, return_inverse=True)
        group = group.ravel()
        faces = group[index]
        roots = np.arange(len(pos))
        while True:
            edges = roots[faces]
            old = roots.copy()
            np.minimum.at(roots, edges, edges.min(axis=1, keepdims=True))
            roots = roots[roots]
            if np.array_equal(old, roots):
                break
        pieces = roots[faces[:, 0]]
        a, b, c = pos[index].transpose(1, 0, 2)
        area = np.bincount(pieces, np.linalg.norm(np.cross(b - a, c - a), axis=1))
        a, b, c = uv[index].transpose(1, 0, 2)
        x, y = (b - a).T
        s, t = (c - a).T
        cover = np.bincount(pieces, abs(x * t - y * s))
        i = area.argmax()
        print("Largest", key, round(1024 * np.sqrt(cover[i] / area[i])), "px/m")


density()
