"""Bake the five rooms from telescope-simulator 9ea996b, in Y-up metres.

With Pillow (WebP, FreeType), DejaVu Serif Bold and Node, from the engine root:
  taskset -c 4-7 npm install --prefix "$OUT" meshoptimizer@1.1.1 assimpjs@0.0.10
  NODE_PATH="$OUT/node_modules" taskset -c 4-7 python3 -B games/telescope/client/tools/house_props.py "$REF" "$OUT"

OUT is a scratch directory. Use --preview to keep just the intermediate glTFs.
Fittings and screen prints adapted from Telescope Simulator, copyright 2026
David Cramer (Apache-2.0). Scans and surfaces by Poly Haven (CC0).
Poly Haven 1K sources are cached in /tmp/polyhaven_house_cache. Only the book
set needs assimpjs (MIT, wraps BSD-3-Clause Assimp) to convert FBX to glTF.
The build uses meshoptimizer (MIT) and Pillow (HPND), like yard_models.py.
"""
import gzip
import json
import struct
import subprocess
import sys
from collections import defaultdict
from functools import cache
from io import BytesIO
from itertools import pairwise
from math import cos, exp, hypot, pi, sin
from pathlib import Path
from random import Random
from urllib.request import Request, urlopen

from PIL import Image, ImageColor, ImageDraw, ImageFont

import yard_models as yard
from yard_models import CLIENT, Y, ZERO, add, extent, rotate

materials = {}

# Each view can hold many accessors at different byte offsets. Decode once
# per GLB, including the meshopt filter on quantized normals.
DECODE = """
const fs = require("fs"), decoder = require("meshoptimizer/decoder.cjs");
const raw = fs.readFileSync(0);
decoder.ready.then(() => {
  for (const e of JSON.parse(process.argv[1])) {
    const dst = Buffer.alloc(e.count * e.byteStride);
    decoder.decodeGltfBuffer(dst, e.count, e.byteStride,
      raw.subarray(e.byteOffset, e.byteOffset + e.byteLength), e.mode, e.filter);
    process.stdout.write(dst);
  }
});
"""


def unpack(path, out):
    if path.suffix == ".gltf":
        doc = json.loads(path.read_text())
        raw = memoryview((path.parent/doc["buffers"][0]["uri"]).read_bytes())
    else:
        src = path.read_bytes()
        end = 20 + struct.unpack_from("<I", src, 12)[0]
        doc = json.loads(src[20:end])
        raw = memoryview(src)[end+8:]
    views = doc["bufferViews"]
    compressed = [v["extensions"]["EXT_meshopt_compression"] for v in views if "extensions" in v]
    if compressed:
        decoded = BytesIO(subprocess.check_output(["node", "-e", DECODE, json.dumps(compressed)], input=raw))
    data = []
    for view in views:
        start, size = view.get("byteOffset", 0), view["byteLength"]
        data.append(decoded.read(size) if "extensions" in view else raw[start:start+size])

    for i, tex in enumerate(doc.get("textures", [])):
        if "source" in tex:
            image = path.parent/doc["images"][tex["source"]]["uri"]
        else:
            embedded = doc["images"][tex["extensions"]["EXT_texture_webp"]["source"]]
            image = BytesIO(data[embedded["bufferView"]])
        file = f"{path.stem}_{i}.png"
        Image.open(image).save(out/file, compress_level=1)
        tex["file"] = file

    def read(index):
        acc = doc["accessors"][index]
        view = acc["bufferView"]
        width = {"SCALAR": 1, "VEC2": 2, "VEC3": 3}[acc["type"]]
        fmt, limit = {5120: ("b", 127), 5122: ("h", 32767), 5123: ("H", 65535),
                      5125: ("I", 4294967295), 5126: ("f", 1)}[acc["componentType"]]
        row = struct.Struct("<" + fmt*width)
        start = acc.get("byteOffset", 0)
        stride = views[view].get("byteStride", row.size)
        values = [row.unpack_from(data[view], start+i*stride) for i in range(acc["count"])]
        if acc.get("normalized"):
            return [tuple(max(-1, v/limit) for v in p) for p in values]
        return values

    return doc, read


def cross(a, b):
    return tuple(a[i-2]*b[i-1] - a[i-1]*b[i-2] for i in range(3))


def orient(node, point):
    # q * point * inverse(q). The clock, binoculars and both pillows
    # have independent local rotations beneath the placement yaw.
    if "rotation" not in node:
        return point
    q = node["rotation"]
    t = cross(q[:3], point)
    return tuple(v+2*(q[3]*a+b) for v, a, b in zip(point, t, cross(q[:3], t)))


def register_materials(doc):
    for paint in doc["materials"]:
        pbr = paint["pbrMetallicRoughness"]
        for group, key in [(pbr, "baseColorTexture"), (pbr, "metallicRoughnessTexture"),
                           (paint, "normalTexture")]:
            if key in group:
                group[key] = doc["textures"][group[key]["index"]]["file"]
        name = paint["name"]
        if name in ("oak", "linen", "stone_counter"):
            tile = {"oak": "oak", "linen": "cloth", "stone_counter": "stone"}[name]
            pbr.update(baseColorTexture=tile+".png", metallicRoughnessTexture=tile+"-r.png",
                       baseColorFactor=[.82, .77, .66, 1] if tile == "cloth" else [1]*4)
            paint["normalTexture"] = tile+"-n.png"
        paint.pop("occlusionTexture", None)
        materials[name] = paint


