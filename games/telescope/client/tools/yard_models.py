"""Bake the yard, in metres and Y up, from telescope-simulator 9ea996b.

From the engine root, with Pillow (WebP, FreeType), DejaVu Sans and Node:
  taskset -c 0-3 npm install --prefix "$OUT" meshoptimizer@1.1.1
  NODE_PATH="$OUT/node_modules" taskset -c 0-3 python3 games/telescope/client/tools/yard_models.py "$REF" "$OUT"
Append --preview to emit only glTFs. OUT is a scratch folder. Open the
intermediate glTFs together in Blender. Emit triangles directly to preserve metric UV seams and the exact
local frames of the colliders. No modelling tools or decoder needed in-game.

Scans, garden_gnome and metal_stool_02 by Poly Haven (https://polyhaven.com, CC0).
Framed sky art from NASA SVS, Deep Star Maps 2020 and CGI Moon Kit (public domain).
Polar chart adapted from David Nash's HYG v4.1, CC BY-SA 4.0, same terms
as client/data/stars.bin (see CREDITS.md). Meshoptimizer (MIT) decodes the
reference's compressed props. Pillow (HPND) bakes the scans and signs.
"""
import json
import struct
import subprocess
import sys
from collections import defaultdict
from contextlib import contextmanager
from io import BytesIO
from itertools import pairwise, product
from math import asin, atan2, ceil, cos, cosh, hypot, pi, radians, sin, tanh, tau
from pathlib import Path
from random import Random

from PIL import Image, ImageDraw, ImageFilter, ImageFont

CLIENT = Path(__file__).resolve().parents[1]
SIGNS = (-1, 1)
ZERO = (0, 0, 0)
X, Y, Z = range(3)
rng = Random(41)

# Tile width, in metres. The wood scans have different grain directions.
tile = dict(soil=3.2, pave=2.1, stone=1.2, slab=2.4, plaster=2.6,
            floor=2.2, tile=1.2, check=1.8, cloth=.78, deck=1.9, oak=1.25, walnut=1.22, roof=2)
# Texture, linear tint, roughness factor, metal, emission.
materials = {key: (key, (1, 1, 1), 1, 0, 0) for key in tile}
materials.update({
    "lawn": ("soil", (.57, .94, .69), 1, 0, 0),
    "bed": ("soil", (.25, .17, .11), 1, 0, 0),
    "clapboard": ("plaster", (.37, .46, .48), .9, 0, 0),
    "paint": ("oak", (.10, .32, .29), .84, 0, 0),
    "cedar": ("oak", (.55, .46, .39), 1, 0, 0),
    "iron": (None, (.047, .058, .068), .39, .68, 0),
    "rubber": (None, (.024, .03, .04), .87, 0, 0),
    "foam": ("foam", (1, 1, 1), .85, 0, 0),
    "well": ("foam", (.27, .25, .24), 1, 0, 0),
    "labels": ("labels", (1, 1, 1), .82, 0, 0),
    "plate": (None, (.72, .68, .56), .56, .06, 0),
    "kraft": ("plaster", (.75, .48, .24), .96, 0, 0),
    "clay": ("plaster", (.79, .24, .108), .98, 0, 0),
    "leaf": (None, (.073, .215, .058), .78, 0, 0),
    "sage": (None, (.19, .34, .118), .91, 0, 0),
    "shoot": (None, (.26, .42, .104), .68, 0, 0),
    "straw": (None, (.39, .29, .081), .94, 0, 0),
    "coal": ("oak", (.045, .041, .039), 1, 0, 0),
    "ember": (None, (1, .089, .012), .92, 0, 1.6),
    "pane": (None, (.77, .88, .99), .105, 0, 0),
    "linen": (None, (.68, .54, .38), .93, 0, .22),
    "drape": (None, (.24, .31, .36), .91, 0, .035),
    "room": ("room", (1, 1, 1), .88, 0, .84),
    "inlay": ("brush", (1, .66, .26), .36, .88, 0),
    "steel": (None, (.47, .52, .56), .33, .83, 0),
    "brass": (None, (.91, .54, .18), .29, .73, 0),
    "cream": (None, (.72, .68, .56), .56, .06, 0),
    "wine": (None, (.35, .037, .018), .46, .24, 0),
    "glass": (None, (.06, .14, .19), .13, .38, 0),

    "white": (None, (1, .86, .72), .29, 0, 3.5),
    "red": (None, (1, .045, .012), .29, 0, 2.2),
    "beacon": (None, (1, .06, .04), .36, 0, 1.7),
    "ridge": (None, (.017, .027, .044), 1, 0, 0),
    "skyprint": ("skyprint", (1, 1, 1), .68, 0, 0),
    "enamel": ("enamel", (1, 1, 1), .42, 0, 0),
    "targets": ("targets", (1, 1, 1), .42, 0, 0),
    "bluecap": (None, (.013, .09, .54), .28, 0, 0),
    "butter": (None, (.73, .32, .053), .57, 0, 0),
    "lacquer": (None, (.04, .17, .18), .39, .12, 0),
    "scarlet": (None, (.78, .025, .01), .38, 0, 0),
    "porcelain": (None, (.89, .89, .82), .22, 0, 0),
    "mirror": (None, (.59, .68, .74), .085, .76, 0),
    "ivory": ("plaster", (.82, .71, .59), .94, 0, 0),
    "celadon": ("plaster", (.46, .56, .39), .94, 0, 0),
    "marine": ("plaster", (.29, .43, .53), .94, 0, 0),
    "navy": ("plaster", (.068, .12, .19), .66, 0, 0),
    "quilt": ("cloth", (.12, .23, .38), 1, 0, 0),
    "teal": ("cloth", (.088, .19, .23), 1, 0, 0),
    "flax": ("cloth", (.89, .79, .64), 1, 0, 0),
    "ochre": ("cloth", (.65, .31, .074), 1, 0, 0),
    "rust": ("cloth", (.39, .095, .047), 1, 0, 0),
    "paper": ("paper", (1, 1, 1), .6, 0, 0),
    "clock": ("paper", (1, 1, 1), .46, 0, 1.4),
    "chart": ("chart", (1, 1, 1), .75, 0, 0),
})

for zone, rgb in zip(("porch", "strings", "living", "kitchen", "den", "bed", "bath"),
                     [(1, .48, .17), (1, .48, .17), (1, .786, .553), (1, .879, .729),
                      (1, .84, .653), (1, .744, .516), (1, .941, .866)]):
    materials["lamp_"+zone] = (None, rgb, .42, 0, 3 if zone in ("porch", "strings") else 1.65)

# Each batch shares a draw, including materials with different vertex tints.
batches = defaultdict(lambda: defaultdict(list))
solids = []


def add(a, b):
    return tuple(x + y for x, y in zip(a, b))


def rotate(p, axis, angle):
    a, b = (axis + 1) % 3, (axis + 2) % 3
    q = list(p)
    q[a] = p[a]*cos(angle) - p[b]*sin(angle)
    q[b] = p[a]*sin(angle) + p[b]*cos(angle)
    return tuple(q)


def extent(points):
    return [(min(v), max(v)) for v in zip(*points)]


@contextmanager
def solid(origin=ZERO, axis=Y, angle=0, form="BOX", batch_name=None):
    """One local bounding volume. Group only contiguous layers of trim."""
    points = []

    def emit(material, vertices, uv):
        points.extend(vertices)
        world = [add(origin, rotate(p, axis, angle)) for p in vertices]
        texture = materials[material][0]
        if batch_name:
            batch = batch_name
        elif material in ("leaf", "sage", "shoot", "straw"):
            batch = "planting"
        elif material.startswith("lamp_"):
            batch = material
        elif form is None:
            batch = "horizon"
        elif material in ("white", "red", "plate", "pane"):
            batch = material
        elif texture in ("paper", "chart", "labels", "skyprint", "enamel", "targets"):
            batch = "notes"
        elif texture in ("cloth", "floor", "tile", "check"):
            batch = "interior"
        elif texture in ("pave", "soil", "stone", "slab", "plaster"):
            batch = "grounds"
        else:
            batch = "joinery"
        out = batches[batch][material]
        out.append([p+tex for p, tex in zip(world, uv)])

    yield emit
    if form:
        bounds = extent(points)
        centre = tuple((a+b)/2 for a, b in bounds)
        size = tuple(b-a for a, b in bounds)
        assert min(size) > .0001, (origin, size)
        solids.append((form, add(origin, rotate(centre, axis, angle)), size, axis, angle))


def moving(name):
    return solid(form=None, batch_name=name)


def face(emit, mat, vertices, normal, uv):
    # Orient a convex polygon outwards before triangulation.
    a, b, c = vertices[:3]
    u = [x-y for x, y in zip(b, a)]
    v = [x-y for x, y in zip(c, a)]
    if sum(normal[i]*(u[i-2]*v[i-1] - u[i-1]*v[i-2]) for i in range(3)) < 0:
        vertices, uv = vertices[::-1], uv[::-1]
    emit(mat, vertices, uv)


def board(emit, mat, at, size, bevel=0, axis=Y, angle=0):
    """Cut the six panels, twelve chamfers and eight corner facets."""
    assert 0 <= bevel < min(size)/2
    half = [s/2 for s in size]
    tex = materials[mat][0]
    scale = tile.get(tex, .27 if tex == "foam" else 100)
    shift = (rng.random(), rng.random())

    def panel(normal, vertices):
        # Project the scan along the longest board dimension. Split wide
        # panels to stay inside das_asset's four-repeat UV range.
        axes = sorted(range(3), key=lambda i: (abs(normal[i]), -size[i]))
        u, v = axes[:2]
        if tex in ("oak", "walnut"):
            u, v = v, u
        uv = [(p[u]/scale + shift[0], p[v]/scale + shift[1]) for p in vertices]
        face(emit, mat, [add(at, rotate(p, axis, angle)) for p in vertices],
             rotate(normal, axis, angle), uv)

    for i in range(3):
        j, k = (i+1) % 3, (i+2) % 3
        for s in SIGNS:
            n = [0]*3
            n[i] = s
            a, b = half[j]-bevel, half[k]-bevel
            m, l = ceil(2*a/(3.8*scale)), ceil(2*b/(3.8*scale))
            for row, col in product(range(m), range(l)):
                corners = []
                for x, y in ((0, 0), (1, 0), (1, 1), (0, 1)):
                    p = [0]*3
                    p[i] = s*half[i]
                    p[j] = a*(2*(row+x)/m-1)
                    p[k] = b*(2*(col+y)/l-1)
                    corners.append(p)
                panel(n, corners)
        if bevel:
            for a, b in product(SIGNS, repeat=2):
                n = [0]*3
                n[j], n[k] = a, b
                corners = []
                for s, side in ((1, j), (1, k), (-1, k), (-1, j)):
                    p = [v*(h-bevel) for v, h in zip(n, half)]
                    p[i], p[side] = s*(half[i]-bevel), n[side]*half[side]
                    corners.append(p)
                panel(n, corners)
    if bevel:
        for n in product(SIGNS, repeat=3):
            panel(n, [[s*(half[i] if i == j else half[i]-bevel)
                       for i, s in enumerate(n)] for j in range(3)])


def block(mat, at, size, bevel=0, axis=Y, angle=0):
    with solid(at, axis, angle) as emit:
        board(emit, mat, ZERO, size, bevel)


def drum(emit, mat, at, r, height, axis=Y, sides=20):
    def point(i, y):
        p = (r*cos(tau*i/sides), height*y/2, r*sin(tau*i/sides))
        return add(at, rotate(p, Z if axis == X else X, pi/2 if axis != Y else 0))

    for s in SIGNS:
        disc = [point(i, s) for i in range(sides)]
        if s == 1:
            disc.reverse()
        emit(mat, disc, [(0, 0)]*sides)
    for i in range(sides):
        emit(mat, [point(i, -1), point(i, 1), point(i+1, 1), point(i+1, -1)], [(0, 0)]*4)


def turned(e, mat, at, profile, sides=32):
    """Connect rings (height, radius) from base to crown, including lips."""
    def ring(y, r):
        return [add(at, (r*cos(i*tau/sides), y, r*sin(i*tau/sides))) for i in range(sides)]
    rows = [ring(*p) for p in profile]
    for disc in (rows[0], rows[-1][::-1]):
        e(mat, disc, [(p[X], p[Z]) for p in disc])
    for a, b in pairwise(rows):
        for i in range(sides):
            e(mat, [a[i-1], b[i-1], b[i], a[i]],
              [(i/sides, a[i][Y]), (i/sides, b[i][Y]),
               ((i+1)/sides, b[i][Y]), ((i+1)/sides, a[i][Y])])


def scans(data, out):
    # Art above the sofa and side table, cropped from the same sky as outside.
    art = Image.new("RGB", (1024, 1024))
    for top, file in [(0, "milkyway"), (512, "moon-color")]:
        img = Image.open(data/(file+".webp")).convert("RGB")
        art.paste(img.resize((1024, 512), Image.Resampling.LANCZOS), (0, top))
    art.save(out/"skyprint.png")
    for name in tile:
        for suffix in ("", "-n", "-r"):
            im = Image.open(data/"surf"/f"{name}{suffix}.webp").convert("RGB")
            if name == "soil" and not suffix:
                # Lift the scan's midtones without clipping pale thatch.
                # The bare earth in the beds shares this map, so its tint
                # compensates for the grass's brighter diffuse response.
                im = im.point(lambda x: x*(1+.26*(1-x/255)))
            if suffix == "-r":
                if name == "stone":
                    # Compress the wet/dry variation into matte sandstone.
                    im = im.point(lambda x: 174 + x*.175)
                # glTF stores roughness in G, metallic in B.
                im = Image.merge("RGB", (Image.new("L", im.size, 255), im.getchannel("R"),
                                         Image.new("L", im.size, 0)))
            im.save(out/f"{name}{suffix}.png")

    noise = Random(312)
    for name, n in (("foam", 256), ("brush", 128), ("room", 128)):
        im = Image.new("RGB", (n, n))
        for y in range(n):
            grain = noise.randrange(211, 255)
            for x in range(n):
                if name == "foam":
                    v = noise.randrange(56, 107) if noise.random() > .19 else noise.randrange(22, 58)
                    rgb = (v+17, v+21, v+25)
                elif name == "brush":
                    rgb = (grain, grain, grain)
                else:
                    light = 1/(1+((x-43)/44)**2+((y-77)/39)**2)
                    rgb = tuple(int(base+light*gain) for base, gain in ((75, 180), (45, 142), (39, 69)))
                im.putpixel((x, y), rgb)
        im.save(out/f"{name}.png")


def smooth_normals(points):
    """Blend shallow changes in curvature, keeping rims and lids sharp."""
    def unit(p):
        length = hypot(*p)
        return tuple(v/length for v in p) if length else (0, 1, 0)

    faces = defaultdict(set)
    normals = []
    for i in range(0, len(points), 3):
        a, b, c = points[i:i+3]
        u = [x-y for x, y in zip(b, a)]
        v = [x-y for x, y in zip(c, a)]
        n = unit([u[j-2]*v[j-1]-u[j-1]*v[j-2] for j in range(3)])
        for p in (a, b, c):
            faces[p].add(n)
            normals.append(n)
    result = []
    for p, n in zip(points, normals):
        near = [other for other in sorted(faces[p]) if sum(x*y for x, y in zip(n, other)) > .93]
        result.append(unit([sum(axis) for axis in zip(*near)]))
    return result


