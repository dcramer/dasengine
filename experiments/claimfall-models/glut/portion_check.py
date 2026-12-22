"""Measure projected mantle colour and show true outlines of exported meshes."""

import sys
from pathlib import Path
import subprocess

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).parent))
from glb import Model
from carve import np
from _patina import triangles

name, dest = sys.argv[-2:]
dest = Path(dest)


def read(name):
    model = Model(Path("target/glut") / (name + ".glb"))
    faces = []
    fields = []
    for prim in model.data["meshes"][0]["primitives"]:
        a = prim["attributes"]
        mat = model.data["materials"][prim["material"]]
        acc = model.data["accessors"][prim["indices"]]
        v = model.data["bufferViews"][acc["bufferView"]]
        idx = np.frombuffer(
            model.binary,
            "<u4" if acc["componentType"] == 5125 else "<u2",
            acc["count"],
            v.get("byteOffset", 0) + acc.get("byteOffset", 0),
        ).reshape(-1, 3)
        p = model.array(a["POSITION"]) * [-1, 1, -1]
        assert np.isfinite(p).all() and np.allclose(model.array(a["WEIGHTS_0"]).sum(axis=1), 1)
        faces.append(p[idx])
        fields.append(np.full(len(idx), mat["name"] == "side"))
        if name != "nipper" and "normalTexture" in mat:
            assert (mat["name"] == "side") == ("keeps" not in mat.get("extras", {}))
    return np.concatenate(faces), np.concatenate(fields)


def view(f, mask, eye):
    d = np.array(eye) / np.linalg.norm(eye)
    h = np.cross([0, 1, 0], d)
    h /= np.linalg.norm(h)
    uv = f @ np.array([h, -np.cross(d, h)]).T
    z = f @ d
    uv -= uv.min(axis=(0, 1))
    width = 416
    uv = uv * ((width - 3) / uv.max()) + 1
    buffer = np.full((2, width * width), -np.inf)
    for pixels, i, w in triangles(uv, width):
        np.maximum.at(buffer, (mask[i].astype(int), pixels), np.einsum("ij,ij->i", z[i], w))
    visible = np.isfinite(buffer).any(axis=0)
    print("tint", eye, round(100 * (buffer[1] > buffer[0]).sum() / visible.sum(), 2))
    return np.where(visible, 0, 255).astype("u1").reshape(width, width)


f, mask = read(name)
print("bounds", f.min((0, 1)), f.max((0, 1)))
sheet = np.hstack([view(f, mask, d) for d in [(-0.43, 0.8, -0.418), (0.59, 0.34, -0.73), (1, 0.08, 0)]])
subprocess.run(
    [
        "convert",
        "-size",
        f"{sheet.shape[1]}x{sheet.shape[0]}",
        "-depth",
        "8",
        "gray:-",
        "-resize",
        "690x",
        "-bordercolor",
        "white",
        "-border",
        "6",
        dest / "black.png",
    ],
    input=sheet.tobytes(),
    check=True,
)

# Hit the actual front surface along each sightline before placing the camera.
from mathutils.bvhtree import BVHTree

rays = {
    "needler-2": [
        ((0.052, 1.871, -0.444), (0.41, 0.14, -1)),
        ((-0.132, 2.09, 0.631), (-0.24, 1, 0.36)),
        ((0.43, 0.22, -0.49), (0.98, 0.26, -0.5)),
    ],
    "nibbler": [
        ((0.154, 0.49, -0.57), (0.45, 0.23, -1)),
        ((-0.36, 0.24, -0.89), (-0.29, 0.08, -1)),
        ((0.31, 0.81, 0.12), (0.61, 1, -0.24)),
    ],
    "drifter": [
        ((0.54, 3.79, -2.76), (0.49, 0.09, -1)),
        ((3.26, 5.63, -1.11), (1, 0.13, -0.32)),
        ((1.96, 1.27, -1.1), (0.58, 0.19, -1)),
    ],
    "matron": [
        ((0.125, 2.26, -1.14), (0.41, 0.14, -1)),
        ((0.44, 1.24, -0.809), (0.27, -0.14, -1)),
        ((1.26, 0.22, -1.39), (0.63, 0.26, -1)),
        ((1.391, 2.512, -1.814), (1, 0.17, -0.39)),
    ],
    "popper": [
        ((0.07, 0.36, -0.64), (0.22, 0.15, -1)),
        ((0.423, 0.659, 0.128), (1, 0.32, 0.09)),
        ((0.21, 0.84, -0.02), (0.07, 1, -0.26)),
        ((0.262, 0.817, 0.522), (0.63, 0.45, 1)),
    ],
}
mesh = BVHTree.FromPolygons(f.reshape(-1, 3), np.arange(f.size // 3).reshape(-1, 3), all_triangles=True)
with (dest / "cameras").open("w") as output:
    for c, d in rays[name]:
        d = d / np.linalg.norm(d)
        point = mesh.ray_cast(c + d * 12, -d)[0]
        if point is None:
            point = c
            print("Miss", c)
        eye = np.array(point) + d * 0.5
        print(*eye, *point, file=output)
        print("camera", eye, mesh.ray_cast(eye, -d)[3])
