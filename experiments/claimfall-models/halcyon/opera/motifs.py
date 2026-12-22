"""Raised appliqué and open bronze tracery. All lengths here are millimetres."""

from form import *
import form
from chapel import band


def rod(b, key, path, w=3, n=12, m=18, front=None):
    if front is None:
        front = np.eye(3)[np.argmin(abs(unit(V(path[-1][:3]) - path[0][:3])))]
    return line("fillet", b, key, path, w, front, res=(n, m))


def stud(b, key, p, w, h=None, d=None):
    return lens("bead", b, key, p, (w, h or w, d or w), res=(16, 10))


def curl(b, key, p, x, y, w, t=1.25, phase=0):
    a = np.linspace(0, 1, 24)
    theta = phase + t * 2 * pi * a
    path = p + (cos(theta) * (1 - 0.905 * a))[:, None] * x + (sin(theta) * (1 - 0.905 * a))[:, None] * y
    rod(b, key, [(*pt, w * (1 - 0.7 * u)) for pt, u in zip(path, a)], w, m=33, front=unit(np.cross(x, y)))
    stud(b, "reed", path[-1], w * 0.918)


def leaf(b, key, p, end, side, w, deep, vein=True):
    # Waist at the stem, asymmetrical S-curve and a keeled centre.
    d = end - p
    face = unit(np.cross(d, side))
    if face[2] > 0:
        face = -face
    points = [
        (*(p + d * t + side * a * w + face * h * deep), w * r, deep * r)
        for t, a, h, r in [
            (0, 0, 0, 0.08),
            (0.25, 0.4, 1, 0.69),
            (0.51, 0.24, 1.33, 1),
            (0.78, -0.27, 0.9, 0.54),
            (1, 0, 0, 0.025),
        ]
    ]
    o = sweep("petal", b, key, points, face, lip=deep * 0.25, res=(16, 16))
    if vein:
        chase(
            o,
            "wire",
            [(0.03, 0, deep * 0.06), (0.47, 0.083, deep * 0.154), (0.94, 0, deep * 0.021)],
            offset=deep * 0.033,
            res=(8, 15),
        )
    return o


def flower(b, p, s, sz):
    for j in range(5):
        a = j * pi * 0.4
        d = sin(a) * X + cos(a) * Y
        leaf(b, "reed", p, p + d * sz, cos(a) * X - sin(a) * Y, sz * 0.32, sz * 0.121, False)
    stud(b, s, p + sz * 0.2 * F, sz * 0.305)


def coil(b, pos, axis, w, row, key="reed", front=F, n=32):
    return sweep(
        "ferrule", b, key, [(*(pos + t * axis), w * k, w * k) for t, k in row], front, axis, res=(n, 3 * len(row))
    )


def hem(o, key, a, t0=0, t1=1, w=3, offset=1):
    return chase(o, key, [(t, a, w) for t in np.linspace(t0, t1, 7)], offset=offset, res=(10, 36))


def rim(o, key, t, w=2, lo=-pi, hi=pi, n=48):
    return chase(o, key, [(t, a, w) for a in np.linspace(lo, hi, n)], offset=w * 0.26, res=(10, n))