def trim_contacts(meshes):
    """Subtract shared areas once, even across material and draw boundaries.

    Work in the dominant projection of each plane. Clip only positive-area
    intersections, keeping the earlier surface and interpolating the cut UVs.
    Distinct moving parts have independent coordinates, as do the LCD digits.
    """
    planes = defaultdict(list)

    def subtract(poly, triangle, u, v):
        outside = []
        inside = poly
        for a, b in pairwise(triangle+[triangle[0]]):
            dx, dy = b[u]-a[u], b[v]-a[v]
            distances = [dx*(p[v]-a[v])-dy*(p[u]-a[u]) for p in inside]
            if max(distances) <= 1e-12:
                return [poly]
            if min(distances) >= -1e-12:
                continue
            keep, rest = [], []
            for i, q in enumerate(inside):
                p = inside[i-1]
                l, r = distances[i-1], distances[i]
                if l*r < 0:
                    cut = tuple(x+(y-x)*l/(l-r) for x, y in zip(p, q))
                    keep.append(cut)
                    rest.append(cut)
                if r >= 0:
                    keep.append(q)
                if r <= 0:
                    rest.append(q)
            outside.append(rest)
            inside = keep
        return outside

    count = 0
    for name, groups in meshes.items():
        frame = name.removesuffix("_pane") if name.startswith(("toy_", "digit")) or "_door" in name else ""
        for material, points in groups.items():
            output = []
            for tri in points:
                a, b, c = tri[:3]
                x, y = [[p[j]-a[j] for j in range(3)] for p in (b, c)]
                n = [x[j-2]*y[j-1]-x[j-1]*y[j-2] for j in range(3)]
                k = max(range(3), key=lambda j: abs(n[j]))
                if abs(n[k]) < 1e-12:
                    continue
                u, v = (k+1)%3, (k+2)%3
                slope, rise = n[u]/n[k], n[v]/n[k]
                d = a[k]+slope*a[u]+rise*a[v]
                plane = planes[frame, k, round(slope, 8), round(rise, 8), round(d, 8)]
                l, r = min(p[u] for p in tri), max(p[u] for p in tri)
                low, high = min(p[v] for p in tri), max(p[v] for p in tri)
                pieces = [tri]
                for left, right, bottom, top, other in plane:
                    if l >= right-1e-10 or r <= left+1e-10 or low >= top-1e-10 or high <= bottom+1e-10:
                        continue
                    pieces = [q for p in pieces for q in subtract(p, other, u, v)]
                    if not pieces:
                        break
                if pieces != [tri]:
                    count += 1
                plane.append((l, r, low, high, tri if n[k] > 0 else tri[::-1]))
                output.extend(pieces)
            groups[material] = output
    return count


def check_rounding():
    """Re-test contact edges on the pack's per-mesh 16-bit grid.

    Split after clipping. Two convex pieces sharing a diagonal can overlap
    once rounded, especially on long thin trim in a yard-sized mesh.
    """
    rounded = {}
    for name, group in batches.items():
        bounds = extent(p[:3] for polys in group.values() for poly in polys for p in poly)

        def snap(p):
            return tuple(lo+round((x-lo)*65535/(hi-lo))*(hi-lo)/65535 if hi > lo else lo
                         for x, (lo, hi) in zip(p, bounds))
        rounded[name] = {mat: [[snap(poly[0]), snap(a), snap(b)]
                               for poly in polys for a, b in pairwise(poly[1:])]
                         for mat, polys in group.items()}
    count = trim_contacts(rounded)
    assert not count, f"{count} faces overlap after rounding. Offset their joints by a grid cell."


def export(out, name, groups):
    raw = bytearray()
    doc = dict(asset={"version": "2.0"}, scene=0, scenes=[{"nodes": [0]}],
               nodes=[{"mesh": 0}], meshes=[{"primitives": []}], bufferViews=[],
               accessors=[], images=[], textures=[], materials=[])

    def texture(file):
        image = dict(uri=file+".png")
        if image not in doc["images"]:
            doc["textures"].append(dict(source=len(doc["images"])))
            doc["images"].append(image)
        return dict(index=doc["images"].index(image))

    def stream(values, width):
        start = len(raw)
        for p in values:
            raw.extend(struct.pack("<"+"f"*width, *p))
        doc["bufferViews"].append(dict(buffer=0, byteOffset=start, byteLength=len(raw)-start))
        acc = dict(bufferView=len(doc["bufferViews"])-1, count=len(values),
                   componentType=5126, type=f"VEC{width}")
        if width == 3:
            acc["min"], acc["max"] = zip(*extent(values))
        doc["accessors"].append(acc)
        return len(doc["accessors"])-1

    for mat, polygons in groups.items():
        points = [(p[:3], p[3:]) for poly in polygons for b, c in pairwise(poly[1:]) for p in (poly[0], b, c)]
        scan, tint, rough, metal, glow = materials[mat]
        pbr = dict(baseColorFactor=[*tint, 1], metallicFactor=metal, roughnessFactor=rough)
        paint = dict(name=mat, pbrMetallicRoughness=pbr)
        if scan:
            pbr["baseColorTexture"] = texture(scan)
            if scan in tile:
                paint["normalTexture"] = texture(scan+"-n")
                pbr["metallicRoughnessTexture"] = texture(scan+"-r")
        if glow:
            if mat == "room":
                paint["emissiveTexture"] = texture(scan)
            paint["emissiveFactor"] = tint
            paint["extensions"] = {"KHR_materials_emissive_strength": dict(emissiveStrength=glow)}
            doc["extensionsUsed"] = ["KHR_materials_emissive_strength"]
        positions, uv = zip(*points)
        attrs = dict(POSITION=stream(positions, 3))
        if mat in ("steel", "glass", "wine", "clay", "iron", "lamp_strings", "lamp_porch", "brass"):
            attrs["NORMAL"] = stream(smooth_normals(positions), 3)
        if scan:
            attrs["TEXCOORD_0"] = stream(uv, 2)
        doc["meshes"][0]["primitives"].append(dict(attributes=attrs, material=len(doc["materials"])))
        doc["materials"].append(paint)
    doc["buffers"] = [dict(uri=name+".bin", byteLength=len(raw))]
    (out/f"{name}.bin").write_bytes(raw)
    (out/f"{name}.gltf").write_text(json.dumps(doc))


def prop(public, out, source, name, x, floor, z, scale_factor=1):
    """Expand EXT_meshopt_compression, KHR_mesh_quantization and EXT_texture_webp."""
    src = (public/f"models/props/{source}.glb").read_bytes()
    end = 20 + struct.unpack_from("<I", src, 12)[0]
    doc = json.loads(src[20:end])
    raw = src[end+8:]
    for i, tex in enumerate(doc["textures"]):
        image = doc["images"][tex.pop("extensions")["EXT_texture_webp"]["source"]]
        view = doc["bufferViews"][image["bufferView"]]
        path = f"{name}{i}.png"
        Image.open(BytesIO(raw[view["byteOffset"]:][:view["byteLength"]])).convert("RGB").save(out/path)
        image.clear()
        image["uri"] = path
        tex["source"] = doc["images"].index(image)
    decoded = bytearray()
    views = []
    for acc, fmt, maximum in zip(doc["accessors"], ("H", "3bx", "3h2x", "2H"), (1, 127, 32767, 65535)):
        ext = doc["bufferViews"][acc["bufferView"]]["extensions"]["EXT_meshopt_compression"]
        data = subprocess.check_output(["node", "-e", """
const decoder = require("meshoptimizer/decoder.cjs");
const e = JSON.parse(process.argv[1]);
decoder.ready.then(() => {
  const dst = Buffer.alloc(e.count * e.byteStride);
  decoder.decodeGltfBuffer(dst, e.count, e.byteStride, require("fs").readFileSync(0), e.mode, e.filter);
  process.stdout.write(dst);
});
""", json.dumps(ext)], input=raw[ext["byteOffset"]:][:ext["byteLength"]])
        start = len(decoded)
        if maximum == 1:
            decoded.extend(data)
        else:
            rows = [tuple(max(-1, x/maximum) for x in row) for row in struct.iter_unpack("<"+fmt, data)]
            for row in rows:
                decoded.extend(struct.pack("<"+"f"*len(row), *row))
            acc["componentType"] = 5126
            if "min" in acc:
                acc["min"], acc["max"] = zip(*extent(rows))
        acc.pop("normalized")
        acc["bufferView"] = len(views)
        views.append(dict(buffer=0, byteOffset=start, byteLength=len(decoded)-start))
    doc["bufferViews"] = views
    doc["buffers"] = [dict(uri=f"{name}.bin", byteLength=len(decoded))]
    del doc["extensionsRequired"], doc["extensionsUsed"]
    node = doc["nodes"][0]
    scale = node["scale"] = [v*scale_factor for v in node["scale"]]
    acc = doc["accessors"][2]
    size = [(b-a)*s for a, b, s in zip(acc["min"], acc["max"], scale)]
    centre = (x, floor + size[1]/2, z)
    node["translation"] = centre
    # Only the stool has a quarter turn about Y in the original file.
    solids.append(("BOX", centre, size[::-1] if name == "stool" else size, Y, 0))
    (out/f"{name}.bin").write_bytes(decoded)
    (out/f"{name}.gltf").write_text(json.dumps(doc))


# Magnet centres on the 1536 x 1024 enamel, shared by paper and hardware.
PINS = ((1240, 88, "bluecap"), (1392, 124, "scarlet"))


# Pen paths in tenths of a capital, y=10 at the baseline. A slash lifts
# the nib. Keep the retraces (especially on m, n and p) in writing order.
HAND = {
    "A": "0,10 3,1 4,0 7,10 / 1,6 6,6",
    "B": "1,0 1,10 / 0,1 4,0 6,1 6,3 4,5 1,5 5,5 7,7 6,9 3,10 0,10",
    "J": "1,1 7,0 / 5,1 5,8 4,10 2,10 0,8",
    "L": "1,0 0,9 1,10 6,9",
    "M": "0,10 1,0 4,6 8,0 9,10",
    "N": "0,10 0,0 7,10 7,0",
    "P": "0,0 0,10 / 0,1 3,0 6,1 6,3 4,5 0,5",
    "S": "6,1 4,0 1,1 0,3 2,5 5,6 6,8 4,10 1,10 0,9",
    "T": "0,1 8,0 / 4,1 4,10",
    "a": "5,5 4,4 2,4 0,7 0,9 2,10 4,8 5,4 5,9 6,10",
    "b": "0,0 0,10 1,6 3,4 5,5 5,8 3,10 1,10",
    "c": "5,5 4,4 2,4 0,6 0,9 2,10 5,9",
    "d": "5,5 3,4 1,5 0,8 1,10 3,10 5,7 6,0 5,10",
    "e": "0,7 3,7 5,6 4,4 2,4 0,6 0,9 2,10 5,9",
    "g": "5,5 3,4 1,5 0,8 1,10 4,9 5,4 5,12 4,14 1,14 0,13",
    "h": "1,0 0,10 1,6 3,4 5,5 5,10",
    "i": "1,4 1,10 / 1,1 1,1",
    "k": "0,0 0,10 / 5,4 0,8 / 2,7 5,10",
    "l": "1,0 0,8 1,10",
    "m": "0,4 0,10 1,6 3,4 4,5 4,10 5,6 7,4 8,5 9,10",
    "n": "0,4 0,10 1,6 3,4 5,5 5,10",
    "o": "4,4 2,4 0,6 0,9 2,10 4,9 5,6 4,4 3,4",
    "p": "0,4 0,14 0,7 2,4 4,4 5,6 4,9 1,10",
    "r": "0,4 0,10 1,6 3,4 4,4",
    "s": "5,4 2,4 0,5 1,7 4,8 4,9 2,10 0,10",
    "t": "2,1 2,8 3,10 5,9 / 0,5 5,4",
    "u": "0,4 0,9 2,10 4,8 5,4 5,10",
    "v": "0,4 2,10 6,4",
    "w": "0,4 2,10 4,6 6,10 9,4",
    "x": "0,4 5,10 / 5,4 0,10",
    "0": "4,0 2,1 0,5 0,8 2,10 4,10 6,7 6,2 5,0 3,0",
    "1": "0,3 3,0 3,10",
    "2": "0,2 2,0 5,0 6,2 5,4 0,10 7,9",
    "3": "0,1 4,0 6,1 5,3 2,5 5,5 6,7 5,9 2,10 0,9",
    "4": "4,0 0,7 7,7 / 5,3 5,10",
    "5": "6,0 1,0 0,5 3,4 5,5 6,7 5,9 2,10 0,9",
    "6": "5,0 2,2 0,6 0,9 2,10 5,9 6,7 5,5 3,5 0,7",
    "7": "0,1 7,0 2,10 / 2,5 6,5",
    "8": "4,5 1,3 1,1 3,0 5,0 6,2 5,4 1,6 0,8 2,10 5,10 6,8 5,6 3,5",
    "9": "5,2 4,0 2,0 0,2 0,5 2,6 5,4 6,1 4,10",
    "°": "2,0 0,1 0,3 2,3 3,1 2,0",
    "+": "0,6 6,6 / 3,3 3,9",
    "=": "0,5 6,5 / 0,8 6,8",
    "⁄": "0,11 5,0",
    "!": "1,0 0,7 / 0,10 0,10",
    "'": "1,0 0,2",
    ".": "0,10 0,10",
}


