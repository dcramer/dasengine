# /// script
# dependencies = ["pillow==11.3.0"]
# ///
"""taskset -c 0-3 uv run games/telescope/client/tools/burrow_models.py

Blender 5.2.6. Append --render for Cycles stills in /tmp/burrow_preview,
--check to test packed clearances and compare a rebuild with the committed pack.

Millimetres, game axes throughout (no gear::IMPORT). Place altaz_head on
the tripod at (0, 920, 0). Place altaz_saddle at (0, 300, 0) in the
head and pitch about +X. Burrow's rail sole O sits at (0, -100, 0)
in the rotating saddle, hence (0, 200, 0) in the head when level.

In the tube frame, aim down -Z. Seat the diagonal at (0, 100, 182.5).
Its eyepiece shoulder is (0, 148, 206.5), pointing up. For direct viewing
rotate an eyepiece +90 degrees about X onto the visual back instead.
For finder850 and red_dot roll +45 degrees about Z and move out 78 and
84 mm respectively along the rolled Y from (0, 100, 120).
"""
import gzip
from itertools import combinations
import json
from math import cos, exp, hypot, radians, sin, sqrt, tau
from pathlib import Path
import struct
import subprocess
import sys
from tempfile import TemporaryDirectory

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve()
PACK = HERE.parents[1]/"assets/burrow.pack"
PREVIEW = Path("/tmp/burrow_preview")
NAMES = ("burrow127", "altaz_head", "eyepiece_40", "eyepiece_6", "altaz_saddle")
ASSEMBLY = ("altaz_head", "altaz_saddle", "burrow127")

if "bpy" in sys.modules:
    import bpy
    from mathutils import Matrix, Vector
    from mathutils.bvhtree import BVHTree
    sys.path.insert(0, str(HERE.parent))
    from house_furniture import studio, textures
    from workshop_models import prepare
else:
    from PIL import Image, ImageChops, ImageDraw
    from accessories_models import band, disk, knurl, paint_grip, words
    from eq_models import Model, O, V, X, Y, Z, atlas, finder_shoe, finishes, uv
    from yard_extras_models import linen

    finishes.update({
        "midnight": ("193861", .25, .59),
        "enamel": ("ffffff", .25, .59),
        "bronze": ("ca945f", .32, .83),
        "champagne": ("f2cf99", .28, .84),
        "brass": ("efb660", .3, .88),
        "chrome": ("eaf1fa", .16, .97),
        # The silver spot faces the lamp directly through the meniscus.
        # Give its outward face a dark, satin anti-reflection coating.
        "aluminium": ("15181e", .46, .99),
        "oxide": ("1c202b", .38, .65),
        "emerald": ("10c48a", .24, .73),
        "cast": ("414650", .5, .49),
        "corrector_teal": ("183e43", .08, 0),
        "corrector_plum": ("392742", .08, 0),
        "edge_teal": ("285b5c", .12, .45),
        "edge_plum": ("544263", .12, .45),
        "gasket": ("17191d", .73, 0),
        "retainer": ("191c22", .56, .58),
        # Keep teal on the corrector edge. A polished, nearly neutral
        # aluminium primary confines the headlamp return to the inner rim.
        "primary_teal": ("0c0e12", .14, 1),
        "primary_indigo": ("786987", .17, .88),
        "optic": ("ffffff", .09, .48),
        "engraved": ("ffffff", .32, .75),
    })


def socket_head(m, p, axis, r=4):
    # Hex recess down to the parent face.
    def hexagon(ray, height):
        if ray.length() < r*.55:
            flat = max(abs(ray.unit().dot(X*cos(a)+axis.cross(X)*sin(a)))
                       for a in (tau/12, tau/4, 5*tau/12))
            return ray*(cos(tau/12)/flat)

    m.turn(p, axis, [(r, 0), (r, r*.38, "oxide"), (r*.88, r*.5, "nickel"),
                     (r*.49, r*.5, "black"), (r*.47, r*.42, "edge"),
                     (r*.47, 0, "flock")], 12, reshape=hexagon)


def chamber(m, p, aperture, front, rear, hub, shade, mirror):
    """A solid liner, from the light trap across the primary and up the
    bore, returning behind the rear cell. The outer skin has its own
    continuous inner wall. Their radial overlap survives polygon sag."""
    bore = aperture+3
    stop = aperture*.22
    lip = rear-aperture*.07
    outside = aperture+7
    # Return the liner towards the corrector through three knife edges.
    # The blackened bevel faces the observer, the undercut faces the mirror.
    ribs = []
    for depth in (rear*.46, front*.21, front*.66):
        ribs.extend([(bore, depth+4, "flock"), (aperture, depth+1, "oxide"),
                     (aperture, depth, "black"), (bore, depth-3, "cast")])
    m.turn(p, Z, [(0, rear*.5), (stop-2, rear*.5, "flock"), (stop-2, 0, "flock"),
                  (stop, 0, "black"), (stop, rear, "oxide"), (aperture, lip, mirror),
                  (bore, lip, "black"), *ribs, (bore, front, "flock"),
                  (outside, front, "black"), (outside, rear+12, "flock"),
                  (0, rear+12, "flock")], 32)
    # Project the polished surfaces in mm. At 16 texels/mm even the
    # finest brushed-metal grain in shape.wgsl stays below one texel.
    # The Burrow's faster spherical figure rolls the headlamp reflection
    # off towards the edge. Change the optical normals only, keeping the
    # turned liner and its two seats exactly where they were.
    radius = aperture / (.15 if mirror == "primary_teal" else .14)
    centre = p+Z*(rear-radius)
    m.faces[mirror] = [(q, (centre-q).unit(), polish_uv(q-p)) for q, _, _ in m.faces[mirror]]
    # Extend the secondary shade under the silver spot or Fastar cell.
    m.turn(p, Z, [(0, shade), (hub, shade, "flock"), (hub+3, shade+hub, "black"),
                  (hub+5, shade+hub+1, "cast"), (hub+5, shade+hub+3, "oxide"),
                  (0, shade+hub+3, "flock")], 24)


