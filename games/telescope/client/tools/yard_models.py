"""Bake the yard, in metres and Y up, from telescope-simulator ba17116.

From the engine root, with Pillow (WebP, FreeType), DejaVu Sans and Node:
  npm install --prefix "$OUT" meshoptimizer@1.1.1
  NODE_PATH="$OUT/node_modules" taskset -c 0-3 python3 games/telescope/client/tools/yard_models.py "$REF" "$OUT"
OUT is a scratch folder. The intermediate glTFs can be opened together in
Blender. Emit triangles directly to preserve metric UV seams and the exact
local frames of the colliders. No modelling tools or decoder needed in-game.

Scans and metal_stool_02 by Poly Haven (https://polyhaven.com, CC0).
Polar chart adapted from David Nash's HYG v4.1, CC BY-SA 4.0, same terms
as client/data/stars.bin (see CREDITS.md). Meshoptimizer (MIT) decodes the
reference's compressed stool. Pillow (HPND) bakes the scans and signs.
"""
from collections import defaultdict
from contextlib import contextmanager
from io import BytesIO
from itertools import product
import json
from math import atan2, ceil, cos, hypot, pi, radians, sin, tau
from pathlib import Path
from random import Random
import struct
import subprocess
import sys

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
    "foam": (None, (.074, .085, .097), .98, 0, 0),
    "steel": (None, (.47, .52, .56), .33, .83, 0),
    "brass": (None, (.91, .54, .18), .29, .73, 0),
    "cream": (None, (.72, .68, .56), .56, .06, 0),
    "wine": (None, (.35, .037, .018), .46, .24, 0),
    "glass": (None, (.06, .14, .19), .13, .38, 0),
    "amber": (None, (1, .48, .17), .29, 0, 3),
    "window": (None, (.91, .46, .19), .31, 0, .54),
    "white": (None, (1, .86, .72), .29, 0, 3.5),
    "red": (None, (1, .045, .012), .29, 0, 2.2),
    "beacon": (None, (1, .035, .009), .36, 0, 8),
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
        elif material in ("white", "red"):
            batch = material
        elif texture in ("paper", "chart"):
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
    scale = tile.get(tex, 100)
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


def scans(data, out):
    for name in tile:
        for suffix in ("", "-n", "-r"):
            im = Image.open(data/"surf"/f"{name}{suffix}.webp").convert("RGB")
            if suffix == "-r":
                # glTF stores roughness in G, metallic in B.
                im = Image.merge("RGB", (Image.new("L", im.size, 255), im.getchannel("R"),
                                         Image.new("L", im.size, 0)))
            im.save(out/f"{name}{suffix}.png")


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
            paint["emissiveFactor"] = tint
            paint["extensions"] = {"KHR_materials_emissive_strength": dict(emissiveStrength=glow)}
            doc["extensionsUsed"] = ["KHR_materials_emissive_strength"]
        positions, uv = zip(*points)
        attrs = dict(POSITION=stream(positions, 3))
        if scan:
            attrs["TEXCOORD_0"] = stream(uv, 2)
        doc["meshes"][0]["primitives"].append(dict(attributes=attrs, material=len(doc["materials"])))
        doc["materials"].append(paint)
    doc["buffers"] = [dict(uri=name+".bin", byteLength=len(raw))]
    (out/f"{name}.bin").write_bytes(raw)
    (out/f"{name}.gltf").write_text(json.dumps(doc))