def marker_board(out):
    pen = Random(81)
    sheet = Image.new("RGB", (1536, 1024), "#f3f5f1")
    dry = ImageDraw.Draw(sheet, "RGBA")
    for _ in range(84):
        x, y = pen.randrange(1500), pen.randrange(1024)
        dry.arc((x-260, y-98, x+pen.randrange(180, 510), y+92),
                14, 159, (77, 108, 152, pen.randrange(3, 11)), pen.randrange(3, 24))
    sheet = sheet.filter(ImageFilter.GaussianBlur(5))
    draw = ImageDraw.Draw(sheet, "RGBA")
    black, blue, green, red = "#17202b", "#1048ad", "#007453", "#c22138"

    def stroke(points, ink, width=3.6):
        # Round the hand's changes of direction, then drag a slightly
        # flattened felt tip along the path at 4x texture resolution.
        for _ in range(2):
            points = [points[0]] + [((1-t)*x+t*u, (1-t)*y+t*v)
                                    for (x, y), (u, v) in pairwise(points)
                                    for t in (.17, .83)] + [points[-1]]
        (left, right), (top, bottom) = extent(points)
        left, top = int(left)-6, int(top)-6
        size = ceil(right-left)+6, ceil(bottom-top)+6
        mask = Image.new("L", tuple(4*s for s in size))
        nib = ImageDraw.Draw(mask)
        phase = pen.random()*tau
        distance = 0
        for (x, y), (u, v) in pairwise(points):
            length = hypot(u-x, v-y)
            count = max(1, ceil(length*3))
            for i in range(count+1):
                t = i/count
                a, b = 4*(x-left+t*(u-x)), 4*(y-top+t*(v-y))
                pressure = sin(phase+(distance+length*t)*.24)
                r = width*(2+.18*pressure)
                density = round(225+17*pressure+pen.uniform(-9, 9))
                nib.ellipse((a-r, b-.83*r, a+r, b+.83*r), density)
            distance += length
        sheet.paste(ink, (left, top), mask.resize(size, Image.Resampling.LANCZOS))

    def write(words, x, y, ink, height=32, slope=-.018):
        for i, c in enumerate(words):
            if c == " ":
                step = height*.44
            else:
                sx, sy = (height*pen.uniform(.09, .108) for _ in range(2))
                slant = pen.uniform(-.04, .20)
                base = y+height*(.058*sin(i*.8)+pen.uniform(-.048, .048))
                width = height*pen.uniform(.105, .127)
                span = 0
                for path in HAND[c].split("/"):
                    points = []
                    for p in path.split():
                        u, v = map(int, p.split(","))
                        span = max(span, u)
                        points.append((x+sx*(u+(10-v)*slant+pen.uniform(-.31, .31)),
                                       base+sy*(v-10+pen.uniform(-.31, .31))))
                    stroke(points, ink, width)
                step = sx*span+height*pen.uniform(.19, .28)
                if c.isdigit():
                    step += height*.115
            x += step
            y += slope*step
        return x

    end = write("Tonight's Plan", 96, 132, blue, 43)
    stroke([(91, 159), (225, 153), (end-25, 148), (end+9, 141)], blue)
    stroke([(111, 165), (189, 161), (260, 158)], blue, 2.6)
    stroke([(end+29, 110), (end+83, 107), (end+105, 111)], blue)
    stroke([(end+88, 99), (end+105, 111), (end+84, 118)], blue)
    x = end+144
    end = write("40° N", x, 124, black, 37)
    stroke([((x+end)/2+(.5*(end-x)+25)*cos(i*.28), 104+44*sin(i*.28)-6*cos(i*.28)
             +pen.uniform(-3, 3)) for i in range(-7, 18)], red)
    for y, scope, wide, short in ((256, "Big Tub 8", "37.5x", "133x"),
                                   (532, "Larkspur 80", "18.8x", "67x")):
        end = write(scope, 115, y, black, 36)
        stroke([(109, y+23), (182, y+21), (end, y+13)], green)
        write("32mm = "+wide, 139, y+83, blue)
        write("9mm = "+short, 510, y+77, blue)
    stroke([(375, 359), (390, 394), (436, 398)], red)
    stroke([(422, 386), (439, 398), (421, 409)], red)
    write("+2x = 75 ⁄ 266x", 453, 405, red, 29)
    for i, target in enumerate(("Moon", "Jupiter + 4 moons", "M31", "M42", "Saturn")):
        x, y = 916+pen.randrange(-3, 4), 330+78*i
        corners = [(x-2, y-24), (x+26, y-26), (x+24, y), (x, y+1), (x, y-26)]
        stroke([(u+pen.uniform(-2, 2), v+pen.uniform(-2, 2)) for u, v in corners], blue)
        if i < 2:
            stroke([(x+3, y-15+i*4), (x+14, y-4), (x+35+i*5, y-37)], green, 5)
        write(target, x+48, y, black)
    end = write("Bahtinov", 163, 826, green, 30)
    stroke([(end+12, 807), (413, 816), (449, 810)], green)
    stroke([(432, 802), (453, 810), (431, 824)], green)
    for dx, dy, ink in [(62, 29, black), (65, -28, black), (76, -2, red)]:
        stroke([(550-dx, 809-dy), (550, 809), (550+dx, 809+dy)], ink)
    draw.ellipse((545, 804, 555, 814), red)
    write("center spike!", 656, 819, red, 28, -.056)
    # A quick sketch of Saturn and a couple of nib tests in the margin.
    stroke([(1201+43*cos(i*.34), 651+42*sin(i*.34)) for i in range(21)], blue, 3)
    stroke([(1201+86*cos(i*.22), 652+13*sin(i*.22)-31*cos(i*.22))
            for i in range(-5, 20)], blue, 3)
    stroke([(1320, 902), (1351, 880), (1330, 906), (1361, 885), (1348, 903), (1372, 894)], green)
    stroke([(1335, 921), (1366, 911), (1391, 908)], green, 2.6)

    for (x, y, _), color, lines, lean in zip(PINS, ("#ffe678", "#ffa18a"),
                                             (("charge", "AAs"), ("dew", "strap!")), (-8, 7)):
        note = [(x-62, y-16-lean), (x+63, y-16+lean), (x+63-2*lean, y+109+lean),
                (x-62-2*lean, y+109-lean)]
        draw.polygon([(u+3, v+6) for u, v in note], (52, 46, 25, 40))
        draw.polygon(note, color)
        for j, line in enumerate(lines):
            write(line, x-43-lean, y+47+j*39, black, 20, lean/62)
    # Skins are 1024 square. Overlap the source crops by 512 pixels
    # for matching mip borders, mapping only the outer 768 of each.
    for start, name in ((0, "enamel"), (512, "targets")):
        sheet.crop((start, 0, start+1024, 1024)).save(out/(name+".png"))


BAY_LABELS = ("DOB BASE", "TRIPOD / EQ", "HEAVY MOUNT",
              "HERON 150", "BURROW 127", "MERIDIAN 8", "MERIDIAN 14",
              "FILTERS", "ADAPTERS", "EYEPIECES")


TRAY_SIZES = ("32mm", "25mm", "18mm", "12mm", "9mm", "6mm", "2″", "1¼″")


def size_tag(index):
    x, y = 528+index%4*60, 460+index//4*22
    return x+1, y+1, x+59, y+21


def bay_tag(name):
    i = BAY_LABELS.index(name)
    x, y = 528+i%2*248, 8+i//2*48
    return x+2, y+2, x+238, y+42


def lunar_disc(data, radius):
    # Orthographic near side. The reference crops 1820 columns off
    # each end of the 8192 x 4096 NASA longitude/latitude map.
    source = Image.open(data/"moon-color.webp").convert("L")
    source = source.resize((1138, 1024), Image.Resampling.LANCZOS)
    grey = source.point(lambda v: (v-106)*2.25+76).load()
    disc = Image.new("L", (radius*2, radius*2), 15)
    for j in range(radius*2):
        lat = asin((radius-j-.5)/radius)
        width = radius*cos(lat)
        for i in range(ceil(radius-width-.5), int(radius+width+.5)):
            lon = asin((i+.5-radius)/width)
            disc.putpixel((i, j), grey[int(569+lon*1024/pi), int(512-lat*1024/pi)])
    return disc


def lettering(out, data):
    def label(x, y, text, size, ink, anchor="lm", bold=True, mono=False):
        font = "DejaVuSans" + ("Mono" if mono else "") + ("-Bold" if bold else "")
        draw.text((x, y), text, ink, font=ImageFont.truetype(font+".ttf", size), anchor=anchor)

    blue, red, paper = "#143556", "#ac3024", "#f2f2e8"
    atlas = Image.new("RGB", (1024, 1024), paper)
    draw = ImageDraw.Draw(atlas)
    marker_board(out)

    # The Moon and Messier prints share the old board's space above the clock.
    draw.rectangle((0, 0, 639, 639), "#0f0f0f")
    label(320, 42, "LUNAR OBSERVING MAP", 35, paper, "mm")
    label(320, 84, "M A R I A    /    C R A T E R S", 18, "#bbbbbb", "mm")
    radius = 209
    atlas.paste(lunar_disc(data, radius), (320-radius, 339-radius))
    for name, lon, lat, tx, ty in [
        ("Copernicus", -20.08, 9.62, 26, 158), ("Tycho", -11.36, -43.31, 29, 480),
        ("Clavius", -14.4, -58.8, 94, 586), ("Mare Tranquillitatis", 31.4, 8.5, 612, 139),
    ]:
        x = 320+radius*cos(radians(lat))*sin(radians(lon))
        y = 339-radius*sin(radians(lat))
        for ink, width in (("#111111", 5), (paper, 2)):
            draw.line([(x, y), ((tx+x)/2, ty+17), (tx, ty+17)], ink, width)
            draw.ellipse((x-9, y-9, x+9, y+9), outline=ink, width=width)
        label(tx, ty, name, 20, paper, "lm" if tx < 320 else "rm")
    label(606, 597, "N ↑    E →", 19, paper, "rm")
    draw.rectangle((656, 0, 1023, 88), blue)
    label(840, 33, "MESSIER", 37, paper, "mm")
    label(840, 68, "DEEP-SKY CHECKLIST", 20, "#ffd078", "mm")
    for i, (season, *targets) in enumerate([
        ("SPRING", "M51   Whirlpool", "M81   Bode’s Galaxy", "M104 Sombrero"),
        ("SUMMER", "M13   Hercules Cluster", "M57   Ring Nebula", "M8     Lagoon Nebula"),
        ("AUTUMN", "M31   Andromeda", "M33   Triangulum", "M15   Pegasus Cluster"),
        ("WINTER", "M42   Orion Nebula", "M45   Pleiades", "M1     Crab Nebula"),
    ]):
        y = 115+i*131
        label(686, y, season, 22, red)
        draw.line((812, y, 992, y), "#ca9f55", 3)
        for j, name in enumerate(targets):
            v = y+(j+1)*29
            draw.rectangle((690, v-8, 706, v+8), outline=blue, width=2)
            label(725, v, name, 21, blue, bold=False)

    draw.rectangle((0, 690, 256, 1023), fill="#17161a")
    draw.rectangle((13, 702, 243, 1009), fill="#ed4631")
    for i, word in enumerate(("RED", "LIGHTS", "ONLY")):
        label(128, 750+i*64, word, (62, 48, 60)[i], "#151318", "mm")
    draw.ellipse((72, 933, 184, 985), fill="#151318")
    draw.ellipse((108, 939, 148, 979), fill="#ed4631")
    draw.ellipse((119, 950, 137, 968), fill="#151318")
    draw.rectangle((280, 690, 1023, 1023), "#100707")
    label(650, 960, "UNTIL DAWN", 54, "#ff5734", "mm", mono=True)
    for y in (817, 869):
        draw.ellipse((637, y-10, 657, y+10), fill="#ff381a")
    # Stencilled crate cards occupy the unused band above the clock.
    for i, text in enumerate(("DOB", "ALT-AZ", "EQ", "HEAVY EQ")):
        draw.rectangle((305+175*i, 698, 470+175*i, 742), paper)
        label(387+175*i, 720, text, 26, blue, "mm")
    atlas.save(out/"paper.png")

    # Azimuthal equidistant projection about the north celestial pole.
    chart = Image.new("RGB", (1024, 1024), "#0e253b")
    draw = ImageDraw.Draw(chart)

    def project(ra, dec):
        t, r = radians(ra-165), (90-dec)*9
        return 512+sin(t)*r, 485+cos(t)*r

    for r in range(90, 451, 90):
        draw.ellipse((512-r, 485-r, 512+r, 485+r), outline="#497189", width=2)
    for a in range(0, 360, 30):
        draw.line((512, 485, *project(a, 40)), "#39566d", 2)
    constellations = json.loads((data/"constellations.json").read_text())
    for constellation in constellations:
        if constellation["id"] in ("UMa", "UMi", "Cas", "Cep", "Dra"):
            for line in constellation["lines"]:
                for a, b in pairwise(line):
                    if min(a[1], b[1]) >= 40:
                        draw.line((*project(*a), *project(*b)), "#bd9760", 3)
    for ra, dec in struct.iter_unpack("<II", (data/"stars.bin").read_bytes()):
        mag = (ra & 1023)/50-2
        dec = (dec >> 10)*180/4194304-90
        if dec >= 40 and mag <= 6.5:
            x, y = project((ra >> 10)*360/4194304, dec)
            r = max(1.3, 10-mag*1.55)
            draw.ellipse((x-r, y-r, x+r, y+r), fill="#fffaeb")
    names = {name: project(ra, dec) for name, ra, dec, *_ in json.loads((data/"names.json").read_text())}
    x, y = names["Polaris"]
    draw.line((*names["Merak"], *names["Dubhe"], x, y), "#ff9862", 3)
    draw.ellipse((x-23, y-23, x+23, y+23), outline="#ff744b", width=5)
    label(x+36, y, "POLARIS", 30, "#ffe2a3")
    for star in ("Merak", "Dubhe"):
        x, y = names[star]
        label(x-16, y, star, 24, paper, "rm")
    label(512, 977, "THE POINTERS    /    Follow Merak through Dubhe", 29, paper, "mm")
    chart.save(out/"chart.png")

    # Separate small prints share a high-resolution atlas with the case labels.
    sheet = Image.new("RGB", (1024, 1024), "#14161a")
    draw = ImageDraw.Draw(sheet)
    draw.rectangle((0, 0, 511, 503), "#f5e9cc")
    label(256, 40, "TELESCOPE OPTICS", 35, blue, "mm")
    draw.line((25, 74, 486, 74), blue, 3)
    cyan = "#167974"
    for y, system in ((210, "NEWTONIAN"), (405, "REFRACTOR")):
        label(281, y-86, system, 23, blue)
        for sign in SIGNS:
            draw.line((89, y+sign*54, 458, y+sign*54), blue, 8)
            draw.polygon([(62, y+sign*40), (45, y+sign*40-6), (45, y+sign*40+6)], red)
    # The secondary folds the converging rays out through the focuser.
    draw.line((154, 156, 190, 156), "#f5e9cc", 11)
    draw.arc((196, 95, 452, 325), -26, 26, cyan, 11)
    draw.line((153, 191, 191, 229), blue, 8)
    for sign in SIGNS:
        offset = sign*40
        draw.line([(28, 210+offset), (439, 210+offset),
                   (172+sign*11, 210+sign*11), (172, 108)], red, 3)
        draw.line([(28, 405+offset), (94, 405+offset), (424, 405)], red, 3)
    draw.ellipse((82, 350, 106, 460), outline=cyan, width=6)
    draw.rectangle((150, 98, 194, 109), blue)
    draw.rectangle((428, 385, 452, 425), blue)
    label(465, 292, "Primary mirror", 18, cyan, "rm")
    label(45, 480, "Objective lens", 18, cyan)
    label(465, 480, "Eyepiece", 18, blue, "rm")

    for i, name in enumerate(BAY_LABELS):
        x, y = 528+i%2*248, 8+i//2*48
        draw.rectangle((x, y, x+239, y+43), "#292e34" if i < 3 else blue)
        label(x+120, y+22, name, 23, "#f6d693", "mm")
    # Perforated hardboard and a moulded rubber tread with an inset rim.
    draw.rectangle((528, 264, 767, 455), "#b98251")
    for x, y in product(range(534, 768, 12), range(270, 456, 12)):
        draw.ellipse((x-2, y-1, x+2, y+3), "#e2ad76")
        draw.ellipse((x-2, y-2, x+2, y+2), "#43291e")
    for i, size in enumerate(TRAY_SIZES):
        x, y, _, _ = size_tag(i)
        label(x+29, y+10, size, 15, paper, "mm")
    draw.rectangle((776, 264, 1015, 503), "#242a30")
    draw.rounded_rectangle((781, 269, 1010, 498), 9, "#30353b", "#737578", 2)
    for y in range(277, 492, 6):
        draw.line((789, y, 1002, y), "#42474b", 2)
    for i, text in enumerate(("8×50 FINDER", "32mm PLÖSSL", "9mm", "2× BARLOW", "FILTERS",
                             "OPTICAL CLOTH", "LENS CLEANER", "1¼″ ADAPTER", "COLLIMATOR", "T-RING")):
        x, y = i%2*512, 512+i//2*100
        if i >= 5:
            draw.rectangle((x+1, y+1, x+510, y+98), paper)
            draw.rectangle((x+6, y+8, x+505, y+92), outline=blue, width=4)
        label(x+256, y+50, text, 49 if i < 5 else 41, paper if i < 5 else blue, "mm")
    sheet.save(out/"labels.png")


def print_face(emit, mat, centre, width, height, rect=(2, 2, 1022, 1022), east=False):
    # When looking west the right edge of a print is towards north.
    def corner(dx, dy):
        x, y = dx*width/2, dy*height/2
        return add(centre, (0, y, -x) if east else (x, y, 0))
    u, v, r, b = [c/1024 for c in rect]
    emit(mat, [corner(-1, 1), corner(-1, -1), corner(1, -1), corner(1, 1)],
         [(u, v), (u, b), (r, b), (r, v)])


