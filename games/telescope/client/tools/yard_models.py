"""Bake the yard, in metres and Y up, from telescope-simulator ba17116.

From the engine root, with Pillow (WebP, FreeType), DejaVu Sans, Z003 Medium Italic and Node:
  taskset -c 0-3 npm install --prefix "$OUT" meshoptimizer@1.1.1
  NODE_PATH="$OUT/node_modules" taskset -c 0-3 python3 games/telescope/client/tools/yard_models.py "$REF" "$OUT"
Append --preview to emit only glTFs. OUT is a scratch folder. Open the
intermediate glTFs together in Blender. Emit triangles directly to preserve metric UV seams and the exact
local frames of the colliders. No modelling tools or decoder needed in-game.

Scans, garden_gnome and metal_stool_02 by Poly Haven (https://polyhaven.com, CC0).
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
from math import atan2, ceil, cos, cosh, hypot, pi, radians, sin, tau
from pathlib import Path
from random import Random

from PIL import Image, ImageDraw, ImageFont

CLIENT = Path(__file__).resolve().parents[1]
SIGNS = (-1, 1)
ZERO = (0, 0, 0)
X, Y, Z = range(3)
rng = Random(41)

# Tile width, in metres. The wood scans have different grain directions.
tile = dict(soil=3.2, pave=2.1, stone=1.2, slab=2.4, plaster=2.6,
            deck=1.9, oak=1.25, walnut=1.22, roof=2)
# Texture, linear tint, roughness factor, metal, emission.
materials = {key: (key, (1, 1, 1), 1, 0, 0) for key in tile}
materials.update({
    "lawn": ("soil", (.38, .65, .39), 1, 0, 0),
    "bed": ("soil", (.34, .23, .15), 1, 0, 0),
    "clapboard": ("plaster", (.37, .46, .48), .9, 0, 0),
    "paint": ("oak", (.10, .32, .29), .84, 0, 0),
    "cedar": ("oak", (.55, .46, .39), 1, 0, 0),
    "iron": (None, (.047, .058, .068), .39, .68, 0),
    "rubber": (None, (.024, .03, .04), .87, 0, 0),
    "foam": ("foam", (1, 1, 1), .98, 0, 0),
    "well": ("foam", (.42, .39, .38), 1, 0, 0),
    "labels": ("labels", (1, 1, 1), .82, 0, 0),
    "plate": (None, (.72, .68, .56), .56, .06, 0),
    "kraft": ("plaster", (.75, .48, .24), .96, 0, 0),
    "clay": ("plaster", (.79, .24, .108), .98, 0, 0),
    "leaf": (None, (.073, .215, .058), .78, 0, 0),
    "sage": (None, (.19, .34, .118), .91, 0, 0),
    "coal": ("oak", (.045, .041, .039), 1, 0, 0),
    "ember": (None, (1, .089, .012), .92, 0, 1.6),
    "pane": (None, (.77, .88, .99), .105, 0, 0),
    "linen": (None, (.68, .54, .38), .93, 0, .22),
    "drape": (None, (.24, .31, .36), .91, 0, .035),
    "room": ("room", (1, 1, 1), .88, 0, .84),
    "shade": (None, (1, .56, .205), .86, 0, 1.45),
    "inlay": ("brush", (1, .66, .26), .36, .88, 0),
    "steel": (None, (.47, .52, .56), .33, .83, 0),
    "brass": (None, (.91, .54, .18), .29, .73, 0),
    "cream": (None, (.72, .68, .56), .56, .06, 0),
    "wine": (None, (.35, .037, .018), .46, .24, 0),
    "glass": (None, (.06, .14, .19), .13, .38, 0),
    "amber": (None, (1, .48, .17), .29, 0, 3),

    "white": (None, (1, .86, .72), .29, 0, 3.5),
    "red": (None, (1, .045, .012), .29, 0, 2.2),
    "beacon": (None, (1, .06, .04), .36, 0, 1.7),
    "ridge": (None, (.017, .027, .044), 1, 0, 0),
    "paper": ("paper", (1, 1, 1), .6, 0, 0),
    "clock": ("paper", (1, 1, 1), .46, 0, 1.4),
    "chart": ("chart", (1, 1, 1), .75, 0, 0),
})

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
def solid(origin=ZERO, axis=Y, angle=0, form="BOX"):
    """One local bounding volume. Group only contiguous layers of trim."""
    points = []

    def emit(material, vertices, uv):
        points.extend(vertices)
        world = [add(origin, rotate(p, axis, angle)) for p in vertices]
        texture = materials[material][0]
        if form is None:
            batch = "horizon"
        elif material in ("white", "red", "plate", "pane"):
            batch = material
        elif texture in ("paper", "chart", "labels"):
            batch = "notes"
        elif texture in ("pave", "soil", "stone", "slab", "plaster"):
            batch = "grounds"
        else:
            batch = "joinery"
        out = batches[batch][material]
        for i in range(2, len(vertices)):
            out.extend((world[k], uv[k]) for k in (0, i-1, i))

    yield emit
    if form:
        bounds = extent(points)
        centre = tuple((a+b)/2 for a, b in bounds)
        size = tuple(b-a for a, b in bounds)
        assert min(size) > .0001, (origin, size)
        solids.append((form, add(origin, rotate(centre, axis, angle)), size, axis, angle))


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
    for name in tile:
        for suffix in ("", "-n", "-r"):
            im = Image.open(data/"surf"/f"{name}{suffix}.webp").convert("RGB")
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
                    rgb = (v, v+3, v+6)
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

    for mat, points in groups.items():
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
        if mat in ("steel", "glass", "wine", "clay", "iron", "amber", "brass"):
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


def lettering(out, data):
    def label(x, y, text, size, ink, anchor="lm", bold=True, mono=False):
        font = "DejaVuSans" + ("Mono" if mono else "") + ("-Bold" if bold else "")
        draw.text((x, y), text, ink, font=ImageFont.truetype(font+".ttf", size), anchor=anchor)

    blue, red, paper = "#143556", "#ac3024", "#f2f2e8"
    atlas = Image.new("RGB", (1024, 1024), paper)
    draw = ImageDraw.Draw(atlas)
    label(39, 65, "Gear notes", 57, red)
    label(971, 65, "Latitude: 40° N", 36, blue, "rm")
    draw.ellipse((620, 15, 1006, 112), outline=red, width=4)
    rows = [
        ("Telescope", "Mass", "Mount", "Counterweights", "32 mm"),
        ("Big Tub 8", "9.5 kg", "Dob base", "—", "38×"),
        ("Larkspur 80", "3.2 kg", "Alt-az", "—", "19×"),
        ("Burrow 127", "3.4 kg", "Alt-az", "—", "47×"),
        ("Heron 150", "5.2 kg", "EQ", "2 × 5 kg", "23×"),
        ("Meridian 8", "5.9 kg", "EQ", "2 × 5 kg", "64×"),
        ("Meridian 14", "21 kg", "Heavy EQ", "3 × 10 kg", "122×"),
    ]
    for i, row in enumerate(rows):
        y = 157 + i*55
        for x, text in zip((39, 282, 421, 613, 865), row):
            label(x, y, text, 25 if not i else 30, red if not i else blue, bold=not i)
    for y in (184, 522):
        draw.line((39, y, 983, y+1), blue, 3)
    label(39, 561, "Payload     Alt-az   9 kg      /      EQ   14 kg      /      Heavy EQ   34 kg", 26, red)
    # A pair of quick dry-erase reminders in the bottom margin.
    for x, y, text, angle in ((51, 604, "Check balance!", 4), (731, 603, "Cap off", -5)):
        note = Image.new("RGBA", (278, 72))
        ImageDraw.Draw(note).text((8, 6), text, red, font=ImageFont.truetype("Z003-MediumItalic.otf", 48))
        note = note.rotate(angle, resample=Image.Resampling.BICUBIC)
        atlas.paste(note, (x, y), note)
    draw.line((380, 632, 430, 620, 540, 638, 622, 619), blue, 3)
    draw.line((495, 631, 484, 655, 510, 655, 495, 631), blue, 3)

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
    label(256, 40, "Finding Polaris", 36, paper, "mm")
    def sketch(uv):
        u, v = uv
        return (int(253+(u-512)*.57), int(255+(v-485)*.5))

    for constellation in constellations:
        if constellation["id"] in ("UMa", "UMi"):
            for line in constellation["lines"]:
                for a, b in pairwise(line):
                    if min(a[1], b[1]) < 40:
                        continue

                    pair = [sketch(project(*p)) for p in (a, b)]
                    draw.line(pair, "#8ca9c9", 2)
                    for u, v in pair:
                        draw.ellipse((u-4, v-4, u+4, v+4), paper)
    u, v = sketch(names["Polaris"])
    draw.line([sketch(names[n]) for n in ("Merak", "Dubhe", "Polaris")], "#e69554", 3)
    draw.ellipse((u-12, v-12, u+12, v+12), outline=paper, width=3)
    label(u+22, v, "POLARIS", 20, paper)
    label(256, 481, "Merak   →   Dubhe   × 5", 25, "#e69554", "mm")
    draw.rectangle((512, 0, 1023, 511), paper)
    label(768, 45, "POLAR SCOPE", 32, blue, "mm")
    for r in (3, 118, 135, 186):
        draw.ellipse((768-r, 275-r, 768+r, 275+r), outline=blue, width=3)
    for i in range(60):
        a = tau*i/60

        def tick(r, a=a):
            return (768+r*sin(a), 275-r*cos(a))
        draw.line((*tick(118), *tick(143 if i%5 else 154)), blue, 3)
        if not i%15:
            label(*tick(168), str(i//5 or 12), 24, blue, "mm")
    draw.ellipse((846, 172, 864, 190), outline=red, width=4)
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
        print_face(e, "paper", (0, 0, .017), 1.41, .94, (3, 3, 1021, 680))
    with solid((7.75, 1.115, -2.99)) as e:
        board(e, "steel", ZERO, (.72, .015, .07), .003)
        for i, cap in enumerate(("wine", "glass", "rubber")):
            x = -.16 + i*.16
            drum(e, "cream", (x, .016, 0), .008, .107, X, 10)
            drum(e, cap, (x+.064, .016, 0), .009, .021, X, 10)
    with solid((9.37, 1.58, -3.03)) as e:
        board(e, "walnut", ZERO, (1.12, 1.12, .026), .005)
        print_face(e, "chart", (0, 0, .014), 1.074, 1.074)
    for i, (x, y, size) in enumerate(((10.43, 1.93, .69), (10.25, 1.31, .372))):
        with solid((x, y, -2.997), Z, .026 if i else -.015) as e:
            board(e, "kraft", ZERO, (size, size, .009))
            print_face(e, "labels", (0, 0, .0055), size, size, (4+512*i, 4, 508+512*i, 508))
            for s in SIGNS:
                drum(e, "wine", (s*(size/2-.024), size/2-.021, .012), .009, .017, Z, 12)
    with solid((6.071, 1.62, -2.11), X, -.042) as e:
        board(e, "iron", ZERO, (.008, .53, .41))
        print_face(e, "paper", (.005, 0, 0), .4, .52, (3, 694, 253, 1020), True)
        for s, t in product(SIGNS, repeat=2):
            drum(e, "brass", (.011, s*.237, t*.18), .007, .012, X, 12)
    with solid((6.09, 2.35, -.7)) as e:
        board(e, "rubber", ZERO, (.058, .25, .55), .009)
        print_face(e, "clock", (.03, 0, 0), .52, .23, (284, 750, 1020, 1020), True)
    # One seven-segment digit per instance. Offset across the display in Rust.
    for i, lit in enumerate(("abcdef", "bc", "abdeg", "abcdg", "bcfg", "acdfg",
                             "acdefg", "abc", "abcdefg", "abcdfg")):
        def draw_segment(mat, vertices, uv, i=i):
            out = batches[f"digit{i}"][mat]
            for k in (0, 1, 2, 0, 2, 3):
                out.append((vertices[k], uv[k]))
        for code, (y, z) in zip("abcdefg", [(2, 0), (1, -1), (-1, -1), (-2, 0),
                                           (-1, 1), (1, 1), (0, 0)]):
            if code in lit:
                print_face(draw_segment, "red", (0, y*.03, z*.03),
                           .011 if z else .05, .05 if z else .011, east=True)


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
            board(e, "roof", (0, .041, 0), (length+.6, .06, slope+.02))
            board(e, "deck", ZERO, (length+.59, .024, slope))
        for edge in SIGNS:
            block("oak", add(middle, (edge*(length/2+.3), -.015, 0)), (.055, .185, slope+.04),
                  .004, X, s*pitch)
        block("walnut", (x, y-.054, z+s*span), (length+.58, .15, .055))
        # Continuous blocking behind the fascia closes the gap above each wall.
        block("cedar", (x, y+foot*.46, z+s*(run-.04)), (length, foot*1.3, .12))
        if shed:
            for i in range(6):
                at = add(middle, rotate((-2.4+i*.96, -.071, 0), X, s*pitch))
                block("oak", at, (.059, .118, slope-.06), .003, X, s*pitch)
    block("iron", (x, peak+.072, z), (length+.68, .058, .21))
    if shed:
        block("walnut", (x, peak-.102, z), (length, .2, .085))


def shed():
    block("slab", (8.6, .005, -.7), (5.2, .08, 5), .006)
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
        with solid((6.033, 1.35, -.7+s*1.725)) as e:
            board(e, "deck", ZERO, (.066, 2.7, 1.55))
            for i in range(5):
                board(e, "paint", (-.046, 0, s*(i-2)*.30), (.026, 2.7, .048))
        jamb = -.7+s*.95
        block("oak", (6.018, 1.04, jamb+s*.05), (.156, 2.08, .1), .005)
        # Offset the hinge pin by the leaf thickness so the entire opening
        # remains usable, even alongside the hinge straps.
        pin = (5.94, 1.06, jamb+s*.04)
        with solid(pin, Y, -s*.32) as e:
            for i in range(7):
                board(e, "paint", (0, 0, s*(i+.5)*.95/7), (.037, 2.02, .95/7), .002)
            for t in SIGNS:
                board(e, "paint", (-.026, t*.37, s*.475), (.018, .829, .069), .003, X, s*t*.76)
            for y in (-.74, 0, .74):
                board(e, "paint", (-.028, y, s*.475), (.023, .112, .91), .003)
            for y in (-.74, .74):
                board(e, "iron", (-.044, y, s*.175), (.012, .052, .345), .003)
                drum(e, "iron", (-.019, y, 0), .017, .156, sides=12)
                for z in (.055, .16, .29):
                    drum(e, "steel", (-.054, y, s*z), .009, .008, X, 8)
        with solid(pin, Y, -s*.32) as e:
            for y in (-.078, .078):
                drum(e, "iron", (-.052, y, s*.873), .017, .068, X, 12)
            drum(e, "brass", (-.086, 0, s*.873), .013, .177)
    block("deck", (6.033, 2.39, -.7), (.066, .62, 1.9))
    block("oak", (5.99, 2.14, -.7), (.112, .12, 2.12), .004)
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
    # The downlight hangs just outside the end of the white tubes.
    channel((10.07, 2.48, -1.81), 1.39, pi/2)
    for z in (-2.37, -1.25):
        height = 3.55-.85*abs(z+.7)/2.8-2.49
        block("iron", (10.07, 2.49+height/2, z), (.017, height, .017))


def channel(at, length, angle=0):
    with solid(at, Y, angle) as e:
        board(e, "steel", ZERO, (length, .028, .064), .005)
        for s in SIGNS:
            board(e, "steel", (0, -.019, s*.027), (length, .023, .009), .003)
            board(e, "iron", (s*(length/2-.016), -.012, 0), (.033, .052, .068), .005)
        board(e, "red", (0, -.025, 0), (length-.063, .024, .044), .01)


def tools():
    # Sewn head strap over the brass hook, tilt bracket and concentric bezel.
    with solid((6.107, 1.68, 1.11)) as e:
        for s in SIGNS:
            board(e, "rubber", (0, -.095, s*.033), (.032, .214, .008), .003, X, -s*.31)
            board(e, "wine", (.015, -.095, s*.033), (.005, .214, .004), 0, X, -s*.31)
        board(e, "rubber", (0, .004, 0), (.033, .011, .036))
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
            board(e, "iron", rotate((0, .026, .039), Y, a), (.002, .002, .008), 0, Y, a)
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
    for i, r in enumerate((.036, .047, .066)):
        a = -2.45+i/3
        pocket(i+2, 10.685, a+1/6, 10.45, 10.805, a, a+1/3, r, 0)


def shelf():
    for i, (z, w, h) in enumerate(((-2.09, .255, .212), (-1.807, .235, .154), (-.451, .267, .196))):
        with solid((10.9, 1.675, z), Y, rng.uniform(-.14, .14)) as e:
            board(e, "kraft", (0, h/2, 0), (.216, h, w), .003)
            board(e, "kraft", (0, h, 0), (.223, .034, w+.01), .004)
            board(e, "cream", (0, h+.018, 0), (.22, .003, .031))

            def front(mat, vertices, uv):
                e(mat, [(-v, y, u) for u, y, v in vertices], uv)
            print_face(front, "labels", (0, h*.52, .109), .201, .039, tag(7+i))
    # Ribbed squeeze blower with a long tapered nozzle.
    with solid((10.852, 1.675, -1.462), form="CYLINDER") as e:
        turned(e, "wine", ZERO, [(0, .035), (.021, .056), (.065, .067), (.108, .056), (.149, .021)])
        turned(e, "rubber", ZERO, [(.139, .022), (.168, .021), (.252, .006)])
        for j in range(4):
            drum(e, "rubber", (0, .05+j*.012, 0), .068, .004, sides=32)
    for i, z in enumerate((-1.208, -.851, .532)):
        h, r = (.222, .058) if i == 1 else (.137, .089)
        with solid((10.885, 1.675, z), form="CYLINDER") as e:
            drum(e, "glass" if i == 1 else "steel", (0, h/2, 0), r, h, sides=48)
            if i == 1:
                turned(e, "cream", ZERO, [(h, .057), (h+.024, .028), (h+.068, .028)])
                drum(e, "wine", (0, h+.075, 0), .024, .019, sides=32)
            else:
                drum(e, "paint", (0, h-.008, 0), r+.004, .023, sides=48)
            drum(e, "iron", (0, .007, 0), r+.004, .013, sides=48)
            # Wrap the label around the aisle-facing arc.
            a, b, c, d = [v/1024 for v in tag(6 if i == 1 else 5)]
            for j in range(14):
                def corner(t, s, r=r, h=h):
                    angle = (t-.5)*2.45
                    return (-(r+.001)*cos(angle), h*.52+(.5-s)*r*.46, (r+.001)*sin(angle))
                uv = [(j/14, 0), (j/14, 1), ((j+1)/14, 1), ((j+1)/14, 0)]
                e("labels", [corner(*v) for v in uv], [(a+(c-a)*t, b+(d-b)*s) for t, s in uv])
    with solid((10.883, 1.675, .057)) as e:
        for j in range(5):
            for i in range(24):
                a = i*pi/12
                board(e, "rubber", rotate((0, .006+j*.011, .098), Y, a), (.029, .012, .012), .004, Y, a)
        for s in SIGNS:
            board(e, "wine", (s*.098, .028, 0), (.019, .061, .025), .003)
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
    block("deck", (10.55, .236, -.7), (.805, .048, 3.28), .004)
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
            board(e, "iron", (-.4, .042, s*.34), (.032, .059, .089), .004)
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
    for i, z in enumerate((-1.29, -.997, -.68, -.32)):
        r = .113 if i < 2 else .144
        with solid((10.364, .26, z), form="CYLINDER") as e:
            turned(e, "iron", ZERO, [(0, r-.01), (.008, r), (.064, r), (.077, r-.01), (.077, .019), (.013, .019)], 48)
            drum(e, "rubber", (0, .012, 0), .018, .007)
            for j in (0, 1):
                drum(e, "steel", (0, .019+.033*j, 0), r+.001, .003, sides=48)
    block("deck", (10.90, 1.66, -.7), (.31, .03, 3.2), .004)
    for z in (-2.1, -.7, .7):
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


def opening(e, x, w, lit, doors=False):
    bottom, h = (.36, 2.29) if doors else (1.04, 1.61)
    y = bottom+h/2
    # The glass sits back from the architrave. The four reveals continue
    # through to the room, with gathered curtains behind both sashes.
    for s in SIGNS:
        board(e, "oak", (x+s*(w/2-.035), y, -10.22), (.07, h, .58))
        board(e, "oak", (x, y+s*(h/2-.035), -10.22), (w, .07, .58))
        board(e, "cream", (x+s*w/2, y, -9.933), (.104, h, .095), .008)
        board(e, "paint", (x+s*(w/2-.095), y, -10.01), (.06, h-.08, .085), .005)

        def edge(t, v, s=s):
            gather = 1-.47*sin(v*pi)
            return (x+s*(w/2-.068-t*w*.255*gather), bottom+.06+v*(h-.12),
                    -10.19+.046*cos(9*pi*t)-.045*sin(pi*v))

        for i in range(18):
            for j in range(6):
                pts = [edge((i+a)/18, (j+b)/6) for a, b in ((0, 0), (1, 0), (1, 1), (0, 1))]
                face(e, "linen" if lit else "drape", pts, (0, 0, 1), [(0, 0)]*4)
    board(e, "cream", (x, bottom+h, -9.923), (w+.21, .119, .136), .012)
    board(e, "pane", (x, y, -10.038), (w-.16, h-.12, .007))
    board(e, "paint", (x, y, -10), (.105 if doors else .064, h, .096), .004)
    board(e, "paint", (x, bottom+h-.36, -10.005), (w-.12, .042, .077), .004)
    if doors:
        for s in SIGNS:
            board(e, "paint", (x+s*w/4, bottom+.245, -10), (w/2-.032, .49, .145), .008)
            board(e, "oak", (x+s*w/4, bottom+.245, -9.922), (w/2-.24, .31, .026), .009)
            board(e, "paint", (x+s*.067, y, -9.98), (.083, h, .115), .006)
            drum(e, "brass", (x+s*.068, y-.13, -9.883), .032, .09, Z)
            board(e, "brass", (x+s*.122, y-.13, -9.827), (.142, .029, .028), .009)
    else:
        board(e, "paint", (x, bottom+.078, -10), (w, .075, .095), .005)
        for s in SIGNS:
            board(e, "cream", (x+s*w*.249, y, -10.017), (.027, h-.14, .04))
    if lit:
        print_face(e, "room", (x, y, -10.495), w, h, (8, 8, 1016, 1016))
        # Table lamp and its pool of light on plaster.
        lamp = x-.155*w
        board(e, "walnut", (lamp, bottom+.157, -10.35), (.54, .31, .22), .012)
        if x > 0:
            board(e, "oak", (x, .31+bottom, -10.342), (w-.12, .048, .25), .005)
            for j in range(3):
                drum(e, "cream", (x+.21+j*.154, bottom+.409, -10.348), .057, .15)
                drum(e, "walnut", (x+.21+j*.154, bottom+.492, -10.348), .06, .021)
        drum(e, "brass", (lamp, bottom+.44, -10.35), .016, .28)
        drum(e, "iron", (lamp, bottom+.33, -10.35), .085, .024)
        turned(e, "shade", (lamp, bottom+.56, -10.35), [(0, .147), (.225, .097)], 20)
    else:
        board(e, "drape", (x, y, -10.49), (w, h, .018))


def railing(x, z, length, angle):
    with solid((x, .36, z), Y, angle) as e:
        for y in (.135, .876):
            board(e, "cedar", (0, y, 0), (length, .092, .062), .005)
        board(e, "oak", (0, .94, 0), (length, .046, .123), .006)
        for i in range(3):
            t = (i-1)*(length/2-.065)
            board(e, "walnut", (t, .505, 0), (.106, 1.01, .106), .005)
            board(e, "cedar", (t, 1.026, 0), (.13, .039, .13), .006)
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
            board(e, "rubber", ZERO, (hypot(step, dy)+.002, .012, .012), 0, Z, atan2(dy, step))
            drum(e, "iron", (0, -.036, 0), .022, .075, sides=10)
            turned(e, "amber", ZERO, [(-.15, .013), (-.134, .034), (-.11, .039),
                                      (-.093, .033), (-.07, .017)], 10)


def house():
    openings = [(-6.37, 1.86, False), (-3.79, 2.19, True), (-1, 1.92, False),
                (1.86, 2.14, True), (4.72, 1.78, False)]
    with solid() as e:
        board(e, "clapboard", (-.8, 1.575, -14.255), (14.4, 3.15, 7.49))
        # Split the siding at every jamb, header and sill.

        def wall(left, right, bottom, top):
            width = right-left
            x = (left+right)/2
            board(e, "clapboard", (x, (bottom+top)/2, -10.26), (width, top-bottom, .516))
            for i in range(18):
                low, high = max(bottom, i*.175), min(top, (i+1)*.175)
                if high > low+.01:
                    board(e, "clapboard", (x, (low+high)/2, -9.99), (width, high-low, .032), 0, X, -.097)
        left = -8
        for x, w, lit in openings:
            door = x == -1
            wall(left, x-w/2, 0, 3.15)
            wall(x-w/2, x+w/2, 0, .36 if door else 1.04)
            wall(x-w/2, x+w/2, 2.65, 3.15)
            opening(e, x, w, lit, door)
            left = x+w/2
        wall(left, 6.4, 0, 3.15)
    for x, w, _ in openings:
        if x != -1:
            block("stone", (x, 1.026, -9.925), (w+.26, .098, .342), .012)
    roof(-.8, 3.15, -14, 14.4, 4, 1.65, False)
    with solid((3.9, 4.21, -13.2)) as e:
        board(e, "stone", ZERO, (.82, 2.12, .76))
        board(e, "iron", (0, 1.11, 0), (.95, .116, .91))
    with solid((-.8, 3.083, -9.607)) as e:
        board(e, "cream", (0, 0, -.094), (14.99, .226, .072))
        drum(e, "iron", ZERO, .087, 14.94, X)
        board(e, "steel", (0, .062, .071), (14.94, .022, .032))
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
            drum(e, "amber", ZERO, .066, .219)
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


def planting(e, x, y, z, size):
    for i in range(14):
        a = i*2.4
        r = rng.uniform(.48, 1)

        def point(u, v, w, a=a):
            return add((x, y, z), rotate((u*size, v*size, w*size), Y, a))
        root = point(0, 0, 0)
        tip = point(r, 1.5-r, 0)
        spine = point(r*.54, 1.32-r*.56, 0)
        for s in SIGNS:
            edge = point(r*.52, 1.2-r*.56, .167*s)
            for tri in ([root, spine, edge], [edge, spine, tip]):
                mat = "sage" if i%3 else "leaf"
                e(mat, tri, [(0, 0)]*3)
                e(mat, tri[::-1], [(0, 0)]*3)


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
                      (.226, rng.uniform(.098, .105), .193), .012, Y, a)
        for i in range(21):
            a = i*2.4
            board(e, "ember", rotate((0, .093, rng.uniform(.035, .358)), Y, a),
                  (.054, .022, .035), .008, Y, a)
        for i in range(4):
            board(e, "coal", ((i%2-.5)*.21, .137+i*.028, (i%2-.5)*.18), (.53, .09, .103),
                  .034, Y, .32+i*1.66)
    for x, z, r in ((-3.48, -6.02, .209), (.98, -5.96, .251), (3.71, -6.04, .18)):
        with solid((x, 0, z)) as e:
            turned(e, "clay", ZERO, [(0, r*.68), (r*1.23, r*.94), (r*1.25, r),
                                   (r*1.48, r), (r*1.5, r*.89), (r*1.36, r*.87)])
            drum(e, "bed", (0, r*1.38, 0), r*.86, .012)
            planting(e, 0, r*1.39, 0, r*1.43)
    with solid((-10.54, 0, -6.18)) as e:
        board(e, "bed", (0, .188, 0), (1.13, .376, 3.15))
        for s in SIGNS:
            for i in range(3):
                board(e, "cedar", (.59*s, .073+i*.145, 0), (.054, .142, 3.26), .004)
                board(e, "cedar", (0, .073+i*.145, 1.597*s), (1.13, .142, .063), .004)
            for t in SIGNS:
                board(e, "oak", (.515*s, .25, 1.51*t), (.096, .5, .096), .004)
        for i, j in product(range(2), range(6)):
            planting(e, (i-.5)*.494, .372, (j-2.5)*.491, rng.uniform(.195, .293))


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
            board(e, "ridge", (0, 1.82, 0), (8.4, 3.64, 7))
            for s in SIGNS:
                board(e, "iron", (0, 4.24, s*1.88), (9, .18, 4.17), 0, X, s*.37)
                end = s*4.2
                face(e, "ridge", [(end, 3.64, -3.5), (end, 4.97, 0), (end, 3.64, 3.5)],
                     (s, 0, 0), [(0, 0)]*3)
            for i in range(3):
                u = (i-1)*2.56
                mat = "room" if i == j or i+j == 1 else "drape"
                print_face(e, mat, (u, 2.45, 3.52), 1.47, 1.33)
                for s in SIGNS:
                    board(e, "linen" if mat == "room" else "drape", (u+s*.61, 2.45, 3.55), (.264, 1.33, .04))
                    board(e, "iron", (u, 2.45+s*.69, 3.56), (1.62, .084, .18))
                board(e, "iron", (u, 2.45, 3.58), (.059, 1.34, .09))
    with solid(form=None) as e:
        for s in SIGNS:
            board(e, "iron", (-31.25+s*.086, 3.82, 70), (.041, 7.64, .041))
        for i in range(17):
            board(e, "iron", (-31.25, .226+i*.445, 70), (.025, .48, .03), 0, Z, .37*(-1)**i)
        for y in (4.88, 7.75):
            drum(e, "beacon", (-31.25, y, 70), .128, .222, sides=12)
            for s in SIGNS:
                drum(e, "iron", (-31.25, y+s*.126, 70), .171, .04)
                for t in SIGNS:
                    drum(e, "iron", (-31.25+s*.106, y, 70+t*.106), .014, .22, sides=8)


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
    for build in (grounds, shed, workbench, house, garden, horizon):
        if build != horizon:
            solids.append(build.__name__.capitalize())
        build()
    solids.append("Workshop stool")
    prop(public, output, "metal_stool_02", "stool", 7.16, .045, 1.04)
    solids.append("Garden gnome")
    prop(public, output, "garden_gnome", "gnome", -2.94, 0, -5.87, .72)
    for name, groups in batches.items():
        export(output, name, groups)
    if "--preview" in sys.argv:
        sys.exit()
    # Keep the wall lettering and paving sharp. Keep the first 512px mip
    # for wood, stone, shingles and the small stool.
    models = ["grounds", "joinery", "notes", "white", "red", "stool", "gnome", "pane", "plate", "horizon"]
    models.extend(f"digit{i}" for i in range(10))
    subprocess.run(["taskset", "-c", "0-3", "cargo", "das", "import", CLIENT/"assets/yard.pack",
                    "pixels=310", "pixels.notes=1600", "pixels.stool=600", "most=90000",
                    *(output/f"{name}.gltf" for name in models)], check=True, cwd=CLIENT.parents[2])
    layout()
