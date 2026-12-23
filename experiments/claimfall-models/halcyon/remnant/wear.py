"""Halcyon repairs on an existing swept surface. Dimensions in millimetres.

Use the original object's sign for the duration of the operation. Coordinates
are station along the section lattice and azimuth in radians, as in form.trace.
"""

from motifs import *


class Surface:
    def __init__(self, o):
        self.bone = o["bone"]
        r, c, *_ = o["grid"]
        self.points = np.empty((r, c, 3), "f")
        o.data.vertices.foreach_get("co", self.points.ravel())
        self.points *= [1000 * o["sign"], 1000, 1000]
        self.sign = o["sign"]
        self.host = o

    def at(self, t, a, h=0):
        rows, cols = self.points.shape[:2]
        i = np.clip(V(t) * (rows - 1), 0, rows - 1.00001)
        j = (0.5 + V(a) / (2 * pi)) * cols
        x, y = np.floor(i).astype(int), np.floor(j).astype(int)
        mix = lambda p, q, k: p + (q - p) * k[..., None]

        def row(k):
            return mix(self.points[k, y % cols], self.points[k, (y + 1) % cols], j - y)

        p = mix(row(x), row(x + 1), i - x)
        if np.isscalar(h) and h == 0:
            return p
        dt = self.at(V(t) + 0.005, a) - self.at(V(t) - 0.005, a)
        da = self.at(t, V(a) + 0.021) - self.at(t, V(a) - 0.021)
        return p + V(h)[..., None] * unit(np.cross(dt, da))

    def path(self, key, t, a, h, r, n=10, guide=None):
        p = self.at(t, a, h)
        return rod(self.bone, key, p, r, n=n, m=len(p) - 1, front=guide)

    def pin(self, t, a, h, r):
        stud(self.bone, "oxide", self.at(t, a, h - 2), r * 1.36)
        stud(self.bone, "reed", self.at(t, a, h + 1), r)
        stud(self.bone, "wire", self.at(t, a, h + r * 0.69), r * 0.44)

    def sheet(self, name, key, map_uv, height, depth, res=(52, 28)):
        """Curved patch with bevels and a closed back. Map [0,1]² to t,a."""
        n, m = res
        v = np.linspace(0, 1, m * form.density + 1)[:, None]
        angle = np.linspace(-pi, pi, n * form.density, endpoint=False)[None, :]
        u = 0.5 + 0.5 * sin(angle)
        # The return lies around the tangent, keeping the long face smooth.
        front = ramp(cos(angle), -0.21, 0.21)
        t, a = map_uv(v, u)
        top = height(t, a) if callable(height) else height
        bevel = 0.118 * depth * (1 - ramp(np.minimum(v, 1 - v), 0, 0.056))
        relief = top - depth * (1 - front) - bevel * (2 * front - 1)
        return grid(name, self.bone, key, self.at(t, a, relief), n, m)

    def mend(self, key, t0, t1, span, offset=6, thickness=10, gold=5):
        """Four keyed shards separated by two irregular soldered breaks."""
        fault = lambda a: 0.477 + 0.14 * a + 0.028 * sin(9 * a) + 0.011 * sin(23 * a + 1)
        split = lambda t: -0.136 + 0.39 * (t - 0.5) + 0.104 * sin(10 * t) + 0.028 * sin(37 * t)

        def bounds(y, x):
            # Apply both shears to the entire sheet, including its solder.
            a = x * span + split(y) * (1 - abs(x))
            t = y + (fault(a) - 0.5) * (1 - abs(2 * y - 1))
            return t0 + (t1 - t0) * t, a

        for j in range(2):
            for k in range(2):

                def patch(v, u):
                    # Take little wedges out of the lip. The returns run
                    # the full thickness of each shard into the cut.
                    x = k - 1 + 0.017 + 0.966 * u
                    y = 0.5 * j + 0.008 + 0.484 * v
                    nick = bell((v - 0.34) / 0.089) + 0.57 * bell((v - 0.51) / 0.058)
                    x = x + (1 - 2 * k) * 0.114 * nick * (1 - u if k == 0 else u)
                    y = y + (1 - 2 * j) * (0.038 * bell((u - 0.41) / 0.081) + 0.053 * bell((u - 0.76) / 0.051)) * (
                        1 - v if j == 0 else v
                    )
                    return bounds(y, x)

                self.sheet("shard", key, patch, offset + 1.42 * (j - k), thickness, (48, 30))
        for along in (False, True):
            q = np.linspace(0, 1, 76)
            t, a = bounds(q, 0 * q) if along else bounds(0.5 + 0 * q, q * 2 - 1)
            self.path("cast", t, a, offset - 2, gold * 1.36)
            self.path("wire", t, a, offset + 1, gold)
        for start, side in [(0.24, 1), (0.654, -1)]:
            q = np.linspace(0, 1, 23)
            t, a = bounds(start - 0.109 * q + 0.024 * sin(6 * q), side * 0.524 * q)
            self.path("wire", t, a, offset + 0.86, 1.92)

    def plug(self, t, a, dt, da):
        """Flanged patch seated in an excavated socket, with a ring of peened pins."""
        p = self.points.copy()
        r, c = p.shape[:2]
        u = (np.linspace(0, 1, r)[:, None] - t) / dt
        v = (np.linspace(-pi, pi, c, endpoint=False)[None, :] - a) / da
        radius = np.hypot(u, v) + 0.076 * sin(7 * np.arctan2(u, v))
        normal = unit(np.cross(np.gradient(p, axis=0), np.gradient(p, axis=1)))
        p -= normal * (18 * ramp(radius, 1, 0.73))[..., None]
        self.host.data.vertices.foreach_set("co", np.ascontiguousarray(p * [self.sign, 1, 1] * 0.001, "f").ravel())
        for mat, k, d in [("stocking", 1.33, 4), ("cast", 1.25, 10), ("reed", 0.945, 11), ("rubbed", 0.85, 13)]:

            def patch(y, x):
                b = 2 * y - 1
                return t + dt * k * b, a + da * k * (2 * x - 1) * sqrt(1.001 - b * b)

            self.sheet("plug", mat, patch, d, 7, (40, 25))
        for q in np.arange(8) * pi / 4:
            self.pin(t + dt * 1.097 * sin(q), a + da * 1.097 * cos(q), 11, 6.4)