def references():
    with solid((7.75, 1.62, -3.025)) as e:
        board(e, "steel", ZERO, (1.45, .98, .032), .006)
        for i, mat in enumerate(("enamel", "targets")):
            u = i*256
            print_face(e, mat, ((i-.5)*.705, 0, .017), .705, .94, (u, 0, u+768, 1024))
        for x, y, cap in PINS:
            centre = ((x-768)*1.41/1536, (512-y)*.94/1024, .021)
            drum(e, "iron", centre, .014, .008, Z)
            drum(e, cap, add(centre, (0, 0, .005)), .012, .004, Z)
    with solid((7.75, 1.115, -2.99)) as e:
        board(e, "steel", ZERO, (.72, .015, .07), .003)
        for i, cap in enumerate(("scarlet", "bluecap", "rubber", "lacquer")):
            x = -.29 + i*.139
            drum(e, "cream", (x, .018, 0), .008, .109, X, 10)
            drum(e, cap, (x+.063, .018, 0), .0105, .021, X, 10)
        board(e, "rubber", (.278, .014, 0), (.136, .014, .052), .005)
        board(e, "navy", (.278, .028, 0), (.14, .022, .056), .007)
    with solid((9.37, 1.58, -3.03)) as e:
        board(e, "walnut", ZERO, (1.12, 1.12, .026), .005)
        print_face(e, "chart", (0, 0, .014), 1.074, 1.074)
    # +Z is to the right as you look east. Keep both frames below the
    # light channel and clear of the shelf and open hard case.
    for z, w, h, rect in ((-.36, 1.04, 1.04, (3, 3, 637, 637)),
                          (.635, .572, .99, (659, 3, 1021, 637))):
        with solid((11.047, 1.762, z), Y, -pi/2) as e:
            board(e, "walnut", ZERO, (w+.044, h+.044, .026), .005)
            print_face(e, "paper", (0, 0, .014), w, h, rect)
    with solid((6.071, 1.62, -2.11), X, -.042) as e:
        board(e, "iron", ZERO, (.008, .53, .41))
        print_face(e, "paper", (.005, 0, 0), .4, .52, (3, 694, 253, 1020), True)
        for s, t in product(SIGNS, repeat=2):
            drum(e, "brass", (.011, s*.237, t*.18), .007, .014, X, 12)
    with solid((6.09, 2.35, -.7)) as e:
        board(e, "rubber", ZERO, (.058, .25, .55), .009)
        print_face(e, "clock", (.03, 0, 0), .52, .23, (284, 750, 1020, 1020), True)
    # One seven-segment digit per instance. Offset across the display in Rust.
    for i, lit in enumerate(("abcdef", "bc", "abdeg", "abcdg", "bcfg", "acdfg",
                             "acdefg", "abc", "abcdefg", "abcdfg")):
        def draw_segment(mat, vertices, uv, i=i):
            out = batches[f"digit{i}"][mat]
            out.append([p+tex for p, tex in zip(vertices, uv)])
        for code, (y, z) in zip("abcdefg", [(2, 0), (1, -1), (-1, -1), (-2, 0),
                                           (-1, 1), (1, 1), (0, 0)]):
            if code in lit:
                print_face(draw_segment, "red", (0, y*.03, z*.03),
                           .011 if z else .048, .048 if z else .011, east=True)


def flagstone(x, z, w, d):
    # Irregular clipped corners with an inset upper arris.
    with solid((x, .004, z), Y, rng.uniform(-.08, .08)) as e:
        rim = []
        for i in range(4):
            a, b = rng.uniform(.46, .84), rng.uniform(.45, .81)
            for u, v in ((1, a), (b, 1)):
                u, _, v = rotate((u, 0, v), Y, -i*pi/2)
                rim.append((w*u/2, 0, d*v/2))
        top = [(u*.96, .016, v*.97) for u, _, v in rim]
        shift = (rng.random(), rng.random())

        def panel(ps, n):
            face(e, "stone", ps, n, [add(shift, (p[X]+p[Y], p[Z]+p[Y])) for p in ps])
        panel(top, (0, 1, 0))
        for i, p in enumerate(rim):
            q = rim[i-1]
            panel([q, p, top[i], top[i-1]], (0, 1, 0))
            panel([q, p, add(p, (0, -.016, 0)), add(q, (0, -.016, 0))], add(p, q))


def grounds():
    block("lawn", (0, -.25, 0), (80, .5, 80))
    with solid() as e:
        board(e, "stone", (0, .003, 0), (4.6, .014, 4.6))
        board(e, "pave", (0, .0225, 0), (4.2, .025, 4.2), .003)
        for s in SIGNS:
            for i in range(7):
                board(e, "stone", (s*2.2, .0225, (i-3)*4.6/7), (.2, .025, 4.6/7-.002), .006)
                level = .021 if s == -1 and i == 3 else .0225
                board(e, "stone", ((i-3)*.6, level, s*2.2), (.598, .025, .2), .006)
        # A blackened recess outlines the brushed brass in the lowered curb.
        for mat, y, k in (("iron", .0342, 1.09), ("inlay", .035, 1)):
            for s in SIGNS:
                pts = [(0, y, -2.2-.087*k), (.086*s*k, y, -2.2+.08*k), (0, y, -2.2+.028*k)]
                face(e, mat, pts, (0, 1, 0), [(x*5+.5, (z+2.3)*5) for x, _, z in pts])
                board(e, mat, (s*.039+.18, y-.0009, -2.2), (.014+(k-1)*.09, .0018, .119*k))
            board(e, mat, (.18, y-.0009, -2.2), (.015+(k-1)*.09, .0018, .14*k), 0, Y, .58)
    # Leave the player's spawn on the grass.
    for i in range(4):
        flagstone(3.37+.74*i, -.7+rng.uniform(-.065, .065), rng.uniform(.61, .66), rng.uniform(.89, 1))
    for i in range(5):
        flagstone(-.16*i, -2.74-.735*i, rng.uniform(.85, .95), rng.uniform(.57, .64))
    for s in SIGNS:
        block("bed", (s*11.96, .008, 6.78), (.83, .032, 8.7), .01)

    def fence(at, length, angle):
        with solid(at, Y, angle) as e:
            count = round(length/.145)
            for i in range(count):
                x = length*((i+.5)/count-.5)
                board(e, "cedar", (x, .86, 0), (length/count-.003, 1.72, .031))
            for y in (.29, 1.46):
                board(e, "walnut", (0, y, .043), (length, .098, .056))
            board(e, "oak", (0, 1.745, 0), (length, .05, .105))
        count = ceil(length/2.55)
        for i in range(count+1):
            p = add(at, rotate(((length-.16)*(i/count-.5), .91, .078), Y, angle))
            with solid(p, Y, angle) as e:
                board(e, "cedar", ZERO, (.116, 1.82, .116))
                board(e, "iron", (0, .93, 0), (.139, .04, .139), .006)
    fence((0, 0, 14.1), 25.2, pi)
    fence((-12.6, 0, 1.55), 25.1, pi/2)
    fence((12.6, 0, 1.55), 25.1, -pi/2)
    fence((-10.3, 0, -11), 4.6, 0)
    fence((9.5, 0, -11), 6.2, 0)


def roof(x, y, z, length, run, rise, shed):
    # Half-gables are real wedges. The shed has only end walls in the loft.
    span = run + .30
    pitch, slope = atan2(rise, span), hypot(rise, span)
    peak = y + rise
    foot = rise*.3/span
    for edge in SIGNS:
        block("cedar", (x+edge*(length-.064)/2, y+foot/2, z), (.064, foot, 2*run))
    for s in SIGNS:
        for edge in SIGNS:
            with solid((x+edge*(length-.064)/2, y+foot, z), Y, pi if s < 0 else 0, "WEDGE") as e:
                h = rise-foot+.01
                for side in SIGNS:
                    xx = side*.032
                    face(e, "cedar", [(xx, 0, 0), (xx, h, 0), (xx, 0, run)],
                         (side, 0, 0), [(0, 0), (0, h/1.25), (run/1.25, 0)])
                face(e, "cedar", [(-.032, 0, run), (.032, 0, run), (.032, 0, 0), (-.032, 0, 0)],
                     (0, -1, 0), [(0, 0), (.05, 0), (.05, 2), (0, 2)])
        middle = (x, peak-rise/2, z+s*span/2)
        with solid(middle, X, s*pitch) as e:
            board(e, "roof", (0, .041, 0), (length+.6+s*.002, .06, slope+.02))
            board(e, "deck", ZERO, (length+.59+s*.002, .024, slope))
        for edge in SIGNS:
            block("oak", add(middle, (edge*(length/2+.3+s*.002), -.015, 0)), (.055, .185, slope+.04),
                  .004, X, s*pitch)
        block("walnut", (x, y-.054, z+s*span), (length+.58, .15, .055))
        # Continuous blocking behind the fascia closes the gap above each wall.
        block("cedar", (x, y+foot*.46, z+s*(run-.04)), (length-.008, foot*1.3, .12))
        if shed:
            for i in range(6):
                at = add(middle, rotate((-2.4+i*.96, -.071, 0), X, s*pitch))
                block("oak", at, (.059+s*.002, .118, slope-.06), .003, X, s*pitch)
    block("iron", (x, peak+.072, z), (length+.68, .058, .21))
    if shed:
        block("walnut", (x, peak-.102, z), (length, .2, .085))


def shed():
    # Print the labels first, then the mats, then the slab. trim_contacts
    # cuts the earlier faces out of the later ones, leaving one flush plane.
    with solid((8.6, .005, -.7)) as e:
        for x, z, sign, name in ((7.40, -1.65, 1, "DOB BASE"), (8.55, .95, -1, "TRIPOD / EQ"),
                                 (8.55, -1.65, 1, "HEAVY MOUNT")):
            def up(mat, vertices, uv):
                e(mat, [(x-8.6+sign*u, .04, z+.7-sign*v) for u, v, _ in vertices], uv)
            print_face(up, "labels", (0, -.431, 0), .48, .08, bay_tag(name))
            print_face(up, "labels", ZERO, 1.02, 1.045, (777, 265, 1015, 503))
        board(e, "slab", ZERO, (5.2, .08, 5), .006)
    block("deck", (11.17, 1.35, -.7), (.06, 2.7, 5))
    for i in range(6):
        block("oak", (11.1, 1.37, -3.08+i*.95), (.08, 2.65, .053), .003)
    for s in SIGNS:
        with solid((8.6, 1.35, -.7+s*2.47)) as e:
            board(e, "deck", ZERO, (5.2, 2.7, .06))
            for i in range(17):
                board(e, "paint", ((i-8)*.30, 0, s*.04), (.046, 2.7, .02))
        for i in range(7):
            block("oak", (6.13+i*.82, 1.37, -.7+s*2.4), (.052, 2.65, .08), .003)
        block("walnut", (8.6, .112, -.7+s*2.34), (5.04, .134, .04))
        # Bury the cut ends 18 mm inside the jamb, never flush with its reveal.
        with solid((6.033, 1.35, -.7+s*1.734)) as e:
            board(e, "deck", ZERO, (.066, 2.7, 1.532))
            for i in range(5):
                board(e, "paint", (-.046, 0, s*(i-2)*.30), (.026, 2.7, .048))
        jamb = -.7+s*.95
        block("oak", (5.9825, 1.04, jamb+s*.05), (.227, 2.08, .1), .005)
    block("deck", (6.033, 2.394, -.7), (.066, .612, 1.939))
    block("oak", (5.99, 2.142, -.7), (.112, .124, 2.12), .004)
    with solid((5.94, 3.05, -.7)) as e:
        board(e, "iron", ZERO, (.03, .3, .69))
        for i in range(5):
            board(e, "oak", (-.03, -.116+i*.058, 0), (.045, .023, .73), .003, Z, .38)
    roof(8.6, 2.7, -.7, 5.2, 2.5, .85, True)
    references()
    with solid((6.0815, 1.32, .55)) as e:
        board(e, "plate", (-.012, 0, 0), (.01, .172, .102), .004)
        board(e, "rubber", (-.006, 0, 0), (.012, .105, .05), .003)
        for i, mat in enumerate(("rubber", "red", "white")):
            board(e, mat, (.004, (i-1)*.033, 0), (.009, .028, .039), .002)
        for y in (-.069, .069):
            drum(e, "steel", (-.006, y, 0), .005, .005, X, 8)
    block("deck", (6.158, 1.12, 1.22), (.184, .026, .74), .004)
    for z in (.925, 1.515):
        block("iron", (6.14, 1.076, z), (.145, .062, .018), .003)
    with solid((6.10, 1.68, 1.11)) as e:
        drum(e, "brass", ZERO, .008, .07, X)
        drum(e, "brass", (.035, .014, 0), .008, .04)
    for z in (-1.45, .05):
        with solid((8.6, 2.64, z)) as e:
            board(e, "cream", ZERO, (2.5, .058, .154), .009)
            for s in SIGNS:
                drum(e, "white", (0, -.055, s*.034), .018, 2.38, X, 12)
                board(e, "steel", (s*1.21, -.045, 0), (.057, .069, .13), .005)
        for x in (7.64, 9.56):
            block("iron", (x, 2.934, z), (.015, .54, .015))
    tools()
    for z in (-3.035, 1.635):
        channel((8.6, 2.48, z), 4.84)
    channel((11.04, 2.48, -.7), 4.67, pi/2)
    # Suspend the red strip below the white tubes, across the aisle from
    # the eyepieces. TASK is 100 mm below the centre of this channel.
    channel((9.52, 2.26, -1.86), 1.39, pi/2)
    for z in (-2.42, -1.30):
        height = 3.55-.85*abs(z+.7)/2.8-2.27
        block("iron", (9.52, 2.27+height/2, z), (.017, height, .017))


def channel(at, length, angle=0):
    with solid(at, Y, angle) as e:
        board(e, "steel", ZERO, (length-.038, .028, .064), .005)
        for s in SIGNS:
            board(e, "steel", (0, -.019, s*.027), (length-.038, .023, .009), .003)
            board(e, "iron", (s*(length/2-.016), -.012, 0), (.033, .056, .068), .005)
        board(e, "red", (0, -.025, 0), (length-.063, .024, .044), .01)


def tools():
    # Sewn head strap over the brass hook, tilt bracket and concentric bezel.
    with solid((6.107, 1.68, 1.11), batch_name="headlamp") as e:
        for s in SIGNS:
            board(e, "rubber", (0, -.095, s*.033), (.032+s*.001, .214, .008), .003, X, -s*.31)
            board(e, "wine", (.015, -.095, s*.033), (.005+s*.0014, .201, .004), 0, X, -s*.31)
        board(e, "rubber", (.001, .004, 0), (.038, .011, .036))
        board(e, "rubber", (.015, -.216, 0), (.046, .06, .14), .013)
        for x, r, mat in ((.042, .03, "wine"), (.052, .026, "iron"), (.06, .022, "steel"), (.066, .017, "glass")):
            drum(e, mat, (x, -.216, 0), r, .012, X)
    with solid((6.164, 1.1575, .991), Y, .13) as e:
        board(e, "rubber", ZERO, (.087, .049, .181), .018)
        board(e, "glass", (0, .025, -.038), (.061, .005, .054), .001)
        for i, j in product(range(3), repeat=2):
            drum(e, "wine" if i == j == 1 else "cream", ((i-1)*.022, .026, .012+j*.024), .008, .007, sides=12)
    with solid((6.153, 1.133, 1.198), form="CYLINDER") as e:
        drum(e, "brass", (0, .011, 0), .053, .022, sides=40)
        drum(e, "cream", (0, .023, 0), .045, .004, sides=40)
        for i in range(16):
            a = i*pi/8
            board(e, "iron", rotate((0, .026, .039), Y, a), (.002, .003, .008), 0, Y, a)
        for s in SIGNS:
            board(e, "wine" if s < 0 else "iron", rotate((0, .028, s*.018), Y, .3), (.006, .003, .035), 0, Y, .3)
    with solid((6.15, 1.164, 1.423), Y, -.14) as e:
        drum(e, "wine", ZERO, .022, .184, Z)
        for z, r, mat in ((-.09, .024, "iron"), (.072, .03, "iron"), (.091, .031, "wine"), (.106, .025, "glass")):
            drum(e, mat, (0, 0, z), r, .022, Z)
        for i in range(7):
            drum(e, "rubber", (0, 0, -.056+i*.013), .023, .006, Z)


