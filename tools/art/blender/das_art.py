"""Makes models for games in Blender, from a short script. `cargo das art` runs it.

    from das_art import *

    with asset("crate", triangles=4000):
        body = box((1.2, 0.8, 0.8), at=(0, 0.4, 0), round=0.02, stuff=paint((0.7, 0.35, 0.1)))
        cut(body, box((0.9, 0.5, 0.2), at=(0, 0.4, -0.45), round=0.03))
        bolts([(x, 0.75, -0.4) for x in (-0.5, 0.5)], facing=(0, 0, -1), on=body)

Metres and degrees, with the directions of the engine: X is right, Y is up, and the front looks along -Z.
Everything made inside `with asset(...)` belongs to it. What has `on=` is only painted onto that part: it costs no triangles.

`with skin("frame"):` gives the parts in it pictures of their own, with 1024 more pixels each way. Use one for each square
metre or so of what is seen from close, and one for each hand's length of what is held in front of the eyes.

For something that moves, `skeleton("../models/rifle.model")` takes the bones of a model text, and `with bone("clip"):` hangs
the parts in it on one of them. `with bone("soft"):` is for one skin over all bones, such as cloth over a body.
"""

import math
import os
import sys
import time
from contextlib import contextmanager

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree
from mathutils.kdtree import KDTree

OUT = os.environ.get("DAS_ART_OUT", "/tmp/das-art")
SKIN = 1024
# A quick look is made without pictures of the surface.
QUICK = os.environ.get("DAS_ART_QUICK") == "1"
# From where a quick look is taken.
WAYS = [("front", (0.7, 0.45, -1)), ("back", (-0.8, 0.5, 1))]
MADE = []
NOW = {"skin": "a", "bone": "", "fine": 1.0}
BONES = []
# Where bones without others below them end, by their names.
ENDS = {}
# From the directions of the engine to those of Blender, and turned so that glTF and our importer bring them back.
ACROSS = Matrix(((-1, 0, 0, 0), (0, 0, 1, 0), (0, 1, 0, 0), (0, 0, 0, 1)))


class ArtError(Exception):
    pass


@contextmanager
def skin(name):
    """Parts made in here share pictures of their own."""
    before, NOW["skin"] = NOW["skin"], name
    yield
    NOW["skin"] = before


@contextmanager
def bone(name):
    """Parts made in here hang on this bone."""
    if name != "soft" and name not in [own[0] for own in BONES]:
        known = ", ".join(own[0] for own in BONES) or "none. Call skeleton(\"../models/NAME.model\") first"
        raise ArtError(f"there is no bone {name}, only {known}")
    before, NOW["bone"] = NOW["bone"], name
    yield
    NOW["bone"] = before


def wear_size(times):
    """Makes scratches, chips, dirt and grain so much larger in the materials after it. 1 is right for a crate, and 0.3 for
    something held in the hand."""
    NOW["fine"] = times


def skeleton(path):
    """Takes the bones out of a model text, beside the script."""
    script = os.path.abspath(sys.argv[sys.argv.index("--") + 1])
    BONES.clear()
    ENDS.clear()
    with open(os.path.join(os.path.dirname(script), path), encoding="utf-8") as text:
        for line in text:
            words = line.split("#")[0].split()
            both = words[:1] == ["both"]
            words = words[1:] if both else words
            if words[:1] == ["spot"] and "in" in words:
                # Where the last bone of a leg or an arm ends.
                place, own = words.index("at"), words[words.index("in") + 1]
                at = tuple(float(word) for word in words[place + 1:place + 4])
                for side, times in ((".r", 1), (".l", -1)) if both else (("", 1),):
                    ENDS.setdefault(own + side if both else own, []).append((at[0] * times, at[1], at[2]))
            if words[:1] != ["bone"]:
                continue
            name, place = words[1], words.index("at")
            above = words[words.index("in") + 1] if "in" in words else ""
            at = tuple(float(word) for word in words[place + 1:place + 4])
            known = [own[0] for own in BONES]
            for side, times in ((".r", 1), (".l", -1)) if both else (("", 1),):
                up = above + side if above + side in known else above
                BONES.append((name + side, up, (at[0] * times, at[1], at[2])))
    if not BONES:
        raise ArtError(f"{path} has no lines that begin with bone")


# ---------------------------------------------------------------- forms


def _new(mesh, stuff, on, name="part"):
    thing = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(thing)
    thing["das"] = 1
    thing["skin"] = on["skin"] if on else NOW["skin"]
    thing["bone"] = on["bone"] if on else NOW["bone"]
    if on is not None:
        thing["on"] = on.name
    _dress(thing, stuff or (on.data.materials[0] if on and on.data.materials else None) or bare((0.5, 0.5, 0.5)))
    return thing


def _dress(thing, stuff):
    thing.data.materials.clear()
    thing.data.materials.append(stuff)


def _mesh(build):
    mesh = bpy.data.meshes.new("part")
    form = bmesh.new()
    build(form)
    bmesh.ops.recalc_face_normals(form, faces=form.faces)
    form.to_mesh(mesh)
    form.free()
    return mesh


def _place(thing, at, turn):
    thing.matrix_world = Matrix.Translation(Vector(at)) @ _turned(turn)
    bpy.context.view_layer.update()
    return thing


def turned(way, turn):
    """A way or a place around the middle, after a turn in degrees. For parts that stand on a turned part."""
    return _turned(turn).to_3x3() @ Vector(way)


def _turned(turn):
    x, y, z = (math.radians(v) for v in turn)
    return (Matrix.Rotation(z, 4, "Z") @ Matrix.Rotation(y, 4, "Y") @ Matrix.Rotation(x, 4, "X"))


def _round(thing, width, steps, angle=30):
    if width <= 0:
        return
    more = thing.modifiers.new("round", "BEVEL")
    more.width, more.segments, more.limit_method = width, steps, "ANGLE"
    more.angle_limit = math.radians(angle)
    more.miter_outer = "MITER_ARC"
    more.use_clamp_overlap = True


def box(size, at=(0, 0, 0), turn=(0, 0, 0), round=0.004, steps=2, stuff=None, on=None, taper=None):
    """A box. `taper=(x, z)` is how large its top is, compared with its bottom."""

    def build(form):
        bmesh.ops.create_cube(form, size=1)
        for v in form.verts:
            if taper and v.co.y > 0:
                v.co.x *= taper[0]
                v.co.z *= taper[1]
            v.co = Vector((v.co.x * size[0], v.co.y * size[1], v.co.z * size[2]))

    thing = _new(_mesh(build), stuff, on, "box")
    _round(thing, min(round, min(size) * 0.49), steps)
    return _place(thing, at, turn)


def plate(outline, thick, at=(0, 0, 0), turn=(0, 0, 0), along="Z", round=0.003, steps=2, stuff=None, on=None):
    """A flat piece with any outline. `along` is the way it is thick. With Z the outline is points (x, y), with X points
    (z, y), as for the side of a gun, and with Y points (x, z), as for a floor."""
    order = {"Z": lambda a, b, c: (a, b, c), "X": lambda a, b, c: (c, b, a), "Y": lambda a, b, c: (a, c, b)}[along]

    def build(form):
        front = [form.verts.new(order(a, b, -thick / 2)) for a, b in outline]
        back = [form.verts.new(order(a, b, thick / 2)) for a, b in outline]
        form.faces.new(front)
        form.faces.new(reversed(back))
        for i in range(len(outline)):
            j = (i + 1) % len(outline)
            form.faces.new((front[j], front[i], back[i], back[j]))

    thing = _new(_mesh(build), stuff, on, "plate")
    _round(thing, min(round, thick * 0.49), steps)
    return _place(thing, at, turn)


def lathe(outline, at=(0, 0, 0), turn=(0, 0, 0), sides=32, round=0.002, steps=2, stuff=None, on=None):
    """Turned around Y: points (radius, y) from the bottom to the top. Closed where the radius is 0."""

    def build(form):
        rings = []
        # An outline that ends where it began is a pipe or a collar.
        closed = tuple(outline[0]) == tuple(outline[-1])
        for radius, z in outline[:-1] if closed else outline:
            if radius <= 1e-6:
                rings.append([form.verts.new((0, z, 0))])
            else:
                ways = [math.tau * i / sides for i in range(sides)]
                rings.append([form.verts.new((radius * math.cos(a), z, -radius * math.sin(a))) for a in ways])
        for low, high in zip(rings, rings[1:] + rings[:1] if closed else rings[1:]):
            for i in range(sides):
                j = (i + 1) % sides
                corners = [low[i % len(low)], low[j % len(low)], high[j % len(high)], high[i % len(high)]]
                form.faces.new(list(dict.fromkeys(corners)))
        for ring, up in () if closed else ((rings[0], False), (rings[-1], True)):
            if len(ring) > 1:
                form.faces.new(ring if up else reversed(ring))

    thing = _new(_mesh(build), stuff, on, "lathe")
    _round(thing, round, steps, angle=35)
    return _place(thing, at, turn)


def tube(radius, length, at=(0, 0, 0), along="Y", hole=0, sides=32, round=0.003, steps=2, stuff=None, on=None,
         turn=None):
    """A round bar, or a pipe if `hole` is a radius. `at` is its middle."""
    half = length / 2
    outline = [(radius, -half), (radius, half)]
    if hole:
        outline = [(hole, -half), (radius, -half), (radius, half), (hole, half), (hole, -half)]
    turn = turn or {"Y": (0, 0, 0), "X": (0, 0, -90), "Z": (90, 0, 0)}[along]
    thing = lathe(outline, at, turn, sides, min(round, radius * 0.45), steps, stuff, on)
    if hole:
        form = bmesh.new()
        form.from_mesh(thing.data)
        flat = [f for f in form.faces if len(f.verts) == sides]
        bmesh.ops.delete(form, geom=flat, context="FACES_ONLY")
        bmesh.ops.remove_doubles(form, verts=form.verts, dist=1e-6)
        bmesh.ops.recalc_face_normals(form, faces=form.faces)
        form.to_mesh(thing.data)
        form.free()
    return thing