def place(public, out, room, source, at=ZERO, yaw=0, scale=1):
    doc, read = unpack(public/"models"/(source+".glb"), out)
    register_materials(doc)
    positions = []
    # Repeated planters and page edges carry tens of thousands of
    # triangles even though the details are submillimetre.
    limits = {"potted_plant_02_pot": 3200, "book_encyclopedia_set_01_paper": 180}
    for node in doc["nodes"]:
        assert "children" not in node and "matrix" not in node, "Flatten the source scene before baking"
        size = node.get("scale", (1, 1, 1))
        origin = node.get("translation", ZERO)

        def position(p):
            local = orient(node, tuple(v*s for v, s in zip(p, size)))
            x, y, z = add(at, rotate(tuple(v*scale for v in add(origin, local)), Y, yaw))
            if source == "bath":
                # Inset the east fittings including the overhanging cistern lid.
                x -= .006 * max(0, x) / .74
            return x, y, z

        for prim in doc["meshes"][node["mesh"]]["primitives"]:
            paint = doc["materials"][prim["material"]]
            glass = paint.get("alphaMode") == "BLEND"
            attrs = prim["attributes"]
            points = list(map(position, read(attrs["POSITION"])))
            # Raise the woven stripes above the bath mat and the black
            # drain perforations above the surrounding metal.
            if source == "bath" and paint["name"] == "teal":
                points = [(x, y+.0012 if y < .38 else y, z) for x, y, z in points]
            if paint["name"] == "rubber":
                drains = [(2.9, 1.031, -10.43), (.244, .488, -17.44), (-1.851, 1.192, -15.6)]
                points = [(x, y+.0015 if any(hypot(x-u, y-v, z-w) < .035 for u, v, w in drains)
                           else y, z) for x, y, z in points]
            positions.extend(points)
            normals = [rotate(orient(node, tuple(v/s for v, s in zip(p, size))), Y, yaw)
                       for p in read(attrs["NORMAL"])]
            uv = read(attrs["TEXCOORD_0"])
            vertices = [p+t+n for p, t, n in zip(points, uv, normals)]
            # A separate clear draw keeps glass from obscuring the clock
            # hands, binocular optics and contents of the appliance doors.
            faces = yard.batches["lenses"]["pane"] if glass else yard.batches[room][paint["name"]]
            order = reduced(vertices, [i for i, in read(prim["indices"])], limits.get(paint["name"]))
            faces.extend(order[i:i+3] for i in range(0, len(order), 3))
    bounds = extent(positions)
    print(source, [(round(a, 5), round(b, 5)) for a, b in bounds])
    return bounds


CACHE = Path("/tmp/polyhaven_house_cache")


def haven(asset, kind="gltf"):
    """Keep the model and its relative texture/buffer URIs together between bakes."""
    root = CACHE/asset
    model = root/f"{asset}.{kind}"
    if model.exists() and (kind != "fbx" or all((root/(c+".jpg")).exists() for c in COVERS)):
        return model

    def fetch(url):
        with urlopen(Request(url, headers={"User-Agent": "dasengine-telescope-sim/1.0"}), timeout=60) as r:
            return r.read()

    files = json.loads(fetch("https://api.polyhaven.com/files/"+asset))
    entry = files[kind]["1k"][kind]
    if kind == "fbx":
        # The FBX lists every jacket as a PNG. Only use the selected hardcover set.
        extras = {f"{name}.jpg": files[name]["1k"]["jpg"] for name in COVERS}
    else:
        extras = entry["include"]
    for uri, item in [*extras.items(), (model.name, entry)]:
        path = root/uri
        if not path.resolve().is_relative_to(root):
            raise ValueError(f"Check unexpected Poly Haven path {uri} for {asset}")
        if not path.exists():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(fetch(item["url"]))
    return model


# The book set has no glTF release. Convert the first hardcover from the
# CC0 FBX with Assimp, retaining the second UV set for interchangeable jackets.
BOOK = """
const fs = require('fs');
require('assimpjs')().then(a => {
  const files = new a.FileList();
  files.AddFile('books.fbx', fs.readFileSync(process.argv[1]));
  const result = a.ConvertFileList(files, 'gltf2');
  if (!result.IsSuccess()) throw Error(result.GetErrorCode());
  for (let i=0; i<result.FileCount(); i++) {
    const f = result.GetFile(i);
    fs.writeFileSync(f.GetPath(), f.GetContent());
  }
});
"""
COVERS = [f"book_hardcover_01_cover{i:02}" for i in (2, 6, 8, 24, 29, 35, 36, 48, 51, 54, 65, 66, 68, 34, 85, 87)]

# Reduce the individual scans before making copies. Room-wide decimation
# would spend the budget on chair stitching and lose little objects like pens.
REDUCE = """
const fs = require('fs'), s = require('meshoptimizer/simplifier').MeshoptSimplifier;
s.ready.then(() => {
  const [verts, order, limit] = JSON.parse(fs.readFileSync(0));
  const pos = new Float32Array(verts.flatMap(p => p.slice(0,3)));
  const attrs = new Float32Array(verts.flatMap(p => p.slice(3)));
  const [ids] = s.simplifyWithAttributes(new Uint32Array(order), pos, 3, attrs, 5,
      [.08,.08,.01,.01,.01], null, limit*3, .04, ['Permissive']);
  process.stdout.write(Buffer.from(ids.buffer, ids.byteOffset, ids.byteLength));
});
"""


def reduced(vertices, order, limit):
    if limit and len(order) > 3*limit:
        data = json.dumps([vertices, order, limit]).encode()
        raw = subprocess.check_output(["node", "-e", REDUCE], input=data)
        order = [i for i, in struct.iter_unpack("<I", raw)]
    return [vertices[i] for i in order]