def tag(i):
    x, y = i%2*512, 512+i//2*100
    return x+3, y+3, x+509, y+97


def insert():
    # The bottom of every pocket is the same dark layer. Extrude the
    # shoulders in sections to leave the full depth clear for fingers.
    block("well", (10.45, .939, -1.95), (.735, .024, 1.012), .004)

    def pocket(i, x, z, left, right, lo, hi, r, barrel):
        # Each pair describes longitudinal distance and transverse radius.
        # Neck, two finger scallops and rounded ends.
        if barrel:
            profile = [(0, r+.032), (.016, r+.029), (.03, r+.012), (.035, r), (barrel, r)]
        else:
            profile = [(0, r+.026), (.28*r, r+.022), (.51*r, r+.007)]
        if i == 1:
            # Leave space for the 50 mm pickup grip even in the square
            # corners of the collision approximation to this round well.
            profile.extend(((.044, .044), (.049, .034), (.053, .019), (.055, 0)))
        else:
            profile.extend((barrel+r*sin(a), r*cos(a)) for a in (.59, .89, 1.24, pi/2))
        curve = [(-u, v) for u, v in profile[:0:-1]]+profile
        top = .983
        for a, b in ((lo, z-curve[-1][0]), (z+curve[-1][0], hi)):
            block("foam", ((left+right)/2, .967, (a+b)/2), (right-left, .032, b-a), .002)
        for sign, outer in ((-1, left), (1, right)):
            # Collapse adjacent strips on each shoulder into one collider.
            mid = len(profile)-1
            edge = 4 if barrel else 3
            for start, end in ((0, mid-edge), (mid-edge, mid+edge), (mid+edge, 2*mid)):
                with solid() as e:
                    def panel(mat, points, normal):
                        if normal[Y]:
                            uv = [((u-10)/.27, (v+2)/.27) for u, _, v in points]
                        else:
                            uv = [((v+2)/.27, (y-1)/.27) for _, y, v in points]
                        face(e, mat, points, normal, uv)

                    for (a, m), (b, n) in pairwise(curve[start:end+1]):
                        p, q = (x+sign*m, top, z+a), (x+sign*n, top, z+b)
                        panel("foam", [(outer, top, z+a), p, q, (outer, top, z+b)], (0, 1, 0))
                        panel("well", [p, q, add(q, (0, -.032, 0)), add(p, (0, -.032, 0))], (-sign, 0, 0))
                        panel("foam", [(outer, top, z+a), (outer, top, z+b), (outer, .951, z+b), (outer, .951, z+a)],
                                  (sign, 0, 0))
        # Inset printed tab facing the aisle.
        with solid((left+.061, top+.001, z), X, -pi/2) as e:
            board(e, "rubber", ZERO, (.041, .21, .002))
            # Map the top of the lettering to +X and its right to +Z.
            u, v, w, h = [c/1024 for c in tag(i)]
            e("labels", [(.019, .102, .0016), (-.019, .102, .0016), (-.019, -.102, .0016), (.019, -.102, .0016)],
              [(u, v), (u, h), (w, h), (w, v)])
    pocket(0, 10.32, -2.14, 10.09, 10.45, -2.45, -1.922, .053, .131)
    pocket(1, 10.32, -1.73, 10.09, 10.45, -1.922, -1.45, .043, 0)
    for i, r in enumerate((.043, .047, .066)):
        a = -2.45+i/3
        pocket(i+2, 10.685, a+1/6, 10.45, 10.805, a, a+1/3, r, 0)


def shelf():
    for i, (z, w, h) in enumerate(((-2.65, .255, .212), (-2.334, .235, .154), (-2.027, .267, .196))):
        with solid((10.9, 1.675, z), Y, rng.uniform(-.14, .14)) as e:
            board(e, "kraft", (0, h/2, 0), (.216, h, w), .003)
            board(e, "kraft", (0, h, 0), (.223, .034, w+.01), .004)
            board(e, "cream", (0, h+.018, 0), (.22, .003, .031))

            def front(mat, vertices, uv):
                e(mat, [(-v, y, u) for u, y, v in vertices], uv)
            print_face(front, "labels", (0, h*.52, .109), .201, .039, tag(7+i))
    # Ribbed squeeze blower with a long tapered nozzle.
    with solid((10.852, 1.675, -1.747), form="CYLINDER") as e:
        turned(e, "wine", ZERO, [(0, .035), (.021, .056), (.065, .067), (.108, .056), (.149, .021)])
        turned(e, "rubber", ZERO, [(.139, .022), (.168, .021), (.252, .006)])
        for j in range(4):
            drum(e, "rubber", (0, .05+j*.012, 0), .068, .004, sides=32)
    for i, z in enumerate((-1.529, -1.317, -1.104)):
        h, r = (.222, .058) if i == 1 else (.137, .089)
        with solid((10.885, 1.675, z), form="CYLINDER") as e:
            drum(e, "glass" if i == 1 else "steel", (0, h/2+.003, 0), r, h-.006, sides=48)
            if i == 1:
                turned(e, "cream", ZERO, [(h-.001, .057), (h+.024, .028), (h+.068, .028)])
                drum(e, "wine", (0, h+.075, 0), .024, .019, sides=32)
            else:
                drum(e, "paint", (0, h-.008, 0), r+.004, .023, sides=48)
            drum(e, "iron", (0, .0065, 0), r+.004, .013, sides=48)
            # Wrap the label around the aisle-facing arc.
            a, b, c, d = [v/1024 for v in tag(6 if i == 1 else 5)]
            for j in range(14):
                def corner(t, s, r=r, h=h):
                    angle = (t-.5)*2.45
                    return (-(r+.001)*cos(angle), h*.52+(.5-s)*r*.46, (r+.001)*sin(angle))
                uv = [(j/14, 0), (j/14, 1), ((j+1)/14, 1), ((j+1)/14, 0)]
                e("labels", [corner(*v) for v in uv], [(a+(c-a)*t, b+(d-b)*s) for t, s in uv])
    # Move the shelf's heater lead to the south wall.
    heater_lead()


def heater_lead():
    with solid((6.70, 1.683, 1.622), X, -pi/2) as e:
        for j in range(5):
            for i in range(24):
                a = i*pi/12
                board(e, "rubber", rotate((0, .006+j*.011, .098), Y, a), (.027, .012, .012), .004, Y, a)
        for s in SIGNS:
            board(e, "wine", (s*.098, .028, 0), (.021, .061, .034), .003)
        board(e, "iron", (-.109, .012, .087), (.032, .024, .08), .004)
        board(e, "steel", (-.109, .012, .137), (.017, .008, .024))


def workbench():
    top = 1.098 - .1215 - .12
    with solid((10.537, top-.036, -.7)) as e:
        board(e, "oak", ZERO, (1.046, .072, 3.78), .008)
        board(e, "steel", (-.49, -.05, 0), (.042, .029, 3.70), .004)
        for s in SIGNS:
            board(e, "steel", (-.514, -.05+s*.011, 0), (.012, .006, 3.67), .002)
        board(e, "red", (-.514, -.05, 0), (.009, .013, 3.65))
    for x in (10.14, 10.952):
        for z in (-2.35, .95):
            block("walnut", (x, (.045+top-.072)/2, z), (.096, top-.117, .096), .005)
        block("oak", (x, top-.127, -.7), (.046, .11, 3.25), .003)
    block("deck", (10.55, .236, -.7), (.805, .049, 3.28), .004)
    for z in (-1.92, .52):
        with solid((10.56, .455, z)) as e:
            board(e, "paint", ZERO, (.68, .39, .72), .006)
            for y in (-.093, .093):
                board(e, "walnut", (-.351, y, 0), (.032, .173, .67), .003)
                board(e, "brass", (-.38, y, 0), (.042, .032, .194), .006)
    for z in (-.7-.553, -.7+.553):
        with solid((10.43, top, z)) as e:
            board(e, "walnut", (0, .05, 0), (.3, .1, .078), .005)
            board(e, "rubber", (0, .11, 0), (.3, .02, .078), .003)
        for s in SIGNS:
            block("rubber", (10.43+s*.12, top+.14, z), (.052, .04, .078), .004)
    # Latches and handle sit below the foam for an unobstructed reach.
    with solid((10.45, top, -1.95)) as e:
        board(e, "rubber", (0, .034, 0), (.778, .068, 1.05), .01)
        board(e, "steel", (0, .066, 0), (.784, .009, 1.056), .002)
        for s in SIGNS:
            board(e, "iron", (-.4, .042, s*.34), (.032, .052, .089), .004)
            board(e, "steel", (-.419, .049, s*.34), (.01, .041, .048), .002)
            board(e, "iron", (-.4, .036, s*.115), (.044, .032, .026))
        drum(e, "rubber", (-.421, .036, 0), .015, .247, Z)
    # The lid's inner foam and aluminium rails all lie in its own rotated frame.
    with solid((10.825, top+.07, -1.95), Z, -.195) as e:
        board(e, "iron", (0, .36, 0), (.058, .72, 1.05), .016)
        board(e, "foam", (-.033, .36, 0), (.021, .665, .986), .004)
        for s in SIGNS:
            board(e, "steel", (-.029, .36, s*.512), (.023, .704, .021), .004)
            drum(e, "steel", (0, 0, s*.366), .022, .142, Z)
        for i in range(19):
            board(e, "foam", (-.047, .36, (i-9)*.05), (.015, .62, .036), .007)
    insert()
    block("deck", (10.90, 1.66, -1.902), (.31, .032, 1.868), .004)
    for z in (-2.71, -1.918, -1.07):
        block("iron", (10.973, 1.624, z), (.166, .042, .032))
    shelf()
    for i in range(4):
        with solid((6.85+i*.83, .045, -2.594)) as e:
            for j in range(4):
                board(e, "cedar", (0, .059+j*.118, 0), (.676, .115, .65), .003)
            for s, t in product(SIGNS, repeat=2):
                board(e, "oak", (s*.327, .238, t*.319), (.061, .476, .061), .004)
                for y in (.053, .42):
                    drum(e, "iron", (s*.327, y, t*.35), .009, .005, Z, 8)
            board(e, "walnut", (0, .499, 0), (.72, .046, .705), .005)
            board(e, "iron", (0, .332, .328), (.168, .05, .011), .004)
            print_face(e, "paper", (0, .167, .326), .256, .066,
                       (308+175*i, 700, 467+175*i, 740))


def accessory_tray(emit, row, name):
    # Tray coordinates: +Y out of the foam, +Z towards the front rail.
    def tray(mat, vertices, uv):
        emit(mat, [rotate(p, X, radians(50)) for p in vertices], uv)

    def label(mat, vertices, uv):
        tray(mat, [(x, y, -z) for x, z, y in vertices], uv)

    board(tray, "well", (0, -.018, 0), (1.376, .008, .14))
    board(tray, "steel", (0, .004, -.067), (1.38, .039, .006), .001)
    board(tray, "walnut", (0, .004, .053), (1.38, .039, .034), .002)
    board(tray, "lacquer", (-.574, .004, -.014), (.212, .037, .100), .003)
    board(tray, "steel", (.678, .004, -.014), (.012, .039, .100), .002)
    print_face(label, "labels", (-.574, .014, .024), .193, .033, bay_tag(name))
    for side in SIGNS:
        drum(tray, "brass", (-.574+side*.071, .024, .053), .007, .003, sides=12)

    # Sample from a corner so the four corners of every cell survive.
    angles = [pi/4+j*tau/20 for j in range(20)]
    circle = [(cos(a), sin(a)) for a in angles]
    square = [(u/max(abs(u), abs(v)), v/max(abs(u), abs(v))) for u, v in circle]
    for i in range(6):
        x = -.373+i*.19
        size = i if row == 0 else 6+i//3
        print_face(label, "labels", (x, -.053, .025), .074, .026, size_tag(size))
        radius = .043-i*.002 if row == 0 else (.042 if i < 3 else .032)
        # Connect the rectangular foam cell to concentric rings. The
        # open bore terminates on the dark backing 35 mm below the lip.
        def ring(y, r):
            return [(x+r*u, y, -.014+r*v) for u, v in circle]

        border = [(x+.095*u, .021, -.014+.05*v) for u, v in square]
        rings = [border, ring(.021, radius), ring(.017, radius-.004),
                 ring(.008, radius-.004), ring(.008, radius-.011), ring(-.014, radius-.011)]
        for mat, (outer, inner) in zip(("foam", "foam", "well", "foam", "well"), pairwise(rings)):
            for j in range(len(angles)):
                quad = [outer[j-1], inner[j-1], inner[j], outer[j]]
                tray(mat, quad, [(u/.27, (v+h)/.27) for u, h, v in quad])


def storage():
    # The EQ head rests on the shaft tip. Keep the entire 180 mm
    # collision box clear between the padded cheeks of the parking jig.
    for side in SIGNS:
        with solid((8.35+side*.101, .045, -1.896)) as e:
            board(e, "walnut", (0, .073, 0), (.014, .146, .15), .003)
            board(e, "rubber", (-side*.008, .119, 0), (.004, .05, .144), .001)
    # The mask's three clips and the dovetail screw heads are both 2.5 mm
    # off the bare worktop. Leave the opposite end open for the hard case.
    for x, z, w, d in ((10.43, .45, .311, .311), (10.5, .93, .34, .174)):
        block("rubber", (x, .85775, z), (w, .0025, d))

    # Step the trays out under the apron towards the aisle, leaving
    # a clear sight line over each front rail to the row below it.
    for row, name in enumerate(("EYEPIECES", "ADAPTERS", "FILTERS")):
        with solid((10.00+row*.04, .329+row*.137, -.70), Y, -pi/2) as e:
            depth = .853-row*.04
            board(e, "lacquer", (0, 0, -depth/2-.023), (1.354, .137, depth-.046), .005)
            accessory_tray(e, row, name)

    # Floor-level channels are open at the aisle end. The middle one's
    # front pocket is reserved for the live 5 kg weight, including its knob.
    for x in (9.055, 9.385, 9.715, 10.045):
        block("oak", (x, .083, 1.089), (.028, .076, .822), .005)
    block("walnut", (9.55, .095, 1.52), (1.02, .10, .04), .005)
    for x, z, r in ((9.22, .85, .113), (9.22, 1.26, .144), (9.55, 1.26, .144), (9.88, 1.26, .113)):
        with solid((x, .045, z), form="CYLINDER") as e:
            turned(e, "iron", ZERO, [(0, r-.01), (.008, r), (.064, r), (.077, r-.01),
                                     (.077, .019), (.013, .019)], 48)
            drum(e, "rubber", (0, .012, 0), .018, .007)
            for j in (0, 1):
                drum(e, "steel", (0, .019+.033*j, 0), r+.003, .003, sides=48)

    # Pair of standards per rack, with independently spaced, padded
    # outriggers. Depth follows tube diameter, keeping the short pair
    # behind the tripod. Each shelf leaves the space between arms open.
    # Bridge the studs with two continuous cleats for the standards.
    for y in (1.235, 2.348):
        block("cedar", (9., y, 1.645), (2.62, .082, .03), .003)
    for x, span, shelves in [
        (8.055, .46, (("HERON 150", .274), ("BURROW 127", .251))),
        (9.546, .79, (("MERIDIAN 8", .332), ("MERIDIAN 14", .516))),
    ]:
        for side in SIGNS:
            block("walnut", (x+side*span/2, 1.794, 1.62), (.077, 1.246, .02), .005)
        for row, (name, depth) in enumerate(shelves):
            y = 1.257+row*.563
            with solid((x, y, 1.612), Y, pi) as e:
                board(e, "paint", ZERO, (span-.077, .084, .041), .004)
                print_face(e, "labels", (0, 0, .022), .316, .054, bay_tag(name))
            for side in SIGNS:
                with solid((x+side*span/2, y, 1.61), Y, pi) as e:
                    board(e, "oak", (0, 0, depth/2), (.07, .078, depth), .005)
                    board(e, "rubber", (0, .048, depth/2), (.066, .018, depth-.012), .003)
                    for at in (.028, depth-.028):
                        board(e, "walnut", (0, .09, at), (.064, .066, .042), .004)
                        board(e, "rubber", (0, .127, at), (.066, .013, .046), .003)
                    drum(e, "brass", (0, 0, depth+.003), .012, .006, Z, 12)


