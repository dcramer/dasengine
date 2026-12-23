"""Glut wear in local surface coordinates. Distances and radii are in metres.

The same fields act on the sculpt and on its UV reduction. No random damage.
Callers supply the torn edge, load axis or path of the tool that made the mark.
"""

import numpy as np


def ease(x, a, b):
    f = np.clip((x - a) / (b - a), 0, 1)
    return f * f * (3 - 2 * f)


def notch(along, width, depth, skew=0):
    """V cut with a rounded bottom. Skew displaces one lip of a tear."""
    t = along / width
    return depth * np.maximum(0, 1 - np.sqrt(0.003 + t * t) + skew * t) ** 1.22


def fracture(p, hinge, axis, limit, keep=0.106):
    """Fold the distal end back into the stump along its growth axis."""
    d = np.asarray(axis, dtype=float)
    d /= np.linalg.norm(d)
    q = p - hinge
    past = q @ d - limit
    change = np.maximum(0, past) * (1 - keep)
    p -= change[:, None] * d


def contract(distance, width, depth):
    """Lateral traction and depression along an old closed wound."""
    t = distance / width
    pull = np.exp(-t * t)
    return -distance * 0.43 * pull, depth * (
        0.37 * np.exp(-(((abs(t) - 0.52) * 4) ** 2)) - pull
    )


def dry(rough, exposure=1.0):
    """Preserve variations in the film but break up broad specular highlights."""
    return np.clip(rough + exposure * (0.494 - 0.41 * rough), 0, 1)


def scar(draw, bone, path, radius, across, out, colour="healed"):
    """Two raised banks of scar tissue with the tension strongest in the middle."""
    path = np.asarray(path)
    t = np.linspace(0.0, 1.0, len(path))
    w = radius * (0.06 + 0.94 * np.sin(t * np.pi) ** 0.68)
    for side in [-1, 1]:
        poly = path + w[:, None] * (
            np.asarray(across) * side * 0.84 + np.asarray(out) * 0.19
        )
        draw(
            bone, colour, poly, w * (1 + 0.19 * side), len(path) * 4, 10, across, 0.087
        )
    for i in range(2, len(path) - 1, 3):
        c = path[i]
        a = w[i] * np.asarray(across)
        draw(
            bone,
            colour,
            [c - 2.6 * a, c - a, c + a, c + 3.2 * a + 0.15 * (path[i - 1] - c)],
            w[i] * np.array([0.025, 0.43, 0.38, 0.03]),
            9,
            7,
            out,
            0.107,
        )


def binding(draw, bone, start, step, a, h, turns, radius, material="rivets"):
    """Helical repair with a return strand twisted into a tucked end."""
    theta = np.linspace(0, 2 * np.pi * turns, turns * 28 + 1)
    t = theta[:, None]
    path = start + step * t / (2 * np.pi) + np.cos(t) * a + np.sin(t) * h
    draw(bone, material, path, radius, turns * 35, 9, None, 0.045)
    end = path[-1]
    draw(
        bone,
        material,
        [
            path[0],
            start + a * 1.072 + h * 0.15,
            end + a * 0.089,
            end + h * 0.6 - a * 0.13,
        ],
        radius * 0.94,
        24,
        8,
        None,
        0.071,
    )
    for side in [-1, 1]:
        strip = [
            end + a * 0.066 + step * i * 0.38 + h * (0.074 * side * np.cos(i * 2))
            for i in range(6)
        ]
        draw(bone, material, strip, radius * 0.81, 20, 7, None, 0.042)


def fray(draw, bone, anchor, drag, normal, width, count):
    """Split leather fibres swept along the direction of a repeated rub."""
    for j in range(count):
        t = j / (count - 1)
        a = anchor(t)
        reach = drag * (0.32 + 0.55 * np.sin(np.pi * t) + 0.17 * np.cos(15 * t))
        bend = normal * width * (1 + 0.59 * np.sin(t * 22))
        draw(
            bone,
            "hide" if j % 3 else "brand",
            [
                a,
                a + reach * 0.26 + bend * 0.2,
                a + reach * 0.65 + bend,
                a + reach + bend * 0.68,
            ],
            width * np.array([0.32, 0.21, 0.094, 0.012]),
            12,
            7,
            None,
            0.088,
        )