def stool(public, out):
    """Expand EXT_meshopt_compression, KHR_mesh_quantization and EXT_texture_webp."""
    src = (public/"models/props/metal_stool_02.glb").read_bytes()
    end = 20 + struct.unpack_from("<I", src, 12)[0]
    doc = json.loads(src[20:end])
    raw = src[end+8:]
    for i, tex in enumerate(doc["textures"]):
        image = doc["images"][tex.pop("extensions")["EXT_texture_webp"]["source"]]
        view = doc["bufferViews"][image["bufferView"]]
        path = f"stool{i}.png"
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
    doc["buffers"] = [dict(uri="stool.bin", byteLength=len(decoded))]
    del doc["extensionsRequired"], doc["extensionsUsed"]
    node = doc["nodes"][0]
    # This export has one upright node, turned a quarter turn about Y.
    scale = node["scale"]
    acc = doc["accessors"][2]
    size = [(b-a)*s for a, b, s in zip(acc["min"], acc["max"], scale)]
    centre = (7.16, .045 + size[1]/2, 1.04)
    node["translation"] = centre
    solids.append(("BOX", centre, size[::-1], Y, 0))
    (out/"stool.bin").write_bytes(decoded)
    (out/"stool.gltf").write_text(json.dumps(doc))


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
    label(39, 621, "Slide weights down the bar for more leverage. Balance both axes.", 28, blue, bold=False)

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
    for constellation in json.loads((data/"constellations.json").read_text()):
        if constellation["id"] in ("UMa", "UMi", "Cas", "Cep", "Dra"):
            for line in constellation["lines"]:
                for a, b in zip(line, line[1:]):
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
    with solid((6.071, 1.62, -2.11)) as e:
        board(e, "iron", ZERO, (.008, .53, .41))
        print_face(e, "paper", (.005, 0, 0), .4, .52, (3, 694, 253, 1020), True)
    with solid((6.09, 2.35, -.7)) as e:
        board(e, "rubber", ZERO, (.058, .25, .55), .009)
        print_face(e, "clock", (.03, 0, 0), .52, .23, (284, 750, 1020, 1020), True)
    # One seven-segment digit per instance. Offset across the display in Rust.
    for i, lit in enumerate(("abcdef", "bc", "abdeg", "abcdg", "bcfg", "acdfg",
                             "acdefg", "abc", "abcdefg", "abcdfg")):
        def draw_segment(mat, vertices, uv):
            out = batches[f"digit{i}"][mat]
            for k in (0, 1, 2, 0, 2, 3):
                out.append((vertices[k], uv[k]))
        for code, (y, z) in zip("abcdefg", [(2, 0), (1, -1), (-1, -1), (-2, 0),
                                           (-1, 1), (1, 1), (0, 0)]):
            if code in lit:
                print_face(draw_segment, "red", (0, y*.03, z*.03),
                           .011 if z else .05, .05 if z else .011, east=True)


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
        # Inlaid compass spear and a cut brass N.
        for s in SIGNS:
            face(e, "brass", [(0, .035, -2.29), (.086*s, .035, -2.115), (0, .035, -2.17)],
                 (0, 1, 0), [(0, 0)]*3)
            board(e, "brass", (s*.039+.18, .0337, -2.2), (.014, .0026, .119))
        board(e, "brass", (.18, .0337, -2.2), (.015, .0026, .14), 0, Y, .58)
    # Leave the player's spawn on the grass.
    for i in range(4):
        block("stone", (3.37+.74*i, .004, -.7+.03*(-1)**i), (.65, .032, .98), .011, Y, .024*(-1)**i)
    for i in range(8):
        block("stone", (-.1*i, .004, -2.74-.735*i), (.89, .032, .61), .011, Y, rng.uniform(-.06, .06))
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
        board(e, "cream", (-.012, 0, 0), (.01, .172, .102), .004)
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
    for z in (-3.035, 1.635):
        with solid((8.6, 2.48, z)) as e:
            board(e, "iron", ZERO, (4.84, .035, .035))
            board(e, "red", (0, -.021, 0), (4.78, .012, .021))
    with solid((11.04, 2.48, -.7)) as e:
        board(e, "iron", ZERO, (.035, .035, 4.67))
        board(e, "red", (0, -.021, 0), (.021, .012, 4.61))