def pegboard():
    for x in (10.49, 10.88):
        block("cedar", (x, 1.801, 1.70), (.04, .474, .08))
    with solid((10.686, 1.801, 1.646), Y, pi) as e:
        board(e, "walnut", ZERO, (.676, .665, .028), .006)
        print_face(e, "labels", (0, 0, .015), .636, .625, (3, 3, 509, 501))
    with solid((6.862, 1.693, 1.65), Y, pi) as e:
        board(e, "oak", ZERO, (1.012, .817, .02), .004)
        print_face(e, "labels", (0, 0, .011), .96, .768, (528, 264, 768, 456))
        for side in SIGNS:
            board(e, "walnut", (side*.492, 0, .017), (.024, .803, .028), .004)
            board(e, "walnut", (0, side*.396, .017), (.96, .024, .028), .004)

    # One peg behind each tool, including the coiled heater lead.
    for x, y, reach in [(6.483, 1.829, .058), (6.70, 1.768, .08), (6.927, 1.827, .099),
                        (7.158, 1.816, .064), (7.081, 1.616, .045)]:
        with solid((x, y, 1.639)) as e:
            drum(e, "brass", (0, 0, -reach/2), .006, reach, Z, 12)
            drum(e, "brass", (0, 0, -reach), .009, .009, Z, 12)
    with solid((6.483, 1.687, 1.599)) as e:
        board(e, "rust", (0, .104, 0), (.028, .08, .012), .004)
        board(e, "wine", ZERO, (.156, .207, .059), .022)
        board(e, "scarlet", (0, .031, -.031), (.148, .101, .014), .006)
        drum(e, "brass", (0, -.006, -.041), .009, .007, Z, 12)
    with solid((6.927, 1.629, 1.566), form="CYLINDER") as e:
        turned(e, "bluecap", ZERO, [(0, .019), (.019, .044), (.057, .057), (.099, .043), (.138, .013)])
        turned(e, "rubber", ZERO, [(.137, .014), (.16, .012), (.25, .004)])
        drum(e, "butter", (0, .151, 0), .018, .009)
    with solid((7.158, 1.779, 1.602)) as e:
        board(e, "butter", ZERO, (.151, .042, .029), .006)
        for i in range(7):
            x, h = .06-i*.02, .067+.011*i
            board(e, "steel", (x, .032-h/2, 0), (.006, h, .007), .001)
            board(e, "steel", (x, .035, -.018), (.006, .006, .043), .001)
    # Folded microfiber with offset hems.
    with solid((7.081, 1.49, 1.614), Z, .065) as e:
        for i in range(3):
            board(e, "teal", (.009*i, .012*i, -.006*i), (.23, .224, .007), .002)
            board(e, "flax", (.009*i, .012*i-.103, -.006*i-.004), (.223, .005, .002))


def leaves():
    # With all seven meshes running along +X, only the hinge pose changes.
    for name in ("shed_door_l", "shed_door_r"):
        front = 1 if name.endswith("_l") else -1
        # Swing-clear offset. With the hinge 40 mm inside the reveal, even
        # the back of the leaf must tuck behind the jamb when folded out.
        with moving(name) as e:
            for i in range(7):
                board(e, "paint", (-.039+(i+.5)*.935/7, 1.015, front*.092),
                      (.935/7-.001, 2.02, .037), .002)
            for y in (.275, 1.015, 1.755):
                board(e, "oak", (.428, y, front*.12), (.913, .111, .023), .003)
            for t in SIGNS:
                board(e, "paint", (.43, 1.015+t*.37, front*.119), (.88, .072, .018), .003, Z, t*.76)
                y = 1.015+t*.74
                board(e, "iron", (.151, y, front*.136), (.36, .052, .012), .003)
                drum(e, "iron", (-.022, y, front*.078), .017, .156, sides=12)
                for x in (.055, .16, .29):
                    drum(e, "steel", (x, y, front*.145), .009, .008, Z, 8)
                drum(e, "iron", (.83, 1+t*.078, front*.138), .017, .066, Z, 12)
            drum(e, "brass", (.83, 1, front*.169), .013, .177)
            board(e, "iron", (.83, 1, front*.069), (.05, .204, .015), .006)

    for name in ("back_door_l", "back_door_r", "bed_door", "bath_door", "den_door"):
        glazed = name.startswith("back")
        w, h = (.847, 2.13) if glazed else (.87, 2.05)
        if glazed:
            with moving(name+"_pane") as e:
                board(e, "pane", (w/2, 1.125, 0), (w-.182, 1.83, .006))
        with moving(name) as e:
            if glazed:
                for x in (.052, w-.052):
                    board(e, "cream", (x, h/2+.005, 0), (.098, h-.01, .046), .003)
                for y, height in ((.116, .212), (h-.05, .1)):
                    board(e, "cream", (w/2, y, 0), (w-.198, height, .044), .003)
                board(e, "cream", (w/2, 1.125, 0), (.026, 1.82, .027), .002)
                for y in (.85, 1.48):
                    board(e, "cream", (w/2, y, 0), (w-.196, .026, .032), .002)
            else:
                board(e, "cream", (w/2, h/2+.005, 0), (w, h-.01, .037), .004)
                for x, t in product((.24, .63), SIGNS):
                    for y, height in ((.48, .69), (1.46, .91)):
                        board(e, "porcelain", (x, y, t*.021), (.31, height, .019), .008)
            for t in SIGNS:
                drum(e, "iron", (w-.061, 1.03, t*.031), .031, .026, Z)
                drum(e, "brass", (w-.061, 1.03, t*.049), .012, .029, Z)
                board(e, "brass", (w-.101, 1.03, t*.06), (.131, .022, .02), .006)


def window(a, b, low, high, z, sign):
    """The lining faces outwards. Hang cloth on the room side of the reveal."""
    w, h = b-a, high-low
    with solid(((a+b)/2, (high+low)/2, z), Y, pi if sign < 0 else 0) as e:
        for t in SIGNS:
            board(e, "cream", (t*w/2, 0, 0), (.091, h, .247), .005)
            # The kitchen tap rises just inside the sill.
            depth = .214 if a == 2.15 and t < 0 else .266
            board(e, "cream", (0, t*h/2, 0), (w+.24, .087, depth), .006)
        board(e, "pane", ZERO, (w-.08, h-.08, .007))
        board(e, "cream", ZERO, (.036, h-.076, .048), .003)
        board(e, "cream", ZERO, (w-.076, .035, .042), .003)
        if low == 1.8:
            return
        drum(e, "brass", (0, h/2+.107, -.192), .013, w+.29, X)
        # The den curtains stop above the screen. Keep gathered edges
        # inside the rod and clear of side furniture and the worktop.
        hem = -.5*h+.015 if a != 2.6 else max(-.5*h+.015, 1.68-(low+high)/2)
        for t in SIGNS:
            def fold(u, v, t=t):
                gather = 1-.37*sin(v*pi)
                return (t*(w/2+.075-u*w*.212*gather), hem+v*(h/2+.11-hem),
                        -.193+.028*cos(tau*4*u)-.026*sin(pi*v))
            for i, j in product(range(24), range(6)):
                pts = [fold((i+r)/24, (j+c)/6) for r, c in ((0, 0), (1, 0), (1, 1), (0, 1))]
                for side in SIGNS:
                    face(e, "flax", [add(p, (0, 0, .002*side)) for p in pts], (0, 0, side),
                         [(p[X]*2, p[Y]*2) for p in pts])


def shell():
    # The slab covers thresholds too. Split the surface at the tiled room.
    with solid() as e:
        board(e, "slab", (-.8, .165, -14), (14.4, .33, 8))
        for a, b, lo, hi, mat in [(-8, 6.4, -14, -10, "floor"), (-8, -2.2, -18, -14, "floor"),
                                  (-2.2, .8, -18, -14, "check"), (.8, 6.4, -18, -14, "floor")]:
            board(e, mat, ((a+b)/2, .345, (lo+hi)/2), (b-a, .03, hi-lo))
    block("ivory", (-.8, 3.115, -14), (14.4, .07, 8))

    def wall(a, b, lo, hi, z, outside, front, back):
        # Split partial baseboards from the wall so their collision stops
        # at the cabinets too.
        depth = .16 if outside else .12
        with solid(((a+b)/2, (lo+hi)/2, z)) as e:
            width, height = b-a, hi-lo
            for side, mat in zip(SIGNS, (back, front)):
                board(e, mat, (0, 0, side*depth/4), (width, height, depth/2))
                if side == outside:
                    for i in range(18):
                        l, h = max(lo, i*.175), min(hi, (i+1)*.175)
                        if h-l > .01:
                            board(e, mat, (0, (l+h-lo-hi)/2, side*.089),
                                  (width-.004, h-l-.002, .022), 0, X, -side*.097)
                elif lo == .36:
                    if outside and mat == "celadon":
                        if a < 1.75:
                            block("cream", ((a+1.75)/2, .419, z-.089), (1.75-a-.004, .118, .022), .003)
                    else:
                        board(e, "cream", (0, .059-height/2, side*(depth/2+.009)),
                              (width-.004, .118, .022), .003)

    # Openings are cuts through both faces, never a backdrop behind the glazing.
    for z, side, runs in [
        (-10.08, 1, [(-8, 1.2, "clapboard", "ivory", [(-6.25, -4.35, 1.125, 2.375), (-1.85, -.15, .36, 2.5)]),
                     (1.2, 6.4, "clapboard", "celadon", [(2.15, 3.65, 1.42, 2.4)])]),
        (-17.92, -1, [(-8, -2.2, "marine", "clapboard", [(-5.2, -3.4, 1.2, 2.4)]),
                      (-2.2, .8, "tile", "clapboard", [(-1.2, -.2, 1.8, 2.4)]),
                      (.8, 6.4, "navy", "clapboard", [(2.6, 4.4, 1.3, 2.4)])]),
        (-14, 0, [(-7.84, -2.2, "ivory", "marine", [(-3.65, -2.75, .36, 2.42)]),
                  (-2.2, .8, "ivory", "tile", [(-1.15, -.25, .36, 2.42)]),
                  (.8, 1.2, "ivory", "navy", []), (1.2, 6.24, "celadon", "navy", [(1.55, 2.45, .36, 2.42)])])
    ]:
        for start, end, front, back, holes in runs:
            for a, b, lo, hi in holes:
                wall(start, a-.014, .36, 3.08, z, side, front, back)
                wall(a-.014, b+.014, hi+.014, 3.08, z, side, front, back)
                if lo > .36:
                    wall(a-.014, b+.014, .36, lo-.014, z, side, front, back)
                    window(a, b, lo, hi, z, side)
                else:
                    for x in (a-.042, b+.042):
                        block("cream", (x, (hi+.36)/2, z), (.084, hi-.36, .228 if side else .153), .004)
                    block("cream", ((a+b)/2, hi+.052, z), (b-a+.218, .104, .235 if side else .162), .006)
                start = b+.014
            wall(start, end, .36, 3.08, z, side, front, back)

    for x, a, b, left, right in [
        (-7.92, -17.84, -14, "clapboard", "marine"), (-7.92, -14, -10.16, "clapboard", "ivory"),
        (6.32, -17.84, -14, "navy", "clapboard"), (6.32, -14, -10.16, "celadon", "clapboard"),
        (-2.2, -17.84, -14.06, "marine", "tile"), (.8, -17.84, -14.06, "tile", "navy"),
        (1.2, -13.94, -12.7, "ivory", "celadon")]:
        d = .08 if x in (-7.92, 6.32) else .06
        with solid((x, 1.72, (a+b)/2)) as e:
            for t, mat in zip(SIGNS, (left, right)):
                board(e, mat, (t*d/2, 0, 0), (d, 2.72, b-a))
                if mat == "clapboard" or (x == 6.32 and mat == "celadon"):
                    continue
                if mat == "tile":
                    # Cut the trim around the vanity and cistern.
                    lo, hi = (-16.12, -15.08) if t > 0 else (-16.106, -15.694)
                    for start, end in ((a, lo), (hi, b)):
                        block("cream", (x+t*(d+.009), .418, (start+end)/2),
                              (.021, .114, end-start-.05), .003)
                else:
                    board(e, "cream", (t*(d+.009), -1.302, 0), (.021, .114, b-a-.05), .003)
    block("cream", (1.2, 2.91, -11.43), (.154, .34, 2.54), .005)
    for i, (x, z, side) in enumerate([(.22, -10.16, -1), (.36, -10.16, -1), (.08, -10.16, -1),
                                       (2.68, -13.94, 1), (1.32, -14.06, -1),
                                       (-3.88, -14.06, -1), (-1.38, -14.06, -1)]):
        with solid((x, 1.48, z+side*.006), batch_name=f"switch_{i}") as e:
            board(e, "cream", ZERO, (.082, .129, .012), .004)
            board(e, "porcelain", (0, 0, side*.009), (.038, .067, .014), .003, X, -.13)
            for y in (-.05, .05):
                drum(e, "steel", (0, y, side*.006), .003, .003, Z, 8)


def railing(x, z, length, angle):
    with solid((x, .36, z), Y, angle) as e:
        for y in (.135, .876):
            board(e, "cedar", (0, y, 0), (length, .092, .062), .005)
        board(e, "oak", (0, .94, 0), (length, .046, .123), .006)
        for i in range(3):
            t = (i-1)*(length/2-.065)
            board(e, "walnut", (t, .505, 0), (.106, 1.01, .106), .005)
            board(e, "cedar", (t, 1.026, 0), (.128, .039, .126 if angle else .128), .006)
        n = round(length/.148)
        for i in range(1, n):
            if abs(i-n/2) > .51:
                board(e, "cedar", ((i/n-.5)*length, .507, 0), (.038, .676, .04), .002)


def festoon(a, b, count, sag):
    dx, dz = b[X]-a[X], b[Z]-a[Z]
    step = hypot(dx, dz)/count

    def point(t):
        y = a[Y]+(b[Y]-a[Y])*t-sag*(cosh(.9)-cosh(1.8*t-.9))/(cosh(.9)-1)
        return (a[X]+dx*t, y, a[Z]+dz*t)
    for i in range(count):
        lo, hi = point(i/count), point((i+1)/count)
        p = tuple((x+y)/2 for x, y in zip(lo, hi))
        with solid(p, Y, atan2(-dz, dx)) as e:
            dy = hi[Y]-lo[Y]
            board(e, "rubber", ZERO, (hypot(step, dy)-.001, .012, .012), 0, Z, atan2(dy, step))
            drum(e, "iron", (0, -.036, 0), .022, .075, sides=10)
            turned(e, "lamp_strings", ZERO, [(-.15, .013), (-.134, .034), (-.11, .039),
                                      (-.093, .033), (-.07, .017)], 10)


