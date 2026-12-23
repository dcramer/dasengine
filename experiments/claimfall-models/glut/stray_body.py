"""Shared edit to the master and its existing baked reduction."""

import numpy as np
from wear import contract, ease, fracture, notch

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
        # The blow that glanced off the surviving hook spalled the outer plate first.
        if k in ("armour.l", "sickle.l"):
            line = z + 0.398 + 0.29 * (y - 0.99)
            y -= (
                notch(line, 0.047, 0.055, -0.12) + notch(line - 0.057, 0.014, 0.021)
            ) * ease(y, 0.888, 0.992)
        if k == "blade.l":
            z += ease(-z, 0.586, 0.632) * (
                0.034 * np.exp(-abs((y - 0.621) / 0.024))
                + 0.019 * np.exp(-abs((y - 0.686) / 0.013))
            )
    if k.startswith(("vanes", "web.")) or k == "webinner":
        # Sheared at the base of the long right vane, between its neighbours.
        broken = (
            (x > 0.11)
            & (z > -0.104 + 0.63 * (y - 0.83))
            & (z < 0.172 + 1.16 * (y - 0.84))
            & (y > 0.677)
        )
        if k.startswith("vanes1"):
            broken[:] = False
        q = p[broken]
        h = q[:, 2] - 0.059 - 0.81 * (q[:, 1] - 0.814)
        cut = (
            0.013 * np.sin(136 * h)
            + 0.006 * np.cos(333 * h)
            - notch(h - 0.035, 0.048, 0.084, 0.13)
        )
        fracture(q, [0.256, 0.793, 0.039], [0.33, 1, 0.89], cut)
        p[broken] += (q - p[broken]) * ease(y[broken], 0.70, 0.81)[:, None]
        # Taken from behind, a tooth catches the aft edge and pulls it apart.
        w = y - 0.823 + 0.11 * (z - 0.37)
        z -= (
            notch(w, 0.068, 0.071, -0.15) * ease(z, 0.185, 0.382) * ease(x, 0.13, 0.237)
        )
        # Splayed ear with a second much older, rounded tear.
        left = ease(-x, 0.14, 0.201) * ease(y, 0.73, 0.92)
        x -= 0.057 * left * ease(z, -0.071, 0.039)
        z += (
            left
            * notch(y - 0.936 - 0.11 * (z - 0.1), 0.069, 0.079, 0.23)
            * ease(z, 0.25, 0.063)
        )
    if k == "tail":
        # Opposing tooth prints across the dorsolateral surface.
        track = z - 0.652 + 0.31 * (x - 0.054)
        bite = notch(track, 0.053, 0.038) + notch(track - 0.053, 0.021, 0.014)
        y -= bite * ease(y + 0.92 * (z - 0.65), 0.35, 0.454)
        x -= 0.69 * bite * ease(x - 0.29 * (z - 0.65), 0.023, 0.086)
    if k in ("feet.r", "front.r", "body"):
        # The outer right toenail is gone. Only the quick remains.
        toe = ease(x, 0.303, 0.32) * ease(-z, 0.309, 0.35) * ease(y, 0.126, 0.076)
        z += toe * 0.83 * np.maximum(0, -z - 0.33)
        y += toe * 0.73 * np.maximum(0, 0.049 - y)
    if k in ("thigh.r", "webjoint", "body", "rear", "skirt.r", "vanes1.r"):
        d, a = seam(p)
        shift, sink = contract(d, 0.048, 0.018)
        rim = 0.009 * np.exp(-np.square((abs(d) - 0.012) / 0.009))
        ruck = 0.007 * np.exp(-np.square(d / 0.04)) * np.cos(188 * z - 58 * d)
        x += a * (sink + rim + ruck)
        y += a * shift
    if k in ("thigh.l", "webjoint", "guards.l"):
        z += (
            notch(y - 0.391, 0.041, 0.046, 0.1)
            * ease(-x, 0.191, 0.272)
            * ease(z, 0.325, 0.187)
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


def seam(p):
    x, y, z = p.T
    # Tension drags the middle of the cut forward. Smaller puckers follow the stitch line.
    d = (
        y
        - 0.455
        + 0.55 * (z - 0.231)
        + 0.012 * np.sin(26 * z)
        + 0.002 * np.sin(147 * z)
    )
    a = ease(x, 0.199, 0.276) * ease(z, 0.081, 0.181) * ease(z, 0.465, 0.356)
    return d, a


def wounds(k, p):
    x, y, z = p.T
    if k in ("webjoint", "thigh.r", "rear", "body", "skirt.r"):
        d, a = seam(p)
        line = np.exp(-((d / (0.011 + 0.004 * np.cos(78 * z))) ** 2))
        puckers = np.exp(-(((d - 0.004) / 0.028) ** 2)) * np.exp(
            -np.square(3.4 * np.sin(z * 91 - d * 36))
        )
        return a * (
            0.74 * line + 0.43 * puckers + 0.22 * np.exp(-np.square(d / 0.03))
        ).clip(0, 1)
    if k == "tail":
        d = z - 0.652 + 0.31 * (x - 0.054)
        return (ease(x, 0.019, 0.069) + ease(y + 0.92 * (z - 0.65), 0.37, 0.46)).clip(
            0, 1
        ) * (
            0.77 * np.exp(-np.square(d / 0.02))
            + 0.67 * np.exp(-np.square((d - 0.052) / 0.01))
        )
    if k in ("armour.l", "sickle.l"):
        d = z + 0.398 + 0.29 * (y - 1.06)
        band = ease(y, 0.952, 1.063)
        chip = np.exp(-np.square(d / 0.037))
        rub = sum(
            np.exp(-np.square((d - offset - 0.003 * np.sin(y * 138)) / 0.0036))
            for offset in [-0.034, -0.022, 0.046, 0.058, 0.065]
        )
        return band * (0.76 * chip + 0.55 * rub).clip(0, 1)
    if k in ("shoulder.l", "shoulder.r", "guards.r"):
        s = 1 if k.endswith(".r") else -1
        envelope = (
            ease(abs(x), 0.243, 0.313) * ease(y, 0.267, 0.371) * ease(y, 0.49, 0.401)
        )
        drag = y - 0.377 + 0.48 * (z + 0.122 - 0.049 * s) + 0.003 * np.sin(154 * z)
        return envelope * sum(
            0.68 * np.exp(-np.square((drag - j) / 0.005))
            for j in ([-0.026, -0.014, 0.021] if s < 0 else [0.031, 0.053])
        )
    if k in ("vanes0.l", "web.l", "webinner", "vanes1.r", "web.r"):
        ear = (
            ease(-x, 0.14, 0.201)
            * ease(z, 0.244, 0.104)
            * np.exp(-np.square((y - 0.937 - 0.11 * (z - 0.1)) / 0.048))
        )
        aft = (
            ease(x, 0.124, 0.213)
            * ease(z, 0.225, 0.377)
            * np.exp(-np.square((y - 0.823 + 0.11 * (z - 0.37)) / 0.05))
        )
        return 0.73 * (ear + aft)
    return None