def workbench():
    top = 1.098 - .1215 - .12
    with solid((10.537, top-.036, -.7)) as e:
        board(e, "oak", ZERO, (1.046, .072, 3.78), .008)
        board(e, "iron", (-.49, -.05, 0), (.042, .029, 3.70))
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
    # Foam inserts flank two open recesses. Leave the front edge low for
    # fingers and leave unobstructed space above both optics.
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
    floor = top+.0705
    block("foam", (10.45, floor+.012, -1.95), (.735, .024, 1.012), .004)
    # Slots run along Z. Finder footprint is 86 x 240 mm. The Plössl stands upright.
    for x, w in ((10.144, .103), (10.509, .123), (10.748, .113)):
        block("foam", (x, floor+.04, -1.95), (w, .032, 1.006), .005)
    for a, b in ((-2.453, -2.306), (-1.974, -1.805), (-1.655, -1.447)):
        block("foam", (10.3215, floor+.04, (a+b)/2), (.252, .032, b-a), .004)
    # Six deep eyepiece wells with contrasting rubber bottoms.
    for i in range(7):
        z = -2.405 + i*.15
        block("foam", (10.631, floor+.04, z), (.121, .032, .046), .004)
        if i < 6:
            with solid((10.631, floor+.025, z+.075), form="CYLINDER") as e:
                drum(e, "rubber", ZERO, .049, .002)
    block("deck", (10.90, 1.66, -.7), (.31, .03, 3.2), .004)
    for z in (-2.1, -.7, .7):
        block("iron", (10.973, 1.624, z), (.166, .042, .032))
    for i in range(11):
        z = -2.17 + i*.29
        h = rng.uniform(.116, .25)
        mat = ("wine", "glass", "cream", "iron")[i % 4]
        if i in (2, 5, 9):
            with solid((10.9, 1.675, z), Y, rng.uniform(-.09, .09)) as e:
                board(e, "walnut", (0, h/2, 0), (.24, h, .235), .006)
                board(e, "cream", (-.121, h*.57, 0), (.004, .045, .123))
        else:
            with solid((10.9, 1.675, z), form="CYLINDER") as e:
                drum(e, mat, (0, h/2, 0), .078, h)
                drum(e, "steel", (0, h, 0), .082, .019)
                drum(e, "iron", (0, .005, 0), .081, .009)
                drum(e, mat, (0, h+.01, 0), .069, .003)
                drum(e, "cream" if i % 2 else "brass", (0, h*.43, 0), .079, h*.22)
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


def house():
    with solid((-.8, 1.575, -14)) as e:
        board(e, "clapboard", ZERO, (14.4, 3.15, 8))
        for i in range(18):
            board(e, "clapboard", (0, -1.49+i*.175, 4.01), (14.4, .173, .03), 0, X, -.049)
    roof(-.8, 3.15, -14, 14.4, 4, 1.65, False)
    with solid((3.9, 4.21, -13.2)) as e:
        board(e, "stone", ZERO, (.82, 2.12, .76))
        board(e, "iron", (0, 1.11, 0), (.95, .116, .91))
    with solid((-.8, .06, -9.15)) as e:
        board(e, "walnut", (0, -.013, 0), (14.4, .094, 1.7))
        for i, j in product(range(10), range(4)):
            board(e, "deck", ((j-1.5)*3.6, .046, (i-4.5)*.17), (3.598, .028, .167), .003)
    for x in (-5.94, -3.19, 1.65, 4.35):
        with solid((x, 1.68, -9.935)) as e:
            board(e, "oak", ZERO, (1.95, 1.62, .1), .006)
            board(e, "paint", (0, 0, .059), (1.84, 1.52, .035))
            for a, b in product(SIGNS, repeat=2):
                glass = "window" if x == -3.19 else "glass"
                board(e, glass, (a*.446, b*.362, .082), (.837, .668, .014))
            board(e, "cream", (0, 0, .084), (.053, 1.47, .04))
            board(e, "cream", (0, 0, .084), (1.78, .053, .039))
        block("stone", (x, .836, -9.88), (2.086, .084, .245), .009)
    with solid((-.75, 1.32, -9.93)) as e:
        board(e, "oak", ZERO, (1.51, 2.40, .13))
        board(e, "paint", (0, -.04, .068), (1.31, 2.32, .055), .008)
        for s in SIGNS:
            board(e, "glass", (s*.27, .43, .098), (.49, 1, .015))
            board(e, "walnut", (s*.27, -.62, .102), (.49, .835, .036), .007)
        drum(e, "brass", (.555, -.19, .131), .046, .086, Z)
    for x in (-1.88, .38):
        with solid((x, 2.3, -9.77)) as e:
            board(e, "iron", (0, .045, -.084), (.105, .194, .23))
            drum(e, "amber", ZERO, .066, .198)
            for s in SIGNS:
                drum(e, "iron", (0, .12*s, 0), .103, .046)
    # Two sagging festoons confined to the deck. Each section of cable
    # has its own pitched box, so the space underneath stays clear.
    for x in (-7.65, .4, 6.05):
        block("cedar", (x, 1.43, -8.43), (.102, 2.62, .102), .005)
    for x, step in ((-7.65, .805), (.4, .565)):
        for i in range(10):
            def height(t):
                return 2.7-.276*sin(pi*t/10)
            a, b = height(i), height(i+1)
            with solid((x+(i+.5)*step, (a+b)/2, -8.43), Z, atan2(b-a, step)) as e:
                board(e, "rubber", ZERO, (hypot(step, b-a), .011, .011))
                drum(e, "iron", (0, -.034, 0), .023, .068, sides=10)
                drum(e, "amber", (0, -.092, 0), .036, .061, sides=10)
                drum(e, "amber", (0, -.128, 0), .026, .015, sides=10)


