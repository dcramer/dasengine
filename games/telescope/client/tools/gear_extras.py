"""Rebuild the three accessories in gear.pack from the repository root.

taskset -c 0-3 blender -b --factory-startup -t 4 --python-exit-code 1 -P games/telescope/client/tools/gear_extras.py

Work in mm, with +Z out of each optic. The front accessories share dob's
origin. After import their axis is (0, 118, z), with the mouth at z=580.
The Barlow uses the same shoulder and +Y axis as e9 and e32.
"""
import gzip
from math import cos, pi, radians, sin, sqrt, tau
from pathlib import Path
import struct
import subprocess
import tempfile

import bpy
from mathutils import Vector
from mathutils.geometry import delaunay_2d_cdt


def finish(name, rgb, roughness, metal=0):
    mat = bpy.data.materials.new(name)
    inputs = mat.node_tree.nodes["Principled BSDF"].inputs
    inputs["Base Color"].default_value = (*rgb, 1)
    inputs["Roughness"].default_value = roughness
    inputs["Metallic"].default_value = metal
    return mat


def circle(radius, n, centre=(0, 0)):
    x, y = centre
    return [(x + radius*cos(i*tau/n), y + radius*sin(i*tau/n)) for i in range(n)]


def triangulate(outlines):
    points, loops = [], []
    for line in outlines:
        loops.append(list(range(len(points), len(points)+len(line))))
        points.extend(line)
    # Use the original coordinates on the boundary so the walls share vertices.
    _, _, faces, original, _, sources = delaunay_2d_cdt(list(map(Vector, points)), [], loops, 0, .00001)
    for face, source in zip(faces, sources):
        yield [points[original[i][0]] for i in face], source


class Model:
    def __init__(self, name):
        self.mesh = bpy.data.meshes.new(name)
        self.points = {}
        self.faces = []
        self.finishes = []

    def face(self, mat, points, smooth=False):
        if mat.name not in self.mesh.materials:
            self.mesh.materials.append(mat)
        indices = [self.points.setdefault(tuple(round(v, 4) for v in p), len(self.points)) for p in points]
        self.faces.append(tuple(dict.fromkeys(indices)))
        self.finishes.append((self.mesh.materials.find(mat.name), smooth))

    def turn(self, n, profile, centre=(0, 0), transform=lambda x, y, z: (x, y, z)):
        """Follow a section from bottom to top. Each finish covers the run to its points."""
        previous = None
        for mat, section in profile:
            for radius, z in section:
                ring = [transform(x, y, z) for x, y in circle(radius, n, centre)]
                if previous and mat:
                    for i in range(n):
                        self.face(mat, (previous[i-1], previous[i], ring[i], ring[i-1]), True)
                previous = ring

    def ribs(self, mat, n, heights, radius, transform=lambda x, y, z: (x, y, z)):
        def point(i, z, raised):
            r = radius(i, raised)
            return transform(r*cos(tau*i/n), r*sin(tau*i/n), z)

        for i in range(n):
            for j in range(3):
                a, b = heights[j:j+2]
                self.face(mat, [point(i-1, a, j > 0), point(i, a, j > 0),
                                point(i, b, j < 2), point(i-1, b, j < 2)])

    def plate(self, mat, boundary, holes, bottom, top, mounts=()):
        # Cut right through the sheet, including the walls of every aperture.
        for tri, source in triangulate([boundary, *holes, *mounts]):
            if source == [0]:
                self.face(mat, [(*v, top) for v in tri])
            if not any(1 <= i <= len(holes) for i in source):
                self.face(mat, [(*v, bottom) for v in reversed(tri)])
        for hole in holes:
            for i, p in enumerate(hole):
                q = hole[i-1]
                self.face(mat, [(*p, bottom), (*q, bottom), (*q, top), (*p, top)])

    def build(self, front=False):
        # Blender +Y becomes glTF -Z, then packed +Z. Rotate the whole part
        # before export so it can use the same transform as the tube.
        def metres(x, y, z):
            if front:
                x, y, z = x, 580+z, 118-y
            return x*.001, y*.001, z*.001

        mesh = self.mesh
        mesh.from_pydata([metres(*p) for p in self.points], [], self.faces)
        mesh.set_sharp_from_angle(angle=.55)
        for poly, (index, smooth) in zip(mesh.polygons, self.finishes):
            poly.material_index = index
            poly.use_smooth = smooth
        obj = bpy.data.objects.new(mesh.name, mesh)
        bpy.context.collection.objects.link(obj)
        return obj


