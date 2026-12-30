# /// script
# dependencies = ["pillow==11.3.0"]
# ///
"""taskset -c 8-11 uv run games/telescope/client/tools/yard_extras_models.py

Blender 5.2.6. --check compares a temporary rebuild, --render adds three
Cycles views per model in /tmp/yard_extras_preview. Uses the Poly Haven
cloth scan (CC0) already in house_props.pack. Set GNOME_GLB to the Fal
stoneware source if it isn't in /tmp/telescope_fal_lab/meshes/gnome_fal.glb
(SHA256 e332589f0c8159fcf92ee0305337301023b1f13d253f557d6b8b15eecf3a9d07).

Design dimensions below in mm, Blender +Z up. After gear::IMPORT in game,
+Y up, binoculars and duck face -Z, gnome +Z. Place on Y=0. Curtain anchor
is top centre (X ±0.50, Y -1.50..0 metres), scale local X from 0.22 to 1.0.
Grommet centres hang 42 mm below the top edge.
"""
import gzip
import os
from math import copysign, cos, pi, sin, tau
from pathlib import Path
from random import Random
import struct
import subprocess
import sys
from tempfile import TemporaryDirectory

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve()
ASSETS = HERE.parents[1]/"assets"
PREVIEW = Path("/tmp/yard_extras_preview")
SIDES = (-1, 1)
TILES = {"oatmeal": "cloth", "brass": "brush", "armor": "pebble"}

if "bpy" in sys.modules:
    sys.path.insert(0, str(HERE.parent))
    import bmesh
    import bpy
    from mathutils import Matrix, Vector
    from mathutils.bvhtree import BVHTree
    from house_furniture import SURFACES, board, bridge, mesh, studio, textures
else:
    from PIL import Image


def linen(out):
    # Read the dedicated tile, before tinting. DAS1 stores BC7 with
    # roughness in alpha and BC5 tangent slopes at each mip.
    data = gzip.decompress((ASSETS/"house_props.pack").read_bytes())
    at = 4
    names = []
    while at < len(data):
        kind, size = struct.unpack_from("<BI", data, at)
        at += 5
        part = data[at:at+size]
        at += size
        if kind == 0:
            offset = 4
            for _ in range(int.from_bytes(part[:4], "little")):
                n = int.from_bytes(part[offset:offset+4], "little")
                names.append(part[offset+4:offset+4+n].decode())
                offset += 4+n
        elif kind == 1:
            skin, count = struct.unpack_from("<II", part)
            if names[skin] != "bedroom studio_oatmeal":
                continue
            offset = 8
            for _ in range(count):
                level, = struct.unpack_from("<I", part, offset)
                w = 1024 >> level
                offset += 4
                if w == 256:
                    color = Image.frombytes("RGBA", (w, w), part[offset:offset+w*w], "bcn", 7)
                    slope = Image.frombytes("RGB", (w, w), part[offset+w*w:offset+2*w*w], "bcn", 5)
                    color.convert("RGB").save(out/"cloth.png")
                    x, y = slope.split()[:2]
                    Image.merge("RGB", (x, y, Image.new("L", (w, w), 254))).save(out/"cloth-n.png")
                    rough = color.getchannel("A").point(lambda a: 2*a)
                    Image.merge("RGB", (Image.new("L", (w, w), 255), rough,
                                        Image.new("L", (w, w)))).save(out/"cloth-r.png")
                    return
                offset += 2*w*w
    raise ValueError("Restore the bedroom oatmeal scan in house_props.pack before baking.")


def patterns(out):
    linen(out)
    rng = Random(1250)
    for tile in ("brush", "pebble"):
        w = 128
        heights = [[rng.randrange(-20, 21) for _ in range(w)] for _ in range(w)]
        color, normal = [Image.new("RGB", (w, w)) for _ in range(2)]
        for y, row in enumerate(heights):
            for x in range(w):
                if tile == "brush":
                    h, du, dv = row[0], 0, row[0]//2
                else:
                    h, du, dv = row[x], row[x-1]-row[x], row[x]-heights[y-1][x]
                color.putpixel((x, y), (230+h,)*3)
                normal.putpixel((x, y), (128+du, 128+dv, 253))
        color.save(out/(tile+".png"))
        normal.save(out/(tile+"-n.png"))