def polish_uv(q, scale=8):
    return 256+scale*q[0], 256-scale*q[1]


# Blender and glTF see a thin glossy film. DAS thresholds even BLEND at
# 0.5, so leave the pupil uniformly clear at every mip. Carry the coating
# colour on the primary and the solid ground margin, never a dither mask.
FILM = ("corrector_teal", "corrector_plum")
OPACITY = 51
SMOOTH = (*FILM, "primary_teal", "primary_indigo", "aluminium", "edge_teal",
          "edge_plum", "gasket", "retainer")


def plate(out):
    Image.new("RGBA", (4, 4), (255, 255, 255, OPACITY)).save(out/"film.png")
    Image.new("RGB", (4, 4), "white").save(out/"polish.png")


def plate_material(doc, mat):
    if mat["name"] not in SMOOTH:
        return
    film = mat["name"] in FILM
    if film:
        mat.update(alphaMode="BLEND", doubleSided=False)
    image = dict(uri="film.png" if film else "polish.png")
    if image not in doc["images"]:
        doc["textures"].append(dict(source=len(doc["images"])))
        doc["images"].append(image)
    mat.pop("normalTexture")
    pbr = mat["pbrMetallicRoughness"]
    pbr.pop("metallicRoughnessTexture")
    pbr["baseColorTexture"] = dict(index=doc["images"].index(image))


def preview_plate():
    for name in SMOOTH:
        if name not in bpy.data.materials:
            continue
        tree = bpy.data.materials[name].node_tree
        inputs = tree.nodes["Principled BSDF"].inputs
        for socket in ("Normal", "Roughness", "Base Color"):
            tree.links.remove(inputs[socket].links[0])
        if name in FILM:
            # Only the incident surface carries the film.
            facing = tree.nodes.new("ShaderNodeNewGeometry")
            opacity = tree.nodes.new("ShaderNodeMath")
            opacity.operation = "MULTIPLY_ADD"
            opacity.inputs[1].default_value = -OPACITY/255
            opacity.inputs[2].default_value = OPACITY/255
            tree.links.new(facing.outputs["Backfacing"], opacity.inputs[0])
            tree.links.new(opacity.outputs[0], inputs["Alpha"])


def inspect_plate(folder, name, height, front, width):
    """Axial perspective and oblique orthographic views. Preserve alpha for a green-screen leak test."""
    scene = bpy.context.scene
    scene.render.film_transparent = True
    scene.render.image_settings.color_mode = "RGBA"
    scene.render.resolution_x = scene.render.resolution_y = 768
    scene.cycles.samples = 32
    camera = scene.camera
    camera.data.type = "ORTHO"
    camera.data.ortho_scale = width*.001
    target = Vector((0, front, height))*.001
    for angle in (0, 8, -16, 30):
        direction = Vector((sin(radians(angle)), -cos(radians(angle)), 0))
        camera.data.type = "ORTHO" if angle else "PERSP"
        distance = 1 if angle else camera.data.ortho_scale*camera.data.lens/camera.data.sensor_width
        camera.location = target+direction*distance
        camera.rotation_euler = direction.to_track_quat("Z", "Y").to_euler()
        scene.render.filepath = str(folder/f"{name}_plate_{angle}.png")
        bpy.ops.render.render(write_still=True)
    camera.data.type = "PERSP"
    scene.render.film_transparent = False


def retaining_lip(aperture, edge):
    # Continue the bore across the ground margin. The compressed seal
    # rounds into the matte bevel without reducing the clear aperture.
    return [(aperture, edge, "flock"), (aperture, edge-.35, "gasket"),
            (aperture+.11, edge-.75, "gasket"), (aperture+.4, edge-1.04, "gasket"),
            (aperture+.8, edge-1.15, "gasket"), (aperture+1.4, edge-1.15, "retainer"),
            (aperture+2, edge-2, "retainer")]


def finish_lip(m, p, aperture, edge):
    # Shared radial normals across the rubber bead, including the join
    # to the straight wall. Keep the metal shoulder a separate finish.
    def bead_normal(q):
        ray = V(q[0], q[1], 0).unit()
        centre = ray*(aperture+.8)+Z*max(q[2], edge-.35)
        return (q-centre).unit()

    m.faces["gasket"] = [(q, bead_normal(q-p), polish_uv(q-p)) for q, _, _ in m.faces["gasket"]]
    m.faces["retainer"] = [(q, n, polish_uv(q-p)) for q, n, _ in m.faces["retainer"]]