def padded(s, lo=0.04, hi=0.929, angle=pi, width=1.54):
    """Buttoned wool backing, a central ladder of laces and two buckled straps."""

    def loft(t, a):
        x = (a - angle) / width * 3
        y = (t - lo) / (hi - lo) * 6
        return 6 + 12 * (abs(sin(pi * (x + y)) * sin(pi * (x - y))) + 0.004) ** 0.38

    s.sheet(
        "wadding", "quilting", lambda v, u: (lo + (hi - lo) * v, angle + width * (2 * u - 1)), loft, 15, (104, 51)
    )
    for i in [0, 1]:
        t = lo + (0.184 if i == 0 else 0.801) * (hi - lo)
        s.sheet(
            "binding",
            "cord",
            lambda v, u: (t + (v - 0.5) * 0.113, angle + (u - 0.5) * width * 2.51),
            24,
            10,
            (64, 10),
        )
        q = np.linspace(angle - 1.77, angle + 1.77, 51)
        for j in [-1, 1]:
            s.path("rubbed", t + j * 0.044, q, 24, 2.4, guide=Y)
        for a in [0.39, 0.69, 0.955, 1.228]:
            s.pin(t, angle + a, 25, 4.5)
    for j in [-1, 1]:
        q = np.linspace(lo + 0.19, hi - 0.16, 31)
        s.path("cord", q, angle + 0.186 * j, 20, 9)
        for i in range(5):
            t = lo + 0.235 + i * 0.096
            a = angle + 0.186 * j
            s.pin(t, a, 28, 5.3)
            if i < 4:
                q = np.linspace(0, 1, 12)
                s.path(
                    "wire" if j == 1 else "reed",
                    t + 0.096 * q,
                    angle + j * 0.186 * (1 - 2 * q),
                    30 + j * 2 + 3 * sin(pi * q),
                    2.4,
                )