def ball(size, at=(0, 0, 0), turn=(0, 0, 0), sides=32, stuff=None, on=None):
    size = (size, size, size) if isinstance(size, (int, float)) else size

    def build(form):
        bmesh.ops.create_uvsphere(form, u_segments=sides, v_segments=sides // 2, radius=0.5)
        for v in form.verts:
            v.co = Vector((v.co.x * size[0], v.co.y * size[1], v.co.z * size[2]))

    return _place(_new(_mesh(build), stuff, on, "ball"), at, turn)


def limb(a, b, thick, thick_b=None, sides=24, stuff=None, on=None):
    """A round piece between two points that ends in half balls. It may be thicker at one end."""
    a, b, end = Vector(a), Vector(b), thick if thick_b is None else thick_b
    long = (b - a).length
    steps = 7
    low = [(thick * math.sin(math.pi / 2 * i / steps), -thick * math.cos(math.pi / 2 * i / steps)) for i in range(steps + 1)]
    high = [(end * math.cos(math.pi / 2 * i / steps), long + end * math.sin(math.pi / 2 * i / steps)) for i in range(steps + 1)]
    thing = lathe([(max(0, x), y) for x, y in low + high[:-1]] + [(0, long + end)], sides=sides, round=0, stuff=stuff, on=on)
    return _stand(thing, a, b - a)


def ring(radius, thick, at=(0, 0, 0), turn=(0, 0, 0), flat=1.0, sides=40, stuff=None, on=None):
    """A ring around Y. `flat` below 1 makes it a band that is less high than it is thick."""

    def build(form):
        rows = []
        for i in range(sides):
            a = math.tau * i / sides
            round_it = [math.tau * j / 12 for j in range(12)]
            rows.append([form.verts.new(((radius + thick * math.cos(b)) * math.cos(a), thick * flat * math.sin(b),
                                         (radius + thick * math.cos(b)) * math.sin(a))) for b in round_it])
        for i in range(sides):
            for j in range(12):
                k, l = (i + 1) % sides, (j + 1) % 12
                form.faces.new((rows[i][j], rows[i][l], rows[k][l], rows[k][j]))

    return _place(_new(_mesh(build), stuff, on, "ring"), at, turn)


def band(radius, wide, thick=0.006, at=(0, 0, 0), turn=(0, 0, 0), sides=40, stuff=None, on=None):
    """A flat strap around Y, such as a belt or a cuff. `radius` is what it goes around."""
    half, out = wide / 2, radius + thick
    outline = [(radius - thick, -half), (out, -half), (out, half), (radius - thick, half), (radius - thick, -half)]
    return lathe(outline, at, turn, sides, thick * 0.4, stuff=stuff, on=on)


def hose(points, radius, sides=12, stuff=None, on=None, smooth=6):
    """A cable or bent pipe through points."""
    curve = bpy.data.curves.new("hose", "CURVE")
    curve.dimensions, curve.bevel_depth, curve.bevel_resolution = "3D", radius, max(1, sides // 4 - 1)
    curve.use_fill_caps, curve.resolution_u = True, smooth
    line = curve.splines.new("BEZIER")
    line.bezier_points.add(len(points) - 1)
    for own, at in zip(line.bezier_points, points):
        own.co, own.handle_left_type, own.handle_right_type = at, "AUTO", "AUTO"
    holder = bpy.data.objects.new("hose", curve)
    bpy.context.scene.collection.objects.link(holder)
    bpy.context.view_layer.update()
    mesh = bpy.data.meshes.new_from_object(holder.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    bpy.data.objects.remove(holder)
    return _new(mesh, stuff, on, "hose")


def pipe(points, radius, bend=0.08, sides=16, stuff=None, on=None):
    """A stiff pipe or a frame of tube: straight from point to point, and bent round at each. A `hose` sags between points
    that are far apart, and this does not."""
    points = [Vector(p) for p in points]
    line = [points[0]]
    for before, at, after in zip(points, points[1:], points[2:]):
        room = min(bend, (at - before).length * 0.49, (after - at).length * 0.49)
        a, b = at + (before - at).normalized() * room, at + (after - at).normalized() * room
        line += [a.lerp(at, t).lerp(at.lerp(b, t), t) for t in (i / 6 for i in range(7))]
    line.append(points[-1])
    even = []
    for a, b in zip(line, line[1:]):
        count = max(1, round((b - a).length / max(bend * 0.4, radius)))
        even += [a.lerp(b, i / count) for i in range(count)]
    return hose(even + [line[-1]], radius, sides=sides, stuff=stuff, on=on, smooth=2)


def cut(thing, tool, round=0.003, steps=2):
    """Takes the form of `tool` out of `thing`. The new edges are rounded too."""
    _settle(tool)
    # The cut comes before the rounding, so that all edges are rounded together.
    for own in [m for m in thing.modifiers if m.type == "BEVEL"]:
        round, steps = max(round, own.width), own.segments
        thing.modifiers.remove(own)
    more = thing.modifiers.new("cut", "BOOLEAN")
    more.operation, more.object, more.solver = "DIFFERENCE", tool, "EXACT"
    _settle(thing)
    bpy.data.objects.remove(tool)
    if not thing.data.polygons:
        raise ArtError(f"nothing is left of {thing.name} after a cut. Is the tool larger than the thing?")
    _round(thing, round, steps)
    return thing


def merge(things, soft=0.0, voxel=0.01, stuff=None):
    """Melts forms into one skin, for anything organic: suits, stone, castings. `soft` is how wide the seams flow."""
    first = join(things)
    more = first.modifiers.new("skin", "REMESH")
    more.mode, more.voxel_size, more.use_smooth_shade = "VOXEL", voxel, True
    _settle(first)
    if soft > 0:
        more = first.modifiers.new("soft", "SMOOTH")
        more.factor, more.iterations = 0.5, max(1, int((soft / voxel) ** 2))
        _settle(first)
    if stuff:
        _dress(first, stuff)
    first["smooth"] = 1
    return first


def fold(thing, grow=0.08, hold=(), steps=28, stiff=1.0, inside=0.012, smooth=4):
    """Lets cloth hang on what it covers: it is made larger by `grow`, held in some places, and falls into folds. `hold`
    has (point, reach) for each seam, belt and cuff. `inside` is how far under it the body begins. After `merge`."""
    scene = bpy.context.scene
    body = thing.copy()
    body.data = thing.data.copy()
    scene.collection.objects.link(body)
    for v in body.data.vertices:
        v.co -= v.normal * inside
    body.modifiers.new("stops", "COLLISION")
    body.collision.thickness_outer, body.collision.cloth_friction = 0.002, 12
    held = thing.vertex_groups.new(name="held")
    for v in thing.data.vertices:
        near = max((1 - ((v.co - Vector(at)).length / reach) ** 4 for at, reach in hold), default=0)
        if near > 0:
            held.add([v.index], min(1, near * 1.5), "REPLACE")
    more = thing.modifiers.new("cloth", "CLOTH")
    own = more.settings
    own.quality, own.mass, own.air_damping = 6, 0.25, 4
    own.tension_stiffness = own.compression_stiffness = 12 * stiff
    own.shear_stiffness, own.bending_stiffness = 6 * stiff, 2.5 * stiff
    own.shrink_min = own.shrink_max = -grow
    own.effector_weights.gravity = 0.25
    if hold:
        own.vertex_group_mass, own.pin_stiffness = "held", 2
    more.collision_settings.distance_min, more.collision_settings.use_self_collision = 0.002, False
    more.point_cache.frame_start, more.point_cache.frame_end = 1, steps
    scene.gravity = (0, -9.8, 0)
    for frame in range(1, steps + 1):
        scene.frame_set(frame)
    _settle(thing)
    scene.frame_set(1)
    bpy.data.objects.remove(body)
    thing.vertex_groups.clear()
    soft = thing.modifiers.new("soft", "SMOOTH")
    soft.factor, soft.iterations = 0.5, smooth
    _settle(thing)
    thing["smooth"] = 1
    return thing


def lay(outline, over, thick=0.004, back=False, stuff=None, lift=0.0005):
    """A piece of cloth or a plate that lies on `over` and follows its form: a lapel, a pocket, a patch, a label. The
    outline is points (x, y), seen from the front, or from behind with `back`. It spans hollows as cloth does. After `fold`."""
    out = Vector((0, 0, 1 if back else -1))
    tree = BVHTree.FromObject(over, bpy.context.evaluated_depsgraph_get())
    x, y = [at[0] for at in outline], [at[1] for at in outline]
    step = max(max(x) - min(x), max(y) - min(y)) / 24

    def build(form):
        form.faces.new([form.verts.new((a, b, 0)) for a, b in outline])
        for way, low, high in (((1, 0, 0), min(x), max(x)), ((0, 1, 0), min(y), max(y))):
            for i in range(1, math.ceil((high - low) / step)):
                every = form.verts[:] + form.edges[:] + form.faces[:]
                bmesh.ops.bisect_plane(form, geom=every, plane_co=Vector(way) * (low + i * step), plane_no=way)
        far = {}
        for v in form.verts:
            hit = tree.ray_cast(over.matrix_world.inverted() @ (v.co + out * 2), over.matrix_world.to_3x3().inverted() @ -out)[0]
            far[v] = (over.matrix_world @ hit).dot(out) if hit else None
        known = [value for value in far.values() if value is not None]
        if not known:
            raise ArtError("lay: nothing of `over` is behind this outline. Its points are (x, y), in metres")
        far = {v: min(known) if value is None else value for v, value in far.items()}
        high = dict(far)
        for _ in range(12):
            near = {v: [edge.other_vert(v) for edge in v.link_edges] for v in high}
            high = {v: max(far[v], sum(high[other] for other in near[v]) / len(near[v])) for v in high}
        for v in form.verts:
            v.co = Vector((v.co.x, v.co.y, 0)) + out * (high[v] + lift)

    thing = _new(_mesh(build), stuff or over.data.materials[0], None, "lay")
    if sum(face.normal.dot(out) for face in thing.data.polygons) < 0:
        thing.data.flip_normals()
    more = thing.modifiers.new("thick", "SOLIDIFY")
    more.thickness, more.offset = thick, 1
    _round(thing, thick * 0.4, 2, angle=50)
    _settle(thing)
    return thing


def sculpt(path, takes, stuff, voxel=0.006, soft=0.006, grow=0.0):
    """The forms of a model text melted into one skin, to work on. `takes` names the paints that belong to it. Cuts and
    everything in other paints are left out. Put it into `with bone("soft"):` if it has a skeleton."""
    script = os.path.abspath(sys.argv[sys.argv.index("--") + 1])
    forms = []
    with open(os.path.join(os.path.dirname(script), path), encoding="utf-8") as text:
        for line in text:
            words = line.split("#")[0].split()
            sides = (1, -1) if words[:1] == ["both"] else (1,)
            words = words[len(sides) - 1:]
            if len(words) < 3 or words[0] not in ("ball", "limb", "tube", "box") or words[2] not in takes:
                continue

            def after(key, count, usual=(0, 0, 0)):
                if key not in words:
                    return usual
                place = words.index(key) + 1
                return tuple(float(word) for word in words[place:place + count])

            for side in sides:
                flip = lambda at: (at[0] * side, at[1], at[2])
                turn = after("turn", 3)
                turn = (turn[0], turn[1] * side, turn[2] * side)
                if words[0] in ("ball", "box"):
                    size = tuple(v + 2 * grow for v in after("size", 3))
                    make = ball if words[0] == "ball" else box
                    forms.append(make(size, at=flip(after("at", 3)), turn=turn))
                else:
                    count = 2 if words.index("thick") + 2 < len(words) and words[words.index("thick") + 2][0].isdigit() else 1
                    thick = after("thick", count)
                    forms.append(limb(flip(after("from", 3)), flip(after("to", 3)), thick[0] + grow, thick[-1] + grow))
    if not forms:
        raise ArtError(f"{path} has no ball, limb, tube or box in {', '.join(takes)}")
    return merge(forms, soft=soft, voxel=voxel, stuff=stuff)


def press(thing, strokes):
    """Pushes and pulls the surface with a soft brush, stroke after stroke, as if it were clay. Each stroke is
    (point, by, reach): what lies at `point` moves `by` so many metres, and it fades out to nothing at `reach`, one number
    or three for an oval. A fourth word "both" does the same on the other side. After `merge`."""
    mesh = thing.data
    at = np.empty(len(mesh.vertices) * 3, dtype=np.float32)
    mesh.vertices.foreach_get("co", at)
    at = at.reshape(-1, 3)
    for point, by, reach, *sides in strokes:
        reach = reach if isinstance(reach, (tuple, list)) else (reach,) * 3
        for side in (1, -1) if sides else (1,):
            flip = np.array((side, 1, 1))
            away = (((at - np.array(point) * flip) / np.array(reach)) ** 2).sum(axis=1)
            at += (np.clip(1 - away, 0, 1) ** 2)[:, None] * (np.array(by) * flip)
    mesh.vertices.foreach_set("co", at.ravel())
    mesh.update()
    return thing


def crater(thing, way, wide, deep=0.28, worn=0.0):
    """Where something hit a round body around the middle: a bowl of `wide` metres across in the direction `way`, `deep` as a
    part of that, with a rim. `worn` from 0 to 1 is how much of it time has smoothed away. After `merge`."""
    mesh = thing.data
    at = np.empty(len(mesh.vertices) * 3, dtype=np.float32)
    mesh.vertices.foreach_get("co", at)
    at = at.reshape(-1, 3)
    way = np.array(Vector(way).normalized(), dtype=np.float32)
    front = at @ way > 0
    side = np.linalg.norm(at - np.outer(at @ way, way), axis=1)
    if not front.any():
        return thing
    r = side / (wide / 2)
    bowl = -np.clip(1 - r ** 2, 0, 1) ** (0.8 + worn) * (1 - 0.5 * worn)
    rim = 0.30 * np.exp(-((r - 1.05) / np.where(r < 1.05, 0.16, 0.32)) ** 2) * (1 - 0.8 * worn)
    at += np.outer(np.where(front & (r < 2.2), (bowl + rim) * wide * deep, 0), way)
    mesh.vertices.foreach_set("co", at.ravel())
    mesh.update()
    return thing


def hang(thing, share):
    """Says for each point of a soft skin which bones move it. `share` gets its place as three lists of numbers and answers
    with the weight for each bone, such as {"head": 1 - w, "jaw": w}. For faces, where the nearest bone is not the right one."""
    mesh = thing.data
    at = np.empty(len(mesh.vertices) * 3, dtype=np.float32)
    mesh.vertices.foreach_get("co", at)
    known = [own[0] for own in BONES]
    for name, weights in share(*at.reshape(-1, 3).T).items():
        if name not in known:
            raise ArtError(f"there is no bone {name}, only {', '.join(known)}")
        weights = np.broadcast_to(weights, (len(mesh.vertices),))
        group = thing.vertex_groups.new(name=name)
        for index in np.nonzero(weights > 0.004)[0]:
            group.add([int(index)], float(min(weights[index], 1.0)), "REPLACE")
    return thing


def roots(path, thing, many, where):
    """Writes where hair grows on a skin into a text beside the script, for `das_motion::Hair::roots`. `where` gets places as
    three lists of numbers, and answers with how thick the hair is there, from 0 to 1. The same script gives the same text."""
    script = os.path.abspath(sys.argv[sys.argv.index("--") + 1])
    mesh = thing.data
    mesh.calc_loop_triangles()
    count = len(mesh.loop_triangles)
    corners, points = np.empty(count * 3, dtype=np.int32), np.empty(len(mesh.vertices) * 3, dtype=np.float32)
    mesh.loop_triangles.foreach_get("vertices", corners)
    mesh.vertices.foreach_get("co", points)
    a, b, c = points.reshape(-1, 3)[corners].reshape(-1, 3, 3).transpose(1, 0, 2)
    facing = np.cross(b - a, c - a)
    area = np.linalg.norm(facing, axis=1)
    thick = np.clip(np.broadcast_to(where(*((a + b + c) / 3).T), (count,)), 0, 1) * area
    if thick.sum() <= 0:
        raise ArtError(f"{path}: hair grows nowhere. `where` has to be over 0 somewhere on the skin")
    random = np.random.default_rng(1)
    # More than are needed, and then those that are not too close to others, so that there are no bare spots.
    more = random.choice(count, size=many * 6, p=thick / thick.sum())
    u, v = random.random((2, len(more), 1))
    over = u + v > 1
    u, v = np.where(over, 1 - u, u), np.where(over, 1 - v, v)
    at = a[more] + (b - a)[more] * u + (c - a)[more] * v
    way = facing[more] / np.maximum(area[more], 1e-12)[:, None]
    apart, kept = math.sqrt(area[thick > 0].sum() / 2 / many) * 0.95, []
    while len(kept) < many and apart > 1e-6:
        taken, kept = set(), []
        for i, cell in enumerate(map(tuple, np.floor(at / apart).astype(int))):
            if cell not in taken:
                taken.add(cell)
                kept.append(i)
        apart *= 0.9
    lines = [" ".join(str(round(float(n))) for n in (*(at[i] * 10000), *(way[i] * 100))) for i in kept[:many]]
    with open(os.path.join(os.path.dirname(script), path), "w", encoding="utf-8") as text:
        text.write("# Made by `roots` in an art script. Each line: a place in tenths of a millimetre, and the way out in hundredths.\n")
        text.write("\n".join(lines) + "\n")


def fade(value, low, high):
    """0 under `low`, 1 over `high`, and smooth between. For lists of numbers, in `hang`."""
    part = np.clip((value - low) / (high - low), 0, 1)
    return part * part * (3 - 2 * part)


def horn(points, thick, tip=0.001, sides=18, flat=1.0, rings=0.0, stuff=None, on=None):
    """A claw, tooth, spine or tentacle along points, thick at the first and pointed at the last. `flat` below 1 makes a
    blade, and `rings` is how much it is ringed, as old horns are."""
    points = [Vector(p) for p in points]
    steps = 6 * (len(points) - 1)

    def along(part):
        place = min(part * (len(points) - 1), len(points) - 1.0001)
        i = int(place)
        t = place - i
        a, b, c, d = (points[max(0, min(len(points) - 1, i + k))] for k in (-1, 0, 1, 2))
        return 0.5 * ((2 * b) + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t * t * t)

    def build(form):
        more = steps * (3 if rings else 1)
        side = None
        last = None
        for i in range(more + 1):
            part = i / more
            at = along(part)
            ahead = (along(min(1, part + 0.02)) - along(max(0, part - 0.02))).normalized()
            side = ahead.orthogonal() if side is None else side - ahead * side.dot(ahead)
            side.normalize()
            other = ahead.cross(side)
            wide = tip + (thick - tip) * (1 - part) ** 0.8
            wide *= 1 + rings * 0.18 * math.sin(part * steps * 5.0) * (1 - part)
            now = [form.verts.new(at + side * (math.cos(a) * wide) + other * (math.sin(a) * wide * flat))
                   for a in (math.tau * k / sides for k in range(sides))]
            if last:
                for k in range(sides):
                    form.faces.new((last[k], last[(k + 1) % sides], now[(k + 1) % sides], now[k]))
            else:
                form.faces.new(list(reversed(now)))
            last = now
        form.faces.new(last)

    thing = _new(_mesh(build), stuff, on, "horn")
    thing["smooth"] = 1
    return thing


def carapace(size, at=(0, 0, 0), turn=(0, 0, 0), thick=0.008, lip=0.12, keel=0.06, ribs=7, teeth=0.05, stuff=None):
    """A plate of an insect or a crab: the upper half of an egg whose back edge (+Z) lifts off and ends in teeth. `keel` is
    the ridge in the middle and `ribs` how many run back from the front. All as parts of its size."""
    across, down = 72, 40

    def build(form):
        rows = []
        for i in range(across + 1):
            u = i / across * 2 - 1
            row = []
            for j in range(down + 1):
                v = j / down * 2 - 1
                # On an egg, seen from above.
                edge = math.sqrt(max(0.0, 1 - v * v * 0.94))
                x, z = u * edge, v
                high = math.sqrt(max(0.0, 1 - (x * x) * 0.96 - (v * v) * 0.80))
                back = max(0.0, (v - 0.35) / 0.65)
                rib = 0.5 + 0.5 * math.cos(u * math.pi * ribs)
                high += keel * math.exp(-(u * 7) ** 2) * (0.4 + back) + 0.022 * rib * min(1, (v + 1) * 1.2) + lip * back * back
                # Growth lines follow the edge.
                high += 0.007 * math.sin((v + u * u * 0.35) * 34) * min(1, (v + 1))
                z += teeth * rib * back ** 4 * 2 - 0.10 * u * u * back
                row.append(form.verts.new((x * size[0] / 2, high * size[1], z * size[2] / 2)))
            rows.append(row)
        for i in range(across):
            for j in range(down):
                form.faces.new((rows[i][j], rows[i][j + 1], rows[i + 1][j + 1], rows[i + 1][j]))

    mesh = bpy.data.meshes.new("part")
    form = bmesh.new()
    build(form)
    form.to_mesh(mesh)
    form.free()
    thing = _new(mesh, stuff, None, "carapace")
    more = thing.modifiers.new("thick", "SOLIDIFY")
    more.thickness, more.offset = thick, -1
    _round(thing, thick * 0.35, 2, angle=50)
    thing["smooth"] = 1
    return _place(thing, at, turn)


def rough_up(thing, high, size, seed=0, levels=0, detail=6, kind="noise"):
    """Moves the surface by up to `high`, in lumps of about `size`."""
    if levels:
        more = thing.modifiers.new("fine", "SUBSURF")
        more.subdivision_type, more.levels, more.render_levels = "SIMPLE", levels, levels
    pattern = bpy.data.textures.new("lumps", {"noise": "CLOUDS", "cracks": "VORONOI", "ridges": "MUSGRAVE"}[kind])
    pattern.noise_scale = size
    if kind == "noise":
        pattern.noise_depth = detail
    where = bpy.data.objects.new("where", None)
    where.location = (seed * 7.31, seed * 3.17, seed * 5.53)
    bpy.context.scene.collection.objects.link(where)
    more = thing.modifiers.new("lumps", "DISPLACE")
    more.texture, more.strength, more.mid_level = pattern, high * 2, 0.5
    more.texture_coords, more.texture_coords_object = "OBJECT", where
    bpy.context.view_layer.update()
    _settle(thing)
    bpy.data.objects.remove(where)
    thing["smooth"] = 1
    return thing


def matters(thing, times=6):
    """Keeps more triangles for this part than for the others: a face, or what stands before the player's eyes. Without it, all
    parts get as coarse as each other, and a face shows that first."""
    thing["matters"] = float(times)
    return thing


def join(things):
    """Several parts as one, each with its own material."""
    for thing in things:
        _settle(thing)
    first = things[0]
    if len(things) > 1:
        with bpy.context.temp_override(active_object=first, object=first, selected_editable_objects=things,
                                       selected_objects=things):
            bpy.ops.object.join()
    return first


def copy(thing, by=(0, 0, 0), turn=(0, 0, 0)):
    """Another one, moved by so much and turned around the middle of everything."""
    other = thing.copy()
    other.data = thing.data.copy()
    bpy.context.scene.collection.objects.link(other)
    other.matrix_world = Matrix.Translation(Vector(by)) @ _turned(turn) @ thing.matrix_world
    bpy.context.view_layer.update()
    for detail in [o for o in _all() if o.get("on") == thing.name]:
        again = copy(detail, by, turn)
        again["on"] = other.name
    return other


def mirror(thing, across="X"):
    """The same on the other side."""
    _settle(thing)
    other = thing.copy()
    other.data = thing.data.copy()
    bpy.context.scene.collection.objects.link(other)
    flip = Matrix.Diagonal([-1 if axis == across else 1 for axis in "XYZ"] + [1])
    other.data.transform(flip @ other.matrix_world)
    other.matrix_world = Matrix.Identity(4)
    other.data.flip_normals()
    for side, way in ((".r", ".l"), (".l", ".r")):
        if thing["bone"].endswith(side):
            other["bone"] = thing["bone"][:-2] + way
            break
    bpy.context.view_layer.update()
    for detail in [o for o in _all() if o.get("on") == thing.name]:
        again = mirror(detail, across)
        again["on"] = other.name
    return other


def _settle(thing):
    """Makes everything that modifiers do real, and its place its own."""
    bpy.context.view_layer.update()
    made = bpy.data.meshes.new_from_object(thing.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    made.transform(thing.matrix_world)
    thing.modifiers.clear()
    thing.data = made
    thing.matrix_world = Matrix.Identity(4)
    bpy.context.view_layer.update()


def _all():
    return [o for o in bpy.context.scene.collection.objects if o.get("das")]


# ---------------------------------------------------------------- small things that are only painted on


def _facing(facing):
    return Vector((0, 1, 0)).rotation_difference(Vector(facing).normalized()).to_matrix().to_4x4()


def _stand(thing, at, facing):
    thing.matrix_world = Matrix.Translation(Vector(at)) @ _facing(facing)
    bpy.context.view_layer.update()
    return thing


def bolts(places, facing, on, size=0.012, stuff=None, kind="hex"):
    """Bolt heads. `kind` is hex, round or socket. Without `stuff` they are of steel."""
    stuff = stuff or bare((0.42, 0.42, 0.44), rough=0.35)
    for at in places:
        high = size * 0.45
        if kind == "hex":
            lathe([(size * 1.35, 0), (size * 1.35, high * 0.25), (size * 0.2, high * 0.25)], stuff=stuff, on=on)
            washer = _all()[-1]
            head = lathe([(size, 0), (size, high), (0, high)], sides=6, round=size * 0.12, stuff=stuff, on=on)
            _stand(washer, at, facing)
        elif kind == "round":
            head = ball((size * 2, size * 1.1, size * 2), sides=24, stuff=stuff, on=on)
        else:
            ring = [(size, 0), (size, high), (size * 0.55, high), (size * 0.5, high * 0.1), (0, high * 0.1)]
            head = lathe(ring, sides=24, round=size * 0.1, stuff=stuff, on=on)
        _stand(head, at, facing)


def groove(points, facing, on, wide=0.006, deep=0.004):
    """A line where two sheets meet. It goes through the points, on a flat side."""
    facing = Vector(facing).normalized()
    for a, b in zip(points, points[1:]):
        a, b = Vector(a), Vector(b)
        along = b - a
        side = facing.cross(along).normalized()

        def build(form, along=along, side=side):
            rows = [(-wide, 0.0004), (-wide * 0.45, -deep), (wide * 0.45, -deep), (wide, 0.0004)]
            ends = [[form.verts.new(end + side * out + facing * up) for out, up in rows] for end in (a, b)]
            for i in range(3):
                form.faces.new((ends[0][i], ends[0][i + 1], ends[1][i + 1], ends[1][i]))

        thing = _new(_mesh(build), None, on, "groove")
        thing["sunk"] = 1
        if thing.data.polygons[1].normal.dot(facing) < 0:
            thing.data.flip_normals()


def recess(thing, facing, middle, wide, high, deep=0.030, stuff=None, gap=0.025):
    """A pressed field in a flat side, with a plate in it. `facing` is one of the six directions and `middle` lies on the
    side. `wide` and `high` are as seen from there. Gives the plate, for `bolts`, `groove` and `words` on it. That lies
    0.65 of `deep` below the side."""
    way = Vector(facing).normalized()
    at = Vector(middle)
    axis = max(range(3), key=lambda i: abs(way[i]))
    size = lambda w, h, d: [(d, h, w), (w, d, h), (w, h, d)][axis]
    cut(thing, box(size(wide, high, deep * 2), at=at, round=min(wide, high) * 0.06), round=deep * 0.33, steps=3)
    thick = deep * 0.5
    return box(size(wide - gap * 2, high - gap * 2, thick), at=at - way * (deep * 0.65 + thick / 2), round=0.005, stuff=stuff)


def louvres(middle, facing, wide, count, apart=0.045, stuff=None):
    """Slats over an opening, one above the other, which lean so that rain runs off. `facing` is along X or Z."""
    way = Vector(facing)
    for i in range(count):
        at = Vector(middle) + Vector((0, (i - (count - 1) / 2) * apart, 0))
        turn = (0, 0, way.x * 32) if way.x else (-way.z * 32, 0, 0)
        across = apart * 0.75
        box((across, 0.007, wide) if way.x else (wide, 0.007, across), at=at, turn=turn, round=0.002, stuff=stuff)


def corner(at, size, thick=0.012, stuff=None):
    """A guard of bent plate on the corner of a box whose middle is over 0 0 0. `at` is the corner itself."""
    middle = max(at[1] - size, 0)
    out = [math.copysign(1, at[0]), 1 if middle else -1, math.copysign(1, at[2])]
    for axis in range(3):
        place = [v + s * thick * 0.33 if i == axis else v - s * (size / 2 - thick * 0.8) for i, (v, s) in enumerate(zip(at, out))]
        box([thick if i == axis else size for i in range(3)], at=place, round=thick * 0.4, stuff=stuff)


def weld(points, on, thick=0.006, stuff=None, seed=0):
    """A bead of weld through the points."""
    stuff = stuff or bare((0.36, 0.34, 0.33), rough=0.45)
    bead = hose(points, thick, sides=12, stuff=stuff, on=on, smooth=1)
    for a, b in zip(points, points[1:]):
        a, b = Vector(a), Vector(b)
        count = max(2, int((b - a).length / (thick * 0.8)))
        for i in range(count):
            at = a.lerp(b, i / count)
            ball((thick * 2.6, thick * 1.2, thick * 2.2), at=at, sides=12, stuff=stuff, on=on)
            _all()[-1].rotation_mode = "QUATERNION"
            _all()[-1].rotation_quaternion = (b - a).to_track_quat("Y", "Z")
    bpy.context.view_layer.update()
    return bead


def words(text, at, facing, on, high=0.08, color=(0.9, 0.9, 0.88), worn=0.35, turn=0):
    """Letters sprayed onto a side."""
    letters = bpy.data.curves.new("words", "FONT")
    letters.body, letters.size, letters.align_x, letters.align_y = text, high * 1.4, "CENTER", "CENTER"
    letters.extrude, letters.resolution_u = 0.0, 6
    holder = bpy.data.objects.new("words", letters)
    bpy.context.scene.collection.objects.link(holder)
    bpy.context.view_layer.update()
    mesh = bpy.data.meshes.new_from_object(holder.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    bpy.data.objects.remove(holder)
    thing = _new(mesh, paint(color, wear=worn, under=on.data.materials[0]), on, "words")
    thing["flat"] = 1
    facing = Vector(facing).normalized()
    up = Vector((0, 1, 0)) if abs(facing.y) < 0.9 else Vector((0, 0, -1))
    right = up.cross(facing).normalized()
    frame = Matrix((right, facing.cross(right), facing)).transposed().to_4x4()
    thing.matrix_world = Matrix.Translation(Vector(at) + facing * 0.0006) @ frame @ Matrix.Rotation(math.radians(turn), 4, "Z")
    bpy.context.view_layer.update()
    return thing


# ---------------------------------------------------------------- materials


class _Nodes:
    """Builds the nodes of a material with less writing."""

    def __init__(self, name):
        self.material = bpy.data.materials.new(name)
        self.material.use_nodes = True
        self.tree = self.material.node_tree
        self.tree.nodes.clear()

    def add(self, kind, inputs=None, **settings):
        node = self.tree.nodes.new(kind)
        for key, value in settings.items():
            setattr(node, key, value)
        for key, value in (inputs or {}).items():
            self.set(node.inputs[key], value)
        return node

    def set(self, socket, value):
        if isinstance(value, bpy.types.NodeSocket):
            self.tree.links.new(value, socket)
        elif isinstance(value, (tuple, list)) and len(value) == 3 and len(socket.default_value) == 4:
            socket.default_value = (*value, 1)
        else:
            socket.default_value = value

    def math(self, kind, a, b=0.0, c=0.0, clamp=False):
        node = self.add("ShaderNodeMath", operation=kind, use_clamp=clamp)
        for socket, value in zip(node.inputs, (a, b, c)):
            self.set(socket, value)
        return node.outputs[0]

    def mix(self, part, a, b):
        """Two colours."""
        node = self.add("ShaderNodeMix", data_type="RGBA")
        self.set(node.inputs[0], part)
        self.set(node.inputs[6], a)
        self.set(node.inputs[7], b)
        return node.outputs[2]

    def blend(self, part, a, b):
        """Two numbers."""
        node = self.add("ShaderNodeMix", data_type="FLOAT")
        self.set(node.inputs[0], part)
        self.set(node.inputs[2], a)
        self.set(node.inputs[3], b)
        return node.outputs[0]

    def step(self, value, low, high):
        node = self.add("ShaderNodeMapRange", interpolation_type="SMOOTHSTEP")
        for i, v in enumerate((value, low, high, 0.0, 1.0)):
            self.set(node.inputs[i], v)
        return node.outputs[0]

    def noise(self, size, detail=4, rough=0.55, stretch=(1, 1, 1), warp=0.0, seed=0.0):
        where = self.add("ShaderNodeNewGeometry").outputs["Position"]
        node = self.add("ShaderNodeMapping", {"Vector": where, "Scale": stretch, "Location": (seed, seed * 2.3, seed * 0.7)})
        inputs = {"Vector": node.outputs[0], "Scale": 1 / (size * NOW["fine"]), "Detail": detail, "Roughness": rough, "Distortion": warp}
        return self.add("ShaderNodeTexNoise", inputs).outputs[0]

    def edges(self, wide):
        """1 on edges that stick out, and 0 on flat sides."""
        wide *= NOW["fine"]
        flat = self.add("ShaderNodeNewGeometry").outputs["Normal"]
        soft = self.add("ShaderNodeBevel", {"Radius": wide}, samples=8).outputs[0]
        near = self.add("ShaderNodeVectorMath", {0: flat, 1: soft}, operation="DOT_PRODUCT").outputs["Value"]
        corner = self.math("SUBTRACT", 1.0, near)
        # The same is true of corners that go in. There something is near.
        return self.math("MULTIPLY", self.step(corner, 0.004, 0.10), self.step(self.open(wide * 1.5 / NOW["fine"]), 0.45, 0.62))

    def open(self, far):
        """1 where there is room in front, and 0 deep in a corner."""
        return self.add("ShaderNodeAmbientOcclusion", {"Distance": far * NOW["fine"]}, samples=8).outputs["AO"]

    def done(self, color, rough, metal, high=None, bump=0.0, glow=None, round=0.0015):
        """`high` moves the surface by up to `bump` metres."""
        round, bump = round * NOW["fine"], bump * NOW["fine"]
        facing = self.add("ShaderNodeBevel", {"Radius": round}, samples=8).outputs[0]
        if high is not None and bump > 0:
            facing = self.add("ShaderNodeBump", {"Height": high, "Distance": bump, "Strength": 1.0, "Normal": facing}).outputs[0]
        surface = self.add("ShaderNodeBsdfPrincipled", {"Base Color": color, "Roughness": rough, "Metallic": metal,
                                                        "Normal": facing})
        if glow is not None:
            self.set(surface.inputs["Emission Color"], glow)
            surface.inputs["Emission Strength"].default_value = 1.0
        surface.name = "surface"
        out = self.add("ShaderNodeOutputMaterial", {"Surface": surface.outputs[0]})
        out.name = "out"
        self.material["glows"] = int(glow is not None)
        return self.material


def keeps(stuff):
    """This keeps its own colour when a game gives the model a tint, such as the colour of a team: `RUBBER = keeps(plastic(...))`.
    It counts for whole parts, and flesh and bare metal need no such word: they always keep
    theirs."""
    stuff["keeps"] = 1
    return stuff


def up_close(stuff, material):
    """From close by, the pattern of one of the engine's materials lies on this, such as "rock", "bark" or "concrete". For what
    is so large that its pictures get soft. All parts with the same skin need the same one, and none may glow."""
    stuff["close"] = material
    return stuff


def _dirt(n, color, rough, metal, dirt, tone=(0.055, 0.045, 0.036)):
    """Dust and grease in corners, and thin runs down the sides."""
    if dirt <= 0:
        return color, rough, metal
    deep = n.math("SUBTRACT", 1.0, n.open(0.12))
    spots = n.noise(0.16, 6, 0.65)
    runs = n.noise(0.05, 4, 0.6, stretch=(1, 0.06, 1))
    where = n.math("MULTIPLY", n.step(n.math("ADD", n.math("MULTIPLY", deep, 1.3), n.math("MULTIPLY", spots, 0.45)), 0.35, 0.95), 1.0)
    where = n.math("ADD", where, n.math("MULTIPLY", n.step(runs, 0.58, 0.80), 0.35), clamp=True)
    where = n.math("MULTIPLY", where, dirt, clamp=True)
    return n.mix(where, color, tone), n.blend(where, rough, 0.88), n.blend(where, metal, 0.0)


def paint(color, rough=0.45, wear=0.5, dirt=0.5, under=None, metal=(0.56, 0.55, 0.53), primer=(0.22, 0.10, 0.06), seed=0):
    """Painted metal. `wear` from 0 to 1 is how much of it is chipped off, first at the edges."""
    n = _Nodes("paint")
    tone = n.noise(0.35, 5, 0.6, seed=seed)
    fine = n.noise(0.004, 2, 0.5, seed=seed)
    dark = tuple(v * 0.80 for v in color)
    pale = tuple(min(1, v * 1.08 + 0.015) for v in color)
    own = n.mix(n.step(tone, 0.35, 0.65), dark, pale)
    gloss = n.math("ADD", rough - 0.05, n.math("MULTIPLY", tone, 0.12))
    high = n.math("MULTIPLY", fine, 0.12)
    chips = n.math("ADD", n.math("MULTIPLY", n.noise(0.022, 8, 0.72, seed=seed + 3), 0.62),
                   n.math("MULTIPLY", n.noise(0.17, 4, 0.6, seed=seed + 5), 0.38))
    reach = n.math("ADD", n.math("MULTIPLY", n.edges(0.012), 0.10 + 0.32 * wear), wear * 0.17)
    left = n.math("ADD", chips, reach)
    gone = n.step(left, 0.735, 0.755) if wear > 0 else 0.0
    ring = n.step(left, 0.705, 0.725) if wear > 0 else 0.0
    if under is None:
        scratched = n.noise(0.006, 4, 0.7, stretch=(1, 0.1, 1), seed=seed)
        steel = n.mix(scratched, tuple(v * 0.6 for v in metal), metal)
        own = n.mix(ring, own, primer)
        own = n.mix(gone, own, steel)
        gloss = n.blend(gone, n.blend(ring, gloss, 0.75), n.math("ADD", 0.28, n.math("MULTIPLY", scratched, 0.25)))
        shine = gone
    else:
        # Letters let the paint under them show.
        base = under.node_tree.nodes["surface"].inputs["Base Color"]
        source = under.get("flat") or list(base.default_value)[:3]
        own = n.mix(gone, own, tuple(source))
        shine = 0.0
    high = n.math("SUBTRACT", high, n.math("MULTIPLY", ring, 0.5))
    own, gloss, shine = _dirt(n, own, gloss, shine, dirt)
    material = n.done(own, gloss, shine, high, 0.0006)
    material["flat"] = list(color)
    return material


def bare(color=(0.45, 0.45, 0.47), rough=0.32, dirt=0.35, brushed=None, seed=0):
    """Metal without paint. `brushed` is the way its fine lines go: X, Y or Z."""
    n = _Nodes("bare")
    stretch = {None: (1, 1, 1), "X": (0.03, 1, 1), "Y": (1, 0.03, 1), "Z": (1, 1, 0.03)}[brushed]
    lines = n.noise(0.0025 if brushed else 0.012, 5, 0.65, stretch=stretch, seed=seed)
    tone = n.noise(0.14, 6, 0.62, seed=seed + 1)
    rubbed = n.edges(0.007)
    own = n.mix(tone, tuple(v * 0.62 for v in color), tuple(min(1, v * 1.08) for v in color))
    own = n.mix(n.math("MULTIPLY", rubbed, 0.6), own, tuple(min(1, v * 1.5 + 0.05) for v in color))
    gloss = n.math("ADD", rough - 0.12, n.math("ADD", n.math("MULTIPLY", tone, 0.20), n.math("MULTIPLY", lines, 0.08)))
    gloss = n.blend(rubbed, gloss, max(0.12, rough - 0.12))
    own, gloss, shine = _dirt(n, own, gloss, 1.0, dirt)
    return n.done(own, gloss, shine, lines, 0.00022)


def plastic(color, rough=0.5, dirt=0.35, grain=0.0004, seed=0):
    """Hard plastic, rubber if it is dark and rough, or a cast grip."""
    n = _Nodes("plastic")
    tone = n.noise(0.2, 5, 0.6, seed=seed)
    fine = n.noise(0.0016, 2, 0.5, seed=seed)
    rubbed = n.edges(0.008)
    own = n.mix(tone, tuple(v * 0.86 for v in color), tuple(min(1, v * 1.08) for v in color))
    own = n.mix(n.math("MULTIPLY", rubbed, 0.5), own, tuple(min(1, v * 1.7 + 0.03) for v in color))
    gloss = n.math("SUBTRACT", n.math("ADD", rough - 0.05, n.math("MULTIPLY", tone, 0.12)), n.math("MULTIPLY", rubbed, 0.12))
    own, gloss, shine = _dirt(n, own, gloss, 0.0, dirt)
    return n.done(own, gloss, shine, fine, grain)


def cloth(color, rough=0.85, dirt=0.4, thread=0.0022, folds=0.0, seed=0):
    """Woven cloth. `folds` is how high its creases are, in metres."""
    n = _Nodes("cloth")
    where = n.add("ShaderNodeNewGeometry").outputs["Position"]
    waves = []
    for turn in ((0.6, 0.8, 0.0), (0.6, -0.8, 0.0)):
        turned = n.add("ShaderNodeVectorRotate", {"Vector": where, "Rotation": turn}, rotation_type="EULER_XYZ").outputs[0]
        waves.append(n.add("ShaderNodeTexWave", {"Vector": turned, "Scale": 0.32 / thread, "Distortion": 0.3}).outputs[1])
    weave = n.math("MAXIMUM", *waves)
    tone = n.noise(0.25, 5, 0.6, seed=seed)
    own = n.mix(tone, tuple(v * 0.75 for v in color), tuple(min(1, v * 1.1) for v in color))
    own = n.mix(n.math("MULTIPLY", n.math("SUBTRACT", 1.0, weave), 0.35), own, tuple(v * 0.45 for v in color))
    high = n.math("MULTIPLY", weave, 0.0005)
    if folds > 0:
        creases = n.noise(0.11, 3, 0.5, stretch=(0.7, 1.6, 0.7), warp=1.6, seed=seed + 2)
        high = n.math("ADD", high, n.math("MULTIPLY", n.math("ABSOLUTE", n.math("SUBTRACT", creases, 0.5)), folds * 4))
    own, gloss, shine = _dirt(n, own, rough, 0.0, dirt)
    return n.done(own, gloss, shine, high, 1.0)


def glass(color=(0.02, 0.025, 0.03), rough=0.06, metal=0.0):
    """Dark glass that nobody can see through: screens, visors, lenses."""
    n = _Nodes("glass")
    smears = n.noise(0.06, 6, 0.65, warp=0.8)
    return n.done(color, n.math("ADD", rough, n.math("MULTIPLY", n.step(smears, 0.5, 0.8), 0.12)), metal, round=0.0008)


def light(color, strong=1.0):
    """Shines by itself."""
    n = _Nodes("light")
    return n.done(tuple(v * 0.5 for v in color), 0.4, 0.0, glow=tuple(min(1, v * strong) for v in color))


def _cells(n, size, stretch=(1, 1, 1), warp=0.35, seed=0):
    """How far it is to the edge of a scale, and a number for each scale."""
    where = n.add("ShaderNodeNewGeometry").outputs["Position"]
    lean = n.add("ShaderNodeTexNoise", {"Vector": where, "Scale": 0.35 / (size * NOW["fine"]), "Detail": 2.0}).outputs[1]
    lean = n.add("ShaderNodeVectorMath", {0: lean, 1: (0.5, 0.5, 0.5)}, operation="SUBTRACT").outputs[0]
    lean = n.add("ShaderNodeVectorMath", {0: lean, "Scale": size * NOW["fine"] * warp * 4}, operation="SCALE").outputs[0]
    where = n.add("ShaderNodeVectorMath", {0: where, 1: lean}, operation="ADD").outputs[0]
    where = n.add("ShaderNodeMapping", {"Vector": where, "Scale": stretch, "Location": (seed, seed * 1.7, seed * 0.3)}).outputs[0]
    inputs = {"Vector": where, "Scale": 1 / (size * NOW["fine"])}
    edge = n.add("ShaderNodeTexVoronoi", inputs, feature="DISTANCE_TO_EDGE").outputs["Distance"]
    own = n.add("ShaderNodeTexVoronoi", inputs, feature="F1").outputs["Color"]
    return edge, n.add("ShaderNodeSeparateColor", {"Color": own}).outputs[0]


def hide(color, under=(0.35, 0.10, 0.08), scale=0.011, wet=0.45, spots=None, veins=0.5, glow=None, seed=0):
    """Living skin: small scales, wrinkles, veins, and `under` shining through where it is thin. `wet` is how much of it
    shines, `spots` a second colour, and `glow` a light inside that shines through between the veins."""
    n = _Nodes("hide")
    edge, own = _cells(n, scale, seed=seed)
    plate = n.step(edge, 0.02, 0.22)
    fine, _ = _cells(n, scale * 0.28, seed=seed + 3)
    big, wrinkle = n.noise(0.22, 6, 0.6, seed=seed), n.noise(0.055, 5, 0.6, stretch=(0.5, 1.6, 1.0), warp=1.8, seed=seed + 1)
    crease = n.step(n.math("ABSOLUTE", n.math("SUBTRACT", wrinkle, 0.5)), 0.0, 0.07)
    vein = n.noise(0.13, 3, 0.5, warp=2.4, seed=seed + 5)
    vein = n.math("SUBTRACT", 1.0, n.step(n.math("ABSOLUTE", n.math("SUBTRACT", vein, 0.5)), 0.004, 0.030))
    vein = n.math("MULTIPLY", n.math("MULTIPLY", vein, veins), n.step(big, 0.42, 0.62))
    tone = n.mix(big, tuple(v * 0.45 for v in color), tuple(min(1, v * 1.25) for v in color))
    if spots:
        tone = n.mix(n.step(n.noise(0.075, 4, 0.55, warp=0.7, seed=seed + 7), 0.54, 0.62), tone, spots)
    tone = n.mix(n.math("MULTIPLY", n.math("SUBTRACT", own, 0.5), 0.5, clamp=True), tone, tuple(min(1, v * 1.7) for v in color))
    deep = n.math("SUBTRACT", 1.0, n.open(0.05))
    low = n.math("MULTIPLY", n.math("SUBTRACT", 1.0, n.math("MULTIPLY", plate, crease)), 0.75)
    tone = n.mix(n.math("MAXIMUM", n.math("MULTIPLY", deep, 0.9), n.math("MULTIPLY", low, 0.6)), tone, tuple(v * 0.55 for v in under))
    tone = n.mix(n.math("MULTIPLY", vein, 0.6), tone, under)
    gloss = n.math("SUBTRACT", 0.72, n.math("MULTIPLY", n.step(n.math("ADD", n.noise(0.10, 5, 0.6, seed=seed + 9), n.math("MULTIPLY", deep, 0.35)), 0.38, 0.72), wet * 0.95))
    high = n.math("ADD", n.math("MULTIPLY", plate, 0.42), n.math("MULTIPLY", n.step(fine, 0.0, 0.2), 0.10))
    high = n.math("ADD", high, n.math("ADD", n.math("MULTIPLY", crease, 0.55), n.math("MULTIPLY", vein, 0.7)))
    if glow:
        thin = n.math("MULTIPLY", n.step(big, 0.44, 0.74), n.math("SUBTRACT", 1.0, n.math("MULTIPLY", vein, 1.4, clamp=True)))
        glow = n.mix(n.math("MULTIPLY", thin, n.blend(crease, 0.55, 1.0)), tuple(v * 0.03 for v in glow), glow)
    return n.done(tone, gloss, 0.0, high, scale * 0.16, glow=glow)


def fur(color, back=None, belly=None, long=0.030, way="Z", patches=None, rough=0.86, dirt=0.35, seed=0):
    """A short coat of hair that lies along `way`. `back` and `belly` are the colours of what looks up and down, and
    `patches` a colour for large spots. For a mane or a tail, add thin `horn`s in the same material."""
    n = _Nodes("fur")
    along = {"X": (0.10, 1, 1), "Y": (1, 0.10, 1), "Z": (1, 1, 0.10)}[way]
    hair = n.noise(long * 0.12, 5, 0.7, stretch=along, warp=0.6, seed=seed)
    locks = n.noise(long * 0.55, 4, 0.6, stretch=tuple(v * 2 if v < 1 else v for v in along), warp=1.2, seed=seed + 1)
    big = n.noise(0.25, 5, 0.6, seed=seed + 2)
    tone = n.mix(big, tuple(v * 0.72 for v in color), tuple(min(1, v * 1.2) for v in color))
    if patches:
        tone = n.mix(n.step(n.noise(0.19, 4, 0.6, warp=0.8, seed=seed + 6), 0.55, 0.60), tone, patches)
    up = n.add("ShaderNodeSeparateXYZ", {0: n.add("ShaderNodeNewGeometry").outputs["Normal"]}).outputs[1]
    up = n.math("ADD", up, n.math("MULTIPLY", n.math("SUBTRACT", locks, 0.5), 0.8))
    if back:
        tone = n.mix(n.step(up, 0.55, 0.95), tone, back)
    if belly:
        tone = n.mix(n.step(n.math("MULTIPLY", up, -1.0), 0.15, 0.65), tone, belly)
    tone = n.mix(n.math("MULTIPLY", n.math("SUBTRACT", 1.0, n.step(locks, 0.34, 0.60)), 0.55), tone, tuple(v * 0.35 for v in color))
    tone = n.mix(n.math("MULTIPLY", n.step(hair, 0.50, 0.72), 0.40), tone, tuple(min(1, v * 1.9) for v in color))
    tone, gloss, shine = _dirt(n, tone, rough, 0.0, dirt)
    high = n.math("ADD", n.math("MULTIPLY", hair, 0.5), locks)
    return n.done(tone, gloss, shine, high, long * 0.16)


def chitin(color, edge=(0.42, 0.24, 0.12), rough=0.28, dirt=0.35, seed=0):
    """The hard plates of insects and crabs: polished where it sticks out, pitted, lighter at its thin edges."""
    n = _Nodes("chitin")
    big, streak = n.noise(0.20, 6, 0.6, seed=seed), n.noise(0.045, 6, 0.65, stretch=(1.6, 1.0, 0.22), warp=0.5, seed=seed + 1)
    rubbed = n.edges(0.012)
    pit, _ = _cells(n, 0.010, warp=0.6, seed=seed)
    pits = n.math("SUBTRACT", 1.0, n.step(pit, 0.36, 0.52))
    scratch = n.step(n.noise(0.03, 3, 0.5, stretch=(0.06, 1.2, 1.2), warp=0.3, seed=seed + 4), 0.70, 0.74)
    tone = n.mix(big, tuple(v * 0.35 for v in color), tuple(min(1, v * 1.35) for v in color))
    tone = n.mix(n.math("MULTIPLY", n.step(streak, 0.45, 0.75), 0.55), tone, tuple(min(1, a * 0.6 + b * 0.5) for a, b in zip(color, edge)))
    tone = n.mix(n.math("MULTIPLY", rubbed, 0.75), tone, edge)
    tone = n.mix(n.math("MULTIPLY", scratch, 0.5), tone, tuple(min(1, v * 1.4) for v in edge))
    gloss = n.math("ADD", rough, n.math("ADD", n.math("MULTIPLY", streak, 0.18), n.math("MULTIPLY", scratch, 0.3)))
    high = n.math("SUBTRACT", n.math("ADD", n.math("MULTIPLY", streak, 0.8), pits), n.math("MULTIPLY", scratch, 0.4))
    tone, gloss, shine = _dirt(n, tone, gloss, 0.0, dirt)
    return n.done(tone, gloss, shine, high, 0.0010)


def flesh(color=(0.52, 0.30, 0.21), red=(0.50, 0.13, 0.09), shade=None, marks=(), pores=1.0, wet=0.35, seed=0):
    """Human skin: pores, fine lines, blotches, and redder where it is thin. `marks` has (point, reach, colour, how much) for
    lips, a red nose, stubble and rings under the eyes. `shade` is the colour deep in wrinkles. Light goes into it."""
    n = _Nodes("flesh")
    where = n.add("ShaderNodeNewGeometry").outputs["Position"]
    big, small = n.noise(0.045, 5, 0.6, seed=seed), n.noise(0.007, 4, 0.6, seed=seed + 1)
    pore, own = _cells(n, 0.0023, warp=0.5, seed=seed)
    lines = n.noise(0.0045, 4, 0.6, stretch=(0.5, 1.6, 1.0), warp=1.4, seed=seed + 2)
    crease = n.step(n.math("ABSOLUTE", n.math("SUBTRACT", lines, 0.5)), 0.0, 0.06)
    tone = n.mix(n.step(big, 0.35, 0.70), tuple(v * 0.90 for v in color), tuple(min(1, v * 1.08) for v in color))
    tone = n.mix(n.math("MULTIPLY", n.step(n.noise(0.028, 5, 0.62, seed=seed + 4), 0.45, 0.72), 0.30), tone, red)
    tone = n.mix(n.math("MULTIPLY", n.step(small, 0.62, 0.80), 0.22), tone, tuple(v * 0.62 for v in color))
    for i, (point, reach, stain, much) in enumerate(marks):
        reach = reach if isinstance(reach, (tuple, list)) else (reach,) * 3
        for side in (1, -1) if point[0] else (1,):
            away = n.add("ShaderNodeVectorMath", {0: where, 1: (point[0] * side, *point[1:])}, operation="SUBTRACT").outputs[0]
            away = n.add("ShaderNodeVectorMath", {0: away, 1: reach}, operation="DIVIDE").outputs[0]
            away = n.add("ShaderNodeVectorMath", {0: away}, operation="LENGTH").outputs["Value"]
            rough_edge = n.math("ADD", away, n.math("MULTIPLY", n.math("SUBTRACT", small, 0.5), 0.35))
            tone = n.mix(n.math("MULTIPLY", n.math("SUBTRACT", 1.0, n.step(rough_edge, 0.45, 1.0)), much), tone, stain)
    deep = n.math("SUBTRACT", 1.0, n.open(0.012))
    tone = n.mix(n.math("MULTIPLY", n.step(deep, 0.25, 0.9), 0.55), tone, shade or tuple(v * 0.45 for v in red))
    gloss = n.math("SUBTRACT", n.math("ADD", 0.62, n.math("MULTIPLY", small, 0.12)), n.math("MULTIPLY", n.step(big, 0.40, 0.65), wet * 0.45))
    high = n.math("ADD", n.math("MULTIPLY", n.step(pore, 0.0, 0.30), 0.55 * pores), n.math("MULTIPLY", crease, 0.45 * pores))
    made = n.done(tone, gloss, 0.0, high, 0.00016)
    made["soft"] = 0.8
    return made


def tusk(color=(0.72, 0.62, 0.44), stain=(0.10, 0.045, 0.02), rough=0.32, seed=0):
    """Teeth, claws and bone: stained where they come out, with cracks along them."""
    n = _Nodes("tusk")
    lines = n.noise(0.010, 6, 0.65, stretch=(1.0, 0.16, 1.0), seed=seed)
    big = n.noise(0.09, 5, 0.6, seed=seed + 1)
    deep = n.step(n.math("ADD", n.math("SUBTRACT", 1.0, n.open(0.05)), n.math("MULTIPLY", big, 0.35)), 0.25, 0.85)
    crack = n.step(lines, 0.66, 0.72)
    tone = n.mix(lines, tuple(v * 0.70 for v in color), tuple(min(1, v * 1.15) for v in color))
    tone = n.mix(n.math("MAXIMUM", n.math("MULTIPLY", deep, 0.92), n.math("MULTIPLY", crack, 0.6)), tone, stain)
    gloss = n.math("ADD", rough, n.math("ADD", n.math("MULTIPLY", deep, 0.25), n.math("MULTIPLY", lines, 0.15)))
    return n.done(tone, gloss, 0.0, n.math("SUBTRACT", lines, crack), 0.0008)


def stone(color=(0.32, 0.30, 0.27), rough=0.85, seed=0):
    n = _Nodes("stone")
    big, small, grit = n.noise(0.5, 8, 0.62, seed=seed), n.noise(0.05, 8, 0.7, seed=seed), n.noise(0.004, 3, 0.6)
    own = n.mix(big, tuple(v * 0.55 for v in color), tuple(min(1, v * 1.35) for v in color))
    own = n.mix(n.step(small, 0.55, 0.75), own, tuple(v * 0.5 for v in color))
    own = n.mix(n.math("MULTIPLY", n.edges(0.02), 0.5), own, tuple(min(1, v * 1.7) for v in color))
    high = n.math("ADD", n.math("MULTIPLY", small, 1.0), n.math("MULTIPLY", grit, 0.15))
    own, gloss, shine = _dirt(n, own, rough, 0.0, 0.5)
    return n.done(own, gloss, shine, high, 0.006, round=0.004)


def ice(color=(0.20, 0.42, 0.52), frost=(0.74, 0.82, 0.86), rough=0.16, snow=0.6, seed=0):
    """Old ice: dark and blue where it is deep, clear where it is smooth, with white cracks inside, and frost on its edges and
    on whatever looks up. `snow` is how much of that there is."""
    n = _Nodes("ice")
    big, small = n.noise(0.7, 6, 0.6, warp=0.6, seed=seed), n.noise(0.06, 6, 0.65, seed=seed + 1)
    # Cracks run straight, from one to the next, and only here and there.
    where = n.add("ShaderNodeNewGeometry").outputs["Position"]
    pane = n.add("ShaderNodeTexVoronoi", {"Vector": n.add("ShaderNodeMapping", {"Vector": where, "Scale": (1, 0.55, 1), "Location": (seed, 0.4, seed)}).outputs[0],
                                          "Scale": 1 / (0.26 * NOW["fine"])}, feature="DISTANCE_TO_EDGE").outputs["Distance"]
    crack = n.math("MULTIPLY", n.math("SUBTRACT", 1.0, n.step(pane, 0.0, 0.018)), n.step(n.noise(0.35, 3, 0.5, seed=seed + 2), 0.48, 0.60))
    layers = n.noise(0.16, 4, 0.55, stretch=(0.25, 1.6, 0.25), warp=0.8, seed=seed + 3)
    own = n.mix(big, tuple(v * 0.16 for v in color), tuple(v * 0.80 for v in color))
    own = n.mix(n.math("MULTIPLY", n.step(layers, 0.50, 0.72), 0.45), own, tuple(min(1, v * 1.7) for v in color))
    own = n.mix(n.math("MULTIPLY", crack, 0.50), own, frost)
    up = n.add("ShaderNodeSeparateXYZ", {0: n.add("ShaderNodeNewGeometry").outputs["Normal"]}).outputs["Y"]
    lies = n.step(n.math("ADD", up, n.math("MULTIPLY", n.math("SUBTRACT", small, 0.5), 0.7)), 0.45, 0.80)
    white = n.math("MULTIPLY", n.math("MAXIMUM", lies, n.math("MULTIPLY", n.edges(0.05), 0.7)), snow, clamp=True)
    white = n.math("MAXIMUM", white, n.math("MULTIPLY", n.step(big, 0.64, 0.80), snow * 0.5), clamp=True)
    own = n.mix(white, own, frost)
    gloss = n.blend(white, n.math("ADD", rough, n.math("MULTIPLY", small, 0.10)), 0.80)
    high = n.math("ADD", n.math("MULTIPLY", small, 0.7), n.math("MULTIPLY", crack, -0.4))
    return n.done(own, gloss, 0.0, high, 0.010, round=0.008)


# ---------------------------------------------------------------- from parts to a model


@contextmanager
def asset(name, triangles=8000, bend=30, margin=8):
    """One model. `triangles` is how many it may have at most. Each `skin=` name of its parts gets pictures of its own."""
    for old in list(bpy.data.objects):
        bpy.data.objects.remove(old)
    NOW.update(skin="a", bone="")
    start = time.time()
    yield
    parts = _all()
    if BONES and any(not part["bone"] for part in parts):
        raise ArtError(f"every part of {name} needs a bone, because it has a skeleton. Make them inside of: with bone(\"{BONES[0][0]}\"):")
    if not parts:
        raise ArtError(f"{name} has no parts. Make them inside of: with asset(\"{name}\"):")
    for part in parts:
        smooth = part.get("smooth")
        _settle(part)
        if not smooth or part.get("on"):
            _smooth(part, bend)
        else:
            part.data.shade_smooth()
    solid = [part for part in parts if not part.get("on")]
    details = [part for part in parts if part.get("on")]
    if QUICK:
        _picture(name, parts)
        MADE.append((name, 0))
        return
    _export(name, solid, details, triangles, margin)
    count = MADE[-1][1]
    print(f"ART {name}: {len(solid)} parts, {len(details)} painted on, {count} triangles, {time.time() - start:.0f} s")


def _smooth(thing, angle):
    with bpy.context.temp_override(object=thing, active_object=thing, selected_editable_objects=[thing], selected_objects=[thing]):
        bpy.ops.object.shade_smooth_by_angle(angle=math.radians(angle), keep_sharp_edges=True)
    # Large flat sides stay flat, and the narrow round edges between them take all of the bend.
    more = thing.modifiers.new("flat", "WEIGHTED_NORMAL")
    more.keep_sharp, more.weight, more.mode = True, 100, "FACE_AREA"
    _settle(thing)


def _spots(face):
    """Points all over a face, every 2 cm or so. A large side may show only at its rim."""
    spots, middle = [], face.calc_center_median()
    corners = [v.co for v in face.verts]
    for a, b in zip(corners, corners[1:] + corners[:1]):
        along = min(16, max(1, math.ceil((b - a).length / 0.02)))
        inwards = min(20, max(1, math.ceil((middle - (a + b) / 2).length / 0.02)))
        for i in range(along):
            edge = a.lerp(b, (i + 0.5) / along)
            spots += [edge.lerp(middle, 0.03 + 0.97 * j / inwards) for j in range(inwards)]
    return spots + [middle]


def _hide_inside(things, slides=0.0):
    """Takes away what nobody can see, because it is inside of other parts. What bends also shows what is covered at rest, such
    as a shoulder under a lapel, so everything within `slides` of what can be seen stays."""
    points, faces = [], []
    for thing in things:
        first = len(points)
        points += [v.co.copy() for v in thing.data.vertices]
        faces += [[first + i for i in face.vertices] for face in thing.data.polygons]
    tree = BVHTree.FromPolygons(points, faces)
    ways = []
    for i in range(48):
        z = 1 - (i + 0.5) / 24
        r, a = math.sqrt(max(0, 1 - z * z)), i * 2.399963
        ways.append(Vector((r * math.cos(a), r * math.sin(a), z)))
    lost = 0
    for thing in things:
        form = bmesh.new()
        form.from_mesh(thing.data)
        gone = []
        for face in form.faces:
            spots = _spots(face)
            seen = any(way.dot(face.normal) > 0.05 and tree.ray_cast(spot + face.normal * 2e-4, way, 60)[0] is None
                       for spot in spots for way in [face.normal, *ways])
            if not seen:
                gone.append(face)
        if slides > 0 and gone:
            away = set(gone)
            shown = [face.calc_center_median() for face in form.faces if face not in away]
            near = KDTree(len(shown))
            for i, at in enumerate(shown):
                near.insert(at, i)
            near.balance()
            gone = [face for face in gone if not shown or near.find(face.calc_center_median())[2] > slides]
        lost += len(gone)
        if len(gone) < len(form.faces):
            bmesh.ops.delete(form, geom=gone, context="FACES")
            form.to_mesh(thing.data)
        else:
            thing.data.clear_geometry()
        form.free()
    return lost


def _count(things):
    return sum(sum(len(face.vertices) - 2 for face in thing.data.polygons) for thing in things)


def _select(things, active):
    bpy.context.view_layer.update()
    for own in bpy.context.view_layer.objects:
        if own:
            own.select_set(own in things)
    bpy.context.view_layer.objects.active = active


def _off(rough, tree, points):
    """How far a rough version of a part is from the fine one, both ways: usually, and at most."""
    own = [v.co.copy() for v in rough.data.vertices]
    own += [face.center.copy() for face in rough.data.polygons]
    away = sorted((tree.find_nearest(p)[3] or 0.0) for p in own[::max(1, len(own) // 400)])
    if rough.data.polygons:
        other = BVHTree.FromPolygons([v.co for v in rough.data.vertices], [face.vertices for face in rough.data.polygons])
        away = sorted(away + [other.find_nearest(p)[3] or 0.0 for p in points])
    return away[int(len(away) * 0.9)], away[-1]


def _spend(low, triangles):
    """Takes triangles away where that is seen least, until the model has no more than it may."""
    ladders = []
    for part in low:
        fine = part.data
        tree = BVHTree.FromPolygons([v.co for v in fine.vertices], [face.vertices for face in fine.polygons])
        points = [v.co.copy() for v in list(fine.vertices)[::max(1, len(fine.vertices) // 400)]]
        steps = [(_count([part]), 0.0, 0.0, fine)]
        # From very rough to nearly fine. Whatever has few triangles stays as it is.
        while steps[-1][0] > 24 and len(steps) < 12:
            rough = part.copy()
            rough.data = steps[-1][3].copy()
            bpy.context.scene.collection.objects.link(rough)
            more = rough.modifiers.new("fewer", "DECIMATE")
            more.ratio, more.use_collapse_triangulate = 0.55, True
            _settle(rough)
            count = _count([rough])
            usual, most = _off(rough, tree, points)
            mesh = rough.data
            bpy.data.objects.remove(rough)
            if count >= steps[-1][0] * 0.95 or count < 8:
                break
            steps.append((count, max(usual, steps[-1][1]), max(most, steps[-1][2]), mesh))
        ladders.append(steps)
    # The next step is always the one that costs the least for each triangle that it saves.
    now = [0] * len(low)
    count = sum(steps[0][0] for steps in ladders)
    while count > triangles:
        best, which = None, None
        for i, steps in enumerate(ladders):
            if now[i] + 1 < len(steps):
                before, after = steps[now[i]], steps[now[i] + 1]
                cost = (after[1] ** 2 - before[1] ** 2) * max(low[i].dimensions) * low[i].get("matters", 1.0) / (before[0] - after[0]) + after[1] * 1e-9
                if best is None or cost < best:
                    best, which = cost, i
        if which is None:
            break
        count -= ladders[which][now[which]][0] - ladders[which][now[which] + 1][0]
        now[which] += 1
    for part, steps, chosen in zip(low, ladders, now):
        part.data = steps[chosen][3]
        # How far the painter has to look for the fine part.
        part["off"] = steps[chosen][2]
        part["fewer"] = int(chosen > 0)
    off = sorted(steps[chosen][1] for steps, chosen in zip(ladders, now))
    print(f"ART {count} triangles are left of {sum(steps[0][0] for steps in ladders)}, {off[len(off) // 2] * 1000:.1f} mm off, {off[-1] * 1000:.1f} at most")


def _export(name, solid, details, triangles, margin):
    scene = bpy.context.scene
    # What is painted: all parts as fine as they are. Each more object costs a second for each picture, so what lies on one
    # part becomes one.
    fine = {part.name: part for part in solid}
    owners = {}
    for detail in details:
        owners.setdefault(detail["on"], []).append((detail, _sticks_out(detail)))
    details = []
    for owner, own in owners.items():
        whole = join([detail for detail, _ in own])
        whole["on"], whole["out"] = owner, max(out for _, out in own)
        details.append(whole)
    low = []
    for part in solid:
        if part["bone"] and part["bone"] != "soft":
            part.vertex_groups.new(name=part["bone"]).add(range(len(part.data.vertices)), 1.0, "REPLACE")
        light_one = part.copy()
        light_one.data = part.data.copy()
        light_one["high"] = part.name
        scene.collection.objects.link(light_one)
        low.append(light_one)
    _hide_inside(low, 0.02 if BONES else 0.0)
    for empty in [part for part in low if not part.data.polygons]:
        low.remove(empty)
        bpy.data.objects.remove(empty)
    _spend(low, triangles)
    bpy.context.view_layer.update()

    skins = sorted({part["skin"] for part in low})
    pictures, groups = {}, {}
    details_of = {skin: [d for d in details if d["skin"] == skin] for skin in skins}
    all_of = {skin: [part for part in low if part["skin"] == skin] for skin in skins}
    for skin in skins:
        own = all_of[skin]
        _lay_out(own)
        pictures[skin] = _bake(name, skin, own, fine, details_of[skin], margin)
        groups[skin] = own
    final = []
    for skin in skins:
        # Both wear the same pictures.
        fixed = None
        for part in groups[skin]:
            if all(m.get("keeps") for m in fine[part["high"]].data.materials):
                if fixed is None:
                    fixed = pictures[skin].copy()
                    fixed["keeps"] = 1
                _dress(part, fixed)
            else:
                _dress(part, pictures[skin])
        final.append(join(groups[skin]))
    model = join(final)
    model.name = name
    for other in [o for o in bpy.data.objects if o is not model]:
        if other.type == "MESH":
            bpy.data.objects.remove(other)
    model.data.transform(ACROSS)
    chosen = [model] + ([_rig(name, model)] if BONES else [])
    _select(chosen, model)
    path = os.path.join(OUT, f"{name}.glb")
    bpy.ops.export_scene.gltf(filepath=path, export_format="GLB", use_selection=True, export_apply=not BONES,
                              export_yup=True, export_image_format="AUTO", export_tangents=False, export_extras=True)
    MADE.append((name, _count([model])))


def _rig(name, model):
    """Bones for a finished model."""
    armature = bpy.data.objects.new(f"{name} bones", bpy.data.armatures.new("bones"))
    bpy.context.scene.collection.objects.link(armature)
    _select([armature], armature)
    bpy.ops.object.mode_set(mode="EDIT")
    for own, above, at in BONES:
        made = armature.data.edit_bones.new(own)
        at = (ACROSS @ Vector((*at, 1))).to_3d()
        below = [ACROSS @ Vector((*other[2], 1)) for other in BONES if other[1] == own]
        # The last one of a line goes to its spot, or on in the direction that it came from.
        below = below or [ACROSS @ Vector((*end, 1)) for end in ENDS.get(own, [])]
        came = next((at - (ACROSS @ Vector((*other[2], 1))).to_3d() for other in BONES if other[0] == above), None)
        on = came * 0.7 if came is not None and came.length > 0.02 else Vector((0, 0, 0.08))
        end = sum((v.to_3d() for v in below), Vector()) / len(below) if below else at + on
        made.head, made.tail = at, end if (end - at).length > 0.01 else at + Vector((0, 0, 0.05))
        if above:
            made.parent = armature.data.edit_bones[above]
    bpy.ops.object.mode_set(mode="OBJECT")
    loose = [v.index for v in model.data.vertices if not v.groups]
    if loose:
        _soften(model, loose, armature)
    model.parent = armature
    model.modifiers.new("bones", "ARMATURE").object = armature
    return armature


def _soften(model, loose, armature):
    """Skin over all bones: each point goes with the ones that are near, and most with the nearest. Where there is much flesh
    over the bones, the change from one to the next is spread over the skin, so that a haunch bends and does not fold."""
    lines = [(own.name, own.head_local.copy(), own.tail_local.copy()) for own in armature.data.bones]
    groups = {own: model.vertex_groups.get(own) or model.vertex_groups.new(name=own) for own, _, _ in lines}
    names, loose = {own: i for i, (own, _, _) in enumerate(lines)}, list(loose)
    held, thick = np.zeros((len(loose), len(lines))), np.zeros(len(loose))
    for row, index in enumerate(loose):
        at = model.data.vertices[index].co
        away = []
        for own, a, b in lines:
            along = b - a
            part = max(0.0, min(1.0, (at - a).dot(along) / max(along.length_squared, 1e-9)))
            away.append(((at - (a + along * part)).length, own))
        away.sort()
        near = max(away[0][0], 0.02)
        shares = [(own, math.exp(-((far - away[0][0]) / (near * 0.35)) ** 1.5)) for far, own in away[:4]]
        for own, share in shares:
            held[row, names[own]] = share
        # A leg stays as it is, and a trunk is spread as far as it can be.
        thick[row] = max(0.0, min(1.0, (away[0][0] - 0.045) / 0.09))
    held /= held.sum(axis=1, keepdims=True)
    rows = {index: row for row, index in enumerate(loose)}
    pairs = np.array([(rows[a], rows[b]) for a, b in (edge.vertices for edge in model.data.edges) if a in rows and b in rows]).reshape(-1, 2)
    if len(pairs):
        ends = np.array([model.data.vertices[index].co for index in loose])
        long = float(np.median(np.linalg.norm(ends[pairs[:, 0]] - ends[pairs[:, 1]], axis=1)))
        # Each round goes one edge further. This many reach about 7 cm.
        count = np.maximum(np.bincount(pairs.ravel(), minlength=len(loose)), 1)[:, None]
        for _ in range(int(min(400, max(1, 2 * (0.07 / max(long, 1e-3)) ** 2)))):
            around = np.zeros_like(held)
            np.add.at(around, pairs[:, 0], held[pairs[:, 1]])
            np.add.at(around, pairs[:, 1], held[pairs[:, 0]])
            held += (around / count - held) * (0.5 * thick[:, None])
        _lie_on(held, ends, pairs)
    for row, index in enumerate(loose):
        # Four bones at the most.
        best = np.argsort(held[row])[-4:]
        whole = held[row][best].sum()
        for bone_of in best:
            if held[row, bone_of] / whole > 0.02:
                groups[lines[bone_of][0]].add([index], float(held[row, bone_of] / whole), "REPLACE")


def _lie_on(held, ends, pairs, reach=0.04):
    """A lapel, a pocket or a shirt under a coat bends as the largest piece does that it lies on. With weights of its own it would
    sink into the cloth, or stand off it."""
    piece = np.arange(len(ends))
    while True:
        least = piece.copy()
        np.minimum.at(least, pairs[:, 0], piece[pairs[:, 1]])
        np.minimum.at(least, pairs[:, 1], piece[pairs[:, 0]])
        least = least[least]
        if (least == piece).all():
            break
        piece = least
    names, count = np.unique(piece, return_counts=True)
    under = np.flatnonzero(piece == names[count.argmax()])
    tree = KDTree(len(under))
    for index in under:
        tree.insert(ends[index], int(index))
    tree.balance()
    for name in names[names != names[count.argmax()]]:
        own = np.flatnonzero(piece == name)
        near = [tree.find_n(ends[index], 4) for index in own]
        if np.mean([found[0][2] < reach for found in near]) < 0.8:
            continue
        for index, found in zip(own, near):
            shares = np.array([1 / (far + 1e-4) for _, _, far in found])
            held[index] = (held[[other for _, other, _ in found]] * shares[:, None]).sum(axis=0) / shares.sum()


def _lay_out(things):
    """Gives every face a place on the pictures, all with the same number of pixels for each metre."""
    _select(things, things[0])
    for thing in things:
        while thing.data.uv_layers:
            thing.data.uv_layers.remove(thing.data.uv_layers[0])
        thing.data.uv_layers.new(name="UVMap")
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=math.radians(50), island_margin=0.0, area_weight=0.6, correct_aspect=True,
                             scale_to_bounds=False)
    bpy.ops.uv.select_all(action="SELECT")
    bpy.ops.uv.average_islands_scale()
    bpy.ops.uv.pack_islands(rotate=True, margin_method="ADD", margin=0.0025, shape_method="CONVEX")
    bpy.ops.object.mode_set(mode="OBJECT")


def _bake(name, skin, low, fine, details, margin):
    """Paints everything that the fine parts show onto pictures."""
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    _use_card(scene)
    scene.cycles.samples = 16
    scene.render.use_persistent_data = True
    scene.cycles.use_denoising = False
    everything = {m for o in list(fine.values()) + details for m in o.data.materials}
    glows = any(m.get("glows") for part in low for m in fine[part["high"]].data.materials) or \
        any(m.get("glows") for d in details for m in d.data.materials)
    kinds = ["color", "stuff", "slope"] + (["glow"] if glows else [])
    images = {}
    for kind in kinds:
        image = bpy.data.images.new(f"{name}-{skin}-{kind}", SKIN * 2, SKIN * 2, alpha=False)
        image.colorspace_settings.name = "sRGB" if kind in ("color", "glow") else "Non-Color"
        if kind == "color":
            # A colour that nothing has, to see what was missed.
            image.generated_color = (1.0, 0.0, 1.0, 1.0)
        images[kind] = image
    target = bpy.data.materials.new(f"{name} {skin}")
    target.use_nodes = True
    soft = max((m.get("soft", 0) for part in low for m in fine[part["high"]].data.materials), default=0)
    if soft:
        target["soft"] = soft
    close = {m.get("close") for part in low for m in fine[part["high"]].data.materials}
    if len(close) > 1:
        raise ArtError(f"some parts of the skin {skin} of {name} have an up_close and others do not, or another one. Give them a skin of their own")
    if close and None not in close:
        target["close"] = close.pop()
    canvas = target.node_tree.nodes.new("ShaderNodeTexImage")
    groups = _apart(low, fine, details)
    for kind in kinds:
        for material in everything:
            _show_only(material, kind)
        for material in everything:
            _paint_on(material, images[kind])
        canvas.image = images[kind]
        for group, own in groups:
            for other in low:
                other.hide_render = other is not group
            for other in list(fine.values()) + details:
                other.hide_render = False
            what = "NORMAL" if kind == "slope" else "EMIT"
            if not own:
                # These wear what they show, so nothing has to be looked for. The fine ones would lie in the same place.
                for other in fine.values():
                    other.hide_render = other.name in group["highs"]
                _select([group], group)
                bpy.ops.object.bake(type=what, use_selected_to_active=False, margin=margin * 2,
                                    normal_space="TANGENT", use_clear=False)
                continue
            _dress(group, target)
            target.node_tree.nodes.active = canvas
            _select([*own, group], group)
            far = 0.0010 + own[0]["far"] * 1.1
            bpy.ops.object.bake(type=what, use_selected_to_active=True, cage_extrusion=far,
                                max_ray_distance=far * 2 + 0.002, margin=margin * 2, normal_space="TANGENT",
                                use_clear=False)
    for material in everything:
        _show_only(material, None)
    for part in low:
        part.hide_render = False
    _missed(name, skin, low, images["color"])
    _fill(images)
    return _final(target, canvas, images)


def _fill(images):
    """Gives the gaps between the painted parts the colours around them. From far away a pixel shows them too."""
    wide = images["color"].size[0]

    def read(image):
        pixels = np.empty(wide * wide * 4, dtype=np.float32)
        image.pixels.foreach_get(pixels)
        return pixels.reshape(wide, wide, 4)[:, :, :3]

    color = read(images["color"])
    # Each step halves the picture and counts only what is painted. Then the gaps are filled from the coarse to the fine.
    known = ~((color[:, :, 0] > 0.95) & (color[:, :, 1] < 0.05) & (color[:, :, 2] > 0.95))
    for image in images.values():
        steps = [(read(image) * known[:, :, None], known.astype(np.float32))]
        while steps[-1][1].shape[0] > 1:
            half = lambda v: v[0::2, 0::2] + v[1::2, 0::2] + v[0::2, 1::2] + v[1::2, 1::2]
            total, count = half(steps[-1][0] * np.maximum(steps[-1][1], 0)[:, :, None]), half(steps[-1][1])
            steps.append((total / np.maximum(count, 1e-6)[:, :, None], np.minimum(count, 1.0)))
        filled = steps[-1][0]
        for value, count in reversed(steps[:-1]):
            filled = np.where(count[:, :, None] > 0, value, filled.repeat(2, axis=0).repeat(2, axis=1))
        out = np.ones((wide, wide, 4), dtype=np.float32)
        out[:, :, :3] = filled
        image.pixels.foreach_set(out.ravel())
        image.update()


def _missed(name, skin, low, image):
    """Says how much of the surface the painter did not find."""
    wide = image.size[0]
    pixels = np.empty(wide * image.size[1] * 4, dtype=np.float32)
    image.pixels.foreach_get(pixels)
    pixels = pixels.reshape(image.size[1], wide, 4)
    bad = whole = 0.0
    for part in low:
        places = part.data.uv_layers[0].data
        # Not whole faces: the middle of one that goes around a hole is in the hole.
        part.data.calc_loop_triangles()
        for face in part.data.loop_triangles:
            corners = [places[i].uv for i in face.loops]
            u, v = sum(c[0] for c in corners) / len(corners), sum(c[1] for c in corners) / len(corners)
            r, g, b = pixels[min(image.size[1] - 1, max(0, int(v * image.size[1]))), min(wide - 1, max(0, int(u * wide)))][:3]
            whole += face.area
            bad += face.area if r > 0.95 and g < 0.05 and b > 0.95 else 0.0
    share = 100 * bad / max(whole, 1e-9)
    print(f"ART {name}, skin {skin}: {share:.1f}% was not painted" + ("" if share < 1 else ". Allow more triangles, or make thin parts thicker"))


def _apart(low, fine, details):
    """Parts that can be painted in one go: those that wear nothing, and those that do and do not touch each other. `low`
    holds the joined ones afterwards."""
    by_owner = {}
    for detail in details:
        by_owner.setdefault(detail["on"], []).append(detail)
    plain, sets = [], []
    for part in low:
        own = by_owner.get(part["high"], [])
        fewer = part.get("fewer", 0)
        if not own and not fewer:
            plain.append(part)
            continue
        corners = [Vector(v) for other in [part, *own] for v in other.bound_box]
        reach = max([part.get("off", 0.0), *(other.get("out", 0.0) for other in own)])
        room = Vector((0.003 + reach,) * 3)
        near = (Vector(map(min, *corners)) - room, Vector(map(max, *corners)) + room)
        for parts, sources, rooms in sets:
            if all(any(near[1][i] < room[0][i] or near[0][i] > room[1][i] for i in range(3)) for room in rooms):
                break
        else:
            parts, sources, rooms = [], [], []
            sets.append((parts, sources, rooms))
        parts.append(part)
        sources.extend([fine[part["high"]], *own])
        rooms.append(near)
        part["reach"] = reach
    groups = []
    for parts, sources in [(plain, None)] * bool(plain) + [(parts, sources) for parts, sources, _ in sets]:
        highs = [part["high"] for part in parts]
        far = max((part.get("reach", 0.0) for part in parts), default=0.0)
        whole = join(parts)
        whole["highs"] = highs
        if sources:
            # Blender starts anew for every object that it paints from, so they become one.
            details[:] = [detail for detail in details if detail["on"] not in highs]
            source = join(sources)
            for own in highs:
                fine.pop(own)
            fine[source.name] = source
            sources = [source]
            source["far"] = far
        groups.append((whole, sources))
    low[:] = [group for group, _ in groups]
    return groups


def _paint_on(material, image):
    """Bakes go to the picture in the active node of each material."""
    nodes = material.node_tree.nodes
    canvas = nodes.get("canvas") or nodes.new("ShaderNodeTexImage")
    canvas.name, canvas.image = "canvas", image
    nodes.active = canvas


def _sticks_out(detail):
    if detail.get("flat") or detail.get("sunk"):
        return 0.0015
    side = sorted(detail.dimensions)
    return min(side[0] * 1.1, 0.03)


def _show_only(material, kind):
    """Makes one property of a material shine, so that it can be painted."""
    tree = material.node_tree
    surface, out = tree.nodes["surface"], tree.nodes["out"]
    for node in [node for node in tree.nodes if node.name.startswith("only")]:
        tree.nodes.remove(node)
    if kind in (None, "slope"):
        tree.links.new(surface.outputs[0], out.inputs["Surface"])
        return

    def put(socket, name):
        source = surface.inputs[name]
        if source.is_linked:
            tree.links.new(source.links[0].from_socket, socket)
        elif hasattr(source.default_value, "__len__"):
            socket.default_value = source.default_value if name != "Emission Color" or material.get("glows") else (0, 0, 0, 1)
        else:
            socket.default_value = source.default_value

    shine = tree.nodes.new("ShaderNodeEmission")
    shine.name = "only"
    if kind == "stuff":
        mixed = tree.nodes.new("ShaderNodeCombineColor")
        mixed.name = "only mixed"
        room = tree.nodes.new("ShaderNodeAmbientOcclusion")
        room.name, room.samples = "only room", 16
        room.inputs["Distance"].default_value = 0.4
        tree.links.new(room.outputs["AO"], mixed.inputs[0])
        put(mixed.inputs[1], "Roughness")
        put(mixed.inputs[2], "Metallic")
        tree.links.new(mixed.outputs[0], shine.inputs["Color"])
    else:
        put(shine.inputs["Color"], "Base Color" if kind == "color" else "Emission Color")
    tree.links.new(shine.outputs[0], out.inputs["Surface"])


def _final(target, canvas, images):
    """A plain material that glTF can hold."""
    tree = target.node_tree
    tree.nodes.remove(canvas)
    surface = next(node for node in tree.nodes if node.type == "BSDF_PRINCIPLED")

    def picture(kind):
        node = tree.nodes.new("ShaderNodeTexImage")
        node.image = images[kind]
        images[kind].pack()
        return node

    tree.links.new(picture("color").outputs[0], surface.inputs["Base Color"])
    split = tree.nodes.new("ShaderNodeSeparateColor")
    tree.links.new(picture("stuff").outputs[0], split.inputs[0])
    tree.links.new(split.outputs[1], surface.inputs["Roughness"])
    tree.links.new(split.outputs[2], surface.inputs["Metallic"])
    room = bpy.data.node_groups.get("glTF Material Output")
    if room is None:
        room = bpy.data.node_groups.new("glTF Material Output", "ShaderNodeTree")
        room.interface.new_socket("Occlusion", in_out="INPUT", socket_type="NodeSocketFloat")
    more = tree.nodes.new("ShaderNodeGroup")
    more.node_tree = room
    tree.links.new(split.outputs[0], more.inputs["Occlusion"])
    slope = tree.nodes.new("ShaderNodeNormalMap")
    tree.links.new(picture("slope").outputs[0], slope.inputs["Color"])
    tree.links.new(slope.outputs[0], surface.inputs["Normal"])
    if "glow" in images:
        tree.links.new(picture("glow").outputs[0], surface.inputs["Emission Color"])
        surface.inputs["Emission Strength"].default_value = 6.0
    return target


def from_file(path):
    """A file that a person made. Each collection becomes a model with its name, and so does a file without any. It keeps the
    materials that glTF knows: pictures, or one colour. Collections whose name begins with _ stay out."""
    bpy.ops.wm.open_mainfile(filepath=path)
    scene = bpy.context.scene
    groups = [(own.name, list(own.all_objects)) for own in scene.collection.children if not own.name.startswith("_")]
    if not groups:
        groups = [(os.path.splitext(os.path.basename(path))[0], list(scene.objects))]
    for name, things in groups:
        things = [thing for thing in things if thing.type in ("MESH", "CURVE", "ARMATURE", "EMPTY", "FONT")]
        if not any(thing.type != "EMPTY" for thing in things):
            continue
        for thing in things:
            thing.hide_set(False)
        _select(things, things[0])
        if QUICK:
            _picture(name, [thing for thing in things if thing.type == "MESH"])
            MADE.append((name, 0))
            continue
        bpy.ops.export_scene.gltf(filepath=os.path.join(OUT, f"{name}.glb"), export_format="GLB", use_selection=True,
                                  export_apply=True, export_yup=True)
        MADE.append((name, 0))
        print(f"ART {name}: {len(things)} objects from {os.path.basename(path)}")


def _use_card(scene):
    own = bpy.context.preferences.addons["cycles"].preferences
    for kind in ("OPTIX", "CUDA", "HIP", "ONEAPI", "METAL"):
        try:
            own.compute_device_type = kind
            own.get_devices()
        except (TypeError, RuntimeError):
            continue
        cards = [device for device in own.devices if device.type == kind]
        if cards:
            for device in own.devices:
                device.use = device.type == kind
            scene.cycles.device = "GPU"
            return
    scene.cycles.device = "CPU"


def _picture(name, parts):
    """A look at the fine parts, from the front and from behind, as Blender shows them."""
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    _use_card(scene)
    scene.cycles.samples, scene.cycles.use_denoising = 64, True
    scene.render.resolution_x, scene.render.resolution_y = 1100, 800
    corners = [part.matrix_world @ Vector(corner) for part in parts for corner in part.bound_box]
    low = Vector(map(min, *corners))
    high = Vector(map(max, *corners))
    middle, reach = (low + high) / 2, (high - low).length / 2
    world = scene.world or bpy.data.worlds.new("world")
    scene.world = world
    world.use_nodes = True
    ground = world.node_tree.nodes.get("Background") or world.node_tree.nodes.new("ShaderNodeBackground")
    ground.inputs[0].default_value, ground.inputs[1].default_value = (0.55, 0.6, 0.7, 1), 0.5
    for way, strong, size in (((-0.6, 1.6, -1.2), 260, 1.2), ((1.6, 0.5, -0.3), 90, 1.6), ((0.4, 1.0, 1.5), 200, 0.8)):
        lamp = bpy.data.lights.new("lamp", "AREA")
        lamp.energy, lamp.size = strong * reach * reach, size * reach
        holder = bpy.data.objects.new("lamp", lamp)
        holder.location = middle + Vector(way).normalized() * reach * 3
        holder.rotation_euler = (-Vector(way)).to_track_quat("-Z", "Y").to_euler()
        scene.collection.objects.link(holder)
    eye = bpy.data.cameras.new("eye")
    eye.lens = 60
    holder = bpy.data.objects.new("eye", eye)
    scene.collection.objects.link(holder)
    scene.camera = holder
    for side, way in WAYS:
        holder.location = middle + Vector(way).normalized() * reach * 3.9
        back = Vector(way).normalized()
        right = Vector((0, 1, 0)).cross(back).normalized()
        holder.matrix_world = Matrix.Translation(holder.location) @ Matrix((right, back.cross(right), back)).transposed().to_4x4()
        scene.render.filepath = os.path.join(OUT, f"{name}-{side}.png")
        bpy.ops.render.render(write_still=True)
    print(f"ART {name}: {len(parts)} parts, {_count(parts)} triangles before baking")
