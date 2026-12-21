"""Plates that wrap around a body: armour, helmets, guards, shells of machines. `from das_armour import *`. A box that is melted onto
a limb looks like dough. A plate that follows the limb, with a rim and a gap to the next one, looks made.
`games/lowlight/client/art/warden.py` is dressed in them."""

import bmesh

from das_art import *
from das_art import _dress, _mesh, _new, _place, _round


def _between(rows, part):
    """The row at `part` of the way, on a smooth curve through all of them."""
    at = next((i for i in range(len(rows) - 2) if part <= rows[i + 1][0]), len(rows) - 2)
    a, b, c, d = rows[max(at - 1, 0)], rows[at], rows[at + 1], rows[min(at + 2, len(rows) - 1)]
    t = min(max((part - b[0]) / max(c[0] - b[0], 1e-6), 0), 1)
    return [q + 0.5 * t * (r - p + t * (2 * p - 5 * q + 4 * r - s + t * (3 * (q - r) + s - p))) for p, q, r, s in zip(a[1:], b[1:], c[1:], d[1:])]


def shell(a, b, rows, front=(0, 0, -1), thick=0.006, square=2.0, ridge=0.0, lip=0.0015, across=30, along=14, round=0.0016, stuff=None, on=None):
    """A plate around the line from `a` to `b`. Each row says: how far along it is, from 0 to 1, how far the plate is from the line
    to the sides and to the `front`, and from which angle to which it goes. 0 is the front, 90 is to the right of whoever wears it.
    Narrower rows at the ends round off its corners. `square` above 2 makes it boxier, `ridge` lifts a line down its middle, and
    `lip` a rim at its edges."""
    a, b = Vector(a), Vector(b)
    line = (b - a).normalized()
    ahead = Vector(front)
    ahead = (ahead - line * ahead.dot(line)).normalized()
    # To the right, whichever way the line runs.
    side = Vector((ahead.y * line.z - ahead.z * line.y, ahead.z * line.x - ahead.x * line.z, ahead.x * line.y - ahead.y * line.x))
    side = side if side.x >= 0 or abs(side.x) < 1e-6 else -side

    def ends(count):
        """More points at the edges, where the rim is."""
        inner = [0.06 + 0.88 * i / (count - 1) for i in range(count)]
        return [0.0, 0.025] + inner + [0.975, 1.0]

    def build(form):
        us, vs = ends(across), ends(along)
        grids = []
        for deep in (0.0, thick):
            grid = []
            for v in vs:
                wide, far, first, last = _between(rows, v)
                line_of = []
                for u in us:
                    angle = math.radians(first + (last - first) * u)
                    s, c = math.sin(angle), math.cos(angle)
                    out = (abs(s) ** square + abs(c) ** square) ** (-1 / square)
                    at_edge = min(u, 1 - u, v, 1 - v) < 0.03
                    more = (lip if at_edge else 0) + ridge * math.exp(-((first + (last - first) * u) / 9) ** 2) * min(1, 6 * v, 6 * (1 - v))
                    more = more - deep if deep == 0 else -deep
                    line_of.append(form.verts.new(a + (b - a) * v + side * s * out * (wide + more) + ahead * c * out * (far + more)))
                grid.append(line_of)
            grids.append(grid)
        outer, inner = grids
        for grid in grids:
            for low, high in zip(grid, grid[1:]):
                for i in range(len(us) - 1):
                    form.faces.new((low[i], low[i + 1], high[i + 1], high[i]))
        last = len(us) - 1
        for i in range(last):
            for row in (0, -1):
                form.faces.new((outer[row][i], outer[row][i + 1], inner[row][i + 1], inner[row][i]))
        for i in range(len(vs) - 1):
            for end in (0, last):
                form.faces.new((outer[i][end], outer[i + 1][end], inner[i + 1][end], inner[i][end]))
        bmesh.ops.recalc_face_normals(form, faces=form.faces)

    thing = _new(_mesh(build), stuff, on, "shell")
    _round(thing, min(round, thick * 0.45), 2, angle=40)
    return thing


def grown(rows, more, ends=0):
    """The same rows further out, for a second plate over the first, and `ends` degrees narrower on both sides."""
    return [(part, wide + more, far + more, first + ends, last - ends) for part, wide, far, first, last in rows]