def tuft(b, p, down, key="cord", count=7, scale=1):
    """An irregular tuft with a few fibres surviving beyond the knot."""
    for k in range(count):
        length = scale * (14 + 8 * sin(k * 2.3) + 6 * cos(13.8 * p[0]))
        a = p + scale * X * (k - count * 0.5) * 1.21
        d = down * length + scale * (F * sin(k) * 6 + X * cos(2 * k) * 5)
        rod(
            b,
            key,
            [(*a, 1.35 * scale), (*(a + d * 0.55 + F * 1.8), scale), (*(a + d), 0.28 * scale)],
            1,
            n=8,
            m=6,
            front=F,
        )


class Drapery:
    """Pierce a folded, two-sided grid along the seams between its gores.
    The damaged cloth has closed returns and a real break in the silhouette.
    Locations in the width direction are fractions of the half span.
    """

    def __init__(self, host, borders, holes):
        self.s = Surface(host)
        self.b = self.s.bone
        self.holes = holes
        for k, (a, b) in enumerate(zip(borders, borders[1:])):
            n, m = 48, 148
            t = np.linspace(0, 1, m * form.density + 1)[:, None]
            phi = np.linspace(-pi, pi, n * form.density, endpoint=False)[None, :]
            lo = self.boundary(t, a, 1)
            hi = self.boundary(t, b, -1)
            u = lo + (hi - lo) * (0.5 + 0.5 * sin(phi))
            # Both faces follow the same fold. Close the section around
            # every cut edge instead of leaving a hole in the back.
            p = self.place(t, u, 4.25 * ramp(cos(phi), -0.285, 0.285) * 2 - 4.25)
            grid("gore", self.b, "faded", p, n, m)
        objects.remove(host)
        bpy.data.objects.remove(host, do_unlink=True)

    def place(self, t, u, h):
        a = np.arcsin(np.clip(u, -0.9998, 0.9998))
        front = self.s.at(t, a)
        back = self.s.at(t, pi - a)
        return 0.5 * (front + back) + unit(front - back) * V(h)[..., None]

    def boundary(self, t, u, side):
        q = u - 0.006 * side
        for centre, x, dt, dx, darn in self.holes:
            if x != u:
                continue
            y = (t - centre) / dt
            q = q + side * dx * np.maximum(0, 1 - y * y) ** 0.64 * (
                1 + 0.16 * sin(9 * y + side) + 0.088 * cos(18 * y - 1.9 * side)
            )
        return q

    def stitch(self, t, u, dt, dx):
        # Alternate warp and weft over and under each other. Lay the stitches
        # through the cloth at the selvage and hide their ends behind it.
        for axis in [0, 1]:
            for j in range(-5, 6):
                z = j * 0.159
                edge = sqrt(1 - z * z)
                half = edge * 1.19 + 0.204 + 0.06 * cos(2 * j + axis)
                x = np.linspace(-half, half, 34)
                y = z + 0.027 * sin(5 * x + j)
                h = 1.11 * cos(pi * x / 0.159 + j * pi) * (1 - 2 * axis) + 2.5
                h -= 11 * ramp(abs(x), half - 0.221, half)
                h += 3.1 * ramp(abs(x), edge * 0.68, half - 0.214)
                v, a = (x, y) if axis else (y, x)
                points = self.place(t + dt * v, u + dx * a, h)
                key = ("cord" if j % 3 else "reed") if axis else ("old" if j % 3 else "rubbed")
                rod(self.b, key, points, 1.35, n=8, m=34, front=F)

    def mend(self):
        for t, u, dt, dx, darn in self.holes:
            if darn:
                self.stitch(t, u, dt, dx)
            for sign in [-1, 1]:
                q = np.linspace(t - dt, t + dt, 34)
                path = self.place(q, self.boundary(q, u, sign), 1)
                rod(self.b, "cord" if darn else "pile", path, 2.6, n=8, m=32, front=F)
                if not darn:
                    tuft(self.b, path[11 * sign], -Y, "pile", 4, 0.7)
        for x in np.linspace(-0.98, 0.98, 36):
            tuft(
                self.b,
                self.place(1, x, 1),
                -Y,
                "pile" if sin(33 * x) > -0.65 else "cord",
                4,
                1.6 + 0.5 * sin(26 * x),
            )