def hardcover(out):
    name = "decorative_book_set_01"
    fbx = haven(name, "fbx")
    subprocess.run(["node", "-e", BOOK, fbx], cwd=out, check=True)
    doc, read = unpack(out/"result.gltf", out)
    mesh = next(n["mesh"] for n in doc["nodes"] if n["name"] == COVERS[0])
    prim = doc["meshes"][mesh]["primitives"][0]
    pos, uv, normals = (read(prim["attributes"][k]) for k in ("POSITION", "TEXCOORD_1", "NORMAL"))
    # FBX stores the spine along Z, with the jacket on the -Y edge.
    unique = {}
    ids = []
    for i, in read(prim["indices"]):
        x, y, z = pos[i]
        a, b, c = normals[i]
        vertex = (x, z, -y, *uv[i], a, c, -b)
        ids.append(unique.setdefault(vertex, len(unique)))
    book = reduced(list(unique), ids, 104)
    atlas = Image.new("RGB", (1024, 768), "#e6dbc0")
    for i, cover in enumerate(COVERS):
        page = Image.open(fbx.parent/(cover+".jpg")).resize((248, 184), Image.Resampling.LANCZOS)
        atlas.paste(page, (i%4*256+4, i//4*192+4))
    atlas.save(out/(name+".png"))
    yard.materials[name] = (name, (1, 1, 1), .62, 0, 0)
    print(name, len(book)//3, "triangles per volume")
    return book


@cache
def scan(out, asset):
    doc, read = unpack(haven(asset), out)
    register_materials(doc)
    limits = {"modern_wooden_cabinet": 1900, "dining_chair_02": 3300,
              "classic_laptop": 3100, "clipboard": 650, "steel_frame_shelves_01": 1100,
              "wooden_display_shelves_01": 1200, "side_table_01": 950}
    parts = {}
    for node in doc["nodes"]:
        if "mesh" not in node:
            continue
        assert not set(node).intersection(("scale", "children", "matrix")), asset
        for prim in doc["meshes"][node["mesh"]]["primitives"]:
            pos, uv, normals = (read(prim["attributes"][k]) for k in ("POSITION", "TEXCOORD_0", "NORMAL"))
            verts = [add(orient(node, p), node.get("translation", ZERO))+t+orient(node, n)
                     for p, t, n in zip(pos, uv, normals)]
            mat = doc["materials"][prim["material"]]["name"]
            order = [i for i, in read(prim["indices"])]
            parts[node["name"], mat] = reduced(verts, order, limits.get(asset))
    return parts


def install(room, parts, at, size, yaw=0, roll=0):
    """Fit local width, height and depth about the floor centre, then turn."""
    bounds = extent(v[:3] for vertices in parts.values() for v in vertices)
    origin = [(lo+hi)/2 if i != Y else lo for i, (lo, hi) in enumerate(bounds)]
    scale = [s/(hi-lo) for s, (lo, hi) in zip(size, bounds)]

    def turn(p):
        return rotate(rotate(p, yard.Z, roll), Y, yaw)

    for (_, mat), vertices in parts.items():
        placed = []
        for v in vertices:
            pos = turn(tuple((a-b)*s for a, b, s in zip(v, origin, scale)))
            n = turn(tuple(a/s for a, s in zip(v[5:], scale)))
            placed.append(add(at, pos)+v[3:5]+n)
        yard.batches[room][mat].extend(placed[i:i+3] for i in range(0, len(placed), 3))


def furnish(public, out):
    def prop(room, name, at, yaw=0, scale=1):
        return place(public, out, room, "props/"+name, at, yaw, scale)

    prop("living", "sofa_02", (-5.6, .36, -13.38), 0, 1.12)
    prop("living", "throw_pillows_01", (-6.05, .83, -13.34), .1, .82)
    prop("living", "modern_arm_chair_01", (-7, .36, -11.05), 2.3, .95)
    table = prop("living", "modern_coffee_table_01", (-5.6, .378, -12.2), pi/2)
    prop("living", "potted_plant_01", (-3.58, .36, -10.69), .6, 1.05)
    prop("living", "binoculars", (-5.35, table[Y][1], -12.18), .8)
    prop("living", "moon_rock_03", (-5.91, table[Y][1], -12.25), .4, 1.3)
    place(public, out, "kitchen", "kitchen")
    prop("kitchen", "potted_plant_04", (5.87, 1.27, -10.55), .45, .88)
    prop("bedroom", "alarm_clock_01", (-7.41, .88, -15.035), 1.35)
    prop("bedroom", "throw_pillows_01", (-7.49, .88, -16), pi/2, 1.24)
    prop("bedroom", "potted_plant_02", (-3.19, .36, -17.37), 2, .95)
    place(public, out, "bathroom", "bath")
    prop("bathroom", "rubber_duck_toy", (.42, .94, -17.113), -2.2, .42)
    prop("den", "mid_century_lounge_chair", (5.4, .36, -14.95), -2.5, .95)
    prop("den", "desk_lamp_arm_01", (2.86, 1.201, -17.51), pi+.1, .92)
    prop("den", "book_encyclopedia_set_01", (1.04, 1.475, -16.29), pi/2, 1.22)
    prop("den", "potted_plant_02", (1.86, .36, -17.38), .23, .94)
    yard.batches["lenses"] = yard.batches.pop("lenses")


def furniture(out):
    # Fixed tops under the brass bell, the clock (lowest point 0.87877),
    # the bedside lamp bases and the articulated lamp (lowest point 1.12005).
    install("living", scan(out, "modern_wooden_cabinet"), (.48, .36, -13.73), (1.04, .82, .36))
    for z in (-14.9, -17.1):
        install("bedroom", scan(out, "side_table_01"), (-7.55, .36, z), (.46, .5185, .46), pi/2)
    install("bedroom", scan(out, "vintage_wooden_drawer_01"), (-2.52, .36, -16.5), (1.36, .86, .46), -pi/2)
    bed(out)

    install("den", scan(out, "WoodenTable_01"), (3.5, .36, -17.46), (1.66, .76, .70))
    install("den", scan(out, "dining_chair_02"), (3.55, .36, -16.84), (.42, .94, .52), pi)
    install("den", scan(out, "classic_laptop"), (3.55, 1.1205, -17.48), (.42, .35, .315))
    install("den", scan(out, "clipboard"), (3.982, 1.1205, -17.371), (.229, .042, .337), -.16)
    supplies = scan(out, "stationery_supplies")

    def item(name):
        return {k: v for k, v in supplies.items() if k[0].endswith("_"+name)}

    install("den", item("pencilcup"), (3.946, 1.1205, -17.684), (.084, .084, .084))
    for i, name in enumerate(("pencil_new_a", "pen_red", "pencil_new_b", "pen_blue")):
        length = (.19, .14, .17, .16)[i]
        install("den", item(name), (3.921+.014*i, 1.132+length/2, -17.684+.009*(i%2)),
                (length, .008, .008), 0, pi/2+.12-.08*i)
    install("den", item("pen_fancy"), (3.18, 1.121, -17.304), (.14, .014, .01), -.28)
    install("den", item("eraser"), (3.197, 1.121, -17.376), (.045, .011, .019), .26)
    libraries(out)


def libraries(out):
    # Heights of upward-facing timber faces in the two source meshes.
    # The end panels on the low cabinet project above the centre shelf.
    low = scan(out, "wooden_display_shelves_01")
    rise = 1.115/(1.54241-.00044)
    install("den", low, (1.045, .36, -16.60), (.32, rise*(1.55662-.00044), 1.02))
    book = hardcover(out)
    rand = Random(95)
    name = "decorative_book_set_01"

    def row(room, centre, yaw, start, count, stack=False, height=.30):
        for cover in rand.sample(range(len(COVERS)), count):
            thick = rand.uniform(.031, .059)
            h = rand.uniform(.71, 1)*height
            depth = rand.uniform(.16, .22)
            offset = (start+thick/2, 0, rand.uniform(.01, .046))
            jacket = []
            for x, y, z, u, v, *n in book:
                # The page edges lie outside the second UV island.
                u, v = ((cover%4*256+4+248*u)/1024, (cover//4*192+4+184*v)/768) if v >= 0 else (.5, .5)
                jacket.append((x, y, z, u, v, *n))
            if stack:
                offset = (-h/2, start+thick/2, .02)
            at = add(centre, rotate(offset, Y, yaw))
            install(room, {(name, name): jacket}, at, (thick, h, depth), yaw, -pi/2 if stack else 0)
            start += thick+.002

    for i, y in enumerate((.41389, .79014, 1.16508)):
        for j in (-1, 0, 1):
            if (i+j)%3:
                row("den", (1.045, .36+rise*(y-.00044), -16.6-j*.333), pi/2, -.146, 5, height=.235)

    frame = scan(out, "steel_frame_shelves_01")
    for room, x, z, yaw, width in [
        ("living", -1.96, -13.75, 0, 1.05),
        ("den", 6.06, -16.935, -pi/2, 1.05), ("den", 6.06, -15.865, -pi/2, 1.05),
        ("den", 3.565, -14.24, pi, .85), ("den", 4.435, -14.24, pi, .85),
    ]:
        install(room, frame, (x, .36, z), (width, 2, .32), yaw)
        for i, y in enumerate((1.32893, 6.38610, 11.44965, 16.51179)):
            centre = (x, .36+2*(y+.01068)/21.39192, z)
            side = rand.choice((-1, 1))
            start = -width/2+.063 if side < 0 else .034
            row(room, centre, yaw, start, rand.randint(5, 6), height=rand.uniform(.28, .38))
            if (i+int(10*x))%3:
                pile = add(centre, rotate((-.23*side*width, 0, 0), Y, yaw))
                row(room, pile, yaw, 0, rand.randint(2, 4), stack=True, height=.27)


def bed(out):
    """Walnut platform with rolled upholstery, piped linen and a turned-back duvet."""
    # Sew a repeatable herringbone into the scanned weave.
    cloth = Image.open(out/"cloth.png").convert("RGB").resize((1024, 1024))
    stitch = ImageDraw.Draw(cloth, "RGBA")
    for x in range(-128, 1025, 128):
        for y in range(-128, 1025, 128):
            for shift, color, width in [(0, (18, 28, 38, 86), 10), (5, (255, 245, 227, 104), 4)]:
                stitch.line([(x+shift, y), (x+64+shift, y+64), (x+shift, y+128)], color, width)
    cloth.save(out/"duvet.png")
    yard.materials["quilt"] = ("duvet", (.14, .28, .39), .93, 0, 0)
    yard.materials["teal"] = ("cloth", (.16, .32, .32), .9, 0, 0)
    with yard.solid((-6.74, .36, -16), form=None, batch_name="bedroom") as e:
        yard.board(e, "walnut", (0, .219, 0), (2.05, .185, 1.66), .019)
        yard.board(e, "oak", (0, .305, 0), (2.06, .036, 1.668), .011)
        yard.board(e, "walnut", (-1.041, .61, 0), (.054, 1.03, 1.706), .024)
        for x in (-.896, .896):
            for z in (-.71, .71):
                yard.turned(e, "walnut", (x, 0, z), [(.01, .028), (.024, .031), (.134, .058)], 12)
                yard.turned(e, "brass", (x, 0, z), [(0, .028), (.016, .03)], 12)

    def span(a, b):
        return [x-y for x, y in zip(a[:3], b[:3])]

    def surface(mat, rows):
        # Shared smooth normals across the folds, with UVs in cloth space.
        grid = [[(x-6.74, y+.36, z-16, u, v) for x, y, z, u, v in row] for row in rows]
        faces = yard.batches["bedroom"][mat]
        smooth = []
        for i, row in enumerate(grid):
            line = []
            for j, point in enumerate(row):
                along = span(row[min(j+1, len(row)-1)], row[max(j-1, 0)])
                across = span(grid[min(i+1, len(grid)-1)][j], grid[max(i-1, 0)][j])
                n = cross(along, across)
                line.append(point+tuple(v/hypot(*n) for v in n))
            smooth.append(line)
        for a, b in pairwise(smooth):
            faces.extend([a[j-1], a[j], b[j], b[j-1]] for j in range(1, len(a)))

    # Domed channels tighten into pinches where the stitched diamonds meet.
    def cushion(i, j):
        z, y = (j/64-.5)*1.65, .34+.756*i/28
        u, v = z*pi/.20625, (y-.34)*pi/.189
        edge = min(.825-abs(z), y-.34, 1.096-y)
        seam = abs(sin(u+v)*sin(u-v))
        loft = .022*seam**.42-.013*max(0, 1-seam*12)
        x = -1.024+(.033+loft)*min(1, edge/.039)**.5
        return x, y, z, z*1.3, y*1.3

    surface("teal", [[cushion(i, j) for j in reversed(range(65))] for i in range(29)])

    # Rounded mattress corners, a convex sidewall and two raised welt seams.
    def ring(inset, y):
        result = []
        for corner, (x, z) in enumerate(((.91, .714), (-.91, .714), (-.91, -.714), (.91, -.714))):
            for i in range(8):
                a = (corner+i/7)*pi/2
                r = .076-inset
                result.append((.015+x+r*cos(a), y, z+r*sin(a), (corner+i/8)*.85, 3*y))
        return result+[(*result[0][:3], 3.4, 3*y)]

    profile = [(.068, .518), (.024, .513), (.008, .498), (.006, .489), (.001, .485),
               (.006, .481), (.002, .42), (.006, .359), (.001, .355), (.006, .351), (.02, .324)]
    surface("flax", [ring(r, y) for r, y in profile])
    with yard.solid((-6.74, .36, -16), form=None, batch_name="bedroom") as e:
        top = [p[:3] for p in ring(.068, .518)[:-1]]
        yard.face(e, "flax", top, (0, 1, 0), [(x, z) for x, y, z in top])

    # Sweep the duvet over both long edges and the foot. Its raised return
    # starts beyond the pillow seams. Short diagonal ridges gather at the hem.
    def duvet(x, z, lip):
        dx, dz = max(0, x-.942), max(0, abs(z)-.736)
        side = 1 if z >= 0 else -1
        folds = sin(25*x+4*z)+.54*sin(47*x-6*z)+.36*cos(62*x+11*z)
        wave = sin(18*z+2*x)+.48*sin(43*z-3*x)
        tuck = .014*sin(8*z+.6)+.009*cos(14*z)
        # Round the hanging corners instead of drawing them to a point.
        fall = hypot(dx, dz)
        gather = min(dx, dz)
        x += .044*gather
        z += side*.04*gather
        y = .566+lip+.008*folds+.006*wave+.009*abs(sin(12*x+z)*sin(13*z))
        y -= fall-.084*(1-exp(-fall/.084))
        x += (.125+.008*wave)*(1-exp(-dx/.084))-dx+tuck*max(0, .45-x)
        z += side*((.104+.008*folds)*(1-exp(-dz/.082))-dz)
        return x, y, z

    def panel(mat, profile):
        surface(mat, [[(*duvet(x, z, lip), u, z*1.28) for z in (j*2.14/52-1.07 for j in range(53))]
                      for x, lip, u in profile])

    panel("quilt", [(-.222+i*1.472/46, 0, i/24) for i in range(47)])
    panel("flax", [(-.196, -.038, 0), (-.29, -.031, .13), (-.335, -.006, .19),
                   (-.342, .025, .23), (-.31, .051, .29), (-.242, .057, .387),
                   (-.173, .044, .481), (-.142, .018, .531), (-.141, .002, .561)])


def joinery():
    # The reference installs the mirror separately from bath.glb.
    with yard.solid((-2.12, 1.79, -15.6), Y, pi/2, form=None, batch_name="bathroom") as e:
        yard.board(e, "steel", ZERO, (.86, .76, .026), .007)
        yard.board(e, "mirror", (0, 0, .014), (.82, .72, .009), .003)
    with yard.solid((2.86, 1.121, -17.51), form=None, batch_name="den") as e:
        yard.turned(e, "iron", ZERO, [(0, .091), (.015, .091), (.024, .064), (.027, .027), (.077, .022)])


def random_stream(seed):
    """The same stars, cloud bands and ridgelines as core/noise.ts."""
    mask = 0xffffffff
    while True:
        seed = (seed + 0x6d2b79f5) & mask
        t = ((seed ^ (seed >> 15)) * (seed | 1)) & mask
        t ^= (t + (t ^ (t >> 7)) * (t | 61)) & mask
        yield (t ^ (t >> 14)) / 4294967296


def screen_print(index, title, sky, accent):
    # Draw at twice the canvas resolution, including the clipped print margin.
    rand = random_stream(31 + index).__next__
    tan = "#ffe3ae"
    paper = Image.new("RGB", (1024, 1408), tan)
    art = paper.copy()
    draw = ImageDraw.Draw(art)
    colors = list(zip(ImageColor.getrgb(sky), ImageColor.getrgb(accent)))
    for y in range(1200):
        t = min(1, max(0, (y-200)/900))
        draw.line((0, y, 1024, y), tuple(round(a+(b-a)*t) for a, b in colors))
    for i in range(170):
        x, y, r = rand()*1024, rand()*900, rand()*5.2
        draw.rectangle((x, y, x+r, y+r), tan)
        if i % 12 == 0:
            draw.rectangle((x+1, y-12, x+2, y+15), tan)
            draw.rectangle((x-10, y+1, x+13, y+2), tan)

    globe = Image.new("RGBA", (1024, 1024))
    rings = ImageDraw.Draw(globe)

    def arcs(start):
        if index == 0:
            for i in range(8):
                w, h = 344+16*i, 78+4*i
                rings.arc((512-w, 512-h, 512+w, 512+h), start, start+180,
                          tan if i % 3 else accent, 6 if i % 3 else 10)

    arcs(180)
    planet = Image.new("RGB", (540, 540), accent)
    ink = ImageDraw.Draw(planet, "RGBA")
    for i in range(58):
        color = (*ImageColor.getrgb(sky if i % 4 else tan), round(rand()*66))
        if index in (0, 4):
            y = rand()*560-10
            ink.rectangle((0, y, 540, y+rand()*16), color)
        else:
            x, y, r = rand()*540, rand()*540, rand()*44
            ink.ellipse((x-r, y-r, x+r, y+r), color)
    shadow = Image.new("L", planet.size)
    shade = ImageDraw.Draw(shadow)
    shade.rectangle((270, 0, 540, 540), 166)
    shade.ellipse((124, -2, 416, 542), 0)
    planet.paste(sky, (0, 0, 540, 540), shadow)
    mask = Image.new("L", planet.size)
    ImageDraw.Draw(mask).ellipse((0, 0, 539, 539), 255)
    globe.paste(planet, (242, 242), mask)
    arcs(0)
    globe = globe.rotate(.32*180/pi, Image.Resampling.BICUBIC)
    art.paste(globe, (0, -60), globe)
    for j, color in enumerate((tan, accent, sky, "#101626")):
        ridge = [(16*i, 832+j*86-cos(i/6+index+j)*58+rand()*40) for i in range(65)]
        draw.polygon([(0, 1200), *ridge, (1024, 1200)], color)
    paper.paste(art.crop((38, 38, 986, 1170)), (38, 38))
    font = ImageFont.truetype("DejaVuSerif-Bold.ttf", 104)
    ImageDraw.Draw(paper).text((512, 1324), " ".join(title), "#162337", font, anchor="ms")
    return paper


def posters(out):
    prints = [
        ("SATURN", "#162448", "#ed9561", (-2.625, 1.992, -10.16), pi, .832),
        ("MARS", "#382139", "#ed633c", (5.299, 1.973, -17.84), 0, .71),
        ("EUROPA", "#132f44", "#7cc9ca", (-7.84, 1.897, -10.956), pi/2, .504),
        ("LUNA", "#203456", "#bfccdb", (-7.84, 2.167, -16), pi/2, .67),
        ("TITAN", "#422c35", "#f0af4e", (4.47, 2, -13.94), 0, .65),
    ]
    for i, (title, sky, accent, wall, yaw, w) in enumerate(prints):
        name = "poster_"+title.lower()
        screen_print(i, title, sky, accent).save(out/(name+".png"))
        yard.materials[name] = (name, (1, 1, 1), .72, 0, 0)
        h = w*1.375
        # Six millimetres off plaster, with 2 mm from backing to print.
        with yard.solid(wall, Y, yaw, form=None, batch_name="frames") as e:
            yard.board(e, "walnut", (0, 0, .023), (w+.046, h+.046, .034), .004)
            for side in (-1, 1):
                yard.board(e, "brass", (side*(w/2+.003), 0, .042), (.006, h+.008, .009), .001)
        with yard.solid(wall, Y, yaw, form=None, batch_name=name) as e:
            yard.print_face(e, name, (0, 0, .042), w, h)


# Ask the engine for the same pairs as "art check", before the importer
# reorders triangles and loses the correspondence with material and UVs.
# Round-trip just positions so a cut which reopens after quantization is
# caught too. Masked leaves get a second winding in das_import.
CONTACTS = """
use das_asset::{Arriving, Contents, Outline, Packed, Part, POINT_BYTES};
use std::io::{Read, Write};

// Pass the first simplified level through the same cutter. Keep every
// texture mip and the exact mesh. Lower levels collapse the cabinetry.
fn levels(data: &[u8], save: bool) {
    let mut parts = Arriving::default().more(data).unwrap();
    parts.retain(|p| !matches!(p, Part::Level { level: 2.., .. }));
    for part in &mut parts {
        match part {
            Part::Contents(c) => {
                for shape in &mut c.shapes {
                    shape.errors.truncate(2);
                }
            }
            Part::Level { shape, level: 1, mesh } => {
                let path = format!("level-{shape}.raw");
                if save {
                    let points = std::fs::read(path).unwrap();
                    let mut ids = std::collections::BTreeMap::new();
                    mesh.points.clear();
                    mesh.order.clear();
                    for p in points.chunks_exact(POINT_BYTES) {
                        let id = ids.entry(p).or_insert_with(|| {
                            let id = mesh.points.len() / POINT_BYTES;
                            mesh.points.extend(p);
                            id as u32
                        });
                        mesh.order.push(*id);
                    }
                } else {
                    let points = mesh.points.as_chunks::<POINT_BYTES>().0;
                    let raw: Vec<u8> = mesh.order.iter().flat_map(|&i| points[i as usize]).collect();
                    std::fs::write(path, raw).unwrap();
                    println!("{shape}");
                }
            }
            _ => {}
        }
    }
    if save {
        std::io::stdout().write_all(&das_asset::write(&parts)).unwrap();
    }
}

fn main() {
    let mut data = Vec::new();
    std::io::stdin().read_to_end(&mut data).unwrap();
    if let Some(mode) = std::env::args().nth(1) {
        return levels(&data, mode == "save");
    }
    let mut mesh = Packed::default();
    for point in data.chunks_exact(12) {
        mesh.order.push(mesh.order.len() as u32);
        mesh.points.extend(point);
        mesh.points.extend([0; POINT_BYTES - 12]);
    }
    let shape = Outline {
        name: "room".into(), low: Default::default(), high: Default::default(), errors: vec![0.],
    };
    let parts = [
        Part::Contents(Contents { shapes: vec![shape], skins: vec![] }),
        Part::Level { shape: 0, level: 0, mesh },
    ];
    let file = Arriving::default().more(&das_asset::write(&parts)).unwrap();
    let Part::Level { mesh, .. } = &file[1] else { unreachable!() };
    for patch in mesh.coplanar_overlaps() {
        let [a, b] = patch.triangles;
        println!("{a} {b}");
    }
}
"""


def contact_tool(out):
    tool = out/"contacts"
    root = CLIENT.parents[2]
    build = subprocess.check_output(["cargo", "build", "--release", "-p", "das_asset",
                                     "--message-format=json-render-diagnostics"], cwd=root)
    libs = {item["target"]["name"]: Path(path) for item in map(json.loads, build.splitlines())
            for path in item.get("filenames", []) if path.endswith(".rlib")}
    subprocess.run(["rustc", "-", "--edition=2024", "-O", "-o", tool,
                    *(f"-L{path.parent}" for path in libs.values()),
                    "--extern", f"das_asset={libs['das_asset']}"],
                   input=CONTACTS.encode(), cwd=root, check=True)
    return tool


def normal(tri):
    a, b, c = tri
    return cross([b[i]-a[i] for i in range(3)], [c[i]-a[i] for i in range(3)])


def subtract(poly, triangle, gap):
    """Clip in the dominant projection, interpolating normals and UVs at cuts."""
    n = normal(triangle)
    axis = max(range(3), key=lambda i: abs(n[i]))
    u, v = (axis+1) % 3, (axis+2) % 3
    if n[axis] < 0:
        u, v = v, u
    for a, b in pairwise(triangle+triangle[:1]):
        dx, dy = b[u]-a[u], b[v]-a[v]
        pad = gap*hypot(dx, dy)
        d = [dx*(p[v]-a[v])-dy*(p[u]-a[u])+pad for p in poly]
        if max(d) <= 0:
            yield poly
            return
        if min(d) >= 0:
            continue
        inside, outside = [], []
        for i, p in enumerate(poly):
            l, r = d[i-1], d[i]
            if l*r < 0:
                cut = tuple(x+(y-x)*l/(l-r) for x, y in zip(poly[i-1], p))
                inside.append(cut)
                outside.append(cut)
            if r >= 0:
                inside.append(p)
            if r <= 0:
                outside.append(p)
        yield outside
        poly = inside


def trim(tool, name, groups):
    # Keep the larger surface continuous. Only split the intersecting faces.
    # If a cut rounds back across an edge, allow another packed cell.
    faces = [(mat, [p[0], b, c]) for mat, polys in groups.items()
             for p in polys for b, c in pairwise(p[1:])]
    for attempt in range(9):
        gap = attempt*.00009
        triangles = [face for _, face in faces]
        backs = [i for i, (mat, _) in enumerate(faces) if materials.get(mat, {}).get("alphaMode") == "MASK"]
        indices = list(range(len(faces))) + backs
        raw = bytearray()
        for i, source in enumerate(indices):
            tri = triangles[source]
            for x, y, z, *_ in tri if i < len(faces) else reversed(tri):
                raw.extend(struct.pack("<3f", -x, y, -z))
        pairs = subprocess.check_output([tool], input=raw).splitlines()
        print(name, "overlapping pairs:", len(pairs))
        if not pairs:
            result = defaultdict(list)
            for mat, face in faces:
                result[mat].append(face)
            return result
        cuts = defaultdict(set)
        for pair in pairs:
            a, b = (indices[int(i)] for i in pair.split())
            if hypot(*normal(triangles[a])) < hypot(*normal(triangles[b])):
                a, b = b, a
            cuts[b].add(a)
        new = []
        for i, (mat, tri) in enumerate(faces):
            if i not in cuts:
                new.append((mat, tri))
                continue
            pieces = [tri]
            for j in sorted(cuts[i]):
                pieces = [q for p in pieces for q in subtract(p, triangles[j], gap)]
            new.extend((mat, [p[0], b, c]) for p in pieces for b, c in pairwise(p[1:])
                       if hypot(*normal([p[0], b, c])) > 1e-10)
        faces = new
    raise ValueError(f"Separate remaining contacts in {name} before baking")


def two_levels(tool, path):
    raw = gzip.decompress(path.read_bytes())
    out = path.parent
    shapes = subprocess.check_output([tool, "extract"], input=raw, cwd=out)
    # das_asset::put_point for these static meshes. Interpolate position,
    # normal and UV, keeping the material bytes constant across each face.
    corner = struct.Struct("<3f6h16s")
    for shape in shapes.decode().splitlines():
        file = out/f"level-{shape}.raw"
        points = iter(corner.iter_unpack(file.read_bytes()))
        groups = defaultdict(list)
        for a, b, c in zip(points, points, points):
            assert a[-1] == b[-1] == c[-1], "Expected one paint per static triangle"
            groups[a[-1]].append([(-x, y, -z, *row[:-1]) for x, y, z, *row in (a, b, c)])
        clean = trim(tool, file.name, groups)
        with file.open("wb") as stream:
            for paint, faces in clean.items():
                for face in faces:
                    for x, y, z, *row in face:
                        stream.write(corner.pack(-x, y, -z, *map(round, row), paint))
    data = subprocess.check_output([tool, "save"], input=raw, cwd=out)
    return gzip.compress(data, compresslevel=9, mtime=0)


def export(out, name, groups):
    """One glTF per room, with one primitive per material and original smooth normals."""
    raw = bytearray()
    doc = dict(asset={"version": "2.0"}, scene=0, scenes=[{"nodes": [0]}],
               nodes=[{"mesh": 0}], meshes=[{"primitives": []}], bufferViews=[],
               accessors=[], images=[], textures=[], materials=[])

    def texture(file):
        image = dict(uri=file)
        if image not in doc["images"]:
            doc["textures"].append(dict(source=len(doc["images"])))
            doc["images"].append(image)
        return dict(index=doc["images"].index(image))

    def stream(points, offset, width):
        start = len(raw)
        fmt = struct.Struct("<"+"f"*width)
        for p in points:
            row = p[offset:offset+width]
            if offset == 5:
                # Undo inverse scale and normalize interpolated cut normals.
                length = hypot(*row)
                row = tuple(v/length for v in row) if length else (0, 1, 0)
            raw.extend(fmt.pack(*row))
        doc["bufferViews"].append(dict(buffer=0, byteOffset=start, byteLength=len(raw)-start))
        acc = dict(bufferView=len(doc["bufferViews"])-1, count=len(points),
                   componentType=5126, type=f"VEC{width}")
        if offset == 0:
            acc["min"], acc["max"] = zip(*extent(p[:3] for p in points))
        doc["accessors"].append(acc)
        return len(doc["accessors"])-1

    for mat, triangles in groups.items():
        points = [p for tri in triangles for p in tri]
        if mat in materials:
            paint = materials[mat].copy()
            pbr = paint["pbrMetallicRoughness"] = paint["pbrMetallicRoughness"].copy()
            for group, key in [(pbr, "baseColorTexture"), (pbr, "metallicRoughnessTexture"),
                               (paint, "normalTexture")]:
                if key in group:
                    group[key] = texture(group[key])
        else:
            tile, tint, rough, metal, _ = yard.materials[mat]
            pbr = dict(baseColorFactor=[*tint, 1], roughnessFactor=rough, metallicFactor=metal)
            paint = dict(name=mat, pbrMetallicRoughness=pbr)
            if tile:
                pbr["baseColorTexture"] = texture(tile+".png")
        attrs = dict(POSITION=stream(points, 0, 3))
        if len(points[0]) == 8:
            attrs["NORMAL"] = stream(points, 5, 3)
        if "baseColorTexture" in pbr:
            attrs["TEXCOORD_0"] = stream(points, 3, 2)
        doc["meshes"][0]["primitives"].append(dict(attributes=attrs, material=len(doc["materials"])))
        doc["materials"].append(paint)
    doc["buffers"] = [dict(uri=name+".bin", byteLength=len(raw))]
    (out/f"{name}.bin").write_bytes(raw)
    (out/f"{name}.gltf").write_text(json.dumps(doc))


def bake(public, out):
    out.mkdir(parents=True, exist_ok=True)
    for tile in ("walnut", "oak", "stone", "cloth"):
        for suffix in ("", "-n", "-r"):
            file = tile+suffix
            image = Image.open(public/"data/surf"/(file+".webp")).convert("RGB")
            if suffix == "-r":
                image = Image.merge("RGB", (Image.new("L", image.size, 255), image.getchannel("R"),
                                            Image.new("L", image.size, 0)))
            image.save(out/(file+".png"), compress_level=1)
    furnish(public, out)
    furniture(out)
    joinery()
    posters(out)
    tool = contact_tool(out)
    for name, groups in yard.batches.items():
        export(out, name, trim(tool, name, groups))
    if "--preview" in sys.argv:
        return
    path = out/"house_props.pack"
    # Lower the top mip on the shared furniture atlases. Retain the
    # prints at full resolution and inherit the caller's CPU affinity.
    subprocess.run(["cargo", "das", "import", path,
                    "most=100000", "pixels=185", "pixels.bedroom=128", "pixels.living=120", "pixels.den=120",
                    *(f"pixels.{name}=1200" for name in yard.batches if name.startswith("poster_")),
                    *(out/f"{name}.gltf" for name in yard.batches)], check=True, cwd=CLIENT.parents[2])
    packed = two_levels(tool, path)
    (CLIENT/"assets/house_props.pack").write_bytes(packed)
    print("house_props.pack:", len(packed), "bytes")


if __name__ == "__main__":
    bake(Path(sys.argv[1]).resolve()/"public", Path(sys.argv[2]).resolve())
