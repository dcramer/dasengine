"""Check the exported material boundaries, rig and projected side area in Blender's Python."""

import json
import os
from pathlib import Path
import struct
import subprocess
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from carve import np
from _patina import triangles

model = os.environ.get("GLUT_MODEL", "nipper")
folder = Path("target/glut") / model / sys.argv[-1]
folder.mkdir(parents=True, exist_ok=True)


def read_glb(name):
    with open(Path("target/glut") / (name + ".glb"), "rb") as file:
        file.seek(12)
        length, _ = struct.unpack("<II", file.read(8))
        data = json.loads(file.read(length))
        file.read(8)
        return data, file.read()


def array(index):
    a = data["accessors"][index]
    b = data["bufferViews"][a["bufferView"]]
    kind = {5121: "u1", 5123: "<u2", 5125: "<u4", 5126: "<f4"}[a["componentType"]]
    size = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}[a["type"]]
    assert "byteStride" not in b
    return np.frombuffer(blob, kind, a["count"] * size, b.get("byteOffset", 0) + a.get("byteOffset", 0)).reshape(
        -1, size
    )


def clearance(blades):
    """Check the actual reduced cutting faces in the authoring poses."""
    import hunger_rig as rig

    geometry = {k: np.vstack(parts) for k, parts in blades.items()}
    tree = rig.skeleton()
    for clip, count in [("stand", 96), ("walk", 72), ("sweep", 54), ("charge", 24)]:
        floor = gap = 10
        for i in range(count + 1):
            matrices = rig.pose(clip, i / count, tree)
            unturn = matrices["shoulders"].inverted()
            half = {}
            for key, p in geometry.items():
                m = matrices[key]
                floor = min(floor, (p @ np.array(m[1][:3])).min() + m[1][3])
                across = (unturn @ m)[0]
                side = 1 if key.endswith(".r") else -1
                half[key] = ((p @ np.array(across[:3]) + across[3]) * side).min()
            gap = min(gap, half["great.l"] + half["great.r"], half["small.l"] + half["small.r"])
        print(
            clip, "tusk clearance above ground", round(float(floor), 3), "m, across chest", round(float(gap), 3), "m"
        )


