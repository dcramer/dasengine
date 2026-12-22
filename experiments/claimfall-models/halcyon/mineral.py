"""An inclusion below the polish. Two strata of broken ice and clouded quartz."""

from form import *


def veins(u, v, cloud, grain):
    # Colour and light from inside the stone. Keep the outer surface polished.
    haze = cloud(4) + 0.47 * cloud(9) + 0.24 * cloud(23) + 0.11 * cloud(53) + 0.073 * cloud(170)
    veil = cloud(6) + 0.52 * cloud(12) + 0.23 * cloud(28) + 0.14 * cloud(97)
    cracks = np.zeros_like(u)
    flashes = np.zeros_like(u)
    rng = np.random.default_rng(1701)

    # Finite faults fork at acute angles. Draw secondary breaks much finer.
    def split(x, y, a, length, scale, depth):
        dx, dy = cos(a), sin(a)
        along = ((u - x) * dx + (v - y) * dy) / length
        across = (v - y) * dx - (u - x) * dy + 0.0031 * veil
        width = scale * (0.4 + 0.74 * bell((along - 0.48) / 0.39))
        weight = ramp(along, 0, 0.082) * ramp(along, 1, 0.53)
        cracks[:] = np.maximum(cracks, weight * bell(across / width))
        flashes[:] += weight * bell((across / width - 3) / 7) * 0.23
        if depth:
            t = rng.uniform(0.32, 0.77)
            split(
                x + t * dx * length,
                y + t * dy * length,
                a + rng.choice([-1, 1]) * rng.uniform(0.37, 0.94),
                length * 0.52,
                scale * 0.57,
                depth - 1,
            )
            split(
                x + 0.74 * dx * length,
                y + 0.74 * dy * length,
                a + rng.uniform(-0.36, 0.36),
                length * 0.65,
                scale * 0.72,
                depth - 1,
            )

    for _ in range(8):
        split(*rng.uniform(0.12, 0.88, 2), rng.uniform(-pi, pi), rng.uniform(0.235, 0.48), 0.002, 2)
    milk = ramp(haze + 0.36 * veil, -0.31, 0.66)
    ice = bell((veil + 0.37 * haze - 0.14) / 0.205)
    stria = bell((sin(2 * pi * (2 * u - 3 * v + 0.18 * haze)) - 0.63) / 0.085)
    flare = flashes + 0.63 * cracks + 0.17 * ice + 0.115 * stria
    color = (
        V([0.142, 0.37, 0.685])
        + milk[..., None] * V([0.213, 0.507, 0.51])
        + flare[..., None] * V([0.817, 0.998, 1])
    )
    edge = bell((0.49 - haze - 0.24 * veil) / 0.08)
    color += edge[..., None] * [0.34, 0.14, 0.231]
    color += bell((haze + 0.72 * veil + 0.27) / 0.265)[..., None] * [0.248, -0.081, 0.146]
    color += grain[..., None] * 0.022
    glow = color**2 * (0.41 + 0.31 * ice + 0.45 * cracks)[..., None]
    return color, glow, 0.082 + 0.034 * veil, 0.007 * grain
