"""Shared edit to the master and its existing baked reduction."""

import numpy as np

remove = {
    "eyes",
    "cheek",
    "chin",
    "bite",
    "brow",
    "blade.r",
    "sickle.r",
    "armour.r",
    "saddle",
}


def ease(x, a, b):
    f = np.clip((x - a) / (b - a), 0, 1)
    return f * f * (3 - 2 * f)


def edit(k, p):
    x, y, z = p.T
    if k in ("body", "muzzle", "trunk", "front.l", "front.r", "lift", "rear"):
        # Pull the old fused muzzle under the new cranium. Leave the wrists alone.
        h = (
            ease(z, -0.323, -0.534)
            * ease(0.235 - abs(x), 0.018, 0.096)
            * ease(y, 0.207, 0.286)
        )
        x *= 1 - 0.59 * h
        y += (0.428 - y) * h * 0.72
        z += (-0.394 - z) * h * 0.932
        belly = (
            ease(0.148 - abs(x), 0, 0.058)
            * ease(z, -0.192, 0.017)
            * ease(z, 0.315, 0.131)
        )
        y += 0.038 * belly * ease(y, 0.48, 0.295)
    if k in ("blade.l", "sickle.l", "armour.l"):
        # Remove two bites from the cutting edge.
        y -= 0.093 * ease(-z, 0.152, 0.62)
        if k == "blade.l":
            z += ease(-z, 0.586, 0.632) * (
                0.034 * np.exp(-abs((y - 0.621) / 0.024))
                + 0.019 * np.exp(-abs((y - 0.686) / 0.013))
            )
    if k in ("vanes0.r", "vanes1.r", "web.r", "webinner"):
        cut = ease(y, 0.76, 0.858) * ease(x, 0.13, 0.19) * ease(z, 0.041, 0.144)
        y -= (
            cut
            * np.maximum(
                0,
                y
                - (
                    0.838
                    + 0.011 * np.sin(104 * z)
                    + 0.008 * np.cos(227 * z)
                    + 0.051 * ease(z, 0.24, 0.306)
                ),
            )
            * 0.91
        )
    if k.startswith("shoulder") or k == "body" or k in ("trunk", "front.l", "front.r"):
        pin = (
            ease(abs(x), 0.195, 0.26)
            * ease(y, 0.35, 0.468)
            * ease(y, 0.62, 0.51)
            * ease(z, 0.048, -0.126)
            * ease(z, -0.35, -0.27)
        )
        x *= 1 - 0.113 * pin
