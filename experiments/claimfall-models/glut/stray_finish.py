"""Aged tool steel, stitched hide and regrown tissue. Tile sizes in metres."""

from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import gaussian_filter

stock = {
    "iron": ("595962", 0.285, 0.629),
    "edge": ("c9c4b7", 0.174, 0.29),
    "ash": ("774228", 0.388, 0.64),
    "hide": ("472723", 0.272, 0.57),
    "ochre": ("bc752e", 0.32, 0.654),
    "repair": ("485662", 0.268, 0.49),
    "rivets": ("908576", 0.117, 0.463),
    "brand": ("d4c99c", 0.16, 0.72),
    "healed": ("9b5845", 0.17, 0.659),
    "flesh": ("702e2a", 0.26, 0.39),
    "chin": ("351d20", 0.272, 0.63),
    "nose": ("251b20", 0.172, 0.57),
    "horn": ("523431", 0.302, 0.732),
    "bone": ("dfbd8e", 0.198, 0.54),
    "gum": ("803731", 0.179, 0.346),
    "socket": ("140c13", 0.15, 0.325),
    "amber": ("eb8121", 0.124, 0.249),
    "side": ("d2ccbc", 0.185, 0.63),
    "glint": ("fff5d2", 0.095, 0.18),
    "black": ("232027", 0.184, 0.51),
}


def generate(k):
    base, _size, rough = stock[k]
    rng = np.random.default_rng(8157 + list(stock).index(k))
    n = 1024
    v, u = np.indices((n, n), dtype="f") / n
    T = 2 * np.pi

    def noise(r):
        p = rng.normal(size=(r, r)).astype("f")
        im = Image.fromarray(np.pad(p, 2, mode="wrap"))
        return np.asarray(
            im.resize((n, n), Image.Resampling.BICUBIC, box=(2, 2, r + 2, r + 2))
        )

    a, g, h, b = noise(6), noise(28), noise(138), noise(490)

    def col(s):
        return np.array(list(bytes.fromhex(s)), dtype="f")

    rgb = np.broadcast_to(col(base), (n, n, 3)).copy()

    def tint(s, t):
        rgb[:] += (col(s) - rgb) * np.clip(t, 0.0, 1.0)[:, :, None]

    pit = np.clip((b + 0.32 * h - 1.25) * 1.26, 0, 1)
    level = 0.062 * b + 0.091 * h + 0.145 * g
    shade = 1 + 0.08 * a + 0.074 * g + 0.054 * h + 0.038 * b
    film = rough + 0.054 * g + 0.042 * h + 0.029 * b
    metal = np.zeros_like(b)
    if k in ("iron", "edge", "rivets", "repair", "ochre", "black"):
        wire = Image.new("L", (n, n))
        draw = ImageDraw.Draw(wire)
        for _ in range(155):
            x, y = rng.integers(1024, size=2)
            length = rng.exponential(55)
            t = rng.normal(1.43 if k in ("iron", "ochre") else 0.52, 0.137)
            draw.line(
                (x, y, x + length * np.cos(t), y + length * np.sin(t)),
                int(rng.integers(60, 251)),
                int(rng.choice([1, 1, 1, 2, 4])),
            )
        scratch = np.asarray(wire, dtype="f") / 255
        wear = np.clip((g + 0.63 * h + 0.38 * b + 0.39 * a - 1.61) * 2, 0, 1)
        paint = k in ("ochre", "repair", "black")
        metal[:] = 1
        if paint:
            shade += 0.077 * a
            tint("58493f", np.clip(wear * 4, 0, 1))
            tint("958575", wear)
            metal[:] = np.maximum(scratch, wear)
            level -= 0.58 * wear
        if k != "edge":
            tint("7a4025", np.clip((-g - 0.44 * h - 1.7) * 0.74, 0, 1))
        shade += 0.37 * scratch - 0.2 * pit
        film -= 0.16 * scratch
        level -= 0.236 * scratch + 0.206 * pit
        if k == "edge":
            # Burnished, with fine streaks of pale silicate still in the grinding marks.
            metal[:] = np.clip(0.45 + 0.081 * g + 0.14 * h + 0.073 * a, 0, 1)
            grain = gaussian_filter(b, (6, 0.28))
            level += grain * 0.28
            shade += 0.19 * grain
    elif k == "ash":
        t = np.sin(
            T * 13 * u + 0.61 * np.sin(2 * T * v) + 1.73 * a + 0.26 * g + 0.14 * h
        )
        fibre = gaussian_filter(b, (17, 0.44))
        level += 0.19 * t + 0.66 * fibre
        shade += 0.113 * t + 0.29 * fibre
        tint("ce9160", 0.51 * np.maximum(0, t) ** 8)
    elif k in ("bone", "horn"):
        layer = np.cos(9 * T * v + 0.121 * h + 0.539 * g + a * 1.98)
        crack = np.exp(
            -np.square(13 * np.sin(3 * T * u + g * 0.16 + 0.9 * a + 0.05 * h))
        ) * np.clip(0.41 * h, 0, 1)
        level += 0.307 * layer - 0.24 * crack
        shade += 0.092 * layer - 0.37 * crack
        if k == "horn":
            tint("713f2d", np.clip(0.4 * a + 0.21 * g, 0, 1))
            # Fine scuffing follows the direction of shell growth.
            grain = gaussian_filter(h, (21, 0.52), mode="wrap")
            scuff = np.clip((grain - 0.29) * 3.4, 0, 1) * np.clip(a + 0.21 * g, 0, 1)
            level -= scuff * 0.47
            tint("c0926a", scuff * 0.78)
    else:
        wrinkle = np.exp(
            -np.square(4 * np.sin(T * 7 * v + 0.36 * g + 1.7 * a + 0.11 * h))
        )
        level += 0.286 * h + 0.148 * b - 0.348 * pit - 0.217 * wrinkle
        shade -= 0.206 * pit + 0.115 * wrinkle
        if k in ("socket", "glint", "amber"):
            level *= 0.086
            shade = 0.8 + 0.19 * shade
        if k in ("flesh", "healed", "chin"):
            tint("c17a5b", 0.23 * abs(h) + 0.1 * g + 0.09 * a)
        if k in ("hide", "side"):
            level += 0.27 * (np.sin(T * 84 * u) * np.cos(T * 91 * v))
        if k == "nose":
            pits = np.clip(0.8 * h + 0.4 * g - 0.1, 0, 1)
            level += 0.85 * pits
            shade += 0.18 * pits
    level = gaussian_filter(level, 0.68, mode="wrap")
    nrm = np.stack(
        [
            np.roll(level, 1, 1) - np.roll(level, -1, 1),
            np.roll(level, -1, 0) - np.roll(level, 1, 0),
            np.full_like(h, 1.17),
        ],
        2,
    )
    nrm /= np.linalg.norm(nrm, axis=2, keepdims=True)
    for i, arr in enumerate(
        [
            rgb * shade[:, :, None],
            127.5 + 127.5 * nrm,
            np.stack([np.ones_like(h), film, metal], 2) * 255,
        ]
    ):
        Image.fromarray(np.clip(arr, 0, 255).astype("uint8")).save(
            folder / f"{k}{i}.png", compress_level=1
        )


if __name__ == "__main__":
    folder = Path("target/glut/nipper-2/finish")
    folder.mkdir(parents=True, exist_ok=True)
    for k in stock:
        f = folder / f"{k}2.png"
        if not f.exists() or f.stat().st_mtime < Path(__file__).stat().st_mtime:
            generate(k)
