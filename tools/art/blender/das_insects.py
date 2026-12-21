"""Legs of insects, spiders and crabs. `from das_insects import *`. A limb with a ball at each joint looks like a sausage. These are hard
tubes with a keel and grooves, which swell where the muscle is, end in a collar over the next one, and have soft folds between.
`games/lowlight/client/art/skitter.py` stands on them."""

import random

from das_art import *
from das_art import _mesh, _new


def _smooth(rows, part):
    """How thick it is at `part` of the way, on a soft curve through all rows."""
    for (p, thick), (q, more) in zip(rows, rows[1:]):
        if part <= q:
            t = (part - p) / max(q - p, 1e-6)
            return thick + (more - thick) * t * t * (3 - 2 * t)
    return rows[-1][1]


def segment(a, b, rows, up, keel=0.22, grooves=7, deep=0.07, bow=0.0, collar=0.22, sides=56, along=44, stuff=None):
    """A hard piece of a leg from `a` to `b`. `rows` says how thick it is at which part of the way, such as
    `[(0, 0.02), (0.3, 0.05), (1, 0.03)]`. `up` is where its ridge looks, usually away from the body. `bow` bends it that way, as a
    part of its length. `collar` is how far its end stands out over the next piece."""
    a, b = Vector(a), Vector(b)
    line = b - a
    ahead = line.normalized()
    top = Vector(up)
    top = (top - ahead * top.dot(ahead)).normalized()
    side = ahead.cross(top)

    def build(form):
        last = None
        for i in range(along + 1):
            part = i / along
            thick = _smooth(rows, part)
            # The last tenth lifts off, in two steps, like the edge of a sleeve.
            lifts = max(0.0, (part - 0.86) / 0.14)
            thick *= 1 + collar * lifts ** 1.5 + 0.05 * math.sin(min(lifts, 1.0) * math.pi * 2)
            middle = a + line * part + top * (math.sin(part * math.pi) * bow * line.length)
            ring_ = []
            for k in range(sides):
                angle = math.tau * k / sides
                off = min(angle, math.tau - angle)
                far = 1 + keel * math.exp(-(off / 0.34) ** 2) - 0.10 * math.exp(-((off - 0.85) / 0.35) ** 2)
                # Flat on the inside, where it folds against the piece before.
                far -= 0.14 * math.exp(-((math.pi - off) / 0.6) ** 2)
                fades = math.sin(min(max(part, 0.02), 0.98) * math.pi) ** 0.5
                far -= deep * fades * max(0.0, math.cos(angle * grooves + math.pi)) ** 6
                teeth = 0.05 * lifts * math.cos(angle * 9)
                at = middle + (top * math.cos(angle) + side * math.sin(angle)) * (thick * far) + ahead * (teeth * thick)
                ring_.append(form.verts.new(at))
            if last:
                for k in range(sides):
                    form.faces.new((last[k], last[(k + 1) % sides], ring_[(k + 1) % sides], ring_[k]))
            else:
                form.faces.new(list(reversed(ring_)))
            last = ring_
        # It is hollow at its end, so that the next piece comes out of it.
        rim = b + ahead * (rows[-1][1] * 0.05)
        inner = [form.verts.new(rim + (v.co - b) * 0.80 - ahead * (v.co - b).dot(ahead) * 0.80) for v in last]
        deep_ = [form.verts.new(v.co - ahead * rows[-1][1] * 0.7 - (v.co - rim) * 0.15) for v in inner]
        for low, high in ((last, inner), (inner, deep_)):
            for k in range(sides):
                form.faces.new((low[k], low[(k + 1) % sides], high[(k + 1) % sides], high[k]))
        form.faces.new(deep_)

    thing = _new(_mesh(build), stuff, None, "segment")
    thing["smooth"] = 1
    return thing


def folds(a, b, thick, thick_b=None, many=5, high=0.16, sides=40, stuff=None):
    """Soft skin between two hard pieces, in folds around the joint."""
    a, b, end = Vector(a), Vector(b), thick if thick_b is None else thick_b
    rows, steps = [(0.0, -thick * 0.5)], many * 8
    long = (b - a).length
    for i in range(steps + 1):
        part = i / steps
        wide = thick + (end - thick) * part
        rows.append((wide * (1 + high * (abs(math.sin(part * many * math.pi)) ** 0.6 - 0.5)), part * long))
    rows.append((0.0, long + end * 0.5))
    thing = lathe(rows, sides=sides, round=0, stuff=stuff)
    thing.matrix_world = Matrix.Translation(a) @ (b - a).to_track_quat("Y", "Z").to_matrix().to_4x4()
    bpy.context.view_layer.update()
    thing["smooth"] = 1
    return thing


def thorns(a, b, up, count, long, seed=0, lean=0.7, first=0.12, last=0.92, stuff=None):
    """A row of thorns along a piece, no two as long, that lean towards its end. `a` and `b` lie on the surface."""
    rng, a, b = random.Random(seed), Vector(a), Vector(b)
    ahead, top = (b - a).normalized(), Vector(up).normalized()
    parts = []
    for i in range(count):
        part = first + (last - first) * i / max(count - 1, 1) + rng.uniform(-0.02, 0.02)
        own = long * rng.uniform(0.55, 1.15) * math.sin(math.pi * (0.2 + 0.7 * part))
        at = a.lerp(b, part)
        parts.append(horn([at - top * own * 0.12, at + top * own * 0.55 + ahead * own * lean * 0.25, at + top * own + ahead * own * lean], own * 0.17, sides=10, stuff=stuff))
    return parts


def bristles(a, b, ups, count, long, thick=0.0011, seed=0, stuff=None):
    """Stiff hairs that stand off a piece, around the ways `ups`."""
    rng, a, b = random.Random(seed), Vector(a), Vector(b)
    ahead = (b - a).normalized()
    parts = []
    for i in range(count):
        top = Vector(rng.choice(ups)).normalized()
        top = (top + ahead.cross(top) * rng.uniform(-0.5, 0.5)).normalized()
        at, own = a.lerp(b, rng.uniform(0.1, 0.95)), long * rng.uniform(0.5, 1.2)
        parts.append(horn([at, at + top * own * 0.5 + ahead * own * 0.15, at + top * own + ahead * own * 0.5], thick, tip=0.0003, sides=5, stuff=stuff))
    return parts