def finishes():
    def paint(name, color, rough=.43, metal=0):
        mat = bpy.data.materials.new(name)
        inputs = mat.node_tree.nodes["Principled BSDF"].inputs
        inputs["Base Color"].default_value = (*color, 1)
        inputs["Roughness"].default_value = rough
        inputs["Metallic"].default_value = metal

    paint("oatmeal", (1, .85, .68), 1)
    paint("thread", (.49, .33, .19), .9)
    paint("brass", (.95, .55, .17), .27, .86)
    paint("armor", (.028, .034, .038), .73)
    paint("rubber", (.012, .015, .018), .61)
    paint("graphite", (.088, .102, .113), .32, .78)
    paint("optic", (.006, .077, .048), .105, .58)
    paint("yolk", (1, .61, .015), .255)
    paint("wing", (1, .69, .032), .29)
    paint("bill", (1, .176, .018), .24)
    paint("smile", (.32, .043, .007), .37)
    paint("espresso", (.023, .009, .005), .115)
    paint("glint", (.98, .93, .81), .14)
    paint("floor", (.38, .34, .3), .81)


def loft(mat, rings, n=16, *, at=(0, 0, 0), axis=(0, 0, 1), power=1, teeth=0,
         bands=None, caps=True):
    """Stack elliptical sections (height, x radius, y radius, x shift, y shift).
    An axis can tilt the entire stack. Assign finishes between adjacent rings.
    """
    def curve(t):
        return copysign(abs(t)**power, t)

    verts = []
    for z, rx, ry, dx, dy in rings:
        for i in range(n):
            t = tau*i/n
            k = 1-teeth*(i % 2)
            verts.append(((dx+rx*k*curve(cos(t)))*.001, (dy+ry*k*curve(sin(t)))*.001, z*.001))
    faces = bridge(n, len(rings))
    if caps:
        faces += [tuple(reversed(range(n))), tuple(range(len(verts)-n, len(verts)))]
    obj = mesh(mat, verts, faces, smooth=not teeth)
    obj.location = Vector(at)*.001
    # Tracking an already upright axis would turn offset sections by 180 degrees.
    if axis != (0, 0, 1):
        obj.rotation_euler = Vector(axis).to_track_quat("Z", "Y").to_euler()
    data = obj.data
    if caps:
        for face in list(data.polygons)[-2:]:
            face.use_smooth = False
    for j, paint in (bands or {}).items():
        if paint not in data.materials:
            data.materials.append(bpy.data.materials[paint])
        for face in list(data.polygons)[j*n:(j+1)*n]:
            face.material_index = data.materials.find(paint)
    if mat in TILES or any(p in TILES for p in (bands or {}).values()):
        # Wrap the seam per loop so grain never stretches across a face.
        uv = data.uv_layers.active.data
        for i, face in enumerate(list(data.polygons)[:(len(rings)-1)*n]):
            for loop, step in zip(face.loop_indices, (0, 1, 1, 0)):
                v = data.vertices[data.loops[loop].vertex_index].co
                uv[loop].uv = (3*(i % n+step)/n-1, v.z*24)
    return obj


def lathe(mat, at, axis, profile, n=16, **kwargs):
    return loft(mat, [(z, r, r, 0, 0) for z, r in profile], n, at=at, axis=axis, **kwargs)


def oval(mat, at, size, n=12, steps=7, **kwargs):
    x, y, z = size
    return loft(mat, [(z*sin(t), x*cos(t), y*cos(t), 0, 0)
                      for i in range(steps) for t in [(i/(steps-1)-.5)*2.88]], n, at=at, **kwargs)


def block(mat, at, size, bevel=1):
    return board(mat, Vector(at)*.001, Vector(size)*.001, bevel*.001, 1)


