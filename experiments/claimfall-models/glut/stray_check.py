"""Fit inspection cameras to the exported stray and measure visible side fields."""

import sys
from pathlib import Path

import numpy as np
from glb import Model
from PIL import Image

dest = Path("target/glut/nipper-2") / sys.argv[1]
model = Model(dest.parent.with_suffix(".glb"))
data = model.data
faces = []
keys = []
for p in data["meshes"][0]["primitives"]:
    pos = model.array(p["attributes"]["POSITION"]) * np.array([-1, 1, -1], "f")
    acc = data["accessors"][p["indices"]]
    ix = np.frombuffer(
        model.binary,
        "<u4" if acc["componentType"] == 5125 else "<u2",
        acc["count"],
        data["bufferViews"][acc["bufferView"]]["byteOffset"],
    ).reshape(-1, 3)
    faces.append(pos[ix])
    mat = data["materials"][p["material"]]
    use = mat["name"].startswith("web") or mat["name"] == "side"
    assert use == ("keeps" not in mat.get("extras", {}))
    keys.append(np.full(len(ix), use))
faces = np.concatenate(faces)
keys = np.concatenate(keys)
print("bounds", faces.min((0, 1)), faces.max((0, 1)))


def unit(x):
    return np.array(x) / np.linalg.norm(x)


def project(d):
    h = unit(np.cross([0, 1, 0], d))
    return (
        faces.reshape(-1, 3) @ np.stack([h, np.cross(h, d), d], 1).astype("f")
    ).reshape(-1, 3, 3)


def view(d):
    p = project(unit(d))
    uv = p[:, :, :2]
    uv -= uv.min((0, 1))
    n = 332
    uv *= (n - 2) / uv.max()
    z = np.full((2, n * n), -np.inf)
    for start in range(0, len(p), 48000):
        sub = uv[start : start + 48000]
        low = sub.min(1).astype(int)
        size = sub.max(1).astype(int) + 1 - low
        count = size.prod(1)
        index = np.repeat(np.arange(len(sub)), count)
        off = np.arange(len(index)) - (np.cumsum(count) - count)[index]
        x = low[index, 0] + off % size[index, 0]
        y = low[index, 1] + off // size[index, 0]
        a, b, c = p[start + index].transpose(1, 0, 2)
        b = b - a
        c = c - a
        det = b[:, 0] * c[:, 1] - c[:, 0] * b[:, 1]
        r = x + 0.5 - a[:, 0]
        s = y + 0.5 - a[:, 1]
        det[det == 0] = np.nan
        u = (r * c[:, 1] - s * c[:, 0]) / det
        v = (s * b[:, 0] - r * b[:, 1]) / det
        yes = (u >= 0) & (v >= 0) & (u + v <= 1)
        np.maximum.at(
            z,
            (keys[start + index[yes]].astype(int), (y * n + x)[yes]),
            (a[:, 2] + u * b[:, 2] + v * c[:, 2])[yes],
        )
    mask = np.isfinite(z).any(0)
    print("tint", d, round(100 * (z[1] > z[0]).sum() / mask.sum(), 2))
    return np.where(mask, 0, 255).astype("u1").reshape(n, n)


directions = [
    [-0.452, 0.19, -1],
    [1, 0.062, -0.07],
    [-0.56, 0.28, 1],
    [0.021, 1, -0.31],
]
Image.fromarray(np.hstack([view(d) for d in directions])).resize((784, 196)).save(
    dest / "black.png"
)


def hit(t, d):
    tri = project(d)
    h = unit(np.cross([0, 1, 0], d))
    tri -= np.array([h @ t, np.cross(h, d) @ t, d @ t], dtype="f")
    xy = tri[:, :, :2]
    sel = ((xy.min(1) <= 0) & (xy.max(1) >= 0)).all(1)
    a, b, c = tri[sel].transpose(1, 0, 2)
    b -= a
    c -= a
    det = b[:, 0] * c[:, 1] - c[:, 0] * b[:, 1]
    det[det == 0] = np.nan
    u = (-a[:, 0] * c[:, 1] + a[:, 1] * c[:, 0]) / det
    v = (-a[:, 1] * b[:, 0] + a[:, 0] * b[:, 1]) / det
    return (
        t
        + max((a[:, 2] + u * b[:, 2] + v * c[:, 2])[(u >= 0) & (v >= 0) & (u + v <= 1)])
        * d
    )


with (dest / "cameras").open("w") as f:

    def shot(name, d, r, t=(0, 0.657, 0.015), side=2, surface=False):
        d = unit(d)
        t = hit(t, d) if surface else np.array(t)
        print(name, *(t + r * d), *t, r, side, file=f)

    for i, d in enumerate(directions):
        shot(["front", "side", "back", "top"][i], d, 2.46)
        shot("far" + str(i), d, 40)
        shot("ten" + str(i), d, 10)
        t = [
            (-0.091, 0.437, -0.669),
            (0.79, 1.13, -0.724),
            (-0.184, 0.592, 0.266),
            (0.092, 0.66, 0.15),
        ][i]
        for s, r in [("near", 5), ("detail", 0.5)]:
            shot(s + str(i), d, r, t, surface=True)
        shot("team" + str(i), [0.51, 1, -0.45], 2.66, side=i)
    shot("hero", [0.281, 0.295, -1], 2.36, (0, 0.668, -0.06))
    shot("quarter", [-0.32, 0.348, -1], 2.36, (-0.03, 0.676, -0.061))
    shot("graft", [1, 0.088, -0.196], 0.5, (0.427, 1.089, -0.357), surface=True)
    shot("profile", [-1, 0.11, -0.21], 2.381)
    shot("face", [0.85, 0.226, -1], 0.5, (0.117, 0.484, -0.602), surface=True)
    shot("collar", [0.847, -0.18, -1], 0.5, (0.128, 0.386, -0.491), surface=True)
    shot("weapon", [1, 0.2, -0.38], 0.5, (0.409, 1.073, -0.259), surface=True)
    shot("pick", [1, 0.156, -0.49], 0.828, (0.471, 1.089, -0.612))

    shot("snout", [0, 0.154, -1], 2.51)
    shot("wear", [0.967, 0.278, -0.72], 2.54)
    shot("flank", [1, 0.092, 0.234], 0.5, (0.27, 0.439, 0.253), surface=True)
    shot("tailbite", [0.46, 0.52, 1], 0.5, (0.057, 0.408, 0.657), surface=True)
    shot("ear", [-1, 0.27, -0.15], 0.5, (-0.38, 0.966, 0.189), surface=True)
    shot("ragged", [1, 0.26, 0.09], 0.5, (0.277, 0.758, 0.251), surface=True)
    shot("toes", [0.69, 0.419, -1], 0.5, (0.31, 0.05, -0.34), surface=True)
    shot("binding", [0.76, 0.36, 0.25], 0.5, (0.58, 1.1, -0.402), surface=True)

    shot("impact", [-1, 0.43, -0.21], 0.5, (-0.514, 0.966, -0.398), surface=True)
    shot("lid", [0.484, 0.54, -1], 0.5, (0.078, 0.565, -0.618), surface=True)
    shot("cross", [-0.793, 0.264, -0.805], 2.63, (0, 0.663, -0.04))
