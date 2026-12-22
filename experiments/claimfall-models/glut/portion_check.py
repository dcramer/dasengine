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