def binoculars():
    forward = (0, 1, 0)
    for s in SIDES:
        # Squared shoulder, narrowed at the ocular plate. The prism offset
        # takes the 64 mm interpupillary distance to 124 at the objectives.
        loft("armor", [(0, 32, 24, 0, 0), (2, 36, 27, 0, 0), (6, 39, 29, 0, 0),
                       (9, 39, 29, 0, 0), (12, 40, 30, 0, 0), (51, 42, 34, -s*3, 0),
                       (58, 42, 34, -s*3, 0), (62, 41, 33, -s*3, 0), (66, 36, 29, -s*3, 0)],
             20, at=(s*48, -56, 34), axis=forward, power=.65, bands={0: "graphite", 1: "rubber",
                                                                    2: "graphite", 7: "rubber"})
        # Recessed front element, retaining ring and a rolled bumper.
        p = (s*62, 0, 32)
        lathe("armor", p, forward,
              [(3, 25), (12, 26), (65, 30), (67, 29), (69, 30), (72, 30),
               (74, 32), (85, 32), (87.5, 30), (87.5, 28), (86, 27),
               (79, 27), (78, 25), (75, 25)], 28, caps=False,
              bands={2: "graphite", 3: "brass", 4: "graphite", 5: "rubber", 6: "rubber",
                     7: "rubber", 8: "rubber", 9: "rubber", 10: "rubber", 11: "graphite", 12: "rubber"})
        lathe("optic", p, forward, [(74.8, 25.3), (76.7, 18), (78, 9), (78.3, 3)], 28)
        # Dioptre collar, folded rubber lip and eye lens.
        p = (32*s, 0, 39)
        lathe("rubber", p, forward, [(-80, 12), (-87.5, 14), (-87.5, 17), (-86, 19),
                                     (-80, 19), (-78, 17), (-75, 17), (-73, 18), (-64, 18),
                                     (-62, 17), (-60, 19), (-52, 19)], 20, caps=False,
              bands={6: "graphite", 8: "graphite", 9: "brass", 10: "graphite"})
        lathe("optic", p, forward, [(-81, 6), (-80, 12.4)], 20)
        if s == 1:
            lathe("graphite", p, forward, [(-72, 19), (-65, 19)], 48, teeth=.072, caps=False)
        # Open strap loops on the outsides of both prism boxes.
        block("graphite", (s*86, -31, 34), (6, 13, 18))
        for z in (27, 41):
            block("brass", (s*91, -31, z), (9, 4, 3))
        block("brass", (s*95, -31, 34), (3, 4, 16))
    for y in (-52, 2):
        block("graphite", (0, y, 45), (57, 9, 13), 2)
    p = (0, 0, 46)
    lathe("graphite", p, forward, [(-63, 7), (-61, 10), (-49, 10), (-45, 8),
                                   (5, 8), (7, 10), (12, 10), (14, 8)], 16,
          bands={0: "brass", 5: "brass"})
    lathe("brass", p, forward, [(-45, 11), (-43, 15), (-21, 15), (-19, 12)], 20)
    lathe("rubber", p, forward, [(-42, 16.5), (-22, 16.5)], 64, teeth=.105)


def rubber_duck():
    # Pull the back of the body upward into one continuous pointed tail.
    body = loft("yolk", [
        (-38.6, 1, 1, 0, 23), (-38, 6, 6, 0, 23), (-36, 14, 13, 0, 23), (-31, 24, 18, 0, 23),
        (-24, 31, 22, 0, 23), (-14, 36, 24, 0, 22), (-4, 38, 25, 0, 21),
        (8, 39, 24, 0, 20), (18, 37, 22, 0, 20), (26, 33, 20, 0, 21),
        (33, 26, 18, 0, 24), (39, 19, 16, 0, 29), (43, 12, 13, 0, 36),
        (46, 7, 8, 0, 44), (48, 3, 3, 0, 49), (48.5, 1, 1, 0, 50)],
        24, axis=(0, -1, 0))
    for v in body.data.vertices:
        v.co.y = max(0, v.co.y)
    for s in SIDES:
        # Feather tips swept back over the flanks.
        loft("wing", [(-21, 2, 3, -7*s, 3), (-16, 6, 10, -3*s, 1), (-8, 7, 13, 0, 0),
                      (1, 7.5, 13, 0, 0), (11, 6, 11, -s, 3), (21, 4, 7, -4*s, 8),
                      (28, 1, 1, -10*s, 14)], 16, at=(33.5*s, 2, 23), axis=(0, -1, 0))
    oval("yolk", (0, 13, 60.5), (29, 26, 27.8), 28, 15)
    # A broad smiling bill, with a narrower lower lip and raised corners.
    bill = loft("bill", [(47, 6, 7, 0, 0), (48, 12, 12, 0, 0), (50, 15, 15, 0, 0),
                         (52, 16, 15.5, 0, 0), (53, 15.5, 15, 0, 0), (54, 16.6, 16.7, 0, 0),
                         (56, 17, 17, 0, 0), (58, 16, 15.5, 0, 0), (60, 13, 12, 0, 0),
                         (61, 8, 8, 0, 0)], 28, at=(0, 32, 0), bands={3: "smile", 4: "smile"})
    for v in bill.data.vertices:
        v.co.z += .0038*(v.co.x/.017)**2 - .0016*sin(v.co.y*190)
    for s in SIDES:
        oval("smile", (s*5, 42.5, 59.1), (1.05, 1.45, .45), 8, 4)
        oval("espresso", (s*18, 30.5, 67), (4.45, 4.45, 4.65), 14, 7)
        oval("glint", (s*19, 34, 69), (1.16, 1.16, 1.16), 8, 5)