def inspect(creature):
    regions, sides = [], []
    sails = []
    mouth = {}
    footprints = {}
    blades = {}
    width = (
        int(os.environ.get("GLUT_WIDTH", 1024)) if creature == model and model in ("old-hunger", "skimmer") else 1024
    )
    if creature == "old-hunger":
        assert {a["name"] for a in data["animations"]} == {"walk", "stand", "sweep", "charge"}
        assert [m["name"] for m in data["materials"] if "emissiveTexture" in m] == ["eyes"]
        for channel in data["skins"][0]["joints"]:
            if data["nodes"][channel]["name"].startswith("foot."):
                print("Planted joint", data["nodes"][channel]["name"])
    for image in data["images"]:
        b = data["bufferViews"][image["bufferView"]]
        assert image["mimeType"] == "image/png"
        assert struct.unpack_from(">II", blob, b.get("byteOffset", 0) + 16) == (width, width), image["name"]
    print(len(data["images"]), "embedded images at", width, "square")
    if creature == "skimmer":
        assert {a["name"] for a in data["animations"]} == {"hover", "flight", "throw"}
        assert {m["name"] for m in data["materials"] if not m.get("extras", {}).get("keeps")} == {"web.l", "web.r"}
    if creature == "needler":
        fields = {m["name"] for m in data["materials"] if not m.get("extras", {}).get("keeps")}
        assert fields == {"webhood.l", "webhood.r", "webventral", "websternum"}, fields
        assert [m["name"] for m in data["materials"] if "emissiveTexture" in m] == ["eyes"]
    bones = data["skins"][0]["joints"]
    used = set()
    for prim in data["meshes"][0]["primitives"]:
        attr = prim["attributes"]
        mat = data["materials"][prim["material"]]
        field = mat["name"] == "side" if creature == "nest" else mat["name"].startswith("web")
        assert field == (not mat.get("extras", {}).get("keeps")), mat["name"]
        assert "normalTexture" in mat
        for name in ["POSITION", "NORMAL", "WEIGHTS_0", "TEXCOORD_0"]:
            assert np.isfinite(array(attr[name])).all(), (mat["name"], name)
        w, j = array(attr["WEIGHTS_0"]), array(attr["JOINTS_0"])
        assert w.min() >= 0 and np.allclose(w.sum(1), 1) and j.max() < len(bones)
        used.update(j[w > 0].tolist())
        p = array(attr["POSITION"])
        face = array(prim["indices"]).reshape(-1, 3)
        if creature == "old-hunger":
            if mat["name"].startswith("ivory."):
                for i in np.unique(j[w > 0]):
                    bone = data["nodes"][bones[i]]["name"]
                    chosen = p[j[np.arange(len(j)), w.argmax(1)] == i]
                    blades.setdefault(bone, []).append(chosen * [-1, 1, -1])
            sole = p[:, 1] < 0.075
            if sole.any():
                assert np.allclose(w[sole].max(1), 1), "A sole point is shared with the shin"
                for i in np.unique(j[sole][w[sole] > 0]):
                    name = data["nodes"][bones[i]]["name"]
                    assert name.startswith("foot."), mat["name"]
                    footprints.setdefault(name, []).append(p[sole & (j[np.arange(len(j)), w.argmax(1)] == i)])
        if creature == "skimmer" and mat["name"].startswith(("sail", "web")):
            sails.append((p, j, w, face))
        if creature == "skimmer" and mat["name"] in ("talons", "feathers"):
            key = "head" if mat["name"] == "talons" else "jaw"
            joint = [data["nodes"][b]["name"] for b in bones].index(key)
            use = ((j == joint) & (w == 1)).any(axis=1)
            chosen = face[use[face].all(axis=1)]
            assert len(chosen)
            ids, local = np.unique(chosen, return_inverse=True)
            mouth[key] = (p[ids] * [-1, 1, -1], local.reshape(-1, 3))
        regions.append(p[face])
        pink = creature == "nest" and mat["name"] in {
            "mantle",
            "palate",
            "cord",
            "gut",
            "bladder",
            "lip",
            "hide",
            "gristle",
            "lining",
            "nerve",
            "crease",
        }
        sides.append(np.full(len(face), 2 if pink else int(field)))
    if creature == "old-hunger":
        if len(blades) == 4:
            clearance(blades)
        assert len(footprints) == 4
        for key, points in sorted(footprints.items()):
            contact = np.concatenate(points)
            low = contact[:, 1].min()
            floor = contact[contact[:, 1] <= low + 0.005]
            assert -0.00001 <= low <= 0.003 and min(np.ptp(floor, axis=0)[[0, 2]]) > 0.5, key
            print(key, "low mm", round(float(low * 1000), 2), "span in bottom 5 mm", np.ptp(floor, axis=0).round(3))
    if creature == "skimmer":
        import flex

        flex.inspect(sails, [data["nodes"][b]["name"] for b in bones], mouth)
    parents = [data["nodes"][b]["name"] for i, b in enumerate(bones) if i not in used]
    print("Unweighted parents:", parents)
    if creature == "needler":
        assert set(parents) == {"stage", "base"}
        assert sum(data["nodes"][b]["name"].startswith("coil") for b in bones) >= 8
    print("Weighted joints:", len(used), "surfaces:", len(regions), "triangles:", sum(map(len, regions)))
    return np.concatenate(regions) * [-1, 1, -1], np.concatenate(sides)


def coverage(faces, web, yaw, elevation):
    # Orthographic area from the actual tessellation, excluding self-occlusion.
    c, s = np.cos(yaw), np.sin(yaw)
    x, y, z = faces.transpose(2, 0, 1)
    along = z * c - x * s
    up = y * np.cos(elevation) - along * np.sin(elevation)
    depth = y * np.sin(elevation) + along * np.cos(elevation)
    width = 864
    uv = np.stack((x * c + z * s, -up), axis=2)
    uv = (uv - (uv.max((0, 1)) + uv.min((0, 1))) / 2) * (
        23 if model == "nest" else 51 if model in ("old-hunger", "skimmer") else 285
    ) + width / 2
    assert uv.min() > 0 and uv.max() < width, "Reduce the scale to fit the whole silhouette."
    buffer = np.full((3, width**2), -np.inf)
    for pixels, i, w in triangles(uv, width):
        np.maximum.at(buffer, (web[i].astype(int), pixels), np.einsum("ij,ij->i", depth[i], w))
    visible = np.isfinite(buffer).any(axis=0)
    materials = buffer[:, visible].argmax(axis=0)
    fraction = np.mean(materials == 1)
    if np.any(materials == 2):
        print("Pink flesh", round(np.mean(materials == 2) * 100, 2), "%")
    print(
        "Yaw",
        round(np.degrees(yaw)),
        "elevation",
        round(np.degrees(elevation)),
        "side area",
        round(100 * fraction, 2),
        "%",
    )
    return np.where(visible, 0, 255).astype("u1").reshape(width, width)