def corrector(m, p, aperture, curvature, edge, spot):
    """Spherical cap with exact common normals, including at the pole.
    Positive curvature is concave. Continue 2 mm under the retainer."""
    sides = 64
    glass = "corrector_teal" if spot else "corrector_plum"
    margin = "edge_teal" if spot else "edge_plum"
    # Keep a continuous 1.5 mm polished annulus inside the shared seal.
    scale = 8 if spot else 14
    rings = [0, 10, 19, 20, 33, 53] if spot else [30, 55, 80]
    rings.extend([aperture-1.5, aperture, aperture+2])

    def sample(i, r):
        a = tau*(i % sides)/sides
        offset = (X*cos(a)-Y*sin(a))*r
        depth = sqrt(curvature**2-r*r)
        z = edge + (aperture**2-r*r)/(depth+sqrt(curvature**2-aperture**2))
        normal = (-Z*depth-offset)*(1/curvature)
        return p+offset+Z*z, normal, polish_uv(offset, scale)

    for i in range(sides):
        for inner, r in zip(rings, rings[1:]):
            ring = [sample(i, inner), sample(i, r), sample(i+1, r)]
            if inner:
                ring.append(sample(i+1, inner))
            points, normals, coords = zip(*ring)
            if r <= 19:
                m.face("aluminium", points, normals, coords)
            elif r == 20:
                m.face("oxide", points, normals)
            else:
                m.face(margin if r >= aperture else glass, points, normals, coords)

        # Close the ground edge and back. Both ends of the edge are
        # buried in the seat. The rear faces away from the observer.
        if not spot:
            m.face("flock", [p+Z*edge, sample(i, 30)[0], sample(i+1, 30)[0]])
        a, _, uv_a = sample(i, rings[-1])
        b, _, uv_b = sample(i+1, rings[-1])
        c, d = a+Z*6, b+Z*6
        m.face("flock", [a, c, d, b])
        m.face(glass, [p+Z*(-147 if spot else edge+6), d, c],
               [Z]*3, [(256, 256), uv_b, uv_a])


def tube_wall(m, p):
    # Print directly on the enamel on both flanks, upright from either side.
    for i in range(48):
        corners, normals, coords = [], [], []
        side = 1 if i < 24 else -1
        for j, z in [(i, -142), (i+1, -142), (i+1, 98), (i, 98)]:
            ray = X*sin(tau*j/48)-Y*cos(tau*j/48)
            corners.append(p+ray*71+Z*z)
            normals.append(ray)
            coords.append((256-2*(z+22)*side, 415-18*(j%24-12)*side))
        if 8 <= i%24 < 16:
            m.face("enamel", corners, normals, coords)
        else:
            m.face("midnight", corners, normals)


def burrow127(m):
    p = Y*100
    # From the sealed rear bulkhead up the inner wall to the glass.
    # Serrated retaining ring, black knife edges and a turned front lip.
    edge = sqrt(190**2-63.5**2)-344
    m.turn(p, Z, [(0, 114), (67, 114, "flock"), (67, -155, "flock"),
                  (63.5, -155, "black"), *retaining_lip(63.5, edge),
                  (65.5, -169, "flock"), (66, -170, "retainer"), (66, -173, "flock"),
                  (65.2, -174, "oxide"), (66, -175, "flock"), (66, -177, "flock"),
                  (65.2, -178, "oxide"), (66, -179, "flock"), (66, -181.5, "oxide"),
                  (67, -182.5, "edge"), (71.5, -182.5, "bronze"), (73, -181, "champagne"),
                  (73, -176, "bronze"), (72, -175, "oxide"), (72, -174, "oxide"),
                  (73, -173, "bronze"), (73, -148, "bronze"), (73, -146, "champagne"),
                  (71, -144, "oxide"), (71, -142, "black")], 48)
    finish_lip(m, p, 63.5, edge)
    corrector(m, p, 63.5, 190, edge, True)
    chamber(m, p, 63.5, -161, 106, 19, -153, "primary_teal")
    tube_wall(m, p)
    m.turn(p, Z, [(71, 98), (71, 100, "black"), (73, 102, "champagne"),
                  (73, 136, "bronze"), (71, 138, "champagne"), (65, 138, "bronze"),
                  (64, 137, "oxide"), (62, 137, "oxide"), (61, 139, "black"),
                  (59, 140, "edge"), (28, 140, "cast"), (26, 142, "bronze"),
                  (24, 142, "champagne"), (23, 143, "oxide"), (0, 120, "flock")], 48)

    # The optical stop is 32.5 mm down from the 1.25 inch seat. Leave
    # room for the 28 mm star diagonal spigot and a brass compression ring.
    m.turn(p, Z, [(0, 119), (22, 138, "flock"), (23, 143, "oxide"), (23, 150, "black"), (22, 151, "edge"),
                  (19, 151, "oxide"), (19, 154, "steel"), (20, 155, "black"),
                  (20, 179, "oxide"), (20, 180, "champagne"), (20, 182, "black"),
                  (19.5, 182.5, "edge"), (16.5, 182.5, "black"), (16.1, 182.1, "steel"),
                  (16.1, 176, "black"), (16.1, 171, "brass"), (16.1, 150, "oxide"),
                  (13, 150, "black"), (13, 142, "flock"), (12, 141, "black"),
                  (13, 140, "flock"), (13, 122, "flock"), (0, 122, "flock")])
    at = p+Z*173.5
    m.turn(at, Y, [(2, 19), (2, 25, "steel"), (5, 25, "brass")], 24)
    knurl(m, at, Y, 25, 32, 5.6, .6, 12, "brass")
    m.turn(at, Y, [(5, 32), (0, 32, "brass")], 24)

    focus = p+V(43, -13, 140)
    m.turn(focus, Z, [(13, 0), (13, 3, "oxide"), (12, 4, "edge"),
                      (8, 4, "black"), (8, 8, "brass"), (11, 9, "bronze"),
                      (11, 12, "brass"), (10.5, 12.5, "champagne")], 24)
    knurl(m, focus, Z, 12.5, 36, 11.5, 1, 12, "rubber")
    m.turn(focus, Z, [(10.5, 36), (10.5, 39, "brass"), (9.5, 40, "champagne"),
                      (7.8, 40, "bronze"), (7.2, 39.4, "oxide"), (0, 39.4, "black")], 24)
    socket_head(m, focus+Z*39.4, Z, 3)
    for i in range(6):
        a = tau*(i+.5)/6
        socket_head(m, p+(X*cos(a)+Y*sin(a))*68+Z*138, Z, 2.6)

    # Reuse Larkspur's two-level shoe and shift its curved root into the
    # larger rear casting. Retain both 20 micron flank clearances.
    shoe = Model()
    finder_shoe(shoe)
    offset = p+(Y-X).unit()*36+Z*(120-331.5)
    for mat, corners in shoe.faces.items():
        m.faces.setdefault(mat, []).extend((q+offset, n, t) for q, n, t in corners)

    m.prism(O, X, Y, [(-21.5, 0), (21.5, 0), (16, 20), (-16, 20)], 256, "oxide", 2)
    m.box(Y*21, X, Y, 29, 4, 246, "edge", .8)
    for end in [-1, 1]:
        m.box(Y*27+Z*(103*end), X, Y, 24, 12, 36, "black", 2)
        for side in [-1, 1]:
            socket_head(m, V(side*10, 9, 128*end), Z*end)


