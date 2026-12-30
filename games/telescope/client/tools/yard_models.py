"""Bake the yard, in metres and Y up, from telescope-simulator 9ea996b.

From the engine root, with Pillow (WebP, FreeType), DejaVu Sans and Node:
  taskset -c 0-3 npm install --prefix "$OUT" meshoptimizer@1.1.1
  NODE_PATH="$OUT/node_modules" taskset -c 0-3 python3 games/telescope/client/tools/yard_models.py "$REF" "$OUT"
To reuse the original architecture pack before this pass:
  taskset -c 0-3 python3 -B games/telescope/client/tools/yard_models.py --finish "$OLD" "$OUT"
To apply just the exterior pass to the previous finished yard:
  git show f60630a3:games/telescope/client/assets/yard.pack > "$OUT/old.pack"
  taskset -c 0-3 python3 -B games/telescope/client/tools/yard_models.py --exterior "$OUT/old.pack" "$OUT"
To renew the paths and trim overlapping detail faces on the finished yard:
  git show 479b28be:games/telescope/client/assets/yard.pack > "$OUT/old.pack"
  taskset -c 0-3 python3 -B games/telescope/client/tools/yard_models.py --paths "$OUT/old.pack" "$OUT"
To refinish the shed in the fitted yard:
  git show 172398d2:games/telescope/client/assets/yard.pack > "$OUT/old.pack"
  taskset -c 4-7 python3 -B games/telescope/client/tools/yard_models.py --shed "$OUT/old.pack" "$OUT"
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
    # A closed profile sweeps a hollow ring and needs no end discs.
    if profile[0] != profile[-1]:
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


BAY_LABELS = ("DOB BASE", "EQ MOUNT", "TRIPOD", "ALT-AZ", "BURROW 127", "MERIDIAN 8",
              "RED-DOT", "90° DIAGONAL", "CMOS CAMERA", "BAHTINOV MASK", "LARKSPUR 80", "HARMONIC")

# Rows run north to south along the bench. Each entry sets the label,
# optical axis, cell boundary and minimum bore radius in metres.
CASE_ROWS = (
    (10.11, 10.32, 10.39, (
        ("8×50 FINDER", -2.14, -1.95, .052),
        ("40mm", -1.91, -1.82, .033),
        ("32mm", -1.73, -1.64, .044),
        ("20mm", -1.55, -1.41, .033))),
    (10.39, 10.50, 10.57, (
        ("13mm", -2.14, -1.97, .041),
        ("MOON ND25", -1.82, -1.70, .024),
        ("UHC", -1.58, -1.41, .024))),
    (10.57, 10.685, 10.80, (
        ("9mm", -2.45+1/6, -2.21, .044),
        ("6mm", -2.12, -2.04, .033),
        ("2× BARLOW", -1.95, -1.86, .033),
        ("1.25″", -1.77, -1.68, .020),
        ("1.25″", -1.58, -1.41, .020))),
)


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
        label(x+120, y+22, name, 22, "#f6d693", "mm")
    # Recessed rubber tread, with the aisle end reserved for a name.
    draw.rectangle((776, 312, 1015, 551), "#242a30")
    draw.rounded_rectangle((781, 317, 1010, 546), 9, "#30353b", "#737578", 2)
    for y in range(325, 540, 6):
        draw.line((789, y, 1002, y), "#42474b", 2)
    for row, (_, _, _, wells) in enumerate(CASE_ROWS):
        for col, (text, *_) in enumerate(wells):
            x, y, _, _ = case_tag(row, col)
            ink = "#a0b6ba" if text == "1.25″" else paper
            label(x+95, y+23, text, 25 if len(text) > 7 else 32, ink, "mm")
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
    with solid((9.37, 1.58, -3.03)) as e:
        board(e, "walnut", ZERO, (1.12, 1.12, .026), .005)
        print_face(e, "chart", (0, 0, .014), 1.074, 1.074)
    # +Z is to the right as you look east. Keep both frames below the
    # light channel and clear of the open hard case.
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
                level = .020 if s == -1 and i == 3 else .0225
                board(e, "stone", ((i-3)*.6, level, s*2.2), (.598, .025, .2), .006)
        # Leave over 1 mm between the curb, recess and brass after packing.
        for mat, y, k in (("iron", .0336, 1.09), ("inlay", .035, 1)):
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


def inlaid_top(emit, material, at, size, bevel, bounds):
    """Cut one rectangular seat out of the upper panel, keeping its grain."""
    left, right, back, front = bounds
    def cut(mat, points, uv):
        if not all(p[Y] == at[Y]+size[Y]/2 for p in points):
            emit(mat, points, uv)
            return
        a, b = extent(points)[X]
        c, d = extent(points)[Z]
        assert a < left < right < b and c < back < front < d
        for x0, x1, z0, z1 in ((a, left, c, d), (right, b, c, d),
                               (left, right, c, back), (left, right, front, d)):
            patch, coords = [], []
            for x, y, z in points:
                u, v = x0 if x == a else x1, z0 if z == c else z1
                patch.append((u, y, v))
                weights = [((u-a if px == b else b-u)/(b-a)) *
                           ((v-c if pz == d else d-v)/(d-c)) for px, _, pz in points]
                coords.append(tuple(sum(w*t for w, t in zip(weights, axis)) for axis in zip(*uv)))
            emit(mat, patch, coords)
    board(cut, material, at, size, bevel)


def counterweight_tray(e):
    # The slab and the bearing faces are both at 45 mm. Rout the
    # finger grooves down into the oak around each rubber insert.
    for left, x, right, radius in ((9.31, 9.42, 9.53, .078), (9.53, 9.64, 9.74, .078),
                                   (9.74, 9.84, 9.93, .066), (9.93, 10.02, 10.09, .055)):
        def panel(mat, points):
            uv = [(.4+(z-.85)/tile["oak"], .5+(u-9.7)/tile["oak"]) for u, y, z in points]
            face(e, mat, [(u-8.6, y-.005, z+.7) for u, y, z in points], (0, 1, 0), uv)

        # Include the four corners in the outer loop to meet the adjacent cells exactly.
        corners = [(left, .732), (right, .732), (right, .968), (left, .968)]
        edge, angles = [], []
        for (u, v), (a, b) in pairwise(corners+corners[:1]):
            for j in range(16):
                px, pz = u+(a-u)*j/16, v+(b-v)*j/16
                edge.append((px, .045, pz))
                angles.append(atan2(pz-.85, px-x))
        for mat, delta, y in (("oak", .012, .045), ("brass", .009, .045),
                              ("walnut", .005, .038), ("rubber", 0, .045)):
            ring = [(x+(radius+delta)*cos(a), y, .85+(radius+delta)*sin(a)) for a in angles]
            for j in range(len(edge)):
                panel(mat, [edge[j-1], edge[j], ring[j], ring[j-1]])
            edge = ring
        panel("rubber", ring)


def shed():
    # Print the labels first, then the mats, then the slab. trim_contacts
    # cuts the earlier faces out of the later ones, leaving one flush plane.
    with solid((8.6, .005, -.7)) as e:
        for x, z, sign, name, w, d in (
            (7.40, -1.65, 1, "DOB BASE", .87, .94),
            (8.35, -1.85, 1, "EQ MOUNT", .78, .94),
            (8.55, .95, -1, "TRIPOD", 1.02, 1.045),
        ):
            def up(mat, vertices, uv):
                e(mat, [(x-8.6+sign*u, .04, z+.7-sign*v) for u, v, _ in vertices], uv)
            print_face(up, "labels", (0, .09-d/2, 0), .48, .08, bay_tag(name))
            print_face(up, "labels", ZERO, w, d, (777, 313, 1015, 551))
        inlaid_top(e, "slab", ZERO, (5.2, .08, 5), .006,
                   (9.31-8.6, 10.09-8.6, .732+.7, .968+.7))
        counterweight_tray(e)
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
    block("oak", (6.158, 1.12, 1.22), (.184, .026, .74), .004)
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


def case_tag(row, col):
    x, y = 8+col*200, 596+row*60
    return x, y, x+190, y+46


def top_label(emit, at, width, rect):
    # From the aisle +X is up the page and +Z is to the right.
    def up(mat, vertices, uv):
        emit(mat, [add(at, (v, h, u)) for u, v, h in vertices], uv)
    u, v, r, b = rect
    print_face(up, "labels", ZERO, width, width*(b-v)/(r-u), rect)


def insert():
    # Keep a continuous seat under every well. Shallow filter sockets
    # leave 5 mm of the knurled rim proud of the foam.
    floor, top = .951, .983
    block("well", (10.455, .939, -1.95), (.69, .024, 1.08), .004)
    for row, (left, x, right, wells) in enumerate(CASE_ROWS):
        lo = -2.49
        for col, (name, z, hi, r) in enumerate(wells):
            # Finger scallops in the middle, then straight shoulders
            # and round ends. Keep the finder shoe and barrel centred.
            barrel = .130 if name == "8×50 FINDER" else 0
            profile = [(0, r+.016), (.38*r, r+.012), (.65*r, r)]
            if barrel:
                profile.append((barrel, r))
            if name in ("32mm", "9mm"):
                # Clear the 50 mm pickup grip even at the corners of
                # the conservative collision volumes around the lip.
                profile.extend(((r, r), (.049, .034), (.053, .019), (.055, 0)))
            else:
                profile.extend((barrel+r*sin(a), r*cos(a)) for a in (.80, 1.02, 1.29, pi/2))
            curve = [(-u, v) for u, v in profile[:0:-1]]+profile
            start, end = z+curve[0][0], z+curve[-1][0]
            assert lo < start and end < hi, name
            for a, b in ((lo, start), (end, hi)):
                block("foam", ((left+right)/2, (floor+top)/2, (a+b)/2),
                      (right-left, top-floor, b-a))
            for sign, outer in ((-1, left), (1, right)):
                # Split off the two tips so the shoulder colliders leave
                # the complete pickup envelope open, including its corners.
                edge = 4 if barrel else 3
                for section in (curve[:edge+1], curve[edge:-edge], curve[-edge-1:]):
                    with solid() as e:
                        def panel(mat, points, normal):
                            uv = [((u-10)/.27, (v+2+y-top)/.27) for u, y, v in points]
                            face(e, mat, points, normal, uv)
                        for (a, m), (b, n) in pairwise(section):
                            p, q = (x+sign*m, top, z+a), (x+sign*n, top, z+b)
                            panel("foam", [(outer, top, z+a), p, q, (outer, top, z+b)], (0, 1, 0))
                            panel("well", [p, q, (q[0], floor, q[2]), (p[0], floor, p[2])], (-sign, 0, 0))
                            if outer in (10.11, 10.80):
                                panel("foam", [(outer, top, z+a), (outer, top, z+b),
                                               (outer, floor, z+b), (outer, floor, z+a)], (sign, 0, 0))
            if name in ("MOON ND25", "UHC"):
                with solid((x, .964, z), form="CYLINDER") as e:
                    drum(e, "well", ZERO, .022, .026, sides=32)
            width = .162 if len(name) > 7 else .112
            with solid((x-(.118 if barrel else .081), top, z)) as e:
                board(e, "rubber", (0, .001, 0), (width*.25+.006, .002, width+.008))
                top_label(e, (0, .0035, 0), width, case_tag(row, col))
            lo = hi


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
    block("oak", (10.55, .236, -.7), (.805, .049, 3.28), .004)
    for z in (-1.92, .52):
        with solid((10.56, .455, z)) as e:
            board(e, "paint", ZERO, (.68, .39, .72), .006)
            for y in (-.093, .093):
                board(e, "walnut", (-.351, y, 0), (.032, .173, .67), .003)
                board(e, "brass", (-.38, y, 0), (.042, .032, .194), .006)
    # Stop the front pad just behind the dust cap at z = -1.264.
    # Both pads bear on the 121.5 mm radius end rings.
    for z in (-1.231, -.147):
        with solid((10.43, top, z)) as e:
            board(e, "walnut", (0, .05, 0), (.3, .1, .062), .005)
            board(e, "rubber", (0, .11, 0), (.3, .02, .062), .003)
        for s in SIGNS:
            block("rubber", (10.43+s*.12, top+.14, z), (.052, .04, .062), .004)
    # Latches and handle sit below the foam for an unobstructed reach.
    with solid((10.475, top, -1.95)) as e:
        board(e, "rubber", (0, .034, 0), (.752, .068, 1.126), .01)
        board(e, "steel", (0, .066, 0), (.758, .009, 1.132), .002)
        for s in SIGNS:
            board(e, "iron", (-.387, .042, s*.34), (.032, .052, .089), .004)
            board(e, "steel", (-.406, .049, s*.34), (.01, .041, .048), .002)
            board(e, "iron", (-.387, .036, s*.115), (.044, .032, .026))
        drum(e, "rubber", (-.408, .036, 0), .015, .247, Z)
    # The lid's inner foam and aluminium rails all lie in its own rotated frame.
    with solid((10.84, top+.07, -1.95), Z, -.195) as e:
        board(e, "iron", (0, .36, 0), (.058, .72, 1.126), .016)
        board(e, "foam", (-.033, .36, 0), (.021, .665, 1.06), .004)
        for s in SIGNS:
            board(e, "steel", (-.029, .36, s*.55), (.023, .704, .021), .004)
            drum(e, "steel", (0, 0, s*.366), .022, .142, Z)
        for i in range(21):
            board(e, "foam", (-.047, .36, (i-10)*.05), (.015, .62, .036), .007)
    insert()
    for x in (6.85, 7.68):
        with solid((x, .045, -2.594)) as e:
            for j in range(4):
                board(e, "cedar", (0, .059+j*.118, 0), (.676, .115, .65), .003)
            for s, t in product(SIGNS, repeat=2):
                board(e, "oak", (s*.327, .238, t*.319), (.061, .476, .061), .004)
                for y in (.053, .42):
                    drum(e, "iron", (s*.327, y, t*.35), .009, .005, Z, 8)
            if x == 6.85:
                # Inset the felt flush at y=.567. Leave the two walnut
                # tables and the full lift envelope over each unchanged.
                inlaid_top(e, "walnut", (0, .499, 0), (.72, .046, .705), .005,
                           (.108, .352, -.14, .14))
                inlaid_top(e, "oak", (.23, .515, 0), (.244, .014, .28), 0,
                           (.119, .341, -.129, .129))
                board(e, "well", (.23, .518, 0), (.222, .008, .258))
                board(e, "brass", (.18, .414, .328), (.224, .05, .006), .002)
                print_face(e, "labels", (.18, .414, .332), .206, .036, bay_tag("HARMONIC"))
            else:
                board(e, "walnut", (0, .499, 0), (.72, .046, .705), .005)
                print_face(e, "labels", (0, .296, .327), .256, .044, bay_tag("ALT-AZ"))


def storage():
    # Keep the shaft tip on the mat. Padded cheeks guide the head
    # while leaving the 180 mm lift envelope open down to the slab.
    for side in SIGNS:
        with solid((8.35+side*.108, .045, -1.85)) as e:
            board(e, "walnut", (0, .073, 0), (.022, .146, .20), .003)
            board(e, "rubber", (-side*.013, .119, 0), (.004, .05, .194), .001)

    # The small accessories face the aisle. Keep the collimator's
    # bare spot at (10.22, .66) between the camera and refractor.
    for x, z, w, d, name in (
        (10.40, .15, .24, .19, "RED-DOT"),
        (10.40, .37, .24, .19, "90° DIAGONAL"),
        (10.40, .59, .24, .19, "CMOS CAMERA"),
        (10.75, .37, .42, .42, "BAHTINOV MASK"),
        (10.52, .93, .92, .32, "LARKSPUR 80"),
    ):
        with solid((x, .8565, z)) as e:
            board(e, "rubber", (0, .00125, 0), (w, .0025, d), .001)
            top_label(e, (.04-w/2, .0025, 0), min(.24, d-.02), bay_tag(name))

    # Opposed stops retain each original side rail's envelope. Keep
    # the entire disc and clamp screw path between their inside faces.
    for x in (9.45, 9.69):
        with solid((x, .045, .85)) as e:
            for sign in SIGNS:
                board(e, "oak", (0, .027, sign*.106), (.026, .054, .024), .003)
                board(e, "rubber", (0, .028, sign*.092), (.022, .046, .004), .001)
    block("oak", (9.57, .072, .982), (.266, .054, .028), .004)

    # Two continuous wall cleats. Dovetails bear on the arms at
    # y = 1.257. The labels sit on the aisle edge below each rail.
    for y in (1.18, 1.82):
        block("cedar", (8.80, y, 1.645), (2.58, .082, .03), .003)
    for x, name, offsets, depth in (
        (8.055, "BURROW 127", (-.105, .105), .246),
        (9.546, "MERIDIAN 8", (-.151, .138), .32),
    ):
        for offset in offsets:
            with solid((x+offset, 1.257, 1.63)) as e:
                board(e, "walnut", (0, -.089, -.019), (.068, .166, .038), .004)
                board(e, "oak", (0, -.051, -depth/2-.038), (.064, .078, depth), .004)
                board(e, "rubber", (0, -.006, -depth/2-.038), (.06, .012, depth-.012), .002)
        with solid((x, 1.206, 1.582-depth), Y, pi) as e:
            board(e, "walnut", ZERO, (.38, .076, .02), .004)
            print_face(e, "labels", (0, 0, .012), .288, .049, bay_tag(name))
            for side in SIGNS:
                drum(e, "brass", (side*.165, 0, .012), .007, .004, Z, 12)

    # Keep the framed optics reference above the south end of the bench.
    for x in (10.49, 10.88):
        block("cedar", (x, 1.801, 1.70), (.04, .474, .08))
    with solid((10.686, 1.801, 1.646), Y, pi) as e:
        board(e, "walnut", ZERO, (.676, .665, .028), .006)
        print_face(e, "labels", (0, 0, .015), .636, .625, (3, 3, 509, 501))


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
            # Inset the side caps where the two railings meet.
            board(e, "cedar", (t, 1.026, 0), (.128, .039, .122 if angle else .128), .006)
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
    # Preserve the original wood grain and book spacing across shed edits.
    rng.seed(41)
    rng.getrandbits(4936 * 32)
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


# Fan backs and sloping seats face the campfire.
ADIRONDACKS = [(x, z, atan2(-5.24-x, -.91-z)) for x, z in ((-6.48, -2.37), (-6.81, .06))]


def garden():
    for x, z, yaw in ADIRONDACKS:
        with solid((x, 0, z), Y, yaw) as e:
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
            # Step adjoining facets by more than the packed plane tolerance.
            root = rotate((rng.uniform(.09, .32), .094+i*.00027, 0), Y, a)
            for j in range(3):
                p = add(root, rotate((.036*j, .0014*j, 0), Y, a))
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


# Append small painted surfaces directly to an existing DAS1 mesh. This
# preserves the scanned atlases and unrelated geometry byte for byte.
CORNER = struct.Struct("<3f6h8B8x")


def painted(faces, paint):
    """Triangulate Y-up polygons with smooth normals and a per-vertex finish."""
    triangles = [q for face in faces for b, c in pairwise(face[1:]) for q in (face[0], b, c)]
    out = bytearray()
    for point, (nx, ny, nz) in zip(triangles, smooth_normals([p[:3] for p in triangles])):
        x, y, z, u, v = point[:5]
        out.extend(CORNER.pack(-x, y, -z, round(-32767*nx), round(32767*ny), round(-32767*nz), 0,
                               round(8191.75*u), round(8191.75*v), *paint(point)))
    return out


def skyline():
    # Periodic value noise. A wide saddle can carry several crags without
    # repeating the same sawtooth all the way around the sky.
    roll = Random(6516)
    layers = bytearray()
    for tier, (radius, count, rgb, mist) in enumerate([
            (86, 3072, (29, 46, 51), (50, 69, 85)),
            (90, 1024, (62, 82, 115), (114, 138, 163)),
            (94, 1536, (104, 117, 168), (171, 185, 211))]):
        bands = [[roll.uniform(-1, 1) for _ in range(n)] for n in (14, 37, 85, 177, 409)]
        profile = []
        for i in range(count):
            def sample(values):
                u = i*len(values)/count
                k = int(u)
                return values[k-1]*(1-u+k) + values[k]*(u-k)

            a = tau*i/count
            broad, spur, crag, ledge, grit = map(sample, bands)
            folds = .68*spur+.48*crag+.34*ledge+.21*grit
            if tier == 0:
                # Small stands with uneven leaders and gaps at the saddles.
                h = 4.85 + .73*broad + folds + roll.uniform(-.19, .21)
                if roll.random() < .27+.16*spur:
                    h += roll.uniform(.25, 1.28)
            elif tier == 1:
                h = 8.24 + 1.22*broad + folds + .52*sin(7*a) + .16*sin(113*a)
            else:
                tooth = 1-abs(sin(11*a+.75*sin(5*a)+.34*spur))
                h = 11.22 + 1.58*broad + 2.78*tooth + 1.58*folds
                h += .29*sin(67*a+2*spur)+.18*cos(157*a)+roll.uniform(-.13, .13)
            # Keep the original meridian dip and the mast sightline.
            h = 1.6 + (h-1.6)*(1-.18*sin(a)**10)*(1-.62*max(0, cos(a-2.07))**12)
            # Cool air pools against the foot of each ridge. Vary the
            # height of the haze independently of the angular crest.
            profile.append([(radius*cos(a), y, radius*sin(a), haze, spur)
                            for y, haze in ((-8, 1), (.54*h+.56*broad, .78), (h, .04))])

        def tint(p):
            haze, spur = p[3:]
            shade = 1+.075*spur
            color = [round(shade*(c+(m-c)*haze)) for c, m in zip(rgb, mist)]
            return (*color, 255, 255, 0, (0, 2, 4)[tier], 0)

        faces = [[*profile[i][j:j+2], *reversed(profile[i-1][j:j+2])]
                 for i in range(count) for j in range(2)]
        layers.extend(painted(faces, tint))
    return layers


def paving(edge, height):
    """Set out eight staggered courses on the original continuous contact plane.

    Sample individual stones between the joints in the 512-unit scan.
    Roll the shading normals into the mortar without cutting grooves under
    tripod feet. The inset varies slightly at every weathered corner.
    """
    roll = Random(813)
    mesh = bytearray()
    starts = (64, 145, 54, 24)
    for row in range(8):
        pitch = edge/3
        cuts = [-edge] + [-edge+pitch*(i+(.5 if row%2 else 1))
                          for i in range(6 if row%2 else 5)] + [edge]
        for left, right in pairwise(cuts):
            bottom = edge*(row/4-1)
            top = bottom+edge/4
            scan = roll.randrange(4)
            u0 = starts[scan]/512 + roll.randrange(3)/3
            tone = roll.randrange(216, 256)
            cool = roll.randrange(-12, 14)
            rough = roll.randrange(161, 234)
            corners = []
            for x, z, sx, sz in [(left, bottom, 1, 1), (left, top, 1, -1),
                                 (right, top, -1, -1), (right, bottom, -1, 1)]:
                rim = roll.uniform(.014, .023)
                ring = []
                for inset, shade, slope, finish in [(0, .49, 0, 255), (.006, .67, .29, 243),
                                                     (rim, 1, 0, rough)]:
                    px, pz = x+sx*inset, z+sz*inset
                    u = u0+.024+.286*(px-left)/pitch
                    v = scan/4+.024+.202*(pz-bottom)/(top-bottom)
                    light = shade*roll.uniform(.95, 1.04)
                    rgb = [min(255, round(light*c)) for c in (tone-cool, tone, tone+cool)]
                    ring.append(CORNER.pack(-px, height, -pz, round(sx*slope*32767),
                                            round((1-2*slope*slope)**.5*32767), round(sz*slope*32767),
                                            0, round(u*8191.75), round(v*8191.75), *rgb,
                                            255, finish, 0, 0, 66))
                corners.append(ring)
            def quad(a, b, c, d):
                mesh.extend(a+b+c+a+c+d)
            for i, ring in enumerate(corners):
                prev = corners[i-1]
                for j in (0, 1):
                    quad(prev[j], ring[j], ring[j+1], prev[j+1])
            quad(*(r[-1] for r in corners))
    return mesh


def exterior_hardware():
    fittings = Details()
    iron = fittings.emit((50, 57, 63, 255, 94, 178, 0, 0))
    brass = fittings.emit((213, 157, 89, 255, 84, 201, 0, 0))
    for x in (-2.31, .36):
        fittings.origin = (x, 2.26, -9.7)
        # Rolled rims, cage rails and a brass bead on the spun bonnet.
        for side in SIGNS:
            turned(iron, "cream", ZERO, [(side*.114-.005, .104), (side*.114, .109),
                                         (side*.114+.005, .104)], 24)
            for t in SIGNS:
                for y in (-.09, .09):
                    drum(brass, "cream", (.062*side, y, .062*t), .012, .018, sides=10)
        turned(brass, "cream", ZERO, [(.141, .114), (.145, .115), (.148, .108)], 24)
        turned(brass, "cream", ZERO, [(.205, .049), (.21, .05), (.217, .038)], 20)
        # An open iron hoop leaves the switchable glass visible.
        turned(iron, "cream", ZERO, [(-.048, .090), (-.039, .090), (-.039, .084),
                                      (-.048, .084), (-.048, .090)], 24)
    # Square-neck carriage bolts through the two braces of each fan
    # back, just proud of the existing 36 mm slats.
    for x, z, yaw in ADIRONDACKS:
        fittings.origin = (x, 0, z)
        fittings.yaw = yaw
        for k in range(-3, 4):
            for y in (.324, .784):
                depth = -.208-(y-.254)*.408+.005*k*k+.021
                drum(iron, "cream", (k*.082, y, depth), .008, .006, Z, 10)
    return fittings.mesh()


def weather(name, face):
    """Tint only exposed faces. Positions, UVs and hardware pivots stay intact."""
    slot = face[31]
    if slot not in (65, 68, 69, 70, 71):
        return face
    points = list(CORNER.iter_unpack(face))
    x, y, z = (sign*sum(p[k] for p in points)/3 for k, sign in enumerate((-1, 1, -1)))
    # Mix warm heartwood and cooler, silvered boards across each run.
    if slot == 65 and y < .04 and -6 < z < 2.31 and -2.31 < x < 6:
        if max(abs(x), abs(z)) < 2.31:
            along = z if abs(x) > 2.1 else x
            index = round(along/(4.6/7 if abs(x) > 2.1 else .6))
            phase = index*4.2 + (1 if x > 2.1 or z > 2.1 else 0)
            level = .035
        else:
            phase = 2.5*round((x-3.37)/.74) if x > 2.31 else 2.5*round((z+2.74)/.735)
            level = .020
        light = .89+.085*sin(phase)
        color = (light+.05, light, light-.045*cos(phase))
        rough = 204+29*cos(phase)
        def exposure(p):
            return .53+.47*max(0, min(1, (p[Y]-level+.012)/.012))
    elif slot == 68 and face[24] == 162 and -10.005 < z < -9.96:
        # Narrow contact shadows under the lap of each board.
        color, rough = (1, 1, 1), 216
        def exposure(p):
            return .74 if p[Y] % .175 > .16 else 1
    elif name.startswith("shed_door"):
        phase = round((x+.039)*7/.935-.5)*2.4
        color = (1+.14*cos(phase), 1+.09*sin(phase), 1+.11*sin(phase))
        rough = 173+19*sin(phase)
        def exposure(p):
            return .78+.22*min(1, p[Y]/.48)
    elif slot in (69, 70, 71):
        if -6.05 < x < 4.49 and -9.99 < z < -6 and y < 1.5:
            phase = round((z+8.2)/.15+11.5)*2.4 + round((x+.8)/2.6+1.5)*4.7
        elif (abs(x) > 12.38 or z > 13.9 or abs(z+11) < .18) and y < 1.9:
            phase = round((z if abs(x) > 12.38 else x)/.145)*2.4
        elif -7.6 < x < -5.83 and -3.2 < z < .86 and y < 1.1:
            cx, cz, yaw = ADIRONDACKS[int(z > -1)]
            across, _, along = rotate((x-cx, 0, z-cz), Y, -yaw)
            # Give each slat one finish across both of its triangles.
            if abs(across) > .26:
                phase = 1 if across > 0 else 4
            elif along < -.18:
                phase = round(across/.082)*2.4
            else:
                phase = round((.309-along)/.078)*2.4
        elif slot == 70 and -9.74 < z < -9.66 and 3 < y < 3.18:
            phase = 4
        elif slot == 69 and face[24] == 90 and 5.96 < x < 11.21 and -3.24 < z < 1.84:
            # Painted battens outside the shed only.
            phase = round((z if x < 6 else x)/.30)*2.4
        else:
            return face
        color = (1+.08*sin(phase), .92+.135*sin(phase), .87+.16*sin(phase))
        rough = 194+29*cos(phase)
        def exposure(p):
            if y > 3:  # Dark reveal under the gutter.
                return .58 if p[Y] > 3.1 else .93
            return .72+.28*min(1, max(0, p[Y]/.33))
    else:
        return face
    out = bytearray(face)
    for i, p in enumerate(points):
        at = i*CORNER.size
        out[at+24:at+27] = bytes(min(255, round(c*f*exposure(p))) for c, f in zip(p[9:12], color))
        out[at+28] = round(rough)
    return out


def wall_keepsakes():
    # Recess the backing within two stud bays. Nothing crosses the
    # existing inner wall plane (z = 1.740) or extends over a rack.
    with solid((7.21, 1.69, 1.747), Y, pi, form=None, batch_name="pins") as e:
        board(e, "cream", ZERO, (.464, .35, .004), .001)
        print_face(e, "skyprint", (0, 0, .003), .435, .315, (16, 104, 1008, 818))
        for x in (-.196, .196):
            drum(e, "brass", (x, .145, .005), .009, .004, Z, 12)
        # A field slip tucked under the right corner.
        print_face(e, "paper", (.145, -.182, .005), .137, .178, (3, 694, 253, 1020))
        drum(e, "wine", (.15, -.112, .006), .008, .002, Z, 10)
    with solid((6.54, 1.78, 1.749), Y, pi, form=None, batch_name="pins") as e:
        # Four runs of black flex, tied at the peg with a leather keeper.
        for j in range(4):
            def cable(a, b):
                r = .147 + j*.0105 + .004*sin(3*a+j*.21) + .0048*cos(b)
                return (r*cos(a)+.012*sin(2*a), r*1.25*sin(a), .0048*sin(b))
            for i in range(48):
                a, c = tau*i/48, tau*(i+1)/48
                for k in range(6):
                    b, d = tau*k/6, tau*(k+1)/6
                    e("rubber", [cable(a, b), cable(c, b), cable(c, d), cable(a, d)], [(0, 0)]*4)
        board(e, "wine", (0, .20, .005), (.042, .074, .003), .001)
        drum(e, "brass", (0, .221, .0075), .007, .002, Z, 12)
    out = bytearray()
    for mat, faces in batches.pop("pins").items():
        texture, tint, rough, metal, _ = materials[mat]
        rgb = [round(255*c**(1/2.2)) for c in tint]
        slot = {"paper": 78, "skyprint": 79}.get(texture, 0)
        out.extend(painted(faces, lambda p: (*rgb, 255, round(rough*255), round(metal*255), 0, slot)))
    return out


def worn_slab(rim, roll):
    """Keep the eight contact points. Chip inward between them, down into the grass."""
    cx = sum(x for x, z in rim)/8
    cz = sum(z for x, z in rim)/8
    rim = sorted(rim, key=lambda p: atan2(p[1]-cz, p[0]-cx), reverse=True)
    offset = roll.random(), roll.random()
    tint = roll.randrange(204, 246)
    warmth = roll.randrange(-16, 17)
    rough = roll.randrange(176, 224)
    faces, tufts = [], bytearray()

    def stone(x, y, z, light):
        u, v = offset
        return x, y, z, u+(x-cx+y)/1.2, v+(z-cz+y)/1.2, light

    crest = stone(cx, .020, cz, 1)
    rings = []
    for i, (x, z) in enumerate(rim):
        nx, nz = rim[(i+1) % len(rim)]
        dx, dz = nx-x, nz-z
        length = hypot(dx, dz)
        count = max(2, round(length/.091))
        for j in range(count):
            t = (j+roll.uniform(-.31, .31))/count if j else 0
            a, b = x+t*dx, z+t*dz
            # Shallow flaking along most edges, occasional deeper spalls.
            chip = (.004+.063*roll.random()**3)*min(1, length/.26) if j else roll.uniform(.014, .055)
            wear = roll.uniform(.018, .061)
            light = roll.uniform(.83, 1)-chip*2
            def inset(amount, y, shade):
                return stone(a+(cx-a)*amount, y, b+(cz-b)*amount, shade)
            rings.append([inset(chip if j else 0, -.012, .38), inset(chip, .004, .51),
                          inset(chip+wear, .020, light), inset(chip+wear+.09, .020, .99)])
            if not j or chip < .022 or roll.random() < .16:
                continue
            # Short blades root in the recess and lean across the bevel.
            # Stay between the original rim and the new edge, below the tread.
            blades = roll.randint(4, 7)
            for k in range(blades):
                s = (k+.5-blades*.5+roll.uniform(-.08, .08))*.010/length
                def blade(along, inward, y, tone):
                    px = a+dx*along+(cx-a)*inward
                    pz = b+dz*along+(cz-b)*inward
                    rgb = [round(tone*c) for c in (108, 145, 71)]
                    return CORNER.pack(-px, y, -pz, 0, 32767, 0, 0, 0, 0, *rgb, 255, 218, 0, 0, 0)
                left = blade(s-.0038/length, .008, -.002, .39)
                right = blade(s+.0038/length, .008, -.002, .44)
                tip = blade(s+roll.uniform(-.007, .007)/length, roll.uniform(.011, chip),
                            roll.uniform(.011, .020), roll.uniform(.78, 1.18))
                tufts.extend(left+right+tip+right+left+tip)
    for i, ring in enumerate(rings):
        prev = rings[i-1]
        for j in range(3):
            faces.append([prev[j], ring[j], ring[j+1], prev[j+1]])
        faces.append([prev[-1], ring[-1], crest])

    def paint(p):
        rgb = [min(255, round(p[5]*v)) for v in (tint+warmth, tint, tint-warmth)]
        return (*rgb, 255, rough, 0, 0, 65)
    return painted(faces, paint)+tufts


def paths(data):
    # Recover the actual packed footprint, including the rotation of each slab.
    rims = defaultdict(set)
    result = bytearray()
    size = 3*CORNER.size
    for i in range(0, len(data), size):
        face = data[i:i+size]
        if face[31] == 64:
            points = list(CORNER.iter_unpack(face))
            # Refine both triangles of each lawn square near the paths.
            x, z = [(min(p[k] for p in points)+max(p[k] for p in points))/-2 for k in (X, Z)]
            if all(abs(p[Y]) < .0001 for p in points) and (
                    1 < x < 7 and -2.6 < z < 1 or -2.6 < x < 1.3 and -7 < z < -1):
                face = lawn_color(points, worn=True)
        elif face[31] == 65:
            points = list(CORNER.iter_unpack(face))
            x, y, z = (-points[0][X], points[0][Y], -points[0][Z])
            if y < .021 and (2.9 < x < 6 and -1.4 < z < 0 or -6 < z < -2.35 and -1.3 < x < .6):
                index = round((x-3.37)/.74) if x > 2.9 else 4+round((-z-2.74)/.735)
                rims[index].update((-p[X], -p[Z]) for p in points if abs(p[Y]-.004) < .0001)
                continue
            # Staining gathers unevenly at the sills of the bordering stones.
            if max(abs(x), abs(z)) < 2.31 and y < .04:
                face = bytearray(face)
                for n, p in enumerate(points):
                    a, _, b = p[:3]
                    wet = (.5+.27*sin(9*a+7*b)+.22*sin(17*b-5*a))
                    stain = wet*max(0, min(1, (max(abs(a), abs(b))-2.15)/.14))
                    at = n*CORNER.size+24
                    face[at:at+3] = bytes(round(c*(1-k*stain)) for c, k in zip(p[9:12], (.34, .21, .38)))
        result.extend(face)
    assert sorted(rims) == list(range(9)) and all(len(r) == 8 for r in rims.values()), \
        "Supply the original yard with nine eight-cornered stepping stones."
    roll = Random(782)
    for i in sorted(rims):
        result.extend(worn_slab(rims[i], roll))
    return result


def shed_contacts():
    # Local plane coordinates are (along the boards, across them).
    # Centre, full footprint, penumbra and loss of light at the joint.
    floor = [(x, z, .096, .096, .072, .51)
             for x in (10.14, 10.952) for z in (-2.35, .95)]
    floor += [(x, -2.594, .715, .70, .105, .44) for x in (6.85, 7.68)]
    floor += [(x, z, w, d, .032, .29) for x, z, w, d in (
        (7.40, -1.65, .87, .94), (8.35, -1.85, .78, .94),
        (8.55, .95, 1.02, 1.045), (9.70, .85, .78, .236))]
    floor += [(10.56, -.70, .84, 3.37, .31, .25), (7.16, 1.04, .35, .35, .16, .25)]
    floor += [(x, z, .032, .032, .042, .55) for x, z in (
        (6.952, .968), (7.205, .820), (7.115, 1.261), (7.368, 1.109))]
    bench = [(z, 10.43, .062, .30, .042, .42) for z in (-1.231, -.147)]
    bench += [(-1.95, 10.475, 1.126, .752, .057, .43),
              (.37, 10.75, .42, .42, .027, .32), (.93, 10.52, .32, .92, .027, .32)]
    bench += [(z, 10.40, .19, .24, .024, .33) for z in (.15, .37, .59)]
    shelf = [(z, 10.56, .72, .68, .052, .53) for z in (-1.92, .52)]
    shelf += [(-.97, 10.33, .36, .25, .036, .33), (-.42, 10.39, .38, .37, .052, .39)]
    rails = [(x, 1.18, .068, .166, .038, .47) for x in (7.95, 8.16, 9.395, 9.684)]
    north = [(7.75, 1.62, 1.45, .98, .12, .39), (9.37, 1.58, 1.12, 1.12, .12, .39)]
    south = [(8.80, y, 2.58, .082, .087, .42) for y in (1.18, 1.82)]
    south += [(10.686, 1.801, .676, .665, .12, .4), (7.21, 1.69, .464, .35, .048, .41)]
    east = [(-.36, 1.762, 1.084, 1.084, .106, .42), (.635, 1.762, .616, 1.034, .106, .42),
            (-.7, .45, 3.78, .82, .16, .37)]
    west = [(1.22, 1.12, .74, .026, .065, .49), (-2.11, 1.62, .41, .53, .04, .37),
            (-.7, 2.35, .55, .25, .05, .45), (.55, 1.32, .102, .172, .032, .35)]
    for wall in (north, south):
        wall.extend((6.13+i*.82, 1.35, .052, 2.7, .067, .44) for i in range(7))
        wall.append((8.6, .11, 5.04, .134, .09, .35))
    east.extend((-3.08+i*.95, 1.35, .053, 2.7, .067, .44) for i in range(6))
    return dict(floor=floor, bench=bench, shelf=shelf, rail=rails, lip=[], apron=[],
                north=north, south=south, west=west, east=east)


def shed_panel(name, p):
    # Select only the inward-facing, axis-aligned rectangles. The original
    # cutouts around the mats, padded blocks, studs and frames stay open.
    x, y, z = -p[0], p[1], -p[2]
    nx, ny, nz = p[3:6]
    if name == "grounds":
        if p[-1] == 67 and ny == 32767 and abs(y-.045) < .0001:
            return "floor", X, Z
    elif p[-1] == 71:
        if nx == 32767 and abs(x-11.14) < .001:
            return "east", Z, Y
        if nx == -32767 and abs(x-6.066) < .001:
            return "west", Z, Y
        if nz == -32767 and abs(z+3.14) < .001:
            return "north", X, Y
        if nz == 32767 and 1.739 < z < 1.756:
            return "south", X, Y
    elif p[-1] == 69:
        if ny == 32767 and abs(y-.8565) < .0001:
            return "bench", Z, X
        if ny == 32767 and abs(y-.2605) < .0001:
            return "shelf", Z, X
        if nx == 32767 and abs(x-10.014) < .001:
            return "apron", Z, Y
        if nx == 32767 and abs(x-10.1475) < .001:
            return "lip", Z, Y
        if nz == 32767 and abs(z-1.63) < .001:
            return "rail", X, Y


def flush_screw(x, y, corner, emit):
    # Cut the square out of the panel itself. Tarnished brass washer,
    # brushed head and dark drive share the exact support plane.
    def ring(radius, paint):
        result = []
        for i in range(8):
            angle = tau*i/8
            a, b = cos(angle), sin(angle)
            r = radius or .015/max(abs(a), abs(b))
            point = corner(x+r*a, y+r*b)
            if paint:
                point = point[:24]+bytes(paint)+point[32:]
            result.append(point)
        return result

    previous = None
    for radius, color in ((.011, None), (.009, (72, 48, 29, 255, 193, 70, 0, 0)),
                          (.0058, (225, 161, 76, 255, 109, 175, 0, 0)),
                          (.0024, (186, 155, 105, 255, 87, 193, 0, 0))):
        inner = ring(radius, color)
        # Both edges of an annulus take the same metal finish.
        edge = ring(previous, color)
        for i in range(8):
            emit([edge[i-1], edge[i], inner[i], inner[i-1]])
        previous = radius
    emit(ring(.0024, (40, 34, 28, 255, 180, 0, 0, 0)))


def shed_finish(name, data):
    contacts = shed_contacts()
    panels = defaultdict(list)
    out = bytearray()
    for i in range(0, len(data), 3*CORNER.size):
        face = data[i:i+3*CORNER.size]
        if face[31] in (67, 69, 71):
            pts = list(CORNER.iter_unpack(face))
            bounds = tuple(extent([(-p[0], p[1], -p[2]) for p in pts]))
            if 5.99 < bounds[X][0] and bounds[X][1] < 11.21 and -3.21 < bounds[Z][0] and bounds[Z][1] < 1.81:
                panel = shed_panel(name, pts[0])
                if panel and all(shed_panel(name, p) == panel for p in pts):
                    panels[panel, bounds].append(pts)
                    continue
        out.extend(face)

    def cuts(low, high, marks):
        # Avoid slivers within a couple of packed cells of an existing cut.
        result = [low]
        for x in sorted(marks):
            if result[-1]+.002 < x < high-.002:
                result.append(x)
        return result+[high]

    for ((kind, u, v), bounds), pair in panels.items():
        assert len(pair) == 2 and bounds[3-u-v][0] == bounds[3-u-v][1], (kind, bounds)
        p = pair[0][0]
        (left, right), (bottom, top) = bounds[u], bounds[v]
        timber = kind in ("floor", "east", "west", "north", "south")
        pitch = .158 if kind == "floor" else .169
        across = [i*pitch for i in range(-21, 18)] if timber else []
        along = []
        nearby = []
        for a, b, w, d, fade, strength in contacts[kind]:
            if a+w/2+fade < left or a-w/2-fade > right or b+d/2+fade < bottom or b-d/2-fade > top:
                continue
            nearby.append((a, b, w/2, d/2, fade, strength))
            for sign in SIGNS:
                for gap in (0, fade):
                    if not timber:
                        along.append(a+sign*(w/2+gap))
                    across.append(b+sign*(d/2+gap))
        if kind == "floor":
            along.extend([6.08, 6.24, 6.51, 6.94, 7.58, 8.3, 9.4, 11.04, 11.14])
            across.extend([-3.05, -2.92, 1.52, 1.64])
        elif not timber:
            along.extend(i*.15 for i in range(-18, 68))
            if kind in ("apron", "lip", "rail"):
                across.extend([bottom+.009, top-.009])
        screws = []
        if kind == "rail":
            screws = [7.77, 8.59]
            if bottom > 1.7:  # The lower stud is covered by the padded arm.
                screws.append(9.41)
        elif kind == "apron":
            screws = [-2.35, .95]
        centre = (bottom+top)/2
        if screws:
            along = [a for a in along if all(abs(a-x) > .018 for x in screws)]
            along.extend(x+s*.015 for x in screws for s in SIGNS)
            across.extend([centre-.015, centre+.015])
        if kind == "bench":
            # A rubbed patch at the cradle, and short tool tracks on the
            # aisle side of the accessory pads. Keep the thin cuts local.
            along.extend([-.98, -.93, -.80, -.75, -.46, -.38, -.29, .18, .24, .36, .49])
            across.extend([10.06, 10.13, 10.20, 10.24, 10.36, 10.53, 10.68])
            scuffs = [(-.84, 10.372, .077), (-.81, 10.391, .056), (-.54, 10.231, .088),
                      (-.52, 10.241, .063), (.317, 10.158, .048)]
            for a, b, radius in scuffs:
                if left < a < right and bottom < b < top:
                    along.extend([a-radius, a, a+radius])
                    across.extend([b-.0035, b, b+.0035])

        def finish(a, b):
            shade = 1.
            for x, y, w, d, fade, strength in nearby:
                distance = hypot(max(0, abs(a-x)-w), max(0, abs(b-y)-d))
                shade *= 1-strength*max(0, 1-distance/fade)**2
            if timber:
                if kind == "floor":
                    trail = max(0, 1-abs(b+.71+.095*sin(a*7))/.93)
                    traffic = trail*max(0, 1-(a-6)/2.1)
                    shade *= 1-.27*traffic
                    shade *= .62+.38*min(1, max(0, min(b+3.04, 1.64-b, 11.14-a)/.135))
                else:
                    traffic = 0
                    shade *= .76+.24*min(1, max(0, min(b, 2.7-b)/.28))
                # Pick one of twelve scanned deck boards including its
                # own knots and nail stains. Match seams across stud bays.
                uv = (shift+direction*(a-4)/2.07, (row+(b/pitch-board_id)) / 12)
                color = (light, light-warm, light-1.55*warm)
                return uv, color, shade, rough-24*traffic, 71
            wear = 0
            if kind in ("apron", "lip", "rail"):
                wear = max(0, 1-min(b-bottom, top-b)/.009)
                for x in screws:
                    shade *= 1-.38*max(0, 1-hypot(a-x, b-centre)/.03)
            if kind in ("bench", "shelf"):
                front = 10.022 if kind == "bench" else 10.1515
                wear = max(0, 1-(b-front)/.034)
            if kind == "bench":
                stain = max(0, 1-hypot((a+.85)/.25, (b-10.39)/.23))
                stain += .64*max(0, 1-hypot((a-.32)/.32, (b-10.19)/.106))
                shade *= 1-.25*stain
                for x, y, radius in scuffs:
                    mark = max(0, 1-abs(a-x)/radius-abs(b-y)/.0035)
                    shade *= 1-.33*mark
                wear += .48*max(0, 1-hypot((a+.39)/.21, (b-10.21)/.11))
            wear *= .58+.33*sin(a*13)+.09*cos(47*a)
            uv = ((b-10 if v == X else b)/1.25, (a-9 if u == X else a)/1.25)
            return uv, (.91+.09*wear, .85+.15*wear, .76+.22*wear), shade, 248-64*wear, 69

        def corner(a, b):
            xyz = [p[0], p[1], p[2]]
            xyz[u], xyz[v] = -a, b if v == Y else -b
            uv, color, shade, roughness, slot = finish(a, b)
            return CORNER.pack(*xyz, *p[3:7], *(round(x*8191.75) for x in uv),
                               *(min(255, round(255*c*shade)) for c in color), 255, round(roughness), 0, 0, slot)

        # Match the source winding in this two-dimensional projection.
        a, b, c = pair[0]
        reverse = (b[u]-a[u])*(c[v]-a[v]) < (b[v]-a[v])*(c[u]-a[u])
        if v == Y:  # X and Z are negated in the packed mesh.
            reverse = not reverse

        def emit(polygon):
            if reverse:
                polygon.reverse()
            for b, c in pairwise(polygon[1:]):
                out.extend(polygon[0]+b+c)

        for low, high in pairwise(cuts(bottom, top, across)):
            board_id = int(((low+high)/2)//pitch)
            roll = Random(103*sum(map(ord, kind))+board_id)
            row, shift, direction = roll.randrange(12), roll.random()-.5, roll.choice(SIGNS)
            light, warm, rough = roll.uniform(.85, 1), roll.uniform(-.012, .055), roll.randint(202, 255)
            # Limit each contact's subdivisions to the affected rows.
            marks = along.copy()
            if timber:
                for x, y, w, d, fade, _ in nearby:
                    if low <= y+d+fade and high >= y-d-fade:
                        marks.extend(x+s*(w+gap) for s in SIGNS for gap in (0, fade))
            for start, stop in pairwise(cuts(left, right, marks)):
                if low < centre < high and any(start < x < stop for x in screws):
                    assert abs(stop-start-.03) < 1e-6 and abs(high-low-.03) < 1e-6
                    flush_screw((start+stop)/2, centre, corner, emit)
                else:
                    emit([corner(a, b) for a, b in ((start, low), (stop, low), (stop, high), (start, high))])
    assert panels, f"No original shed panels in {name}. Supply the pre-shed pack."
    print(name, len(panels), "shed panels,", (len(out)-len(data))//120, "extra triangles")
    return out


def yard_finish(source, out, mode="--finish"):
    """Refinish the original architecture without rebaking shared solids."""
    import gzip
    import house_props
    out.mkdir(parents=True, exist_ok=True)
    tool = house_props.contact_tool(out)
    original = gzip.decompress(source.read_bytes())
    if mode == "--shed":
        names = ["grounds", "joinery"]
        subprocess.run([tool, "extract", *names], cwd=out, input=original, check=True)
        for name in names:
            file = out/(name+"-0.raw")
            file.write_bytes(shed_finish(name, file.read_bytes()))
        raw = subprocess.check_output([tool, "save", *names], cwd=out, input=original)
        (CLIENT/"assets/yard.pack").write_bytes(gzip.compress(raw, compresslevel=9, mtime=0))
        return
    paths_only = mode == "--paths"
    exterior_only = mode == "--exterior"
    names = ["horizon", "joinery", "grounds", "shed_door_l", "shed_door_r"]
    if paths_only:
        names = ["grounds"]
    subprocess.run([tool, "extract", *names], cwd=out, input=original, check=True)
    for name in names:
        file = out/(name+"-0.raw")
        data = file.read_bytes()
        if paths_only:
            file.write_bytes(paths(data))
            continue
        result = bytearray()
        if name == "horizon":
            result.extend(skyline())
        if name == "joinery":
            if not exterior_only:
                result.extend(wall_keepsakes())
            result.extend(exterior_hardware())
        pad = 0
        size = 3*CORNER.size
        for i in range(0, len(data), size):
            face = data[i:i+size]
            x, y, z = struct.unpack_from("<3f", face)
            if name == "horizon" and hypot(x, z) > 80:
                continue
            if not exterior_only and name == "joinery" and face[31] == 71 and abs(z+1.74) < .001:
                points = list(CORNER.iter_unpack(face))
                if all(6.15 < -p[0] < 7.75 and abs(p[2]+1.74) < .001 for p in points):
                    face = b"".join(CORNER.pack(a, b, -1.755, *rest) for a, b, _, *rest in points)
            if not exterior_only and name == "grounds" and face[31] == 64 and face[24] == 198:
                points = list(CORNER.iter_unpack(face))
                if all(abs(p[1]) < .0001 for p in points):
                    face = lawn_color(points)
            if name == "grounds" and face[31] == 66:
                points = list(CORNER.iter_unpack(face))
                if all(p[Y] > .034 for p in points):
                    if not pad:
                        result.extend(paving(abs(x), y))
                    pad += 1
                    continue
            result.extend(weather(name, face) if name != "horizon" else face)
        if name == "grounds":
            assert pad == 2, "Expected the two original paving triangles. Supply the pre-exterior pack."
            result = paths(result)
        file.write_bytes(result)
    if paths_only:
        fixtures = []
    elif exterior_only:
        _, filaments = light_glass(include_shells=False)
        fixtures = [("filaments", filaments)]
    else:
        glass, filaments = light_glass()
        fixtures = [("lamp_strings", glass), ("filaments", filaments),
                    ("shelf_notes", shelf_notes()), ("fridge_bins", door_bins())]
    for name, mesh in fixtures:
        (out/(name+"-0.raw")).write_bytes(mesh)
        names.append(name)
    raw = subprocess.check_output([tool, "save", *names], cwd=out, input=original)
    # Clip coincident detail faces already present in the finished yard.
    # Keep the outer surfaces continuous and the collision layout intact.
    staged = out/"fitted.pack"
    staged.write_bytes(gzip.compress(raw, compresslevel=1, mtime=0))
    clean = house_props.edit_levels(tool, staged, "toy_keys", "toy_vinyl", "stool",
                                    "joinery", "shelf_notes", "fridge_bins")
    (CLIENT/"assets/yard.pack").write_bytes(clean)


def lawn_color(points, worn=False):
    # Subdivide only the scan's large horizontal tiles, interpolating UVs
    # exactly. Three overlapping swaths soften the repeat across the lawn.
    out = bytearray()
    def draw(a, b, c, depth):
        if depth:
            ab, bc, ca = [tuple((u+v)/2 for u, v in zip(m, n)) for m, n in ((a, b), (b, c), (c, a))]
            for tri in ((a, ab, ca), (ab, b, bc), (ca, bc, c), (ab, bc, ca)):
                draw(*tri, depth-1)
        else:
            for x, y, z, *row in (a, b, c):
                if worn:
                    # Scuffed yellow thatch between steps, darker patches
                    # at their shoulders. Fade before the neighbouring tiles.
                    shed = max(abs(x+4.16)-1.63, abs(z-.71)-.4)
                    house = max(abs(z-4.1)-1.75, abs(x-.218*(z-2.74))-.38)
                    fringe = min(shed, house)+.065*sin(16*x+7*z)+.043*cos(9*x-14*z)
                    bare = .67+.16*sin(8*x-9*z)+.12*cos(12*z+6*x)
                    wear = bare*max(0, min(1, 1-fringe/.28))
                    shade = 1-.21*max(0, 1-abs(fringe)/.18)
                    row[6:9] = [shade*(c+(k-c)*wear) for c, k in zip(row[6:9], (219, 199, 138))]
                else:
                    mix = .5+.21*sin(.72*x+.27*z)+.17*cos(.82*z-.35*x)+.12*sin(1.94*x+1.65*z)
                    row[6:9] = [163+61*mix, 216+34*mix, 222-49*mix]
                out.extend(CORNER.pack(x, y, z, *map(round, row)))
    draw(*points, 3)
    return out


class Details:
    """Small untextured fittings in a shared local frame, in metres."""
    def __init__(self, origin=ZERO, yaw=0):
        self.origin, self.yaw = origin, yaw
        self.faces = defaultdict(list)

    def emit(self, paint):
        def surface(_, points, uv):
            self.faces[paint].append([(*add(self.origin, rotate(p, Y, self.yaw)), 0, 0) for p in points])
        return surface

    def box(self, rgb, at, size, bevel=.002, axis=Y, angle=0, rough=165, glow=0):
        board(self.emit((*rgb, 255, rough, 0, glow, 0)), "cream", at, size, bevel, axis, angle)

    def spin(self, rgb, at, rings, rough=60, sides=24):
        turned(self.emit((*rgb, 255, rough, 0, 0, 0)), "cream", at, rings, sides)

    def mesh(self):
        return b"".join(painted(faces, lambda p: paint) for paint, faces in self.faces.items())


def shelf_notes():
    # Front edge of the shelf is x=10.1475, between the drawer pedestals.
    book = Details((10.33, .2605, -.97), -1.37)
    book.box((107, 48, 31), (0, .003, 0), (.362, .006, .242))
    paper = (237, 220, 178)
    for s in SIGNS:
        book.box(paper, (s*.088, .015, 0), (.172, .018, .234), .002, Z, .022*s)
        for j in range(9):
            x = s*.088
            z = -.077+j*.019
            book.box((137, 148, 154), (x, .0242, z), (.142, .0004, .0007), 0, Z, .022*s)
            if j < (7 if s < 0 else 3):
                for k in range(3):
                    dx = -.049 + k*.044
                    book.box((73, 78, 84), (x+dx, .0244+dx*.022*s, z-.005),
                             (.027+.009*sin(j*3+k), .0006, .002), 0, Z, .022*s)
    pencil = Details((10.30, .265, -.717), .26)
    pencil.box((219, 138, 39), ZERO, (.174, .009, .009), .002)
    pencil.box((224, 107, 83), (.095, 0, 0), (.016, .009, .009))
    pencil.box((220, 184, 128), (-.092, 0, 0), (.010, .006, .006))
    pencil.box((49, 43, 39), (-.099, 0, 0), (.004, .003, .003), .001)
    fleece = Details((10.39, .2611, -.42), -.08)
    for j, (x, z) in enumerate([(0, 0), (.012, -.009), (-.006, .006)]):
        y = .023 + j*.044
        fleece.box((66, 98, 104), (x, y, z), (.367, .046, .38), .017, rough=248)
        for stripe in (.108, .129):
            fleece.box((199, 173, 127), (x, y, z+stripe), (.369, .047, .009), .003)
    return book.mesh()+pencil.mesh()+fleece.mesh()


def door_bins():
    # Hinge-local +X faces into the cabinet. Nest in the gaps between
    # shelves, leaving 110 mm behind the gasket for the furthest rail.
    d = Details()
    pearl, trim = (229, 235, 231), (141, 178, 181)
    d.box(pearl, (.005, -.01, .438), (.012, 1.018, .726), .005)
    for y, z, width in [(-.272, .43, .624), (.012, .423, .61), (.294, .35, .454)]:
        d.box(pearl, (.057, y, z), (.096, .012, width), .005)
        d.box(pearl, (.100, y+.033, z), (.010, .060, width), .004)
        d.box(trim, (.100, y+.058, z), (.011, .008, width+.001), .003)
        for side in SIGNS:
            d.box(pearl, (.054, y+.034, z+side*(width-.01)/2), (.087, .064, .010), .004)
    # Low butter keeper with a contrasting pull, above the condiments.
    d.box((247, 206, 122), (.055, .353, .33), (.077, .106, .277), .017)
    d.box(pearl, (.055, .411, .33), (.082, .013, .285), .005)
    d.box(trim, (.055, .425, .33), (.035, .018, .077), .008)
    for y, z, height, radius, color, cap in [
            (-.266, .194, .172, .034, (169, 43, 28), (241, 218, 185)),
            (-.266, .28, .164, .037, (233, 160, 31), (154, 47, 27)),
            (-.266, .562, .169, .029, (64, 85, 48), (52, 49, 36)),
            (-.266, .632, .163, .028, (124, 43, 24), (191, 59, 25)),
            (.018, .291, .124, .038, (82, 111, 62), (178, 138, 71)),
            (.018, .413, .158, .034, (241, 208, 135), (52, 102, 124))]:
        at = (.055, y, z)
        neck = height*.69
        d.spin(color, at, [(0, radius*.88), (.005, radius), (neck, radius),
                           (neck+.018, radius*.91), (height-.024, .015), (height, .014)], 42)
        d.spin(cap, at, [(height-.004, .017), (height+.014, .017), (height+.016, .015)], 104)
        d.spin((255, 239, 197), at, [(.046, radius+.001), (neck-.007, radius+.001)], 145)
        d.spin(cap, at, [(neck-.015, radius+.0016), (neck-.011, radius+.0016)], 128)
    return d.mesh()


def bulb_profile():
    # Uniform cubic B-spline in (height, radius) mm. Each span is a
    # cubic Bezier with the same first and second derivatives at joins.
    # Mirror the tip handles and finish parallel to the socket. The
    # three controls at the equator give exactly 39 mm at zero slope.
    controls = [(-149.4, -8), (-150.3, 0), (-149.4, 8), (-147.3, 16),
                (-142.7, 24), (-136, 31), (-129, 35.7), (-121, 38.4),
                (-113, 39.3), (-105, 38.4), (-97, 35.45), (-90, 30),
                (-83, 23.6), (-78, 19.7), (-74, 18), (-70, 18), (-66, 18)]
    for i in range(len(controls)-3):
        # Evaluate the cubic and its analytic tangent together. The old
        # secants straddled unequal intervals near the shoulder.
        steps = 5 if i >= 10 else 3
        for j in range(steps + (i == len(controls)-4)):
            t = j/steps
            sample = []
            for a, b, c, d in zip(*controls[i:i+4]):
                p = (a+4*b+c)/6
                q = (c-a)/2
                r = (a-2*b+c)/2
                s = (d-3*c+3*b-a)/6
                sample.append((p+t*(q+t*(r+t*s)), q+t*(2*r+3*t*s)))
            (h, dh), (radius, dr) = sample
            yield h, radius, dh, dr


def bulb_shell(origin, yaw):
    # Keep the original 64 azimuths at maximum diameter for identical
    # rotated bounds. Double the sampling near the ferrule. The tiny
    # first rings need fewer spokes to stay distinct after quantization
    # across the full 17 m of cable.
    width = cos(pi/10)
    rows = []
    for h, radius, dh, dr in bulb_profile():
        sides = 32 if h < -144 else 64 if h < -83.5 else 128
        ring = []
        for i in range(sides):
            c, s = cos(tau*i/sides), sin(tau*i/sides)
            x, y, z = add(origin, rotate((c*radius*.001, h*.001, s*radius*width*.001), Y, yaw))
            nx, ny, nz = rotate((c*dh, -dr, s*dh/width), Y, yaw)
            scale = 32767/hypot(nx, ny, nz)
            ring.append(CORNER.pack(-x, y, -z, round(-nx*scale), round(ny*scale), round(-nz*scale),
                                    0, 0, 0, 255, 201, 128, 255, 39, 0, 10, 0))
        rows.append(ring)
    shell = bytearray()
    for j, (a, b) in enumerate(pairwise(rows)):
        stride = len(b)//len(a)
        for i in range(len(a)):
            k = stride*i
            if stride == 2:
                # Share the midpoint with the finer ring, leaving no T joins.
                shell.extend(a[i-1]+b[k-2]+b[k-1])
            shell.extend(a[i-1]+b[k-1]+b[k])
            if j:
                shell.extend(a[i-1]+b[k]+a[i])
    return shell


def edison(detail):
    # The brass ferrule is opaque, so it travels with the switchable
    # filament batch. Only the hot wire has non-zero emission.
    brass = detail.emit((206, 150, 78, 255, 79, 203, 0, 0))
    turned(brass, "cream", ZERO, [(-.076, .018), (-.075, .022), (-.074, .023),
                                  (-.067, .023), (-.066, .022)], 36)
    # Two ridges on the black socket and a brass crimp under its lip.
    iron = detail.emit((53, 57, 60, 255, 106, 148, 0, 0))
    turned(iron, "cream", ZERO, [(-.066, .023), (-.061, .029), (-.056, .029),
                                  (-.053, .023), (-.035, .024), (-.031, .027),
                                  (-.026, .027), (-.023, .022)], 14)
    turned(brass, "cream", ZERO, [(-.052, .024), (-.05, .025), (-.046, .024)], 14)
    for side in SIGNS:
        detail.spin((142, 93, 50), (side*.006, -.096, 0), [(0, .001), (.021, .001)], sides=8)
    # Sweep a fine U of tungsten from lead to lead, with a soft toe.
    wire = detail.emit((255, 190, 85, 255, 93, 0, 212, 0))
    path = [(-6, -95), (-8, -105)]
    path.extend((-10*cos(i*pi/16), -121-10*sin(i*pi/16)) for i in range(17))
    path.extend([(8, -105), (6, -95)])
    rings = []
    for j, (x, y) in enumerate(path):
        a, b = path[max(0, j-1)], path[min(len(path)-1, j+1)]
        angle = atan2(b[Y]-a[Y], b[X]-a[X])
        rings.append([((x-.93*sin(angle)*cos(t))*.001, (y+.93*cos(angle)*cos(t))*.001,
                       .00093*sin(t)) for t in (tau*i/8 for i in range(8))])
    for a, b in pairwise(rings):
        for i in range(8):
            wire("cream", [a[i-1], a[i], b[i], b[i-1]], [(0, 0)]*4)


def light_glass(include_shells=True):
    glass, filaments = bytearray(), Details()
    anchors = [(-12.522, 3.26, -.944), (-5.935, 3.23, -6.465), (4.335, 3.23, -6.465), (5.13, 3.12, 1.72)]
    for (a, b), count in zip(pairwise(anchors), (14, 17, 14)):
        for i in range(count):
            t = (i+.5)/count
            sag = .385*(cosh(.9)-cosh(1.8*t-.9)*cosh(.9/count))/(cosh(.9)-1)
            x, y, z = [u+(v-u)*t for u, v in zip(a, b)]
            filaments.origin = (x, y-sag, z)
            filaments.yaw = atan2(a[Z]-b[Z], b[X]-a[X])
            if include_shells:
                glass.extend(bulb_shell(filaments.origin, filaments.yaw))
            edison(filaments)
    return glass, filaments.mesh()


if __name__ == "__main__":
    if sys.argv[1] in ("--finish", "--exterior", "--paths", "--shed"):
        yard_finish(Path(sys.argv[2]), Path(sys.argv[3]).resolve(), sys.argv[1])
        sys.exit()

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
    base = output/"architecture.pack"
    base.write_bytes(packed)
    # Finish against a fresh batch just like the standalone --finish
    # path. The architecture export above orders its batches explicitly.
    batches = defaultdict(lambda: defaultdict(list))
    rng.seed(41)
    yard_finish(base, output)
    yard_finish(CLIENT/"assets/yard.pack", output, "--shed")
    print("Audited yard.pack:", (CLIENT/"assets/yard.pack").stat().st_size, "bytes")
    layout()
