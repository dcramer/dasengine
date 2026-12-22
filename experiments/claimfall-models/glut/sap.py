"""Fresh finishes for parts without an equivalent in the Nest."""

import numpy as np
from nest import unit, tau, ramp, sin, cos
from carve import noise
from shared import png


def maps(key):
    v, u = np.indices((1024, 1024), dtype=np.float32).reshape(2, -1) * (tau / 1024)
    p = np.column_stack(((1.8 + 0.77 * cos(v)) * cos(u), (1.8 + 0.77 * cos(v)) * sin(u), 0.77 * sin(v)))
    c, g, s, d = (noise(p, a, 271 + i) - 0.5 for i, a in enumerate([0.77, 0.18, 0.045, 0.012]))
    metal = np.zeros_like(u)
    light = None
    if key == "ore":
        edge = ramp(abs(g + 0.35 * c + 0.11 * s), 0.23, 0.36)
        color = np.array([0.051, 0.177, 0.219]) * (0.72 + 0.56 * c + 0.21 * g + 0.42 * d)[:, None] + edge[
            :, None
        ] * np.array([0.35, 0.37, 0.29])
        metal = 0.91 - 0.37 * edge
        rough = 0.23 + 0.14 * g + 0.11 * c
        relief = 1.66 * edge + 0.42 * g + 0.18 * d
    elif key == "ember":
        fire = (0.37 + 0.76 * sin(v * 0.5) ** 2 + 0.32 * c + 0.16 * g + 0.27 * s) * (
            0.73 + 0.22 * sin(23 * u + 4 * g)
        )
        color = fire[:, None] * np.array([1, 0.235, 0.013])
        light = color * np.array([0.96, 0.61, 0.33])
        rough = 0.16 + g * 0.07
        relief = 0.14 * g + 0.09 * s
    elif key == "cornea":
        x = sin(v * 0.5) * cos(u)
        y = -cos(0.5 * v)
        radial = np.hypot(x, y)
        angle = np.arctan2(y, x)
        spokes = sin(72 * angle + 2.1 * g + 1.55 * sin(7 * radial) + s)
        pupil = ramp(abs(x) * 5.8 + abs(y) ** 2 * 2.3, 0.91, 1.03)
        iris = pupil * ramp(radial, 0.841, 0.72) * ramp(sin(u), 0.04, 0.25)
        fire = iris * (0.63 + 0.23 * spokes + 0.34 * g + 0.21 * s + 0.24 * y)
        color = np.array([0.018, 0.008, 0.014]) + np.array([1.0, 0.32, 0.038]) * fire[:, None]
        light = fire[:, None] * np.array([0.64, 0.137, 0.007])
        rough = 0.074 + 0.017 * g
        relief = 0.027 * g + 0.021 * s
    elif key in ("ichor", "fizz"):
        from nest_organs import tree_map

        branches = tree_map(173 if key == "ichor" else 231)
        sacs = sin(v * 0.5)
        depth = ramp(sacs + 0.124 * c + 0.065 * g, 0.43, 0.987)
        knots = ramp(g + 0.45 * c + 0.21 * s, 0.104, 0.464)
        tone = 0.58 + 0.33 * c + 0.21 * g + 0.106 * s - 0.39 * branches
        wall = np.array([0.118, 0.049, 0.013])
        acid = np.array([0.356, 0.546, 0.039])
        foam = np.zeros_like(g)
        if key == "fizz":
            rng = np.random.default_rng(128)
            for i in range(56):
                a, b, r = rng.uniform(0, tau), rng.uniform(1.79, 4.64), rng.uniform(0.063, 0.256)
                h = 3.36 * sin((u - a) * 0.5) / r
                k = (v - b) / r
                radial = h * h + k * k
                foam += (
                    np.exp(-8 * (radial - 1) ** 2) * (0.56 + 0.49 * k)
                    - 0.48 * ramp(radial, 0.89, 0.11)
                    + 0.79 * np.exp(-21 * ((h + 0.31) ** 2 + (k - 0.52) ** 2))
                )
        depth = depth * (tone + 0.48 * foam - 0.227 * knots)
        color = wall * tone[:, None] + acid * depth[:, None]
        light = acid * (depth * (0.47 - 0.41 * branches) + 0.63 * foam)[:, None]
        relief = 2.16 * branches + 1.02 * knots + 0.31 * g + 0.16 * s + 0.073 * d + 0.674 * foam
        rough = 0.245 + 0.065 * g - 0.081 * branches - 0.06 * knots
    elif key == "meal":
        from nest_organs import tree_map

        branches = tree_map(1371)
        # Project a partly digested swimmer onto the curved flank. Depth
        # softens the far ribs, while the shallow fins have sharp margins.
        x = sin(u - 0.28) + 0.055 * c + 0.018 * g
        y = (v / tau - 0.472) * 3.18 + 0.049 * g + 0.161 * c + 0.105 * cos(u)
        spine = -0.024 + 0.163 * sin(4.24 * x + 0.28)

        def shape(a, b, w, h, soft):
            return ramp(((x - a) / w) ** 2 + ((y - b) / h) ** 2, 1 + soft, 1 - soft)

        shadow = shape(0.409, 0.127, 0.218, 0.152, 0.71)
        shadow *= 1 - 0.68 * shape(0.493, 0.134, 0.046, 0.046, 0.74)
        shadow = np.maximum(
            shadow, ramp(abs(y - spine), 0.084, 0.028) * ramp(x, -0.757, -0.555) * ramp(x, 0.34, 0.20)
        )
        for i in range(10):
            t = 0.247 - 0.081 * i
            bend = y - (-0.024 + 0.163 * sin(4.24 * t + 0.28))
            length = (0.294 - 0.013 * i) * (0.91 + 0.28 * cos(i * 4.7))
            rib = ramp(abs(x - t + 0.37 * bend**2 + 0.13 * bend), 0.047, 0.005) * ramp(abs(bend), length, 0.012)
            shadow = np.maximum(shadow, rib)
        for k in [-1, 1]:
            tail = (
                ramp(abs(y + 0.07 + k * (x + 0.557) * 0.96), 0.142, 0.026)
                * ramp(x, -0.81, -0.72)
                * ramp(x, -0.46, -0.667)
            )
            shadow = np.maximum(shadow, tail)
        shade = 0.26 + 0.63 * ramp(sin(v * 0.5) + 0.15 * c, 0.51, 0.99) + 0.16 * g + 0.16 * c + 0.069 * s
        depth = (1 - 0.83 * shadow) * (1 - 0.81 * branches)
        window = ramp(shade, 0.49, 0.88)
        color = (
            np.array([0.31, 0.071, 0.039]) * (shade * depth)[:, None]
            + np.array([0.14, 0.023, 0.032]) * window[:, None]
        )
        light = np.array([0.714, 0.173, 0.041]) * ((0.81 + 0.39 * c + 0.24 * g) * depth * window)[:, None]
        relief = 0.4 * g + 0.22 * s + 0.08 * d + 2.23 * branches + 0.16 * sin(72 * u + 3 * c + 4 * g)
        pockets = ramp(g + 0.45 * s + 0.23 * d, 0.19, 0.44)
        marbling = ramp(s + 0.56 * d, 0.21, 0.51)
        thin = ramp(sin(12 * u + 4 * c + v * 3) + g, 0.11, 0.99)
        light *= (0.81 + 0.16 * thin - 0.24 * pockets - 0.27 * marbling)[:, None]
        color *= (0.97 + 0.16 * thin - 0.31 * marbling + 0.29 * g + 0.18 * s)[:, None]
        relief += 0.61 * s + 0.27 * d + 1.32 * pockets - 1.73 * marbling
        rough = 0.238 - 0.083 * branches + 0.079 * g + 0.051 * c
    else:
        raise KeyError(key)
    y, x = np.gradient(relief.reshape(1024, 1024))
    normal = unit(np.stack((-x, -y, np.full_like(x, 0.65)), -1))
    results = [
        png(color.clip(0, 1) ** (1 / 2.2)),
        png(normal * 0.5 + 0.5),
        png(np.stack([np.ones_like(g), rough, metal], -1)),
    ]
    if light is not None:
        results.append(png(light.clip(0, 1) ** (1 / 2.2)))
    return results