def fork(m):
    # One swept cheek with a through-window. Clockwise around the hole,
    # counterclockwise around the casting, with a chamfer on both faces.
    # Keep the foot low under the rear focus knob near the zenith.
    outside = [(-39, 51), (42, 51), (129, 110), (151, 142), (151, 314),
               (142, 324), (122, 324), (113, 314), (113, 166), (96, 144),
               (60, 108), (-39, 86)]
    inside = [(19, 69), (38, 69), (115, 121), (137, 150), (137, 251),
              (134, 255), (130, 255), (127, 251), (127, 160), (104, 131),
              (64, 88), (19, 78)]
    for sign in (-1, 1):
        def edge(path, inset, z):
            points = [V(x, y, sign*z) for x, y in path]
            result = []
            for i, q in enumerate(points):
                a = (q-points[i-1]).unit()
                b = (points[(i+1) % len(points)]-q).unit()
                result.append(q+Z.cross(a+b)*(inset/(1+a.dot(b))))
            return result

        loops = [edge(outside, 0, 0), edge(outside, 0, 24), edge(outside, 3, 27),
                 edge(inside, -3, 27), edge(inside, 0, 24), edge(inside, 0, 0)]
        for a, b, mat in zip(loops, loops[1:], ["cast", "edge", "cast", "black", "oxide"]):
            for i in range(len(a)):
                m.face(mat, [a[i-1], a[i], b[i], b[i-1]][::sign])


def cable(m, p, bend, length):
    # Tangential to the worm shaft at both ferrules. Sweep a jacket down
    # a cubic, preserving a circular section perpendicular to the tangent.
    m.turn(p, Z, [(11, -5), (11, 3, "cast"), (9, 5, "edge"), (6, 5, "oxide"),
                  (6, 10, "steel"), (7, 11, "brass"), (7, 22, "brass"),
                  (5, 24, "champagne"), (3.6, 24, "oxide")], 16)
    root = p+Z*23
    across = bend.cross(Z).unit()
    for i in range(13):
        t = i/12
        center = root+Z*(length*t)+bend*(t*t*(3-2*t))
        axis = (Z*length+bend*(6*t*(1-t))).unit()
        normals = [across*cos(tau*j/12)+axis.cross(across)*sin(tau*j/12) for j in range(12)]
        ring = [center+n*4 for n in normals]
        if i:
            for j in range(12):
                m.face("rubber", [prev[j-1], prev[j], ring[j], ring[j-1]],
                       [rays[j-1], rays[j], normals[j], normals[j-1]])
        prev, rays = ring, normals
    end = root+Z*length+bend
    m.turn(end, Z, [(3.6, -.5), (5, -.5, "black"), (6, 1, "edge"), (6, 9, "oxide"),
                    (8, 11, "champagne"), (8, 16, "brass"), (12, 18, "bronze"),
                    (12, 20, "champagne"), (11.4, 21, "oxide")], 32)
    knurl(m, end, Z, 21, 45, 12.3, .9, 16, "brass")
    m.turn(end, Z, [(11.4, 45), (12, 46, "oxide"), (12, 49, "brass"),
                    (11, 50, "champagne"), (8, 50, "brass"), (7, 49, "edge"),
                    (0, 49, "black")])
    socket_head(m, end+Z*49, Z)


