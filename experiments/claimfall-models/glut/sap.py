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