def dust_cap():
    cap = Model("dob_cap")
    satin = finish("Moulded ABS", (.021, .024, .030), .46)
    grip = finish("Textured grip", (.031, .035, .042), .61)
    trim = finish("Polished mould edge", (.015, .018, .024), .29)
    # Leave 0.3 mm radial clearance over the 121.5 mm tube ring. A rolled
    # leading edge and tapered ribs run into the raised front bead.
    n = 192
    cap.turn(n, [
        (satin, [(106, .2), (120.5, .2), (121.8, -.9), (121.8, -14.6),
                 (122.5, -16), (124, -16), (124.6, -15.4), (124.6, -14)]),
        (None, [(124.6, 3)]),
        (satin, [(124.6, 4.7), (124.1, 5.8), (122.7, 6.6), (117.8, 6.6)]),
        (trim, [(117, 5.8), (116, 5.8), (115.2, 6.6)]),
        (satin, [(111, 6.6), (108, 3.8), (106, 3.4)]),
    ])
    cap.ribs(grip, n, [-14, -12, 1, 3], lambda i, raised: 126.3 if raised and i % 4 in (1, 2) else 124.6)
    port = (-61, -32)
    cap.plate(satin, circle(106, n), [circle(25, 64, port)], .2, 3.4, [circle(19, 64)])
    cap.turn(64, [
        (satin, [(19, 3.4), (16.5, 5.1), (15, 5.5)]),
        (trim, [(13, 5.5), (12.3, 4.8)]),
        (satin, [(0, 4.8)]),
    ])

    # Plug with a separate push-fit skirt, a finger lip and a projecting tab.
    def lip(x, y, z):
        # Extend just the outer lip into a broad, bevelled pull tab.
        if z >= 8.6 and x > 27 and abs(y) < 9 and (x*x+y*y) > 29**2:
            x += 10 if abs(y) < 4 else 8 if abs(y) < 7 else 2
        return x+port[0], y+port[1], z

    cap.turn(64, [
        (grip, [(0, 2), (22, 2), (22, -2.5), (24, -2.5), (24.8, -1.6),
                (24.8, 3.6), (28, 3.6), (29, 4.6), (29, 6.8)]),
        (trim, [(28.2, 7.6), (27.5, 7.6), (27.5, 8.6)]),
        (grip, [(29.8, 8.6), (30.5, 9.3), (30.5, 11.2), (29.3, 12.4),
                (25, 12.4), (23.6, 11), (0, 11)]),
    ], transform=lip)
    return cap.build(front=True)


def clip(polygon, nx, ny, limit):
    """Keep the half plane nx*x + ny*y >= limit."""
    cut = []
    for i, (x, y) in enumerate(polygon):
        u, v = polygon[i-1]
        a, b = nx*u + ny*v - limit, nx*x + ny*y - limit
        if (a < 0) != (b < 0):
            t = a/(a-b)
            cut.append((u+t*(x-u), v+t*(y-v)))
        if b >= 0:
            cut.append((x, y))
    return cut


def mask():
    model = Model("bahtinov")
    acrylic = finish("Matte acrylic", (.014, .017, .021), .66)
    edge = finish("Cut edge", (.024, .029, .036), .29)
    nylon = finish("Nylon clips", (.036, .041, .052), .47)
    # 6 mm spines, 50% open grating. Clip parallel strips against each
    # sector so the ends follow the rim and all three fields stay connected.
    field = circle(108, 144)
    slots = []
    for side, angle in [(-1, 0), (1, 20), (1, -20)]:
        sector = clip(field, side, 0, 3)
        if angle:
            sector = clip(sector, 0, 1 if angle > 0 else -1, 3)
        nx, ny = -sin(radians(angle)), cos(radians(angle))
        for i in range(-11, 12):
            offset = i*9.6
            slot = clip(clip(sector, nx, ny, offset-2.4), -nx, -ny, -offset-2.4)
            if slot:
                slots.append(slot)
    mounts = []
    for index in range(3):
        a = tau*index/3 + pi/2

        def place(x, y, z):
            return x*cos(a)-y*sin(a), y*cos(a)+x*sin(a), z

        # Bent clips with a flared lead-in, held by recessed socket screws.
        section = [(111, 2.55), (111, .15), (121.9, .15), (121.9, -16),
                   (122.7, -18), (124.5, -18), (125, -17.5), (125, 1.55), (124, 2.55)]
        for i, (x, z) in enumerate(section):
            u, v = section[i-1]
            model.face(nylon, [place(u, -6, v), place(u, 6, v), place(x, 6, z), place(x, -6, z)])
        model.face(nylon, [place(x, -6, z) for x, z in section])
        model.face(nylon, [place(x, 6, z) for x, z in reversed(section)])
        mounts.append([place(x, y, 0)[:2] for x, y in circle(4, 24, (116, 0))])
        model.turn(24, [(nylon, [(4, 5.75), (4, 7.25), (3.25, 8)])], (116, 0), place)
        for tri, source in triangulate([circle(3.25, 24, (116, 0)), circle(1.8, 6, (116, 0))]):
            if source == [0]:
                model.face(nylon, [place(x, y, 8) for x, y in tri])
        model.turn(6, [(edge, [(1.8, 8), (1.8, 6.95), (0, 6.95)])], (116, 0), place)
    model.plate(acrylic, circle(123.6, 144), slots, 2.55, 5.75, mounts)
    model.turn(144, [(edge, [(123.6, 2.55), (124, 2.95), (124, 5.35), (123.6, 5.75)])])
    return model.build(front=True)