def altaz_saddle(m):
    # The boss turns with the L bracket. Leave room inside the fixed
    # bearing for the coarser LOD's polygonal bore.
    m.turn(O, X, [(0, 80), (32, 80, "black"), (36, 84, "edge"), (36, 105, "cast"),
                  (34, 107, "edge"), (20, 107, "black"), (20, 111, "steel"),
                  (0, 111, "oxide")])
    m.box(V(94.5, -59, 0), X, Y, 21, 152, 54, "cast", 3)
    m.prism(O, X, Y, [(-35, -131), (89, -138), (103, -132), (103, -115),
                      (-35, -115)], 68, "cast", 3)
    m.prism(O, X, Y, [(49, -117), (89, -117), (89, -69)], 42, "black", 2)
    # Crown the three longitudinal rests at the seat datum. The rail
    # bears on lines instead of sharing a face with the bed.
    m.box(-Y*108.25, X, Y, 84, 15.5, 108, "oxide", 2)
    for x in (-14, 0, 14):
        m.prism(X*x, X, Y, [(-6, -101.5), (6, -101.5), (0, -100)], 103, "steel", .35)
    for side in (-1, 1):
        path = [(22, -101), (40, -101), (40, -85), (36, -81), (17, -81)]
        m.prism(O, X, Y, [(side*x, y) for x, y in path[::side]], 103, "black", 1.5)
    for z in (-31, 31):
        p = V(-40, -91, z)
        m.turn(p, -X, [(5, -1), (5, 3, "edge"), (3, 3, "black"), (3, 11, "steel"),
                       (9, 11, "brass"), (10, 12, "champagne")], 24)
        knurl(m, p, X, -24, -12, 11, 1, 12, "black")
        m.turn(p, -X, [(10, 24), (9, 25, "edge"), (5, 25, "oxide"),
                       (4, 26, "brass"), (0, 26, "brass")], 24)