def garden_gnome():
    source = Path(os.environ.get("GNOME_GLB", "/tmp/telescope_fal_lab/meshes/gnome_fal.glb"))
    if not source.is_file():
        raise FileNotFoundError(f"Missing {source}. Set GNOME_GLB to the original Fal gnome GLB.")
    bpy.ops.import_scene.gltf(filepath=str(source.resolve()))
    obj, = [o for o in bpy.context.scene.objects if o.type == "MESH"]
    bpy.context.view_layer.objects.active = obj
    data = obj.data

    # Join duplicated positions first. UVs stay on the face corners, so
    # collapse can't pull the two sides of a texture seam apart.
    bm = bmesh.new()
    bm.from_mesh(data)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-5)
    if any(not e.is_manifold for e in bm.edges):
        raise ValueError("Open gnome after welding. Check the source GLB and merge distance.")
    bm.to_mesh(data)
    bm.free()
    data.update()
    mod = obj.modifiers.new("Stoneware", 'DECIMATE')
    mod.ratio = 4500 / len(data.polygons)
    mod.use_collapse_triangulate = True
    bpy.ops.object.modifier_apply(modifier=mod.name)
    data = obj.data
    # Blender -Y is game +Z. Keep the original asymmetric footprint
    # (65 mm behind the pivot, 73 mm in front) including the spyglass.
    data.transform(Matrix.Rotation(-pi/2, 4, 'Z') @ obj.matrix_world)
    obj.matrix_world = Matrix.Identity(4)
    low, high = [list(map(f, zip(*(v.co for v in data.vertices)))) for f in (min, max)]
    for v in data.vertices:
        v.co = [(x-a)*size/(b-a)+start for x, a, b, size, start in
                zip(v.co, low, high, (.150, .138, .340), (-.075, -.073, 0))]
        if v.co.z < .0005:
            v.co.z = 0
        # Round out the rear lip so the coarse level retains the footprint.
        if v.co.z < .025 and v.co.y > .050:
            v.co.y += (.065-v.co.y)*(v.co.y-.050)/.015
    data.update()

    bm = bmesh.new()
    bm.from_mesh(data)
    # Leave space between the cuff and coat after the importer's second collapse.
    cuff = [v for v in bm.verts if (v.co-Vector((.044, -.028, .145))).length < .018]
    bmesh.ops.smooth_vert(bm, verts=cuff, factor=.42, use_axis_x=True, use_axis_y=True, use_axis_z=True)
    # Relax only the crossing folds. Cutting them would open the ceramic shell.
    folds = crossings(bm)
    if folds:
        bmesh.ops.smooth_vert(bm, verts=folds, factor=.22, use_axis_x=True, use_axis_y=True, use_axis_z=True)
    if crossings(bm) or any(not e.is_manifold for e in bm.edges):
        raise ValueError("Open or intersecting gnome. Check the weld and cuff clearance.")
    bm.to_mesh(data)
    bm.free()
    data.update()
    # Keep the streamed skin name. The brass and glaze share one ORM atlas.
    obj.active_material.name = "studio_brass"
    obj.active_material["close"] = "worn"  # Chipped paint detail at close range.


def crossings(bm):
    bm.faces.ensure_lookup_table()
    tree = BVHTree.FromBMesh(bm)
    affected = set()
    for i, j in tree.overlap(tree):
        a, b = bm.faces[i], bm.faces[j]
        if i < j and not set(a.verts).intersection(b.verts):
            affected.update(a.verts)
            affected.update(b.verts)
    return [v for v in bm.verts if v in affected]