def label(model, silver, ink):
    # As on e9, tessellate the lettering and its substrate together. Include
    # meridians as constraints to keep the two halves flush with the barrel.
    font = bpy.data.curves.new("Marking", "FONT")
    font.font = bpy.data.fonts.load("/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf")
    font.body = "2× BARLOW"
    font.align_x = font.align_y = 'CENTER'
    font.size, font.resolution_u = 8, 4
    obj = bpy.data.objects.new("Marking", font)
    bpy.context.collection.objects.link(obj)
    bpy.context.view_layer.objects.active = obj
    obj.select_set(True)
    bpy.ops.object.convert(target='MESH')
    points = [Vector((v.co.x, v.co.y+13)) for v in obj.data.vertices]
    glyphs = [list(p.vertices) for p in obj.data.polygons]
    bpy.data.objects.remove(obj, do_unlink=True)
    radius = 20.25
    meridians = []
    for i in range(-16, 17):
        meridians.append((len(points), len(points)+1))
        points.extend(Vector((i*tau*radius/64, z)) for z in (8, 18))
    verts, _, faces, _, _, sources = delaunay_2d_cdt(points, meridians, glyphs, 0, .00001)

    for side in (-1, 1):
        def bend(x, z):
            return side*radius*sin(x/radius), -side*radius*cos(x/radius), z

        for face, source in zip(faces, sources):
            model.face(ink if source else silver, [bend(*verts[i]) for i in face], True)


def barlow():
    model = Model("barlow2x")
    black = finish("Anodized aluminium", (.023, .028, .036), .33, .61)
    flock = finish("Baffle", (.006, .008, .011), .87)
    chrome = finish("Brushed chrome", (.68, .72, .77), .27, .92)
    silver = finish("Etched silver", (.54, .58, .63), .38, .74)
    brass = finish("Compression ring", (.72, .44, .17), .31, .87)
    rubber = finish("Knurled sleeve", (.016, .019, .024), .69)
    green = finish("Multicoat", (.016, .124, .106), .08, .45)
    violet = finish("Lens edge", (.095, .037, .115), .12, .5)
    # From the concave field surface, over the 1.25 inch safety undercut
    # and shoulder, down through the eyepiece socket to the back glass.
    model.turn(64, [
        (green, [(0, -28), (4, -28.2), (8, -28.8), (11, -29.5)]),
        (violet, [(12.5, -30)]),
        (flock, [(12.5, -31.5), (13.8, -31.5), (13.8, -34.5)]),
        (chrome, [(14.3, -35), (15.3, -35), (15.875, -34.425), (15.875, -15),
                  (15.2, -13.3), (15.2, -6.5), (15.875, -5.825), (15.875, 0)]),
        (black, [(19, 0), (20.25, 1.25), (20.25, 5), (19.95, 5.3)]),
        (silver, [(19.95, 6.1)]),
        (black, [(20.25, 6.4), (20.25, 8)]),
        (None, [(20.25, 18)]),
        (black, [(20.25, 19.6), (19.95, 19.9)]),
        (silver, [(19.95, 20.7)]),
        (black, [(20.25, 21), (20.25, 25), (19.8, 25.45)]),
        (rubber, [(20.55, 26.2), (20.55, 27.5)]),
        (None, [(20.55, 41.5)]),
        (rubber, [(20.55, 42.8), (19.8, 43.55)]),
        (black, [(20.25, 44), (20.25, 56), (19.8, 56.45), (19.8, 57.5),
                 (20.25, 57.95), (20.25, 59), (19.25, 60), (16.8, 60)]),
        (silver, [(16, 59.2)]),
        (black, [(16, 53.5)]),
        (brass, [(16, 47.5)]),
        (black, [(16, 23), (14.25, 23)]),
        (flock, [(13.75, 22.5), (13.75, -20), (12.5, -20), (12.5, -22)]),
        (violet, [(11, -22.4)]),
        (green, [(8, -22.9), (4, -23.4), (0, -23.55)]),
    ])
    label(model, silver, flock)
    # A diamond grip bounded by two smooth rubber beads.
    def point(j, z, r=20.55):
        return r*cos(j*tau/64), r*sin(j*tau/64), z

    for i in range(64):
        for row in range(7):
            z = 27.5+row*2
            quad = [point(i-1, z), point(i, z), point(i, z+2), point(i-1, z+2)]
            for k in range(4):
                model.face(rubber, [quad[k-1], quad[k], point(i-.5, z+1, 21)])

    # A diagonal screw leaves room for fingers and keeps the body within
    # the width of the case pocket. Cut axial flutes into the screw head.
    def screw(x, y, z):
        return (z-x)/sqrt(2), (z+x)/sqrt(2), 50.5+y

    model.turn(32, [
        (chrome, [(0, 20), (1.7, 20), (1.7, 22.5), (3.5, 22.5), (4, 23)]),
        (None, [(4, 26)]),
        (chrome, [(3.5, 26.5), (2.7, 26.5), (2.4, 26.2), (0, 26.2)]),
    ], transform=screw)
    model.ribs(chrome, 32, [23, 23.4, 25.6, 26], lambda i, raised: 3.68 if raised and i % 2 else 4, screw)
    return model.build()