def altaz_head(m):
    # The fixed setting circle occupies four atlas rows, one per quadrant.
    m.turn(O, Y, [(0, 0), (61, 0, "black"), (63, 2, "black"), (63, 8, "oxide"),
                  (65, 10, "nickel"), (65, 12, "steel")], 48)
    for i in range(48):
        points, normals, coords = [], [], []
        for j, y in [(i, 12), (i+1, 12), (i+1, 27), (i, 27)]:
            ray = X*sin(tau*j/48)+Z*cos(tau*j/48)
            points.append(ray*65+Y*y)
            normals.append(ray)
            coords.append((16+40*(j-12*(i//12)), 150+90*(i//12)+4*(27-y)))
        m.face("engraved", points, normals, coords)
    m.turn(O, Y, [(65, 27), (65, 29, "steel"), (61, 29, "black"), (61, 31, "oxide"),
                  (64, 31, "black"), (64, 42, "cast"), (63, 43, "brass"),
                  (63, 45, "brass"), (59, 49, "cast"), (56, 51, "edge"),
                  (53, 51, "black"), (53, 57, "cast"), (0, 57, "cast")], 48)
    m.prism(Z*64, X, Y, [(0, 29.5), (5, 41), (-5, 41)], 3, "index", .45)
    fork(m)
    pivot = Y*300
    m.turn(pivot, X, [(0, 112), (27, 112, "oxide"), (27, 108, "black"),
                      (37, 108, "black"), (38, 109, "edge"), (38, 112, "brass"), (40, 114, "edge"),
                      (40, 150, "cast"), (38, 152, "edge"), (32, 152, "oxide"),
                      (31, 154, "nickel"), (30, 157, "black"), (26, 157, "oxide"),
                      (25, 158, "brass"), (24, 159, "brass"), (22, 159, "black"),
                      (21, 158, "edge"), (0, 158, "cast")], 32)
    m.turn(pivot, X, [(11, 158), (11, 166, "black"), (9, 168, "edge"),
                      (0, 168, "oxide")], 6)
    for x, y in [(-17, 71), (111, 146), (132, 264)]:
        for side in [-1, 1]:
            socket_head(m, V(x, y, side*27), Z*side, 5)
    cable(m, V(132, 300, 40), V(-31, -48, 0), 97)
    m.box(V(-44, 48, 27), X, Y, 42, 27, 56, "cast", 3)
    cable(m, V(-48, 48, 55), V(-57, -16, 0), 116)


def eyepiece(m, wide):
    field = 13 if wide else 8
    eye = 14 if wide else 10
    top = 82 if wide else 68
    # Internal field stop, chamfered chrome barrel and safety undercut.
    disk(m, -Y*19, -Y, X, field, 32, (128, 229), 86)
    m.turn(O, Y, [(field, -19), (field, -22, "flock"), (14, -22, "oxide"),
                  (14, -25.5, "black"), (14.5, -26, "edge"), (15.4, -26, "steel"),
                  (15.875, -25.525, "chrome"), (15.875, -11, "chrome"),
                  (15.25, -9.5, "nickel"), (15.25, -5, "steel"),
                  (15.875, -4.25, "chrome"), (15.875, 0, "chrome"), (18, 0, "steel"),
                  (19, 1, "nickel"), (19, 4, "oxide")])
    if wide:
        m.turn(O, Y, [(19, 4), (19, 13, "chrome"), (19, 14, "black"),
                      (20.5, 15.5, "steel"), (20.5, 17, "oxide"), (21, 18, "rubber")])
        grip, label = 18, 51
    else:
        m.turn(O, Y, [(19, 4), (19, 8, "black"), (18, 9, "oxide"),
                      (18, 13, "emerald"), (21, 16, "black"), (21, 17, "edge")])
        grip, label = 17, 35
    band(m, O, Y, 21, grip, label-3, 32, 8, "check", (288, 168, 128, 96 if wide else 64))
    accent = "steel" if wide else "emerald"
    m.turn(O, Y, [(21, label-3), (20.5, label-2, "oxide"),
                  (20.5, label-.5, accent), (20, label, accent)])
    band(m, O, Y, 20, label, label+13, 32, 2, "engraved", (12, 360, 488, 100))
    m.turn(O, Y, [(20, label+13), (20.5, label+13.5, accent), (20.5, label+15, accent),
                  (19, label+16.5, "oxide"), (19, top-11, "black"),
                  (20, top-12, "rubber"), (21, top-12, "rubber"),
                  (21.5, top-11, "graphite"), (21.5, top-4, "rubber"),
                  (20.5, top-1.5, "rubber"), (18.5, top, "graphite"),
                  (17, top, "rubber"), (16, top-1.5, "rubber"),
                  (16, top-5, "flock"), (eye+.5, top-5, "oxide"),
                  (eye, top-5.5, "edge"), (eye, top-7, "flock")])
    disk(m, Y*(top-7), Y, X, eye, 32, (128, 229), 86)


def coating(image):
    # Violet and teal interference with a soft, off-axis streak of sky.
    for x in range(-93, 93):
        for y in range(-93, 93):
            r = min(hypot(x, y)/86, 1)
            t = sin(3.7*r)**2
            shine = 32*exp(-((y+.45*x+35)/13)**2)
            image.putpixel((128+x, 229+y), (int(14+22*t+shine*.7),
                                            int(28+53*r**3+shine),
                                            int(59+33*t+26*r**2+shine)))


def setting_circle(color, normal):
    cuts = Image.new("L", color.size)
    draw = ImageDraw.Draw(cuts)
    for row in range(4):
        y = 150+row*90
        for i in range(91):
            x = 16+480*i/90
            length = 25 if i%10 == 0 else 18 if i%5 == 0 else 10
            draw.line((x, y, x, y+length), 255, 3 if i%5 == 0 else 1)
            if i%10 == 5:
                words(draw, x, y+40, str((360-row*90-i)%360), 22, 255)
    color.paste("#141923", (0, 132, 512, 512))
    color.paste("#f6f3df", mask=cuts)

    def slope(x, y):
        return ImageChops.subtract(ImageChops.offset(cuts, x, y),
                                   ImageChops.offset(cuts, -x, -y), 5, 128)

    relief = Image.merge("RGB", (slope(-1, 0), slope(0, 1), Image.new("L", cuts.size, 255)))
    normal.paste(relief.crop((0, 132, 512, 512)), (0, 132))


def artwork(out, name):
    # Match workshop's brushed and pebbled patches. Modulate the latter
    # with the Poly Haven CC0 scan decoded from house_props.pack.
    atlas(out, name)
    for channel, suffix in [("color", ""), ("normal", "-n"), ("orm", "-r")]:
        image = Image.open(out/f"{name}_{channel}.png").convert("RGB")
        grain = image.crop((0, 0, 256, 128)).resize((128, 64))
        grain = grain.resize((256, 128), Image.Resampling.NEAREST)
        scan = Image.open(out/f"cloth{suffix}.png").resize((128, 128))
        if channel == "orm":
            scan = Image.merge("RGB", (scan.getchannel(0), scan.getchannel(1), scan.getchannel(0)))
        grain.paste(Image.blend(grain.crop((128, 0, 256, 128)), scan, .24), (128, 0))
        image.paste(grain)
        image.save(out/f"{name}{suffix}.png")
    if name == "altaz_saddle":
        return  # Metal finishes only, no second copy of the setting circle.
    color = Image.open(out/f"{name}.png").convert("RGB")
    normal = Image.open(out/f"{name}-n.png").convert("RGB")
    draw = ImageDraw.Draw(color)
    if name == "altaz_head":
        setting_circle(color, normal)
    elif name == "burrow127":
        plate(out)
        gold = "#f4cf99"
        draw.rectangle((0, 324, 511, 511), "#193861")
        # An eclipsed disc with a thin orbital arc.
        draw.ellipse((66, 375, 129, 438), fill=gold)
        draw.ellipse((81, 370, 135, 424), fill="#193861")
        draw.arc((54, 391, 150, 429), 343, 163, gold, 3)
        draw.polygon([(124, 377), (127, 388), (138, 391), (127, 394),
                      (124, 405), (121, 394), (110, 391), (121, 388)], "white")
        words(draw, 302, 390, "BURROW   127", 41, "#f6f5ee")
        draw.line((166, 420, 435, 420), gold, 3)
        words(draw, 301, 441, "MAK-CASS    /    1500 mm    f/11.8", 17, gold)
    else:
        coating(color)
        paint_grip(color, normal)
        wide = name == "eyepiece_40"
        ink = "#101620" if wide else "#eff9f4"
        draw.rectangle((0, 326, 511, 511), "#d6dce3" if wide else "#161924")
        words(draw, 143, 407, "40 mm" if wide else "6 mm", 59, ink)
        draw.line((251, 375, 251, 445), ink if wide else "#10c48a", 4)
        words(draw, 360, 395, "PLOSSL" if wide else "PLANETARY", 28, ink)
        if wide:
            # The bundled Pillow font lacks the precomposed capital Ö.
            for x in (347, 355):
                draw.ellipse((x-2, 379, x+2, 383), ink)
        words(draw, 360, 427, "WIDE FIELD" if wide else "LONG ER", 19, ink if wide else "#50ffbf")
    color.save(out/f"{name}.png")
    normal.save(out/f"{name}-n.png")


def design(out):
    linen(out)
    for name in NAMES:
        m = Model()
        if name == "burrow127":
            burrow127(m)
        elif name == "altaz_head":
            altaz_head(m)
        elif name == "altaz_saddle":
            altaz_saddle(m)
        else:
            eyepiece(m, name == "eyepiece_40")
        artwork(out, name)
        for mat in ("brass", "bronze", "champagne", "chrome", "emerald"):
            if mat in m.faces:
                m.faces[mat] = [(p, n, uv("steel", (u-272)/64, (v-24)/64))
                                for p, n, (u, v) in m.faces[mat]]
        data = {key: (finishes[key], corners) for key, corners in m.faces.items()}
        if name == "burrow127":
            # Darker flock on this tube only. Preserve the continuous liner
            # and its vertex order through both levels of simplification.
            data["flock"] = (("0d1117", .98, 0), m.faces["flock"])
        (out/f"{name}.json").write_text(json.dumps(data))
        print(name, sum(len(c) for c in m.faces.values())//3, "triangles", flush=True)


# Targets and camera offsets in the game frame.
VIEWS = {
    "burrow127": [((0, 87, 0), (481, 248, -480)),
                  ((0, 100, -156), (55, 44, -348)),
                  ((7, 100, 145), (116, 90, 332)),
                  ((-54, 152, 120), (-126, 102, 114))],
    "altaz_head": [((24, 132, 58), (-592, 261, 845)),
                   ((60, 221, 0), (401, 253, 390)),
                   ((0, 36, 0), (72, 51, 271))],
    "eyepiece_40": [((0, 28, 0), (-29, 105, 234)), ((0, -5, 0), (28, -83, 104))],
    "eyepiece_6": [((0, 20, 0), (-28, 101, 203)), ((0, -5, 0), (28, -83, 104)),
                   ((0, 63, 0), (29, 98, 43))],
}


def preview(out, name):
    textures(out)
    if name == "burrow127":
        preview_plate()
    PREVIEW.mkdir(exist_ok=True)
    scene = bpy.context.scene
    # The long softbox gives polished barrels and silvering a reference
    # reflection in addition to the two overhead studio lights.
    offset = Vector((.48, -2, -.25))
    bpy.ops.object.light_add(type="AREA", location=offset)
    light = bpy.context.object
    light.data.energy = 75
    light.data.shape = "RECTANGLE"
    light.data.size = .65
    light.data.size_y = 2.6
    light.rotation_euler = offset.to_track_quat("Z", "Y").to_euler()
    for i, ((x, y, z), (dx, dy, dz)) in enumerate(VIEWS[name]):
        target = Vector((-x, z, y))*.001
        offset = Vector((-dx, dz, dy))*.001
        path = PREVIEW/f"{name}_{i}.png"
        if not i:
            studio(target, offset, path, 880, 8)
        else:
            scene.camera.location = target+offset
            scene.camera.data.clip_start = .001
            scene.camera.rotation_euler = offset.to_track_quat("Z", "Y").to_euler()
            scene.render.filepath = str(path)
            bpy.ops.render.render(write_still=True)
    if name == "burrow127":
        inspect_plate(PREVIEW, name, 100, -182.5, 164)


def check_clearance(out):
    # contact_tool expands each packed LOD into game-frame triangles.
    # Check every pairing since the three meshes can change LOD independently.
    meshes = {}
    for name in ASSEMBLY:
        for level in (0, 1):
            raw = (out/f"{name}-{level}.raw").read_bytes()
            seat = Vector((0, -.100 if name == "burrow127" else 0, 0))
            points = [Vector(p)+seat for p in struct.iter_unpack("<3f28x", raw)]
            faces = [(i, i+1, i+2) for i in range(0, len(points), 3)]
            meshes[name, level] = points, faces
    pivot = Vector((0, .300, 0))
    trees = {}
    for angle in range(86):
        pitch = Matrix.Rotation(radians(angle), 3, "X")
        for key, (points, faces) in meshes.items():
            if key[0] == "altaz_head":
                if angle:
                    continue
            else:
                points = [pivot+pitch@p for p in points]
            trees[key] = BVHTree.FromPolygons(points, faces, all_triangles=True)
        for a, b in combinations(trees, 2):
            if a[0] != b[0] and (hits := trees[a].overlap(trees[b])):
                raise ValueError(f"Separate {a} and {b} at {angle} degrees, triangles {hits[0]}")
    print("All packed LOD pairs clear at each degree from 0 to 85.")


def assembly(out, render):
    check_clearance(out)
    if not render:
        return
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for name in ASSEMBLY:
        bpy.ops.import_scene.gltf(filepath=str(out/f"{name}.gltf"))
    saddle = bpy.data.objects["altaz_saddle"]
    tube = bpy.data.objects["burrow127"]
    # Game +X maps to Blender -X and game +Y to Blender +Z.
    saddle.location.z = .300
    saddle.rotation_mode = "XYZ"
    tube.parent = saddle
    tube.location.z = -.100
    for angle in (0, 27, 65):
        saddle.rotation_euler.x = -radians(angle)
        path = PREVIEW/f"assembly_{angle}.png"
        if angle == 0:
            studio((0, 0, .24), (1.05, -.375, .14), path, 1200, 16)
        else:
            bpy.context.scene.render.filepath = str(path)
            bpy.ops.render.render(write_still=True)


def build(out, render):
    if bpy.app.version != (5, 2, 6):
        raise RuntimeError("Use Blender 5.2.6 to reproduce burrow.pack")
    for name in NAMES:
        prepare(out, name)
        bpy.ops.export_scene.gltf(filepath=str(out/f"{name}.gltf"), export_format="GLTF_SEPARATE",
                                  export_apply=True, export_yup=True, export_animations=False)
        if render and name in VIEWS:
            preview(out, name)


def tube_levels(path, name):
    """Keep the full optical surface and the importer's second reduction.
    Use its measured error so the renderer waits for subpixel differences.
    Only swap the first shape's two coarse records before edit_levels trims
    to two levels. Keep every mount, eyepiece and accessory as imported.
    """
    data = bytearray(gzip.decompress(path.read_bytes()))

    def number(offset):
        return struct.unpack_from("<I", data, offset)[0]

    # DAS1 contents: skin names, shape count, first name and bounds.
    at = 13
    for _ in range(number(9)):
        at += 4+number(at)
    at += 4
    if data[:5] != b"DAS1\0" or data[at+4:at+4+number(at)] != name.encode():
        raise ValueError(f"Import {name} first in the DAS1 pack")
    at += 4+number(at)+24
    if number(at) < 3:
        raise ValueError(f"Generate at least three levels for {name}")
    data[at+8:at+16] = data[at+12:at+16]+data[at+8:at+12]
    at = 4
    while at < len(data):
        if data[at] == 2 and number(at+5) == 0 and number(at+9) in (1, 2):
            struct.pack_into("<I", data, at+9, 3-number(at+9))
        at += 5+number(at+1)
    path.write_bytes(gzip.compress(data, compresslevel=1, mtime=0))


def coarse_finish(name, data):
    # The second reduction can blend neighbouring finishes on a single
    # skin. Give each such triangle its majority finish before trimming
    # coplanar faces, which groups triangles by their complete paint.
    if name != "level-0":
        return data
    raw = bytearray(data)
    for i in range(0, len(raw), 120):
        a, b, c = (raw[j+24:j+31] for j in (i, i+40, i+80))
        if a != b or b != c:
            for j in (i, i+40, i+80):
                raw[j+24:j+31] = b if b == c else a
    return raw


def bake(out):
    from house_props import contact_tool, edit_levels

    design(out)
    args = ["blender", "-b", "-t", "4", "--factory-startup", "--python-exit-code", "1",
            "-P", HERE, "--", out]
    if "--render" in sys.argv:
        args.append("--render")
    run = subprocess.run(args, stdout=subprocess.PIPE)
    if run.returncode:
        sys.exit(run.stdout.decode()+"Check Blender 5.2.6 and the burrow geometry.")
    files = []
    for name in NAMES:
        path = out/f"{name}.gltf"
        doc = json.loads(path.read_text())
        doc["images"] = [dict(uri=name+suffix+".png") for suffix in ("", "-n", "-r")]
        doc["textures"] = [dict(source=i) for i in range(3)]
        for mat in doc["materials"]:
            mat["pbrMetallicRoughness"].update(baseColorTexture=dict(index=0),
                                              metallicRoughnessTexture=dict(index=2))
            mat["normalTexture"] = dict(index=1)
            plate_material(doc, mat)
        path.write_text(json.dumps(doc))
        files.append(path)
    path = out/PACK.name
    subprocess.run(["cargo", "das", "import", path, "pixels=38000", "pixels.altaz_saddle=4000", *files],
                   cwd=HERE.parents[4], check=True)
    tube_levels(path, NAMES[0])
    tool = contact_tool(out)
    data = edit_levels(tool, path, edit=coarse_finish)
    if "--check" in sys.argv or "--render" in sys.argv:
        subprocess.run([tool, "extract", *ASSEMBLY], input=gzip.decompress(data), cwd=out, check=True)
        subprocess.run([*args, "--assembly"], check=True)
    return data


if __name__ == "__main__":
    if "bpy" in sys.modules:
        action = assembly if "--assembly" in sys.argv else build
        action(Path(sys.argv[sys.argv.index("--")+1]), "--render" in sys.argv)
    else:
        with TemporaryDirectory() as folder:
            data = bake(Path(folder))
        if "--check" in sys.argv:
            if data != PACK.read_bytes():
                sys.exit(f"{PACK} differs. Run {HERE} without --check to regenerate it.")
            print("Rebuilt pack matches byte for byte.")
        else:
            PACK.write_bytes(data)
        print(len(data), "bytes")