data, blob = read_glb(model)
faces, web = inspect(model)
coverage(faces, web, 2.28, np.arcsin(0.8))
sheet = np.hstack([coverage(faces, web, np.deg2rad(angle), np.deg2rad(12)) for angle in [143, 90, 32]])
if model == "nest":
    for angle, elevation in [(75, 34), (180, 53), (161, 10), (0, 89)]:
        coverage(faces, web, np.radians(angle), np.radians(elevation))
    adjacent = []
    for name in ("nipper", "needler", "old-hunger", "skimmer"):
        data, blob = read_glb(name)
        v, field = inspect(name)
        silhouette = coverage(v, field, np.deg2rad(143), np.deg2rad(12))
        keep = (silhouette == 0).any(0)
        floor = np.flatnonzero((silhouette == 0).any(1))[-1]
        adjacent.append(np.roll(silhouette[:, keep], 532 - floor, axis=0))
    view = sheet[:, :864]
    adjacent.append(np.roll(view, 532 - np.flatnonzero((view == 0).any(1))[-1], axis=0))
    sheet = np.hstack([np.pad(a, ((0, 0), (14, 14)), constant_values=255) for a in adjacent])
if model in ("needler", "old-hunger", "skimmer"):
    data, blob = read_glb("nipper")
    small, field = inspect("nipper")
    neighbour = coverage(small, field, np.deg2rad(143), np.deg2rad(12))

    def lowest(a):
        return np.flatnonzero((a == 0).any(axis=1))[-1]

    def crop(a):
        c = np.flatnonzero((a == 0).any(axis=0))
        return a[:, max(0, c[0] - 38) : c[-1] + 39]

    if model in ("old-hunger", "skimmer"):
        data, blob = read_glb("needler")
        snake, field = inspect("needler")
        taller = coverage(snake, field, np.deg2rad(143), np.deg2rad(12))
        neighbour = np.hstack([crop(np.roll(neighbour, lowest(taller) - lowest(neighbour), axis=0)), crop(taller)])
        if model == "skimmer":
            data, blob = read_glb("old-hunger")
            giant, field = inspect("old-hunger")
            heavy = coverage(giant, field, np.deg2rad(143), np.deg2rad(12))
            neighbour = np.hstack([crop(np.roll(neighbour, lowest(heavy) - lowest(neighbour), axis=0)), crop(heavy)])
            below = coverage(faces, web, np.pi, np.deg2rad(-75))
            sheet = np.hstack([sheet, below])
        sheet = np.hstack([crop(v) for v in np.hsplit(sheet, 4 if model == "skimmer" else 3)])
    line = max(lowest(neighbour), lowest(sheet))
    sheet = np.hstack(
        [np.roll(neighbour, line - lowest(neighbour), axis=0), np.roll(sheet, line - lowest(sheet), axis=0)]
    )
subprocess.run(
    [
        "convert",
        "-size",
        f"{sheet.shape[1]}x{sheet.shape[0]}",
        "-depth",
        "8",
        "gray:-",
        "-trim",
        "+repage",
        "-resize",
        "1280x"
        if model in ("skimmer", "nest")
        else "1056x"
        if model == "old-hunger"
        else "780x"
        if model == "needler"
        else "550x",
        "-bordercolor",
        "white",
        "-border",
        "12",
        folder / "black.png",
    ],
    input=sheet.tobytes(),
    check=True,
)
subprocess.run(["convert", folder / "front.png", "-colorspace", "gray", folder / "grey.png"], check=True)
subprocess.run(
    [
        "convert",
        folder
        / (
            "outside.png"
            if model == "nest"
            else "lice.png"
            if model == "old-hunger"
            else "tail.png"
            if model == "skimmer"
            else "scythe.png"
        ),
        "-gravity",
        "center",
        "-crop",
        "220x220+100+40" if model == "old-hunger" else "240x240-220+30" if model == "nest" else "220x220+0+0",
        "+repage",
        folder / "piece.png",
    ],
    check=True,
)
