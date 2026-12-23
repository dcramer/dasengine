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
