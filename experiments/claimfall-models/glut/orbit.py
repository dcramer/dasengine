"""Corneal curvature, iris fibres, conjunctiva and the two margins of the orbit."""

import numpy as np
from numpy import cos, sin, pi, sqrt
from carve import mesh, paint, noise, ramp, mix, bell, spline


def eye(sign, at=(129, 427, -593), scale=1.0):
    # U runs forward under a raked upper lid. W faces forward and out.
    normal = np.array([0.78 * sign, 0.0, -0.626])
    ahead = np.array([0.626 * sign, 0, 0.78])
    vertical = np.array([0, 1, 0])
    origin = np.array([at[0] * sign, *at[1:]])
    u = -0.953 * ahead - 0.303 * vertical
    v = 0.953 * vertical - 0.303 * ahead
    around = 152

    def surface(name, kind, x, y, z, closed=False):
        p = origin + scale * (x[:, None] * u + y[:, None] * v + z[:, None] * normal)
        i = np.arange(len(p) if closed else len(p) - around)
        j = i + 1 - (i % around == around - 1) * around
        quad = np.column_stack([i, i + around, j + around, j]) % len(p)
        if sign < 0:
            quad = quad[:, ::-1]
        faces = quad.tolist()
        if not closed:
            top = list(range(around))
            bottom = list(range(len(p) - 1, len(p) - around - 1, -1))
            faces += [top[::sign], bottom[::sign]]
        obj = mesh(name, p, faces, kind)
        obj["bone"], obj["skin"] = "head", "eyes"
        return obj, p

    # The cornea rises over the iris. The sclera darkens into the deep socket.
    polar = np.repeat(np.linspace(0.003, pi - 0.003, 118), around)
    a = np.tile(np.arange(around) * 2 * pi / around, 118)
    x, y = 36 * sin(polar) * cos(a), 24 * sin(polar) * sin(a)
    r = np.hypot(x - 4, y + 1)
    face = ramp(cos(polar), 0.15, 0.68)
    cornea = face * ramp(r, 17, 0)
    obj, p = surface("cornea", "iris", x, y, 23 * cos(polar) + 3.35 * cornea)
    ray = np.arctan2(y + 1, x - 4)
    fibre = noise(np.column_stack((sin(ray), cos(ray), r)), [0.075, 0.075, 6], 14)
    iris = ramp(r + fibre * 1.3, 14.7, 12.4) * face
    amber = mix((0.213, 0.042, 0.003), (0.98, 0.29, 0.04), fibre * 0.71 + 0.46 * bell((r - 8) / 4))
    pupil = ramp(abs(x - 4) / 2.8 + ((y + 1 + 0.22 * (x - 4)) / 11.0) ** 2, 0.72, 1.17)
    pigment = mix((0.002, 0.0008, 0.001), amber, pupil)
    rgb = mix((0.014, 0.004, 0.005), pigment, iris)
    # Keep the halo at the edge of the pupil faint enough to read its shape.
    paint(obj, rgb, 0.163 - 0.061 * cornea, 0, 0.026 * iris * pupil * (0.4 + fibre))

    # A closed loop with a rolled inner edge, the soft pad and a deep return
    # into the cheek. The opening sits on the actual eyeball, tapering at the ducts.
    profile = [
        (0, -3),
        (-0.3, 0.9),
        (1.1, 2.8),
        (3, 3.1),
        (5.1, 2.2),
        (9, 2.8),
        (12, -0.4),
        (15, -8),
        (13, -23),
        (3, -23),
        (0, -3),
    ]
    t = np.arange(68) / 68
    rim, depth = np.repeat(spline(profile, t), around, axis=0).T
    a = np.tile(np.arange(around) * 2 * pi / around, len(t))
    upper = ramp(sin(a), -0.08, 0.08)
    x = 30 * cos(a)
    y = sin(a) * (0.61 + 0.39 * abs(sin(a))) * (11.6 - 2 * upper) + 1.2 * cos(a * 2)
    z = 23 * sqrt(np.maximum(0.04, 1 - (x / 36) ** 2 - (y / 24) ** 2))
    z += 3.35 * ramp(np.hypot(x - 4, y + 1), 17, 0)
    obj, p = surface(
        "nictitating rim",
        "socket",
        x + rim * cos(a),
        y + rim * sin(a) * (1 + 0.38 * upper),
        z + depth - 0.36 * rim,
        True,
    )
    shade = noise(p, 3.2, 7)
    edge = ramp(rim, 0.8, 8)
    rgb = mix((0.018, 0.002, 0.002), (0.095, 0.023, 0.015), edge * (0.41 + 0.74 * shade))
    paint(obj, rgb, 0.142 + 0.21 * edge + 0.047 * shade)