def horizon():
    # Keep the ridges in front of the sky's 120 m projection. The mast
    # subtends the same angle at the pad as (-250, 62, 560) in the reference.
    with solid(form=None) as e:
        def ridge(i):
            angle = tau*(i % 256)/256
            h = 9+3*cos(angle*3)+1.1*sin(angle*7)+.74*sin(angle*19)+.33*sin(angle*41)
            h *= 1 - .65*max(0, cos(angle-2.07))**4
            return [(94*cos(angle), y, 94*sin(angle)) for y in (-8, h)]
        for i in range(256):
            a, b = ridge(i)
            c, d = ridge(i+1)
            face(e, "ridge", [a, b, d, c], (-a[0], 0, -a[2]), [(0, 0)]*4)
        for x, z in ((-17, 6), (22, -1), (7, 19)):
            board(e, "ridge", (x, 1.82, z), (8.4, 3.64, 7))
            for s in SIGNS:
                board(e, "iron", (x, 4.24, z+s*1.88), (9, .18, 4.17), 0, X, s*.37)
                end = x+s*4.2
                face(e, "ridge", [(end, 3.64, z-3.5), (end, 4.97, z), (end, 3.64, z+3.5)],
                     (s, 0, 0), [(0, 0)]*3)
        for s in SIGNS:
            board(e, "iron", (-31.25+s*.086, 3.82, 70), (.041, 7.64, .041))
        for i in range(17):
            board(e, "iron", (-31.25, .226+i*.445, 70), (.025, .48, .03), 0, Z, .37*(-1)**i)
        for y in (4.88, 7.75):
            drum(e, "beacon", (-31.25, y, 70), .128, .222, sides=12)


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
    for build in (grounds, shed, workbench, house, horizon):
        if build != horizon:
            solids.append(build.__name__.capitalize())
        build()
    solids.append("Workshop stool")
    stool(public, output)
    for name, groups in batches.items():
        export(output, name, groups)
    # Keep the wall lettering and paving sharp. Keep the first 512px mip
    # for wood, stone, shingles and the small stool.
    models = ["grounds", "joinery", "notes", "white", "red", "stool", "horizon"]
    models.extend(f"digit{i}" for i in range(10))
    subprocess.run(["taskset", "-c", "0-3", "cargo", "das", "import", CLIENT/"assets/yard.pack",
                    "pixels=310", "pixels.notes=1600", "pixels.stool=600", "most=90000",
                    *(output/f"{name}.gltf" for name in models)], check=True, cwd=CLIENT.parents[2])
    layout()
