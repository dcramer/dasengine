"""Diagnostic: substitute three shared finishes on a copy of the full export.

Run in Blender with the normal build complete. Compare untinted at the
same camera positions. A named close pattern and keeps use the same byte.
"""

import sys
from pathlib import Path
import struct
import zlib

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from glb import Model
from carve import np, noise, ramp, bell, mix


def png(pixels):
    def chunk(tag, value):
        return struct.pack(">I", len(value)) + tag + value + struct.pack(">I", zlib.crc32(tag + value))

    w = 1024
    header = struct.pack(">IIBBBBB", w, w, 8, 2, 0, 0, 0)
    data = np.rint(255 * pixels.clip(0, 1)).astype("u1").reshape(w, w * 3)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", header)
        + chunk(b"IDAT", zlib.compress(np.pad(data, ((0, 0), (1, 0))).tobytes(), 2))
        + chunk(b"IEND", b"")
    )


def finish(kind):
    v, u = np.indices((1024, 1024), dtype=np.float32).reshape(2, -1) * (np.pi / 512)
    p = np.column_stack(((2 + 0.72 * np.cos(v)) * np.cos(u), (2 + 0.72 * np.cos(v)) * np.sin(u), 0.72 * np.sin(v)))
    cloud, grain, pits = (noise(p, x, 241 + j) for j, x in enumerate([0.63, 0.074, 0.014]))
    if kind == "ivory":
        crack = bell(11 * np.sin(9 * u + 0.26 * np.sin(6 * v) + 0.86 * cloud + 0.34 * grain)) * ramp(
            grain, 0.34, 0.83
        )
        tone = mix((0.293, 0.151, 0.067), (0.86, 0.665, 0.369), 0.31 + 0.39 * cloud + 0.24 * grain - 0.57 * crack)
        h = grain * 0.16 + pits * 0.095 - crack * 0.51
        film = 0.33 + 0.11 * grain + 0.09 * crack
    elif kind == "shell":
        layer = bell(3 * np.sin(5 * u + 2 * np.sin(v) + cloud + 0.28 * grain))
        worn = ramp(0.44 * cloud + grain + 0.34 * pits, 0.94, 1.48)
        tone = mix(
            (0.014, 0.006, 0.012), (0.163, 0.074, 0.038), 0.52 * cloud + 0.22 * grain + 0.29 * layer + 0.52 * worn
        )
        h = 0.58 * layer + 0.32 * grain + 0.13 * pits - 0.38 * worn
        film = 0.45 + 0.11 * cloud - 0.13 * layer
    else:
        vein = bell(np.sin(4 * v + 2 * np.cos(3 * u) + 2 * cloud + grain * 0.23) * 9) * cloud
        tone = mix((0.036, 0.008, 0.007), (0.21, 0.067, 0.041), 0.73 * cloud + 0.28 * grain - 0.49 * vein)
        h = grain * 0.48 + pits * 0.19 + 0.5 * vein
        film = 0.245 + 0.175 * cloud - 0.073 * vein
    height = h.reshape(1024, 1024)
    y, x = np.gradient(height)
    n = np.stack((-x, y, np.full_like(x, 0.74)), -1)
    n /= np.linalg.norm(n, axis=2, keepdims=True)
    return [png(tone ** (1 / 2.2)), png(n * 0.5 + 0.5), png(np.column_stack((np.ones_like(film), film, film * 0)))]


def substitute(path):
    model = Model(path)
    data = model.data
    textures = {}
    for kind in ("shell", "flesh", "ivory"):
        indices = []
        for img in finish(kind):
            indices.append(dict(index=len(data["textures"])))
            data["textures"].append(dict(source=len(data["images"])))
            data["images"].append(dict(bufferView=model.view(img), mimeType="image/png"))
        textures[kind] = indices
    changed = 0
    for mat in data["materials"]:
        key = mat["name"]
        if key.startswith(("hide.", "belly", "nape")):
            kind = "flesh"
        elif key.startswith(("ivory.", "toes.")):
            kind = "ivory"
        elif key.startswith(
            (
                "arch",
                "apron",
                "bascinet",
                "breaker",
                "burr",
                "crest",
                "cuff",
                "edge",
                "knee",
                "ridge",
                "rib",
                "shank",
                "socket",
                "spike",
                "strut",
                "temple",
                "vault",
            )
        ):
            kind = "shell"
        else:
            continue
        changed += 1
        base, normal, film = textures[kind]
        factor = 1.0
        if key.startswith("ivory."):
            edge = int(key[-1]) / (6 if "great" in key else 3)
            factor = 0.39 + 0.61 * min(1.0, edge * 2.65)
        if key.startswith("toes."):
            factor = 0.58
        mat.update(
            pbrMetallicRoughness=dict(
                baseColorTexture=base, metallicRoughnessTexture=film, baseColorFactor=[factor, factor, factor, 1]
            ),
            normalTexture=normal,
            extras={"close": "flesh" if kind == "flesh" else "shell"},
        )
        mat.pop("occlusionTexture", None)
    print("trial", len(data["materials"]) - changed + 3, "surfaces plus eye glow")
    model.save(path.with_name("shared.glb"))


if __name__ == "__main__":
    substitute(Path("target/glut/old-hunger.glb"))