def read_pack(path):
    """Keep DAS1 outlines and mesh records opaque, including every original LOD."""
    data = gzip.decompress(path.read_bytes())
    size, skins, count = struct.unpack_from("<III", data, 5)
    if data[:5] != b"DAS1\0" or skins or data[-5:] != b"\x09\0\0\0\0":
        raise ValueError(f"Expected a complete, untextured DAS1 pack. Check {path} with cargo das art check.")
    pos = 17
    names, outlines, records = [], [], []
    for _ in range(count):
        start = pos
        length, = struct.unpack_from("<I", data, pos)
        names.append(data[pos+4:pos+4+length].decode())
        pos += 4+length+24  # name and two Vec3 bounds
        levels, = struct.unpack_from("<I", data, pos)
        pos += 4+4*levels
        outlines.append(data[start:pos])
    if pos != size+9:
        raise ValueError(f"Unexpected outline format in {path}. Check crates/asset/src/file.rs.")
    while pos < len(data)-5:
        kind, size, shape = struct.unpack_from("<BII", data, pos)
        if kind != 2 or shape >= count:
            raise ValueError(f"Unexpected record in {path}. Only import static untextured meshes.")
        records.append((shape, data[pos:pos+5+size]))
        pos += 5+size
    return names, outlines, records


def merge(gear, extras):
    names, outlines, records = read_pack(gear)
    added, new_outlines, new_records = read_pack(extras)
    base = ["dobBase", "dobBase_ra", "dob", "finder850", "e32", "e9"]
    if names not in (base, base+added) or added != ["dob_cap", "barlow2x", "bahtinov"]:
        raise ValueError("Unexpected gear order. Check the base imports and accessory names before merging.")
    count = len(base)
    manifest = struct.pack("<II", 0, count+len(added)) + b"".join(outlines[:count]+new_outlines)
    data = bytearray(b"DAS1\0"+struct.pack("<I", len(manifest))+manifest)
    for index, record in records:
        if index < count:
            data.extend(record)
    for index, record in new_records:
        data.extend(record[:5]+struct.pack("<I", count+index)+record[9:])
    data.extend(b"\x09\0\0\0\0")
    gear.write_bytes(gzip.compress(data, compresslevel=9, mtime=0))


def rebuild():
    bpy.ops.object.select_all(action='SELECT')
    bpy.ops.object.delete()
    with tempfile.TemporaryDirectory() as folder:
        extras = Path(folder)/"extras.pack"
        models = []
        for create in (dust_cap, barlow, mask):
            obj = create()
            path = Path(folder)/(obj.name+".glb")
            bpy.ops.object.select_all(action='DESELECT')
            bpy.context.view_layer.objects.active = obj
            obj.select_set(True)
            bpy.ops.export_scene.gltf(filepath=str(path), use_selection=True,
                                      export_format='GLB', export_animations=False)
            models.append(str(path))
        subprocess.run(["taskset", "-c", "0-3", "cargo", "das", "import", str(extras), *models], check=True)
        merge(Path(__file__).resolve().parents[1]/"assets"/"gear.pack", extras)


if __name__ == "__main__":
    rebuild()