def house():
    shell()
    roof(-.8, 3.15, -14, 14.4, 4, 1.65, False)
    with solid((3.9, 4.21, -13.2)) as e:
        board(e, "stone", ZERO, (.82, 2.12, .76))
        board(e, "iron", (0, 1.11, 0), (.95, .116, .91))
    with solid((-.8, 3.083, -9.607)) as e:
        board(e, "cream", (0, 0, -.094), (14.99, .226, .072))
        drum(e, "iron", ZERO, .087, 14.94, X)
        board(e, "steel", (0, .062, .071), (14.93, .022, .032))
    for x in (-7.78, 6.18):
        with solid((x, 0, -9.868)) as e:
            drum(e, "iron", (0, 1.409, 0), .054, 2.818)
            board(e, "iron", (0, 2.91, .134), (.105, .106, .4), .032, X, -.73)
            for y in (.32, 1.49, 2.69):
                drum(e, "steel", (0, y, 0), .061, .036)
    with solid((-.8, 0, -8.2)) as e:
        board(e, "walnut", (0, .163, -.009), (10.4, .326, 3.582))
        for i, j in product(range(24), range(4)):
            board(e, "deck", ((j-1.5)*2.6, .343, (i-11.5)*.15), (2.597, .034, .146), .003)
        for y, j in product((.099, .249), range(4)):
            board(e, "cedar", ((j-1.5)*2.6, y, 1.791), (2.597, .143, .018), .003)
    with solid((-1, 0, -6.225)) as e:
        board(e, "walnut", (0, .073, 0), (3.2, .146, .35), .005)
        for s in SIGNS:
            board(e, "deck", (0, .163, s*.0875), (3.2, .034, .172), .004)
    for x in (-5.935, 4.335):
        railing(x, -8.24, 3.52, pi/2)
    railing(-4.3, -6.465, 3.4, 0)
    railing(2.5, -6.465, 3.8, 0)
    for x in (-2.31, .36):
        with solid((x, 2.26, -9.7)) as e:
            board(e, "iron", (0, .061, -.145), (.081, .18, .29), .009)
            drum(e, "lamp_porch", ZERO, .066, .219)
            for s in SIGNS:
                drum(e, "brass", (0, .119*s, 0), .103, .026)
                for t in SIGNS:
                    drum(e, "iron", (.062*s, 0, .062*t), .008, .232, sides=8)
            turned(e, "iron", ZERO, [(.13, .126), (.22, .034), (.24, .021)], 16)
    anchors = [(-12.522, 3.26, -.944), (-5.935, 3.23, -6.465), (4.335, 3.23, -6.465), (5.13, 3.12, 1.72)]
    for (x, y, z), base in zip(anchors, (1.86, 1.4, 1.4, 0)):
        block("cedar", (x, (y+base)/2, z), (.099, y-base+.06, .099), .005)
    for a, b, n in zip(anchors, anchors[1:], (14, 17, 14)):
        festoon(a, b, n, .385)


def table(x, z, w, d, top):
    with solid((x, .36, z)) as e:
        board(e, "oak", (0, top-.38, 0), (w, .04, d), .007)
        for s, t in product(SIGNS, repeat=2):
            board(e, "iron", (s*(w/2-.055), (top-.4)/2, t*(d/2-.055)), (.035, top-.394, .035))


def rug(x, z, w, d, color):
    # Clear the finished floor and leave 2 mm between the woven borders
    # to allow for quantization without raising the pile above 19 mm.
    with solid((x, .3625, z)) as e:
        board(e, color, (0, .0035, 0), (w, .007, d), .002)
        for i, mat in enumerate(("flax", "teal", "ochre", color)):
            board(e, mat, (0, .0078+i*.002, 0), (w-.09-i*.055, .0024, d-.09-i*.055))
        # Leave at least 40 mm between the centres of the 37 mm diamonds.
        steps = min(10, int(.44*w/.04))
        for s in SIGNS:
            for i in range(-steps, steps+1):
                board(e, "flax", (i*w*.44/steps, .012, s*(d/2-.086)), (.026, .006, .026), 0, Y, pi/4)


def picture(x, y, z, w, h, moon=False, angle=0):
    with solid((x, y, z), Y, angle) as e:
        board(e, "walnut", ZERO, (w+.074, h+.074, .035), .007)
        board(e, "cream", (0, 0, .016), (w+.028, h+.028, .007))
        print_face(e, "skyprint", (0, 0, .021), w, h,
                   (260, 514, 764, 1022) if moon else (2, 89, 1022, 418))


def lamp(x, z, base, y, zone):
    r = .23 if base < .5 else .154
    with solid((x, base, z)) as e:
        turned(e, "brass", ZERO, [(0, .105), (.023, .107), (.038, .023), (y-base, .012)], 16)
        if base > .5:
            turned(e, "clay" if zone == "living" else "porcelain", ZERO,
                   [(.018, .076), (.085, .089), (.15, .055), (.19, .033)], 20)
        turned(e, "lamp_"+zone, (0, y-base, 0), [(-r*.71, r), (r*.67, r*.68)], 24)


def bookshelf(x, z, angle, width):
    with solid((x, .36, z), Y, angle) as e:
        for s in SIGNS:
            board(e, "walnut", (s*(width/2-.016), 1, 0), (.032, 2, .313), .004)
        for i in range(6):
            y = .064+i*.38
            board(e, "oak", (0, y, 0), (width-.062, .032, .307))
            if i == 5:
                continue
            u = -.5*width+.041
            while u < width/2-.119:
                w, h = rng.uniform(.028, .073), rng.uniform(.19, .33)
                d = rng.uniform(.18, .246)
                board(e, rng.choice(["teal", "wine", "quilt", "rust", "ochre", "flax", "paint"]),
                      (u+w/2, y+.016+h/2, 0), (w, h, d))
                board(e, "brass", (u+w/2, y+.062, d/2), (w*.83, .008, .004))
                u += w+.003


def rooms():
    # Keep the coffee table rug inside the scanned sofa and armchair feet.
    # Console table, sofa, armchairs, coffee table and living bookshelf live in house_props.pack.
    rug(-5.6, -12.1, 1.90, 1.62, "rust")
    lamp(-7.25, -13.35, .36, 1.98, "living")
    lamp(.15, -13.66, 1.18, 1.5, "living")
    picture(-5.6, 2.12, -13.92, 1.75, .56)
    picture(.45, 2.2, -13.92, .62, .62, True)

    # The imported kitchen carries the toys at 1.27 m. Keep its pendant lights.
    for x in (3.25, 4.15):
        with solid((x, 2.24, -12.5)) as e:
            drum(e, "iron", (0, .521, 0), .005, .638, sides=8)
            turned(e, "brass", ZERO, [(.09, .135), (.16, .12), (.23, .05), (.246, .019)])
            turned(e, "lamp_kitchen", ZERO, [(.018, .02), (.057, .061), (.1, .057)], 16)

    # Bed, nightstands and dresser live in house_props.pack; keep the rug, lamps and mirror.
    rug(-5.5, -16, 2.6, 2.6, "flax")
    for z in (-14.9, -17.1):
        # Leave the front corner of the nightstand for the alarm clock.
        lamp(-7.55, z, .8785, 1.4, "bed")
    with solid((-2.285, 1.78, -16.5)) as e:
        drum(e, "walnut", ZERO, .36, .035, X, 40)
        drum(e, "mirror", (-.018, 0, 0), .335, .009, X, 40)

    # The mirror and plumbing come with house_props.
    for z in (-15.85, -15.35):
        with solid((-1.95, 2.28, z)) as e:
            drum(e, "brass", (-.114, 0, 0), .027, .163, X)
            turned(e, "lamp_bath", ZERO, [(-.062, .036), (0, .072), (.062, .036)], 16)
    # Run the rug along the vanity, clear of the doorway and striped tub mat.
    rug(-1.31, -15.6, .50, .95, "flax")

    # Desk, laptop, chair and bookshelves live in house_props.pack; keep the rug and light diffusers.
    rug(3.4, -15.7, 2.5, 1.8, "quilt")
    # Keep the switchable diffuser just under the imported lamp's bulb.
    with solid((2.889, 1.789, -17.33)) as e:
        drum(e, "lamp_den", ZERO, .026, .012)
    with solid((3.4, 2.84, -15.9)) as e:
        drum(e, "brass", (0, .186, 0), .177, .108)
        turned(e, "lamp_den", ZERO, [(0, .099), (.076, .218), (.14, .213)])


def toys():
    # Resume the original seed-41 stream at the first toy. Room edits must
    # not re-roll the toys' wood grain, garden plants or fire pit.
    rng.seed(41)
    rng.getrandbits(15749 * 32)
    with solid((-2.61, .36, -10.445)) as e:
        for t in SIGNS:
            for d in SIGNS:
                drum(e, "walnut", (t*.405, .092, d*.151), .026, .184)
            board(e, "oak", (0, .41+t*.215, 0), (.99, .03, .46), .005)
            board(e, "walnut", (t*.33, .41, 0), (.284, .4, .426))
            for j in range(-5, 6):
                board(e, "oak", (t*.33+.024*j, .41, -.216), (.009, .394, .012))
        for i in range(31):
            board(e, ("wine", "navy", "cream", "iron", "ochre")[i%5],
                  (-.171+i*.011, .3675, -.03+.009*sin(2*i)), (.009, .315, .315))
        board(e, "walnut", (0, .6725, 0), (.496, .065, .376), .009)
        board(e, "rubber", (0, .71, 0), (.48, .011, .36))
        drum(e, "steel", (.045, .726, 0), .154, .022, sides=48)
        drum(e, "brass", (-.193, .728, .12), .019, .026)
    with moving("toy_vinyl") as e:
        drum(e, "iron", ZERO, .15, .003, sides=64)
        drum(e, "scarlet", (0, .002, 0), .049, .0015, sides=32)
        drum(e, "cream", (0, .003, .027), .013, .001)
        drum(e, "brass", (0, .006, 0), .004, .012)
    with moving("toy_arm") as e:
        drum(e, "steel", ZERO, .012, .034)
        drum(e, "steel", (0, .011, -.07), .004, .178, Z, 12)
        board(e, "rubber", (0, .006, -.164), (.019, .014, .033), .003)
        drum(e, "brass", (0, -.005, -.165), .001, .009, sides=8)

    with solid((.44, 1.18, -13.75), batch_name="bell_shell") as e:
        drum(e, "iron", (0, .008, 0), .068, .016)
        turned(e, "brass", ZERO, [(.019, .059), (.04, .057), (.055, .049), (.066, .032), (.07, .01)])
    with moving("toy_bell") as e:
        drum(e, "brass", ZERO, .005, .026)
        drum(e, "brass", (0, .014, 0), .017, .006)

    with solid((-7.828, 2.01, -11.95)) as e:
        board(e, "oak", ZERO, (.024, .09, .8), .004)
        for z in (-.28, 0, .28):
            drum(e, "brass", (.05, -.019, z), .007, .094, X)
            drum(e, "brass", (.096, .002, z), .007, .052)
    with moving("toy_keys") as e:
        for i in range(16):
            a = tau*i/16
            board(e, "steel", add((0, -.031, 0), rotate((0, .034, 0), X, a)),
                  (.005, .005, .0118), 0, X, a)
        board(e, "wine", (-.004, -.068, 0), (.009, .065, .043), .004)
        for t, mat in zip(SIGNS, ("brass", "steel")):
            drum(e, mat, (.006, -.067, t*.017), .014, .005, X, 12)
            board(e, mat, (.006, -.11, .017*t), (.004, .068, .012))
            for j in range(3):
                board(e, mat, (.006, -.112-j*.011, .027*t), (.003, .006, .011))

    with solid((3.16, 1.27, -12.43), Y, .2) as e:
        board(e, "walnut", (0, .07, 0), (.155, .14, .155), .007)
        board(e, "oak", (0, .047, .082), (.13, .055, .009), .003)
        drum(e, "brass", (0, .047, .093), .011, .021, Z)
        turned(e, "brass", ZERO, [(.14, .045), (.172, .048), (.215, .077), (.215, .072), (.173, .043)])
        drum(e, "steel", (0, .209, 0), .007, .08)
        for i in range(24):
            p = rotate((.048*(i/24)**.5, .188, 0), Y, i*2.4)
            drum(e, "walnut", p, .009, .012+i*.0002, Z, 8)
    with moving("toy_mill_crank") as e:
        board(e, "steel", (.052, 0, 0), (.128, .008, .017), .003)
        turned(e, "wine", (.105, 0, 0), [(.002, .009), (.024, .019), (.04, .016), (.05, .007)], 16)
    with solid((3.36, 1.27, -12.34)) as e:
        turned(e, "porcelain", ZERO, [(0, .046), (.04, .057)])
        board(e, "iron", (0, .03, .055), (.005, .017, .004))
    with moving("toy_timer_dial") as e:
        turned(e, "scarlet", ZERO, [(0, .057), (.022, .057), (.04, .05), (.052, .032), (.056, .009)])
        board(e, "scarlet", (0, .062, 0), (.068, .031, .014), .006)
        for i in range(30):
            a = i*pi/15
            board(e, "cream", rotate((0, .011, .057), Y, a), (.002, .008 if i%5 else .019, .002), 0, Y, a)

    with solid((4.14, 1.27, -12.48)) as e:
        turned(e, "quilt", ZERO, [(0, .125), (.098, .125), (.098, .122), (.007, .122)], 48)
        for i in range(6):
            x, _, z = rotate((0, 0, .078), Y, i*pi/3)
            for j in range(5):
                drum(e, "ochre", (x, .014+j*.013, z), .034, .012, sides=16)
                drum(e, "walnut", (x+.02*cos(j*5), .072, z+.018*sin(j*5)), .0035, .005, sides=8)
        turned(e, "scarlet", ZERO, [(.021, .042), (.078, .006)])
        drum(e, "flax", (0, .024, 0), .044, .011)
        turned(e, "flax", ZERO, [(.07, .006), (.081, .014), (.094, .006)], 16)
    with moving("toy_tin_lid") as e:
        drum(e, "lacquer", (0, .006, .125), .128, .012, sides=48)
        drum(e, "brass", (0, .013, .125), .031, .003)
        for i in range(12):
            drum(e, "cream", (.082*cos(i*pi/6), .013, .125+.082*sin(i*pi/6)), .009, .003, sides=4)

    with solid((3.25, 1.95, -13.86)) as e:
        board(e, "walnut", ZERO, (.362, .45, .164), .007)
        for t in SIGNS:
            board(e, "oak", (.126*t, .311, .015), (.32, .028, .206+t*.002), .003, Z, -.59*t)
            board(e, "walnut", (.142*t, .212, 0), (.064, .195, .16))
            drum(e, "brass", (.13*t, -.351, .044), .003, .27, sides=8)
            turned(e, "walnut", (.13*t, -.495, .044), [(-.07, .007), (0, .032), (.07, .007)], 12)
        board(e, "oak", (0, .228, .075), (.139, .009, .232))
        board(e, "rubber", (0, .295, -.071), (.22, .166, .018))
        drum(e, "brass", (0, -.034, .084), .15, .013, Z, 40)
        drum(e, "cream", (0, -.034, .092), .14, .007, Z, 40)
        for i in range(12):
            a = i*pi/6
            board(e, "iron", add((0, -.034, .096), rotate((0, .111, 0), Z, a)),
                  (.009, .017 if i%3 else .027, .002), 0, Z, a)
        for a, length, z in ((.7, .084, .099), (-1.2, .116, .104)):
            board(e, "iron", add((0, -.034, z), rotate((0, length/2, 0), Z, a)),
                  (.012, length, .003), 0, Z, a)
    with moving("toy_cuckoo") as e:
        turned(e, "butter", ZERO, [(-.039, .012), (-.016, .036), (.01, .039), (.03, .027), (.039, .009)])
        for t in SIGNS:
            drum(e, "iron", (.015*t, .01, .034), .005, .01, Z, 10)
            drum(e, "wine", (.035*t, -.007, -.008), .015, .051, Z, 12)
        board(e, "scarlet", (0, -.004, .045), (.018, .018, .038), .006, Z, pi/4)


