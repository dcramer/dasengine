"""Pack four related finishes per sheet. Leave a gutter for filtered lookups."""

from io import BytesIO

import numpy as np
from PIL import Image
from wear import dry


def tile_uv(uv, i):
    return (np.clip(uv, 0, 1) * 0.953125 + 0.0234375 + np.array([i % 2, i // 2])) * 0.5


def image(model, index):
    data = model.data
    im = data["images"][data["textures"][index]["source"]]
    v = data["bufferViews"][im["bufferView"]]
    start = v["byteOffset"]
    return Image.open(BytesIO(model.binary[start : start + v["byteLength"]])).convert(
        "RGB"
    )


def sheet(images):
    out = Image.new("RGB", (1024, 1024))
    for i, im in enumerate(images):
        im = im.resize((488, 488), Image.Resampling.LANCZOS)
        out.paste(
            Image.fromarray(
                np.pad(np.asarray(im), ((12, 12), (12, 12), (0, 0)), mode="edge")
            ),
            (512 * (i % 2), 512 * (i // 2)),
        )
    return out


def maps(material):
    pbr = material["pbrMetallicRoughness"]
    return [
        pbr["baseColorTexture"]["index"],
        material["normalTexture"]["index"],
        pbr["metallicRoughnessTexture"]["index"],
    ]


def replace(model, index, im):
    binary = BytesIO()
    im.save(binary, "PNG", compress_level=1)
    v = model.view(binary.getvalue())
    model.data["images"][model.data["textures"][index]["source"]]["bufferView"] = v


def weather(model, groups, sheltered=()):
    data = model.data
    materials = {m["name"]: m for m in data["materials"]}
    for k, mat in materials.items():
        if k in sheltered:
            continue
        idx = maps(mat)[2]
        pixels = np.array(image(model, idx))
        r = pixels[:, :, 1] / 255.0
        pixels[:, :, 1] = np.round(255 * dry(r, 0.72 if k.startswith("web") else 1))
        replace(model, idx, Image.fromarray(pixels))
    primitives = data["meshes"][0]["primitives"]
    for group in groups:
        for ids in zip(*(maps(materials[k]) for k in group)):
            replace(model, ids[0], sheet([image(model, i) for i in ids]))
        leader = data["materials"].index(materials[group[0]])
        for p in primitives:
            k = data["materials"][p["material"]]["name"]
            if k not in group:
                continue
            uv = model.array(p["attributes"]["TEXCOORD_0"])
            uv[:] = tile_uv(uv, group.index(k))
            del uv
            p["material"] = leader
    used = sorted({p["material"] for p in primitives})
    data["materials"] = [data["materials"][i] for i in used]
    for p in primitives:
        p["material"] = used.index(p["material"])


def transfer(model, primitive, points, mask, colour):
    """Bake local healing into existing UV islands, even across a moving joint."""
    from scipy.ndimage import maximum_filter

    data = model.data
    attr = primitive["attributes"]
    uv = model.array(attr["TEXCOORD_0"]).copy()
    a = data["accessors"][primitive["indices"]]
    f = np.frombuffer(
        model.binary,
        "<u2" if a["componentType"] == 5123 else "<u4",
        a["count"],
        data["bufferViews"][a["bufferView"]]["byteOffset"],
    ).reshape(-1, 3)
    # Include a triangle of padding around each painted vertex.
    tri = f[(mask(points) > 0)[f].any(1)].copy()
    del f
    material = data["materials"][primitive["material"]]
    index = maps(material)[0]
    pixels = np.array(image(model, index))
    n = pixels.shape[0]
    alpha = np.zeros((n, n), np.float32)
    for start in range(0, len(tri), 800):
        cells = tri[start : start + 800]
        plane = uv[cells] * n
        lower = plane.min(1).astype(int)
        extent = plane.max(1).astype(int) + 1 - lower
        count = extent.prod(1)
        j = np.repeat(np.arange(len(count)), count)
        off = np.arange(len(j)) - (count.cumsum() - count)[j]
        x = lower[j, 0] + off % extent[j, 0]
        y = lower[j, 1] + off // extent[j, 0]
        a, b, c = plane[j].transpose(1, 0, 2)
        b -= a
        c -= a
        det = b[:, 0] * c[:, 1] - b[:, 1] * c[:, 0]
        det[det == 0] = np.nan
        u = ((x + 0.5 - a[:, 0]) * c[:, 1] - (y + 0.5 - a[:, 1]) * c[:, 0]) / det
        v = ((y + 0.5 - a[:, 1]) * b[:, 0] - (x + 0.5 - a[:, 0]) * b[:, 1]) / det
        keep = (u >= 0) & (v >= 0) & (u + v <= 1)
        a, b, c = points[cells[j[keep]]].transpose(1, 0, 2)
        hits = a + (b - a) * u[keep, None] + (c - a) * v[keep, None]
        np.maximum.at(alpha, (y[keep] % n, x[keep] % n), mask(hits))
    alpha = maximum_filter(alpha, 3)[:, :, None]
    shade = 0.72 + pixels.mean(axis=2, keepdims=True) / 335
    replace(
        model,
        index,
        Image.fromarray(
            np.clip(
                pixels * (1 - alpha) + shade * np.array(colour) * alpha, 0, 255
            ).astype(np.uint8)
        ),
    )