def curtain_panel():
    # Two linen faces with turned edges. Leave a rectangular opening in
    # each crest of the header and sew it to a round eyelet on both sides.
    folds, steps = 7, 10
    columns = folds*steps+1
    drops = (0, 15, 42, 69, 83, 85, 400, 820, 1230, 1446, 1448, 1500)
    vertices, faces, uv = [], [], []
    thread, brass = [], []

    def vertex(x, d, depth):
        vertices.append((x*.001, depth*.001, -d*.001))
        uv.append((x*.004, 3-d*.004))
        return len(vertices)-1

    def quad(a, b, c, d, side, finish=None):
        if finish is not None:
            finish.append(len(faces))
        faces.append((a, b, c, d) if side == 1 else (d, c, b, a))

    def point(side, row, col):
        return ((side+1)//2*len(drops)+row)*columns+col

    for side in SIDES:
        for row, drop in enumerate(drops):
            for col in range(columns):
                u, t = col/(columns-1), drop/1500
                wave = tau*folds*u
                phase = wave+.67*sin(pi*t)*sin(13*u+4*t)+.47*t*sin(16*u)
                ripple = 1.1*sin(17*u+4*t)+1.1*cos(29*u-2*t)
                depth = (18.7+1.2*sin(23*u))*cos(phase)+ripple
                # Flatten the header at each grommet, loosen the folds below it.
                if drop < 90:
                    depth = max(-14, 19*cos(wave))
                hem = drop in (0, 15, 42, 69, 83, 1448, 1500)
                vertex(1000*u-500, drop, depth+side*(1.8 if hem else 1))
                if not row or not col or (row in (2, 3) and 4 <= col % steps <= 7):
                    continue
                p = point(side, row, col)
                quad(p-columns-1, p-columns, p, p-1, side, thread if row in (5, 10) else None)

    # Return the cloth around the four outside edges.
    last = len(drops)-1
    border = ([(0, c) for c in range(columns-1)] + [(r, columns-1) for r in range(last)] +
              [(last, c) for c in range(columns-1, 0, -1)] + [(r, 0) for r in range(last, 0, -1)])
    seam = len(faces)
    for i, b in enumerate(border):
        a = border[i-1]
        quad(point(-1, *a), point(-1, *b), point(1, *b), point(1, *a), 1)

    rim = [(1, c) for c in range(-2, 3)]+[(2, 2)]+[(3, c) for c in range(2, -3, -1)]+[(2, -2)]
    section = [(23, -15.8), (22, -18.5), (17, -18.5), (16, -16),
               (16, -12), (17, -9.5), (22, -9.5), (23, -12.2)]
    for fold in range(folds):
        middle = steps*fold+5
        x = 1000*(fold+.5)/folds-500
        # Counterpart on the back, continuous brass down the bore.
        loops = [[point(-1, r, middle+c) for r, c in rim]]
        for radius, depth in section:
            loops.append([vertex(x+radius*sin(a), 42-radius*cos(a), depth)
                          for i in range(12) for a in [tau*(i-2)/12]])
        loops.append([point(1, r, middle+c) for r, c in rim])
        for j, (before, after) in enumerate(zip(loops, loops[1:])):
            for i in range(12):
                quad(before[i-1], before[i], after[i], after[i-1], -1,
                     brass if 0 < j < len(section) else None)

    obj = mesh("oatmeal", vertices, faces, smooth=True, uv=uv)
    # Flat edge normals retain the rectangular corners in the simplified
    # mesh. Lay UVs across the narrow returns as well as along them.
    layer = obj.data.uv_layers.active.data
    for i in range(seam, seam+len(border)):
        face = obj.data.polygons[i]
        face.use_smooth = False
        for loop in face.loop_indices:
            x, y, z = obj.data.vertices[obj.data.loops[loop].vertex_index].co
            layer[loop].uv = (x*4, y*4) if abs(face.normal.z) > .5 else (y*4, z*4+3)
    for slot, (paint, ids) in enumerate([("thread", thread), ("brass", brass)], 1):
        obj.data.materials.append(bpy.data.materials[paint])
        for i in ids:
            obj.data.polygons[i].material_index = slot


# Target height, hero offset, close-up target and offset, silhouette view.
VIEWS = {
    "binoculars": (35, (-226, 374, 246), (28, -43, 43), (73, -164, 125), (0, 0, 1)),
    "rubber_duck": (43, (-139, 171, 60), (0, 28, 61), (42, 119, 17), (-1, 0, 0)),
    "garden_gnome": (169, (311, -690, 147), (12, -43, 179), (-97, -341, 47), (0, -1, 0)),
    "curtain_panel": (-750, (1620, -3120, -150), (270, 0, -106), (289, -647, -175), (1, -1, 0)),
}


def prepare(name):
    for obj in list(bpy.context.scene.objects):
        bpy.data.objects.remove(obj, do_unlink=True)
    bpy.data.orphans_purge(do_recursive=True)
    SURFACES.clear()
    SURFACES.update(TILES)
    finishes()
    globals()[name]()
    bpy.context.view_layer.update()


def preview(name, out):
    height, offset, focus, near, side = VIEWS[name]
    textures(out)
    floor = board("floor", (0, 0, (-1.51 if height < 0 else 0)-.025), (30, 30, .05), 0)
    studio((0, 0, height*.001), Vector(offset)*.001, PREVIEW/(name+".png"), 800, 6)
    sc = bpy.context.scene
    camera = sc.camera
    camera.data.clip_start = .005
    camera.location = (Vector(focus)+Vector(near))*.001
    camera.rotation_euler = Vector(near).to_track_quat('Z', 'Y').to_euler()
    sc.render.filepath = str(PREVIEW/(name+"_detail.png"))
    bpy.ops.render.render(write_still=True)
    floor.hide_render = True
    dark = bpy.data.materials.new("Ink")
    dark.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (0, 0, 0, 1)
    dark.node_tree.nodes["Principled BSDF"].inputs["Specular IOR Level"].default_value = 0
    bpy.context.view_layer.material_override = dark
    camera.data.type = 'ORTHO'
    camera.data.ortho_scale = abs(height)*.0031 if name != "binoculars" else .27
    camera.location = Vector((0, 0, height*.001))+Vector(side)*2
    camera.rotation_euler = Vector(side).to_track_quat('Z', 'Y').to_euler()
    sc.cycles.samples = 1
    sc.cycles.use_denoising = False
    sc.render.filepath = str(PREVIEW/(name+"_silhouette.png"))
    bpy.ops.render.render(write_still=True)
    bpy.context.view_layer.material_override = None


def build(out, render):
    if bpy.app.version != (5, 2, 6):
        raise RuntimeError("Use Blender 5.2.6 to reproduce yard_extras.pack")
    for name in VIEWS:
        prepare(name)
        fal = name == "garden_gnome"
        bpy.ops.export_scene.gltf(filepath=str(out/(name+(".glb" if fal else ".gltf"))),
                                  export_format="GLB" if fal else "GLTF_SEPARATE", export_extras=fal,
                                  export_apply=True, export_yup=True, export_animations=False)
        if render:
            preview(name, out)


def bake(out):
    import house_props as house
    from yard_models import batches

    patterns(out)
    args = ["blender", "-b", "-t", "4", "--factory-startup", "--python-exit-code", "1",
            "-P", HERE, "--", out]
    if "--render" in sys.argv:
        PREVIEW.mkdir(exist_ok=True)
        args.append("--render")
    run = subprocess.run(args, stdout=subprocess.PIPE)
    if run.returncode:
        sys.exit(run.stdout.decode()+"Check Blender 5.2.6 and the model definitions above.")

    house.SURFACES.update(TILES)
    tool = house.contact_tool(out)
    files = []
    for name in VIEWS:
        if name == "garden_gnome":
            # The GLB already has its final transform and embedded PBR maps.
            files.append(out/"garden_gnome.glb")
            continue
        house.place(None, out, name, name+".gltf")
        for key, tile in TILES.items():
            if "studio_"+key in batches[name]:
                house.materials["studio_"+key]["normalTexture"] = tile+"-n.png"
        clean = house.trim(tool, name, batches[name])
        house.export(out, name, clean)
        files.append(out/(name+".gltf"))
    path = out/"yard_extras.pack"
    subprocess.run(["cargo", "das", "import", path, "pixels=4300", "pixels.curtain_panel=950",
                    "pixels.garden_gnome=1000", *files], cwd=HERE.parents[4], check=True)
    return house.edit_levels(tool, path)


if __name__ == "__main__":
    if "bpy" in sys.modules:
        build(Path(sys.argv[sys.argv.index("--")+1]), "--render" in sys.argv)
    else:
        dest = ASSETS/"yard_extras.pack"
        with TemporaryDirectory() as folder:
            data = bake(Path(folder))
        if "--check" in sys.argv:
            if data != dest.read_bytes():
                sys.exit(f"{dest} differs. Run {HERE} without --check to regenerate it.")
            print("Rebuilt pack matches byte for byte.")
        else:
            dest.write_bytes(data)
        print(len(data), "bytes")
