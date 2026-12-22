"""Stations along two paths to the works, measured from floor level."""

from math import dist

nave = (
    [(0, 0, -8.32)]
    + [(0, 0.17 * (i + 1), -7.78 + 0.475 * i) for i in range(6)]
    + [
        (0, 1.02, -4.23),
        (-0.82, 1.02, -2.82),
        (-3.06, 1.02, -0.91),
        (-3.06, 1.02, 1.99),
        (-2.75, 1.02, 2.92),
        (-0.37, 1.02, 2.92),
        (0.33, 1.02, 3.81),
    ]
)
side = (
    [(-10.25, 0, 3.76)]
    + [(-9.77 + i * 0.555, 0.17 * (i + 1), 3.76) for i in range(6)]
    + [(-5.9, 1.02, 3.76), (-3.3, 1.02, 3.76), (-2.68, 1.02, 2.92), *nave[-2:]]
)


def follow(path, t):
    lengths = [dist(a, b) for a, b in zip(path, path[1:])]
    u = min(1, max(0, t)) * sum(lengths)
    for a, b, length in zip(path, path[1:], lengths):
        if u <= length:
            return tuple(x + (y - x) * u / length for x, y in zip(a, b))
        u -= length
    return path[-1]


court = [
    (x, 0.094, z)
    for x, z in [
        (0, -9.92),
        (0, -6),
        (0, -3.7),
        (-3.28, -3.12),
        (-4.64, -2.05),
        (-4.69, 1.85),
        (-3.46, 3.76),
        (-2.6, 4.94),
    ]
]
west = [(-14, 0, -3.4), (-9.78, 0, -3.4), (-9.57, 0.094, -3.4), (-6.83, 0.094, -3.4), *court[4:]]