def planting(e, x, y, z, size, maturity):
    # New growth stands upright in a tight spiral. Older leaves reach
    # farther out, broaden, then curl and yellow at the tips.
    phase = rng.random()*tau
    count = round(10+9*maturity)
    spread = rng.uniform(.82, 1.08)
    for i in range(count):
        age = i/(count-1)
        a = phase+i*2.4+rng.uniform(-.28, .28)
        r = spread*(.32+.64*age)*rng.uniform(.9, 1.12)
        lift = rng.uniform(1.17, 1.54)
        bend = rng.uniform(-.26, .26)
        width = rng.uniform(.075, .14)*(.74+.65*age)
        tone = "shoot" if age < .21 else rng.choice(("sage", "leaf"))
        faded = age > .75 and rng.random() < maturity*.55

        def point(t, side, layer):
            w = .009+width*sin(pi*max(0, (t-.22)/.78))**.82
            height = t*lift-.99*r*t*t-.29*r*t**5
            local = (r*(.07+.93*t**1.48), height-.3*w*abs(side)+layer*.008,
                     bend*t*t+w*side)
            return add((x, y, z), rotate(tuple(v*size for v in local), Y, a))

        for j, side, layer in product(range(9), SIGNS, SIGNS):
            pts = [point((j+t)/9, u*side, layer) for t, u in ((0, 0), (1, 0), (1, 1), (0, 1))]
            # +X cross +Z points down, even on the drooping end.
            if side == layer:
                pts.reverse()
            upper = "straw" if faded and j >= 7 else tone
            e(upper if layer > 0 else "leaf", pts, [(0, 0)]*4)


def garden():
    # Fan backs and sloping seats face the campfire.
    for x, z in ((-6.48, -2.37), (-6.81, .06)):
        with solid((x, 0, z), Y, atan2(-5.24-x, -.91-z)) as e:
            for s in SIGNS:
                board(e, "cedar", (s*.293, .277, .233), (.058, .554, .083), .004)
                board(e, "walnut", (s*.289, .219, -.073), (.053, .132, .925), .005, X, -.346)
                board(e, "oak", (s*.334, .561, .02), (.143, .039, .772), .009)
                board(e, "cedar", (s*.279, .41, -.295), (.05, .435, .071), .004, X, -.38)
                for t in SIGNS:
                    drum(e, "steel", (s*.317, .582, .225*t), .007, .003, sides=8)
            for i in range(7):
                board(e, "cedar", (0, .348-i*.016, .309-i*.078), (.552, .034, .071), .006, X, -.19)
                k = i-3
                h = .775-.011*k*k
                board(e, "oak", (k*.082, .254+h*.464, -.208-h*.189+.005*k*k),
                      (.076, h, .036), .006, X, -.387)
            for y in (.324, .784):
                board(e, "walnut", (0, y, -.248-(y-.25)*.41), (.606, .077, .035), .004, X, -.387)
    with solid((-5.24, 0, -.91), form="CYLINDER") as e:
        drum(e, "rubber", (0, .011, 0), .642, .022, sides=40)
        drum(e, "coal", (0, .05, 0), .55, .08, sides=40)
        for j in range(3):
            for i in range(14):
                a = (i+.5*j)*tau/14
                board(e, "stone", rotate((0, .051+j*.098, .535), Y, a),
                      (.226, rng.uniform(.098, .101), .193), .012, Y, a)
        # Thin hot cores show through uneven breaks in the charred logs.
        for i in range(6):
            a = .26+i*1.67
            centre = ((i%2-.5)*.19, .132+i*.024, (i%3-1)*.114)
            board(e, "ember", centre, (.47, .055, .058), .022, Y, a)
            left = -.28
            for j in range(7):
                right = left+rng.uniform(.064, .093)
                p = rotate(((left+right)/2, rng.uniform(-.003, .003), 0), Y, a)
                board(e, "coal", add(centre, p), (right-left-.004, rng.uniform(.078, .1), .094),
                      .018, Y, a+rng.uniform(-.07, .07))
                left = right
        for i in range(28):
            a = i*2.4
            root = rotate((rng.uniform(.09, .32), .094+i*.00027, 0), Y, a)
            for j in range(3):
                p = add(root, rotate((.036*j, .00036*j, 0), Y, a))
                board(e, "ember", p, (rng.uniform(.029, .047), .002, rng.uniform(.003, .012)),
                      0, Y, a+rng.uniform(-.49, .49))
    for x, z, r, maturity in ((-3.48, -6.02, .209, .76), (.98, -5.96, .251, .96),
                              (3.71, -6.04, .18, .28)):
        with solid((x, 0, z)) as e:
            turned(e, "clay", ZERO, [(0, r*.68), (r*1.23, r*.94), (r*1.25, r),
                                   (r*1.48, r), (r*1.5, r*.89), (r*1.36, r*.87)])
            drum(e, "bed", (0, r*1.38, 0), r*.86, .012)
            planting(e, rng.uniform(-.024, .024), r*1.38, rng.uniform(-.03, .03),
                     r*(1.08+.53*maturity), maturity)
    with solid((-10.54, 0, -6.18)) as e:
        board(e, "bed", (0, .188, 0), (1.13, .376, 3.15))
        for s in SIGNS:
            for i in range(3):
                board(e, "cedar", (.59*s, .073+i*.145, 0), (.054, .142, 3.26), .004)
                board(e, "cedar", (0, .073+i*.145, 1.597*s), (1.13, .142, .063), .004)
            for t in SIGNS:
                board(e, "oak", (.515*s, .25, 1.51*t), (.096, .5, .096), .004)
        for i, j in product(range(2), range(6)):
            x = (i-.5)*.494+rng.uniform(-.098, .098)
            z = (j-2.5)*.468+(i-.5)*.16+rng.uniform(-.096, .096)
            maturity = rng.uniform(.12, 1)
            planting(e, x, .372, z, .155+.17*maturity, maturity)


def horizon():
    # Even from the opposite fence the ridge is inside the 115 m sky.
    # The mast has the bearing of (-250, 62, 560) in the reference.
    with solid(form=None) as e:
        def ridge(i):
            angle = tau*(i % 256)/256
            h = 9+3*cos(angle*3)+1.1*sin(angle*7)+.74*sin(angle*19)+.33*sin(angle*41)
            h *= 1 - .65*max(0, cos(angle-2.07))**4
            return [(91*cos(angle), y, 91*sin(angle)) for y in (-8, h)]
        for i in range(256):
            a, b = ridge(i)
            c, d = ridge(i+1)
            face(e, "ridge", [a, b, d, c], (-a[0], 0, -a[2]), [(0, 0)]*4)
    for j, (x, z, angle) in enumerate(((-17, 6, pi/2), (22, -1, -pi/2), (7, 19, pi))):
        with solid((x, 0, z), Y, angle, form=None) as e:
            board(e, "ridge", (0, 1.82, -.11), (8.4, 3.64, 6.82))
            piers = [(-3.745, .91), (-1.28, 1.07), (1.28, 1.07), (3.745, .91)]
            for lo, hi in ((0, 1.78), (3.12, 3.64)):
                board(e, "drape", (0, (lo+hi)/2, 3.391), (8.39, hi-lo, .223))
            for u, w in piers:
                board(e, "drape", (u, 2.45, 3.39), (w, 1.34, .22))
            for k in range(19):
                y = .13+k*.187
                for u, w in ([(0, 8.4)] if y < 1.77 or y > 3.14 else piers):
                    board(e, "iron", (u, y, 3.51), (w, .025, .037))
            for s in SIGNS:
                board(e, "iron", (0, 4.24, s*1.88), (9+s*.012, .18, 4.052), 0, X, s*.37)
                board(e, "cream", (0, 3.455, s*3.83), (9.08, .167, .062))
                board(e, "cream", (4.15*s, 1.8, 3.53), (.115, 3.6, .068))
                for t in SIGNS:
                    board(e, "cream", (t*(4.498+s*.006), 4.2, s*1.88), (.068, .19, 4.056), 0, X, s*.37)
                end = s*4.2
                face(e, "ridge", [(end, 3.64, -3.5), (end, 4.97, 0), (end, 3.64, 3.5)],
                     (s, 0, 0), [(0, 0)]*3)
            for i in range(3):
                u = (i-1)*2.56
                mat = "room" if i == j or i+j == 1 else "drape"
                print_face(e, mat, (u, 2.45, 3.315), 1.49, 1.355)
                for t in SIGNS:
                    board(e, "cream", (u+t*.75, 2.45, 3.441), (.09, 1.348, .252))
                    board(e, "cream", (u, 2.45+t*.69, 3.446), (1.69, .084, .273))
                    for k in range(6):
                        board(e, "linen" if mat == "room" else "drape",
                              (u+t*(.433+.048*k), 2.45, 3.36+.016*(-1)**k), (.044, 1.33, .035))
                board(e, "cream", (u, 2.45, 3.452), (.059, 1.337, .09))
                board(e, "cream", (u, 2.646, 3.459), (1.46, .043, .08))
    with solid(form=None) as e:
        for s in SIGNS:
            board(e, "iron", (-31.25+s*.086, 3.82, 70), (.041, 7.64, .041))
        for i in range(17):
            board(e, "iron", (-31.25, .226+i*.445, 70), (.025, .48, .03+(-1)**i*.006), 0, Z, .37*(-1)**i)
        for y in (4.88, 7.75):
            drum(e, "beacon", (-31.25, y, 70), .128, .222, sides=12)
            for s in SIGNS:
                drum(e, "iron", (-31.25, y+s*.126, 70), .171, .04)
                for t in SIGNS:
                    drum(e, "iron", (-31.25+s*.106, y, 70+t*.106), .014, .22, sides=8)


def remap_skins(mesh, indices):
    # DAS1 put_mesh stores point byte 31 (stuff[3]) as a delta column
    # after 9 u16 columns and 7 u8 columns. First 64 are built-in.
    count, = struct.unpack_from("<I", mesh, 8)
    start = 8+4+24+(9*2+7)*count
    old = previous = 0
    for i in range(start, start+count):
        old = (old+mesh[i]) % 256
        current = old if old < 64 else 64+indices[old-64]
        mesh[i] = (current-previous) % 256
        previous = current


def finest_only(path):
    """Retain the exact surfaces requested at distance zero by Yard::draw.

    The generic simplifier collapses reveals, creating coplanar triangles
    again in the streaming previews. Keep the streamed texture mipmaps
    but ship just the audited mesh for each shape (crates/asset/src/file.rs).
    """
    import gzip
    source = BytesIO(gzip.decompress(path.read_bytes()))
    header = source.read(4)
    assert header == b"DAS1", "Asset format changed. Update the yard level filter."
    oak_chains = defaultdict(list)
    output = bytearray(header)
    while True:
        kind, size = struct.unpack("<BI", source.read(5))
        data = source.read(size)
        if kind == 0:
            manifest = BytesIO(data)

            def number():
                return struct.unpack("<I", manifest.read(4))[0]

            # Both doors use the joinery's oak. Share those exact mip
            # chains, preserving the adjacent room/glow pair and all
            # vertex tints. This frees two skins for full-resolution ink.
            names = [manifest.read(number()) for _ in range(number())]
            oak = names.index(b"joinery cedar")
            doors = {names.index(b"shed_door_l paint"), names.index(b"shed_door_r paint")}
            kept = [i for i in range(len(names)) if i not in doors]
            indices = [kept.index(oak if i in doors else i) for i in range(len(names))]
            trimmed = bytearray(struct.pack("<I", len(kept)))
            for i in kept:
                trimmed.extend(struct.pack("<I", len(names[i]))+names[i])
            start = manifest.tell()
            shapes = number()
            for _ in range(shapes):
                manifest.read(number()+24)  # name and two bounds
                stop = manifest.tell()
                levels = number()
                assert levels > 0
                trimmed.extend(data[start:stop])
                trimmed.extend(struct.pack("<I", 1))
                trimmed.extend(manifest.read(4*levels)[:4])
                start = manifest.tell()
            assert not manifest.read(), "Unexpected yard manifest fields. Check das_asset."
            data = trimmed
        elif kind == 1:
            index, = struct.unpack_from("<I", data)
            if index == oak or index in doors:
                oak_chains[index].append(data[4:])
            if index in doors:
                continue
            data = struct.pack("<I", indices[index])+data[4:]
        elif kind == 2:
            if struct.unpack_from("<I", data, 4)[0] != 0:
                continue
            data = bytearray(data)
            remap_skins(data, indices)
        output.extend(struct.pack("<BI", kind, len(data)))
        output.extend(data)
        if kind == 9:
            break
    assert oak_chains[oak] and all(oak_chains[i] == oak_chains[oak] for i in doors), (
        "Door scans differ from the frame. Match the oak and pixel density before sharing.")
    return gzip.compress(output, compresslevel=9, mtime=0)


def layout():
    """Replace only the generated table, leaving the exported anchors and tests alone."""
    path = CLIENT.parent/"shared/src/yard.rs"
    head, rest = path.read_text().split("// BEGIN GENERATED")
    _, tail = rest.split("// END GENERATED")

    # Six decimal places in metres, capped at f32 precision.
    def number(x):
        return str(float(f"{round(x, 6):.7g}")) if abs(x) > 1e-8 else "0."

    def vec(p):
        return "["+", ".join(map(number, p))+"]"

    rows = []
    for item in solids:
        if isinstance(item, str):
            rows.append("        // "+item)
            continue
        form, at, size, axis, angle = item
        params = f"{vec(at)}, {vec(size)}"
        if angle:
            theta = {pi: "PI", pi/2: "FRAC_PI_2", -pi/2: "-FRAC_PI_2"}.get(angle, number(angle))
            params += f", Vec3::{'XYZ'[axis]}, {theta}"
        call = "tilted" if angle else "block"
        if form == "CYLINDER":
            call = "cylinder"
        if form == "WEDGE":
            call = "gable"
            params = f"{vec(at)}, {vec(size)}, {str(bool(angle)).lower()}"
        rows.append(f"        {call}({params}),")
    path.write_text(head+"// BEGIN GENERATED\n"+"\n".join(rows)+"\n        // END GENERATED"+tail)
    subprocess.run(["rustfmt", "--edition", "2024", path], check=True)


if __name__ == "__main__":
    public = Path(sys.argv[1]).resolve()/"public"
    output = Path(sys.argv[2]).resolve()
    output.mkdir(parents=True, exist_ok=True)
    scans(public/"data", output)
    lettering(output, public/"data")
    for build in (grounds, shed, workbench, house, rooms, toys, garden, horizon):
        if build != horizon:
            solids.append(build.__name__.capitalize())
        build()
    leaves()
    solids.append("Modular storage")
    storage()
    pegboard()
    solids.append("Workshop stool")
    prop(public, output, "metal_stool_02", "stool", 7.16, .045, 1.04)
    solids.append("Garden gnome")
    prop(public, output, "garden_gnome", "gnome", -2.94, 0, -5.87, .72)
    # Trim underside contacts on the fittings, preserving continuous floors and signs.
    batches = {"notes": batches.pop("notes"), **batches}
    batches["joinery"] = batches.pop("joinery")
    print("Removed overlapping areas from", trim_contacts(batches), "faces")
    assert trim_contacts(batches) == 0, "Coplanar overlap remains. Separate the touching faces before exporting."
    check_rounding()
    for name, groups in batches.items():
        export(output, name, groups)
    if "--preview" in sys.argv:
        sys.exit()
    # Keep the wall lettering and paving sharp. Keep the first 512px mip
    # for wood, stone, shingles and the small stool.
    models = ["grounds", "joinery", "notes", "white", "red", "stool", "gnome", "pane", "plate", "horizon"]
    models.extend(sorted(set(batches) - set(models)))
    subprocess.run(["taskset", "-c", "0-3", "cargo", "das", "import", output/"yard.pack",
                    "pixels=310", "pixels.notes=1600", "pixels.interior=225",
                    "pixels.stool=600", "most=90000",
                    *(output/f"{name}.gltf" for name in models)], check=True, cwd=CLIENT.parents[2])
    packed = finest_only(output/"yard.pack")
    (CLIENT/"assets/yard.pack").write_bytes(packed)
    print("Audited yard.pack:", len(packed), "bytes")
    layout()
