"""Bake the five rooms from telescope-simulator 9ea996b, in Y-up metres.

With Blender 5.2.6, Pillow (WebP, FreeType), DejaVu Serif Bold and Node:
  taskset -c 0-3 npm install --prefix "$OUT" meshoptimizer@1.1.1
  NODE_PATH="$OUT/node_modules" taskset -c 0-3 python3 -B games/telescope/client/tools/house_props.py "$REF" "$OUT"

To replace only the fridge using the original house_props.pack in OLD:
  taskset -c 0-3 blender -b -t 4 --factory-startup --python-exit-code 1 -P games/telescope/client/tools/house_furniture.py -- "$OUT" fridge
  taskset -c 0-3 python3 -B games/telescope/client/tools/house_props.py --fridge "$OLD" "$OUT"

To refinish the interior in an already fitted house_props.pack (OLD):
  taskset -c 0-3 python3 -B games/telescope/client/tools/house_props.py --stock "$OLD" "$OUT"

OUT is a scratch directory. --preview stops before packing, --render adds
Cycles stills. --reuse uses glTFs already exported by house_furniture.py.
Fittings and screen prints adapted from Telescope Simulator, copyright 2026
David Cramer (Apache-2.0). Scans and surfaces by Poly Haven (CC0).
The build uses meshoptimizer (MIT) and Pillow (HPND), like yard_models.py.
"""
import gzip
import json
import struct
import subprocess
import sys
from collections import defaultdict
from io import BytesIO
from itertools import pairwise
from math import cos, hypot, pi, sin
from pathlib import Path
from random import Random

from PIL import Image, ImageColor, ImageDraw, ImageFont

from house_furniture import SURFACES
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


def register_materials(doc, furniture):
    for paint in doc["materials"]:
        pbr = paint.setdefault("pbrMetallicRoughness", {})
        for group, key in [(pbr, "baseColorTexture"), (pbr, "metallicRoughnessTexture"),
                           (paint, "normalTexture"), (paint, "emissiveTexture")]:
            if key in group:
                group[key] = doc["textures"][group[key]["index"]]["file"]
        name = paint["name"]
        if furniture:
            paint["name"] = "studio_"+name.replace(" ", "_")
            paint.pop("doubleSided", None)
            tile = SURFACES.get(name)
            if tile:
                pbr["baseColorTexture"] = tile+".png"
                if tile == "planetarium":
                    paint["emissiveTexture"] = tile+".png"
                if tile in ("walnut", "oak", "stone", "cloth", "waffle", "quilted"):
                    pbr["metallicRoughnessTexture"] = tile+"-r.png"
                    paint["normalTexture"] = tile+"-n.png"
        elif name in ("oak", "linen", "stone_counter"):
            tile = {"oak": "oak", "linen": "cloth", "stone_counter": "stone"}[name]
            pbr.update(baseColorTexture=tile+".png", metallicRoughnessTexture=tile+"-r.png",
                       baseColorFactor=[.82, .77, .66, 1] if tile == "cloth" else [1]*4)
            paint["normalTexture"] = tile+"-n.png"
        paint.pop("occlusionTexture", None)
        materials[paint["name"]] = paint


FRIDGE_OPENING = (5.610, 1.508, -13.470)


def old_fridge_face(face):
    """Remove the fixed upper door, its gasket, door racks and old contents.
    Keep the steel case, freezer and sill. Shelf glass is in the lenses batch.
    """
    if not all(5.49 < x < 6.18 and .94 < y < 2.11 and -13.92 < z < -13.02
               for x, y, z, *_ in face):
        return False
    door = all(p[0] < 5.609 for p in face)
    inside = all(x < 6.1503 and .970 < y < 2.043 and abs(z+13.47) < .393
                 for x, y, z, *_ in face)
    roof = all(y > 2.046 and abs(z+13.47) < .415 for x, y, z, *_ in face)
    return door or inside or roof


def place(public, out, room, source, at=ZERO, yaw=0, scale=1):
    path = out/source if source.endswith(".gltf") else public/"models"/(source+".glb")
    doc, read = unpack(path, out)
    register_materials(doc, path.suffix == ".gltf")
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
            triangles = (order[i:i+3] for i in range(0, len(order), 3))
            faces.extend(face for face in triangles if source != "kitchen" or not old_fridge_face(face))
    bounds = extent(positions)
    print(source, [(round(a, 5), round(b, 5)) for a, b in bounds])
    return bounds


# Simplify the dense planters and page edges individually to preserve the
# finer details on neighbouring objects.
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


def patterns(out):
    rand = Random(675)
    brush = Image.new("RGB", (128, 128))
    strokes = ImageDraw.Draw(brush)
    for i in range(128):
        value = rand.randrange(213, 256)
        strokes.line((i, 0, i, 127), fill=(value,)*3)
    brush.save(out/"brush.png")

    quilt = Image.open(out/"cloth.png").resize((1024, 1024))
    draw = ImageDraw.Draw(quilt, "RGBA")
    for n in range(0, 1024, 32):
        for i, tone, width in [(0, (12, 22, 31, 74), 6), (4, (255, 255, 255, 104), 3)]:
            draw.line((0, n+i, 1024, n+i), tone, width)
            draw.line((n+i, 0, n+i, 1024), tone, width)
    quilt.save(out/"waffle.png")
    mattress = Image.open(out/"cloth.png").resize((1024, 1024))
    seams = ImageDraw.Draw(mattress, "RGBA")
    for n in range(-1024, 2048, 256):
        for sign in (-1, 1):
            seams.line((n, 0, n+sign*1024, 1024), (74, 51, 34, 68), 4)
            seams.line((n+4, 0, n+sign*1024+4, 1024), (255, 253, 230, 105), 3)
    mattress.save(out/"quilted.png")
    for suffix in ("-n.png", "-r.png"):
        (out/("quilted"+suffix)).write_bytes((out/("cloth"+suffix)).read_bytes())
        (out/("waffle"+suffix)).write_bytes((out/("cloth"+suffix)).read_bytes())

    jackets = Image.new("RGB", (512, 512))
    font = ImageFont.truetype("DejaVuSerif-Bold.ttf", 25)
    for i, (title, color) in enumerate(zip(
        ["NEBULAE", "THE SUN", "NIGHT SKY", "ORBIT", "COSMOS", "STARS", "LUNA", "N.G.C."],
        ["#233853", "#b66838", "#295351", "#702f3c", "#dfcda8", "#c38a36", "#424655", "#283037"],
    )):
        cover = Image.new("RGB", (512, 64), color)
        ink = ImageDraw.Draw(cover)
        gold = "#f3d694" if i != 4 else "#423b3a"
        for j in (26, 36, 476, 486):
            ink.line((j, 0, j, 64), gold, 4)
        if i == 7:
            ink.rectangle((79, 11, 316, 53), "#eee0ba")
            ink.ellipse((392, 18, 420, 46), "#111820", gold, 4)
            gold = "#24364d"
        else:
            ink.ellipse((389, 19, 415, 45), outline=gold, width=3)
            ink.line((379, 43, 425, 21), gold, 3)
        ink.text((192, 32), title, gold, font, anchor="mm")
        jackets.paste(cover.transpose(Image.Transpose.ROTATE_270), (i*64, 0))
    jackets.save(out/"binding.png")

    for tile, ground, line, stars in [
        ("planetarium", "#0a1931", "#295778", "#f4d5a2"),
        ("atlas", "#f7e6c6", "#bda88f", "#273d54"),
    ]:
        chart = Image.new("RGB", (512, 320), ground)
        draw = ImageDraw.Draw(chart)
        for cx in ([256] if tile == "planetarium" else [128, 384]):
            radius = 152 if cx == 256 else 110
            for r in range(radius, 0, -24):
                draw.ellipse((cx-r, 160-r, cx+r, 160+r), outline=line, width=2)
            for i in range(12):
                a = i*pi/6
                draw.line((cx, 160, cx+radius*cos(a), 160+radius*sin(a)), line)
            for i in range(275):
                x, y = rand.uniform(-radius, radius), rand.uniform(-radius, radius)
                if hypot(x, y) < radius:
                    r = 1 if i%9 else 2
                    draw.ellipse((cx+x-r, 160+y-r, cx+x+r, 160+y+r), fill=stars)
            points = [(cx+x, 160+y) for x, y in [(-95, -38), (-59, -44), (-31, -24), (4, -4),
                                                 (55, -7), (65, 38), (12, 30), (4, -4)]]
            draw.line(points, stars, 2)
            for x, y in points:
                draw.ellipse((x-4, y-4, x+4, y+4), stars)
        draw.text((16, 12), "URSA MAJOR", stars, ImageFont.truetype("DejaVuSerif-Bold.ttf", 14))
        chart.save(out/(tile+".png"))


def furniture(public, out):
    patterns(out)
    if "--reuse" not in sys.argv:
        subprocess.run(["blender", "-b", "-t", "4", "--factory-startup", "--python-exit-code", "1",
                        "-P", Path(__file__).with_name("house_furniture.py"), "--", out,
                        *(["--render"] if "--render" in sys.argv else [])], check=True)

    def piece(room, model, x, z, yaw=0):
        place(public, out, room, model+".gltf", (x, .36, z), yaw)

    place(public, out, "kitchen", "fridge.gltf", FRIDGE_OPENING, -pi/2)
    # Stay 5 mm east of the doorway at x=-.05. Give the lamp's 105 mm
    # foot a full flat bearing surface clear of the 3 mm front bevel.
    piece("living", "console", .505, -13.719)
    piece("living", "library", -1.96, -13.755)
    piece("bedroom", "bed", -6.74, -16, pi/2)
    for z in (-14.9, -17.1):
        piece("bedroom", "bedside", -7.55, z, pi/2)
    piece("bedroom", "lowboy", -2.52, -16.5, -pi/2)
    piece("den", "desk", 3.5, -17.46)
    piece("den", "chair", 3.55, -16.82, pi+pi/15)
    piece("den", "west", 1.045, -16.6, pi/2)
    for i, z in enumerate((-16.935, -15.865)):
        piece("den", "east"+str(i), 6.06, z, -pi/2)
    for i, x in enumerate((3.565, 4.435)):
        piece("den", "south"+str(i), x, -14.24, pi)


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
fn levels(data: &[u8], save: bool, selected: &[String]) {
    let mut parts = Arriving::default().more(data).unwrap();
    // Named replacements keep every other record verbatim. Repacking
    // untouched meshes would round their vertex bounds a second time.
    if selected.is_empty() {
        parts.retain(|p| !matches!(p, Part::Level { level: 2.., .. }));
    }
    let Part::Contents(contents) = &parts[0] else { unreachable!() };
    let mut shapes = contents.shapes.clone();
    // An independently moving or translucent batch needs its own draw.
    let original_count = parts.len();
    if save {
        for name in selected {
            if !shapes.iter().any(|s| s.name == *name) {
                parts.push(Part::Level { shape: shapes.len(), level: 0, mesh: Packed::default() });
                shapes.push(Outline { name: name.clone(), low: das_math::Vec3::ZERO,
                    high: das_math::Vec3::ZERO, errors: vec![0.] });
            }
        }
    }
    for part in &mut parts {
        match part {
            Part::Level { shape, level, mesh } => {
                let outline = &mut shapes[*shape];
                let path = if selected.is_empty() {
                    outline.errors.truncate(2);
                    if *level != 1 { continue; }
                    format!("level-{shape}.raw")
                } else {
                    if !selected.contains(&outline.name) { continue; }
                    format!("{}-{level}.raw", outline.name)
                };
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
                    if *level == 0 {
                        let vertices = mesh.points.chunks_exact(POINT_BYTES).map(|p|
                            das_math::Vec3::from_array(std::array::from_fn(|i|
                                f32::from_le_bytes(p[4*i..4*i+4].try_into().unwrap()))));
                        outline.low = vertices.clone().reduce(das_math::Vec3::min).unwrap();
                        outline.high = vertices.reduce(das_math::Vec3::max).unwrap();
                    }
                } else {
                    let points = mesh.points.as_chunks::<POINT_BYTES>().0;
                    let raw: Vec<u8> = mesh.order.iter().flat_map(|&i| points[i as usize]).collect();
                    std::fs::write(&path, raw).unwrap();
                    println!("{path}");
                }
            }
            _ => {}
        }
    }
    if save {
        let Part::Contents(contents) = &mut parts[0] else { unreachable!() };
        contents.shapes = shapes;
        if selected.is_empty() {
            std::io::stdout().write_all(&das_asset::write(&parts)).unwrap();
            return;
        }
        let Part::Contents(contents) = &parts[0] else { unreachable!() };
        let mut original = &data[4..];
        let mut result = data[..4].to_vec();
        for (i,part) in parts.iter().enumerate() {
            let len = 5 + u32::from_le_bytes(original[1..5].try_into().unwrap()) as usize;
            if matches!(part, Part::Contents(_)) || matches!(part, Part::Level { shape, .. }
                if selected.contains(&contents.shapes[*shape].name)) {
                let one = das_asset::write(std::slice::from_ref(part));
                result.extend(&one[4..one.len()-5]);
            } else {
                result.extend(&original[..len]);
            }
            if i < original_count { original = &original[len..]; }
        }
        result.extend(original);
        std::io::stdout().write_all(&result).unwrap();
    }
}

fn main() {
    let mut data = Vec::new();
    std::io::stdin().read_to_end(&mut data).unwrap();
    if std::env::args().nth(1).as_deref() == Some("labels") {
        // Install or refresh the paper and peel atlas without repacking any existing mesh.
        let mut parts = Arriving::default().more(&data).unwrap();
        let Part::Contents(contents) = &mut parts[0] else { unreachable!() };
        let replace = contents.skins.iter().position(|n| n == "kitchen pantry");
        let skin = replace.unwrap_or(contents.skins.len());
        if replace.is_none() {
            contents.skins.push("kitchen pantry".into());
        }
        assert_eq!(skin+1, contents.skins.len(), "Move kitchen pantry to the last slot before restocking");
        let pixels = std::fs::read("labels.rgba").unwrap();
        let color = das_asset::Picture {
            width: 1024, height: 1024, pixels: pixels.as_chunks::<4>().0.to_vec(),
        };
        let rough = das_asset::Picture { width: 1, height: 1, pixels: vec![[255,255,0,255]] };
        let sizes = das_asset::skin(&das_asset::Pictures { color: Some(&color), rough: Some(&rough), ..Default::default() });
        let mut file = das_asset::write(&[parts.remove(0), Part::Skin {
            skin, sizes: sizes.into_iter().enumerate().collect(),
        }]);
        file.truncate(file.len()-5);
        let mut start = 9 + u32::from_le_bytes(data[5..9].try_into().unwrap()) as usize;
        if replace.is_some() {
            // The stock pass writes the entire pantry mip chain immediately after the manifest.
            assert!(matches!(parts.first(), Some(Part::Skin { skin: id, .. }) if *id == skin),
                    "Supply a pack made by --stock with the pantry atlas first");
            start += 5 + u32::from_le_bytes(data[start+1..start+5].try_into().unwrap()) as usize;
        }
        file.extend(&data[start..]);
        std::io::stdout().write_all(&file).unwrap();
        return;
    }
    if let Some(mode) = std::env::args().nth(1) {
        return levels(&data, mode == "save", &std::env::args().skip(2).collect::<Vec<_>>());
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
                    "--extern", f"das_math={libs['das_math']}",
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


def edit_levels(tool, path, *names, edit=None):
    """Edit all levels of named meshes, or trim the second level of each room."""
    raw = gzip.decompress(path.read_bytes())
    out = tool.parent
    files = subprocess.check_output([tool, "extract", *names], input=raw, cwd=out)
    # das_asset::put_point for these static meshes. Interpolate position,
    # normal and UV. Coarse gear meshes also blend vertex paint across
    # a face. Keep the material index and bones constant.
    corner = struct.Struct("<3f6h7B9s" if names else "<3f6h16s")
    for name in files.decode().splitlines():
        file = out/name
        data = file.read_bytes()
        if edit:
            data = edit(file.stem, data)
        points = iter(corner.iter_unpack(data))
        groups = defaultdict(list)
        for a, b, c in zip(points, points, points):
            assert a[-1] == b[-1] == c[-1], "Expected one material index per static triangle"
            groups[a[-1]].append([(-x, y, -z, *row[:-1]) for x, y, z, *row in (a, b, c)])
        clean = trim(tool, file.name, groups)
        with file.open("wb") as stream:
            for paint, faces in clean.items():
                for face in faces:
                    for x, y, z, *row in face:
                        stream.write(corner.pack(-x, y, -z, *map(round, row), paint))
    data = subprocess.check_output([tool, "save", *names], input=raw, cwd=out)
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
                               (paint, "normalTexture"), (paint, "emissiveTexture")]:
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


def check_supports(room, groups):
    """Check the visible timber and mattress after cutting, independently of the walk blockers."""
    supports = {
        "living": [(.44, -13.75, 1.18, .068), (.15, -13.66, 1.18, .105)],
        "bedroom": [(-7.49, -16, .878, .1), (-7.55, -17.1, .8785, .105),
                    (-7.55, -14.9, .8785, .105), (-7.41, -15.035, .8785, .065)],
        "den": [(2.86, -17.51, 1.12, .091), (1.04, -16.29, 1.475, .09)],
    }
    for x, z, top, radius in supports.get(room, []):
        material = "studio_cotton" if top == .878 else "studio_heartwood"
        faces = [tri for tri in groups[material] if all(abs(p[Y]-top) < .0001 for p in tri)
                 and normal(tri)[Y] > 0]
        for i in range(17):
            u, v = (x, z) if i == 0 else (x+radius*cos(i*pi/8), z+radius*sin(i*pi/8))
            if not any(all((b[0]-a[0])*(v-a[2]) <= (b[2]-a[2])*(u-a[0])+1e-9
                           for a, b in pairwise(tri+tri[:1])) for tri in faces):
                raise ValueError(f"Restore {material} at y={top} under ({u}, {v}) in {room}.")


def pantry_labels(out):
    """Draw wraparound fruit prints and food textures on the pantry atlas."""
    image = Image.new("RGB", (1024, 1024), "#fff7de")
    pen = ImageDraw.Draw(image)
    roll = Random(430)
    # Four across. Keep solids under the gutters to protect the smaller mips.
    for i, (ground, edge, fruit) in enumerate([
        ("#fff1cb", "#93263f", "#d83042"), ("#234e40", "#ffdf87", "#98b537"),
        ("#ffbe38", "#cf4924", "#ff761b"), ("#fff9e6", "#235969", "#459987"),
        ("#cf4333", "#ffe6af", "#ff8d36"), ("#207874", "#e2fcdc", "#b4d839"),
        ("#efb340", "#a43524", "#ff752a"), ("#ffe9bd", "#284b6a", "#5391a6")
    ]):
        x, y = 256*(i%4), 256*(i//4)
        pen.rectangle((x, y, x+255, y+255), ground)
        for v in (15, 232, 29, 222):
            pen.rectangle((x, y+v, x+255, y+v+(7 if v in (15, 232) else 3)), edge)
        for side in (-1, 1):
            for j in range(5):
                u, v = x+128+side*(94+9*sin(j*.8)), y+77+j*25
                pen.ellipse((u-4, v-4, u+4, v+4), edge)
        u, v = x+128, y+138
        pen.polygon([(u, v-51), (u-30, v-61), (u-46, v-88), (u-12, v-82)], "#59863a")
        pen.polygon([(u, v-51), (u+12, v-85), (u+54, v-96), (u+32, v-62)], "#83a437")
        if i == 0:
            for row in range(4):
                for j in range(4-row):
                    a, b = u+33*(j-1.5+row*.5), v-36+row*28
                    pen.ellipse((a-20, b-20, a+20, b+20), fruit, outline=edge, width=3)
                    pen.ellipse((a-11, b-12, a-3, b-6), "#ffab72")
        elif i == 1:
            for j in range(-1, 2):
                a = u+47*j
                pen.rounded_rectangle((a-19, v-56+12*abs(j), a+19, v+61), 18, fruit)
                for k in range(4):
                    pen.ellipse((a-9, v+21*k-26, a-3, v+21*k-20), edge)
        elif i in (3, 7):
            pen.ellipse((u-53, v-35, u+53, v+65), fruit)
            pen.polygon([(u-53, v+10), (u, v-65), (u+53, v+10)], fruit)
            pen.ellipse((u-34, v+4, u-19, v+31), "#fffefa")
        else:
            pen.ellipse((u-68, v-68, u+68, v+68), fruit, outline="#fff9de", width=6)
            for j in range(9):
                a = 2*pi*j/9+.2
                pen.line((u, v, u+59*cos(a), v+59*sin(a)), "#fff9de", 5)
    # Speckled shells, apple skin, cheddar, peel, ragù and chopped salad.
    for i, (base, inks, spots) in enumerate([
        ("#fff8e6", ["#be905c", "#e5bd85"], 380),
        ("#e73522", ["#ffaf5e", "#b42629", "#ff582d"], 1250),
        ("#ffbd4f", ["#e49027", "#ffda70"], 680),
        ("#ff9121", ["#e56a12", "#ffba3e"], 2400),
        ("#b23314", ["#e15719", "#ffab40", "#8d2614", "#d54411"], 670),
        ("#477723", ["#90b535", "#286430", "#c1cf54", "#679426"], 550),
    ]):
        x, y = 256*(i%4), 512+256*(i//4)
        pen.rectangle((x, y, x+255, y+255), base)
        for _ in range(spots):
            u, v = x+roll.randrange(12, 244), y+roll.randrange(12, 244)
            r = roll.randint(3, 11) if i >= 4 else roll.choice([1, 1, 2])
            pen.ellipse((u-r, v-r, u+r, v+r), roll.choice(inks))
    # Paprika and mustard. Separate inks keep the squeeze bottles
    # distinguishable even when their caps are out of sight.
    for x, color in [(512, "#ae3126"), (768, "#c58a21")]:
        pen.rectangle((x, 768, x+255, 1023), "#fff0cb")
        for y in [781, 793, 993, 1005]:
            pen.rectangle((x, y, x+255, y+5), color)
        if x == 512:
            pen.polygon([(x+99, 856), (x+128, 824), (x+155, 842), (x+144, 863)], "#498246")
            pen.polygon([(x+99, 850), (x+150, 850), (x+172, 893), (x+153, 938),
                         (x+76, 969), (x+117, 920)], color)
            pen.line((x+133, 861, x+151, 899, x+142, 925), "#ff9c52", 7)
        else:
            for j in range(6):
                a = j*pi/3
                u, v = x+128+39*sin(a), 894+39*cos(a)
                pen.ellipse((u-23, v-23, u+23, v+23), color)
            pen.ellipse((x+108, 874, x+148, 914), "#653c20")
    (out/"labels.rgba").write_bytes(image.convert("RGBA").tobytes())


def groceries(slot, coarse):
    """Local millimetres, +Z towards the cook. Seats shared by the clear
    and solid draws use heights common to both 16-bit position grids.
    """
    groups = defaultdict(list)
    count = 16 if coarse else 32
    top, middle, lower = 238.766, -26.137, -311.962
    origin, yaw = ZERO, 0
    upright = True
    seats = None

    def place(x, y, depth, degrees=0, vertical=True):
        nonlocal origin, yaw, upright
        origin, yaw, upright = (x, y, -depth), degrees*pi/180, vertical

    def finish(rgb, rough=65, metal=0, glow=0, tile=None, clear=False):
        return (clear, tile, (*rgb, 255, rough, metal, glow, slot if tile is not None else 0))

    def face(mat, points, uv=None):
        def vertex(p, tex):
            if not upright:  # dial axis points out of the back panel
                p = rotate(p, yard.X, pi/2)
            x, y, z = add(origin, rotate(p, Y, yaw))
            if seats is not None:
                seats[origin] = min(y, seats.get(origin, y))
                front = -101 if y < lower else -110
                assert abs(x) < 375 and -410 < z < front, f"Move item at {origin} inside the shelf and behind the racks"
            return (*add(FRIDGE_OPENING, (-z*.001, y*.001, x*.001)), *tex)
        groups[mat].append([vertex(p, t) for p, t in zip(points, uv or [(0, 0)]*len(points))])

    def tex(mat, u, v):
        tile = mat[1]
        if tile is None:
            return (0, 0)
        return ((256*(tile%4)+6+244*u)/1024, (256*(tile//4)+6+244*v)/1024)

    def box(mat, pos, size, bevel=1, axis=Y, angle=0):
        yard.board(lambda _, pts, uv: face(mat, pts), "cream", pos, size, bevel, axis, angle)

    def loft(mat, rows, caps=True, repeat=1):
        """Stitch contours in increasing height order. Leave the interfaces
        between successive surface finishes open, including jar labels.
        """
        n = len(rows[0])
        # Centre each repeat on a bottle face. On trays, use actual
        # distance around the perimeter so the straight spans get ink too.
        lengths = [hypot(*(x-y for x, y in zip(p, q)))
                   for p, q in pairwise(rows[0]+rows[0][:1])]
        scale = repeat/sum(lengths)
        # The carton has a corner seam. Bottles start at the back.
        seam = .5 if repeat > 1 and n != 4 else 0
        for j, (a, b) in enumerate(pairwise(rows)):
            distance = 0
            for i in range(n):
                k = (i+1)%n
                u = (seam+distance*scale+1e-8)%1
                distance += lengths[i]
                end = u+lengths[i]*scale
                v, w = 1-j/(len(rows)-1), 1-(j+1)/(len(rows)-1)
                face(mat, [a[i], b[i], b[k], a[k]],
                     [tex(mat, u, v), tex(mat, u, w), tex(mat, end, w), tex(mat, end, v)])
        if caps:
            for row in (rows[0], rows[-1][::-1]):
                face(mat, row, [tex(mat, .5+.45*sin(2*pi*i/n), .5+.45*cos(2*pi*i/n)) for i in range(n)])

    def spin(mat, pos, rings, caps=True, repeat=1, sides=count):
        rows = [[add(pos, (r*sin(2*pi*i/sides), h, -r*cos(2*pi*i/sides)))
                 for i in range(sides)] for h, r in rings]
        loft(mat, rows, caps, repeat)

    def rounded(mat, pos, width, depth, radius, profile, caps=True):
        steps = 2 if coarse else 5
        def outline(h, inset):
            for j, (sx, sz) in enumerate([(1, -1), (1, 1), (-1, 1), (-1, -1)]):
                for k in range(steps+1):
                    a = (j+k/steps)*pi/2
                    yield add(pos, (sx*(width/2-radius)+(radius-inset)*sin(a), h,
                                    sz*(depth/2-radius)-(radius-inset)*cos(a)))
        loft(mat, [list(outline(*p)) for p in profile], caps)

    white = finish((239, 245, 244), 80)
    porcelain = finish((255, 242, 215), 43)
    teal = finish((29, 103, 109), 49)
    steel = finish((191, 202, 207), 83, 207)
    brass = finish((215, 157, 69), 70, 181)
    shadow = finish((49, 71, 78), 127)
    glass = finish((239, 253, 251), 22, clear=True)
    frost = finish((221, 242, 244), 96, clear=True)
    edge = finish((145, 201, 189), 36, 35)
    ice = finish((195, 221, 222), 57)

    def print_on(index, rough=146, tint=(255, 255, 255)):
        return finish(tint, rough, tile=index)

    # Full-depth glass, rolled fascia, captive side channels. Keep the
    # side lights clear (their rear edge is at 57 mm).
    place(0, 0, 0)
    for side in (-1, 1):
        box(finish((221, 245, 255), 79, glow=105), (385.5*side, 0, -44), (9, 1040, 26), 3)
        box(finish((223, 248, 255), 89, glow=96), (386*side, -435, -210), (8, 126, 260), 3)
    for h in (top, middle, lower):
        place(0, h, 0)
        box(glass, (0, -4, -240), (750, 8, 342), 1.6)
        for side in (-1, 1):
            box(white, (382.5*side, -9, -236), (15, 18, 354), 2)
            box(ice, (369*side, -13, -240), (12, 10, 330), 2)
        box(edge, (0, -3, -62), (750, 6, 14), 1)
        box(steel, (0, -11, -62), (750, 10, 14), 1.8)
        box(shadow, (0, -17, -63), (744, 2, 11), .7)

    # Recessed ceiling light, fine ribs and a cool opal cover.
    place(0, 540, 202)
    rounded(ice, ZERO, 452, 131, 26, [(-18, 9), (-16, 4), (-10, 0), (0, 0)])
    rounded(steel, ZERO, 418, 105, 19, [(-21, 2), (-18, 0)])
    rounded(finish((211, 239, 255), 83, glow=188), ZERO, 406, 92, 16, [(-25, 3), (-21, 0)])
    rounded(frost, ZERO, 408, 94, 16, [(-29, 8), (-28, 4), (-25, 0)])
    for i in range(-13, 14):
        box(finish((201, 232, 251), 92, glow=91), (14*i, -29.8, 0), (2, 1.6, 68), .6)

    # Shadowed return-air slots, tilted blades and a graduated thermostat.
    place(0, 425, 420, vertical=False)
    rounded(white, ZERO, 354, 112, 24, [(0, 0), (7, 0), (12, 5)])
    rounded(shadow, (-47, 12, 0), 211, 68, 12, [(0, 0), (2, 1)])
    for i in range(-2, 3):
        # Rest the low edge of each blade against the dark slot backing.
        box(ice, (-47, 14+3.5*cos(.28)+2.1*sin(.28), i*13), (201, 7, 7), 1.4, yard.X, -.28)
    spin(steel, (115, 12, 0), [(0, 43), (4, 43), (7, 40)])
    spin(shadow, (115, 19, 0), [(0, 38), (2, 38)])
    spin(white, (115, 21, 0), [(0, 28), (13, 28), (16, 25)])
    for i in range(-5, 6):
        a = .42*i
        box(ice if i != 1 else teal, (115+33*sin(a), 22, -33*cos(a)), (2, 2, 6), .5, Y, -a)
    box(teal, (122, 38, -15), (4, 2, 14), .7, Y, -.42)

    # The deepest point of the rotating racks is 106 mm from the
    # gasket. Track each item's lowest point before packing both LODs.
    seats = {}

    # Ribbed milk closure, shoulder, foot and raised meniscus.
    place(-300, top, 198, -8)
    spin(edge, ZERO, [(0, 41), (3, 47), (8, 48)])
    spin(finish((255, 247, 219), 58), ZERO, [(8, 43), (145, 44), (148, 45), (147, 40)])
    spin(glass, ZERO, [(8, 48), (71, 48)], False)
    spin(print_on(7), ZERO, [(71, 48), (127, 48)], False, 4)
    spin(glass, ZERO, [(127, 48), (153, 48), (166, 46), (188, 30), (198, 26), (218, 26)], False)
    spin(edge, ZERO, [(218, 26), (220, 30), (225, 30)])
    spin(brass, ZERO, [(225, 29), (228, 30)])
    spin(porcelain, ZERO, [(228, 30), (238, 30), (240, 27)])
    for i in range(16):
        a = i*pi/8+pi/count
        radius = 30*cos(pi/count)+1
        box(porcelain, (radius*sin(a), 232, radius*cos(a)), (2, 7, 2), .55, Y, a)

    # Two-piece glazed stoneware keeper.
    place(-139, top, 199, 6)
    rounded(teal, ZERO, 179, 120, 22, [(0, 10), (5, 3), (11, 0), (14, 1)])
    rounded(teal, ZERO, 159, 104, 20, [(14, 0), (21, 0)])
    rounded(porcelain, ZERO, 158, 103, 20, [(21, 0), (66, 3), (75, 7), (80, 15)])
    spin(teal, ZERO, [(80, 17), (84, 12), (93, 19), (98, 19), (102, 14)])

    # Six speckled eggs. Flared porcelain cups leave the rounded tips visible.
    place(60, top, 189, -5)
    rounded(ice, ZERO, 183, 123, 19, [(0, 6), (5, 0), (12, 0)])
    for j in range(2):
        for i in range(3):
            at = (57*(i-1), 12, 28-56*j)
            spin(teal, at, [(0, 17), (22, 27), (24, 26), (24, 24), (4, 15)], sides=count//2)
            shade = [(255, 253, 242), (232, 184, 142), (248, 223, 187)][(i+2*j)%3]
            spin(print_on(8, 138, shade), at, [(4, 7), (8, 13), (16, 19), (26, 22),
                (36, 22), (46, 20), (57, 15), (64, 9), (67, 4)], sides=12 if coarse else 24)

    # Pressed jug. Pull out the rim on the left and land both ends of
    # the C handle on the flat right facet of the straight body.
    place(237, top, 207, -9)
    spin(edge, ZERO, [(0, 52), (4, 61), (10, 63)])
    spin(finish((255, 142, 12), 49), ZERO, [(10, 57), (147, 58)])
    spin(finish((255, 182, 48), 64), ZERO, [(147, 58), (151, 59), (150, 54)])
    angles = [(i+.5)*2*pi/count for i in range(count)]
    jug = []
    for h, r, lip in [(10, 63, 0), (174, 63, 0), (202, 57, 7), (214, 61, 18),
                      (219, 61, 19), (219, 56, 19), (214, 56, 18), (202, 52, 7), (174, 58, 0)]:
        jug.append([(r*sin(a)-lip*max(0, -sin(a))**12,
                     h+.3*lip*max(0, -sin(a))**12, -r*cos(a)) for a in angles])
    loft(glass, jug[:4], False)
    loft(edge, jug[3:6], False)
    loft(glass, jug[5:], False)
    x0 = 63*cos(pi/count)
    handle = [(x0, 49, 0), (85, 49, 0), (99, 60, .55), (108, 81, 1.27), (108, 145, pi/2),
              (104, 160, 2.1), (91, 166, 2.8), (x0, 166, pi)]
    grip = [2*pi*i/12 for i in range(12)]
    loft(glass, [[(x+7*sin(a)*sin(t), y-7*sin(a)*cos(t), -5*cos(a))
                  for a in grip] for x, y, t in handle], False)

    # Snapping glass lunch boxes. The coloured gasket follows the rolled
    # lip and the clips straddle the smaller lower body.
    for i, lid in enumerate([teal, finish((216, 91, 55), 78)]):
        place(-230, middle+86*i, 225, (-5, 4)[i])
        rounded(edge, ZERO, 204, 151, 26, [(0, 6), (5, 0)])
        rounded(glass, ZERO, 220, 167, 32, [(5, 8), (57, 0), (64, 0)], False)
        rounded(print_on(12+i, 88), ZERO, 201, 148, 29, [(5, 7), (44+7*i, 0), (49+7*i, 4)])
        rounded(ice, ZERO, 226, 173, 32, [(64, 3), (67, 0), (70, 0)])
        rounded(lid, ZERO, 231, 178, 32, [(70, 0), (77, 0), (80, 3)])
        rounded(white, ZERO, 224, 171, 31, [(80, 1), (86, 5)])
        for s in (-1, 1):
            box(lid, (0, 65, s*93), (91, 26, 8), 3)
            box(ice, (0, 68, s*98), (66, 4, 2), .8)

    # A round of aged cheese cut to a wedge, with a thin russet rind.
    place(2, middle, 216, -14)
    rounded(finish((177, 121, 66), 149), ZERO, 172, 152, 22, [(0, 6), (6, 0), (15, 3)])
    wedge = [(-73, 0), (52, -56), (66, -32), (71, 0), (66, 32), (52, 56)]
    def slice_at(h, k):
        return [(k*x, h, k*z) for x, z in wedge]
    loft(print_on(10, 126), [slice_at(15, .94), slice_at(18, 1), slice_at(83, 1), slice_at(86, .96)])
    loft(finish((204, 95, 23), 126), [slice_at(86, .96), slice_at(89, .93)])

    # Preserves and dill with lithographed paper, a rolled tin seam and
    # a stepped vacuum button. The pickles stand on the jar bottom.
    for i, (x, depth, h, lid) in enumerate([(161, 179, 124, finish((162, 44, 40), 68, 138)),
                                             (294, 229, 184, brass)]):
        place(x, middle, depth, (12, -13)[i])
        spin(edge, ZERO, [(0, 44), (4, 51), (11, 52)])
        if i:
            for j in range(6):
                a = j*pi/3
                spin(finish((97+j*7, 124+j*6, 37), 76), (30*sin(a), 11, 30*cos(a)),
                     [(0, 9), (8, 14), (109+j*4, 14), (119+j*4, 11), (123+j*4, 5)], sides=12)
        else:
            spin(finish((130, 20, 46), 47), ZERO, [(11, 47), (82, 47), (84, 46)])
        spin(glass, ZERO, [(11, 52), (31, 52)], False)
        spin(print_on(i), ZERO, [(31, 52), (77+i*18, 52)], False, 4)
        spin(glass, ZERO, [(77+i*18, 52), (h-32, 52), (h-26, 50), (h-20, 44), (h-15, 44)], False)
        spin(steel, ZERO, [(h-15, 48), (h-13, 50), (h-10, 50)])
        spin(lid, ZERO, [(h-10, 49), (h, 49), (h+3, 46), (h+3, 41), (h+1, 38)])

    # The moving racks are part of yard.pack. Keep more drinks and sauces
    # on the deep shelf above the drawers, behind their entire sweep.
    place(-297, lower, 217, -10)
    # Each folded face takes one complete citrus print.
    base = [(-45, 0, -45), (45, 0, -45), (45, 0, 45), (-45, 0, 45)]
    loft(print_on(2), [base, [(x, 149, z) for x, _, z in base]], repeat=4)
    for s in (-1, 1):
        face(porcelain, [(s*45, 149, s*45), (s*45, 149, -s*45), (s*45, 190, -s*2), (s*45, 190, s*2)])
        panel = [(-45, 149, s*45), (45, 149, s*45), (45, 190, s*2), (-45, 190, s*2)]
        face(finish((229, 101, 26)), panel if s == 1 else panel[::-1])
    box(porcelain, (0, 197, 0), (90, 14, 4), 1)
    box(teal, (0, 206, 0), (90, 4, 5), 1)

    for j, (x, depth) in enumerate([(-181, 181), (-110, 280)]):
        place(x, lower, depth, 11-32*j)
        green = finish((29, 110, 85), 32, 31)
        spin(green, ZERO, [(0, 31), (5, 37), (12, 39), (55, 39)])
        spin(print_on(3), ZERO, [(55, 39), (116, 39)], False, 4)
        spin(green, ZERO, [(116, 39), (143, 39), (155, 37), (168, 31), (187, 19), (200, 16), (210, 16)])
        spin(brass, ZERO, [(210, 16), (217, 16)], False)
        spin(green, ZERO, [(217, 16), (220, 15), (222, 18), (226, 18)])
        spin(steel, ZERO, [(226, 18), (228, 19), (240, 19), (242, 16)])

    for j, (x, depth, h, body) in enumerate([(-51, 161, 195, (232, 157, 25)), (41, 199, 213, (173, 38, 21))]):
        place(x, lower, depth, 0)
        enamel = finish(body, 71)
        spin(enamel, ZERO, [(0, 30), (5, 37), (22, 38), (45, 35)])
        spin(print_on(15-j), ZERO, [(45, 35), (106, 33)], False, 2)
        spin(enamel, ZERO, [(106, 33), (h-74, 37), (h-64, 33), (h-54, 19)])
        spin(porcelain, ZERO, [(h-54, 22), (h-51, 24), (h-38, 24), (h-35, 14), (h-10, 5)])
        spin(finish((159, 32, 21)), ZERO, [(h-10, 7), (h, 6), (h+2, 4)])

    for i, (x, depth, angle) in enumerate([(152, 164, -14), (241, 191, 19), (308, 260, -23)]):
        place(x, lower, depth, angle)
        spin(steel, ZERO, [(0, 26), (3, 28), (8, 32), (12, 33)])
        spin(print_on(4+i, 73), ZERO, [(12, 33), (123, 33)], False, 2)
        spin(steel, ZERO, [(123, 33), (132, 28), (134, 28), (135, 30), (138, 30), (138, 26), (134, 25)])
        rounded(shadow, (0, 134, -11), 18, 14, 6, [(0, 0), (1.5, 0)])
        rounded(steel, (0, 134, 7), 14, 21, 6, [(0, 1), (2, 0)])
        spin(shadow, (0, 136, 10), [(0, 4), (1.5, 4)], sides=12)

    for at, bottom in seats.items():
        assert abs(at[1]-bottom) < 1e-6, f"Seat the item at {at} on its support"
    seats = None

    # Two pull-out trays. The inset upper panel sits behind the rolled
    # finger lip. Keep the opaque runners and base below the sightline.
    floor = -522
    for x in (-187, 187):
        place(x, floor, 0)
        box(finish((223, 244, 255), 80, glow=101), (0, lower-floor-11, -161), (329, 6, 110), 2)
        box(white, (0, -9, -236), (366, 18, 344), 4)
        for s in (-1, 1):
            box(frost, (s*179, 76, -254), (8, 152, 306), 2)
        box(frost, (0, 76, -403), (350, 152, 8), 2)
        box(frost, (0, 59, -69), (366, 118, 10), 3)
        box(frost, (0, 139, -97), (366, 42, 8), 2)
        box(ice, (0, 115, -83.5), (350, 6, 19), 2)
        box(ice, (0, 164, -81), (366, 8, 40), 3)
        box(steel, (0, 161, -57), (235, 14, 8), 3)
        for s in (-1, 1):
            box(ice, (s*179, 59, -87.5), (8, 118, 27), 2)
            box(ice, (s*179, 156, -254), (8, 8, 306), 2)

    seats = {}

    # Folded lettuce leaves. Concentric ruffled margins flare out from
    # the heart, with lighter tips and deeper colour in the folds.
    for k, (x, d, scale) in enumerate([(-271, 193, 1), (-105, 180, .87), (-186, 326, .8)]):
        place(x, floor, d, k*31)
        n = 32 if coarse else 64
        rings = []
        for j, (h, r) in enumerate([(0, 21), (30, 55), (66, 69), (87, 77), (98, 77),
                                    (80, 69), (125, 65), (107, 58), (146, 51), (124, 40),
                                    (155, 30), (132, 21), (150, 10)]):
            row = []
            for i in range(n):
                a = 2*pi*i/n
                fold = sin(9*a+.6*k)+.5*sin(17*a+1)
                radius = r*(1+.056*fold)
                y = h+(9*fold+5*sin(4*a+j))*(j >= 2)
                row.append(tuple(scale*v for v in (radius*sin(a), y, -radius*cos(a))))
            rings.append(row)
        for j, pair in enumerate(pairwise(rings)):
            shade = (96+10*j, 154+8*j, 38+4*j) if j%2 else (48+11*j, 127+9*j, 28+3*j)
            loft(finish(shade, 117), pair, False)
        face(finish((193, 213, 95)), rings[-1][::-1])

    # Blushed apples with ribbed shoulders and an indented stem socket.
    for k, (x, d) in enumerate([(69, 205), (177, 219), (282, 200), (128, 314), (258, 307)]):
        place(x, floor, d, k*71)
        rows = []
        for h, r in [(0, 13), (6, 26), (23, 38), (54, 47), (74, 45), (89, 35), (93, 22), (84, 7)]:
            row = []
            for i in range(count):
                a = 2*pi*i/count
                w = r*(1+.036*cos(5*a+k))
                row.append((w*sin(a), h+3*cos(a*5+k)*(h > 65 and r > 7), -w*cos(a)))
            rows.append(row)
        loft(print_on(9, 65, (255, 215+9*k, 205)), rows)
        spin(finish((91, 63, 30), 150), (0, 84, 0), [(0, 3), (24, 2)], sides=8)

    # Vary the centreline with radius to rest both tapered roots on the tray.
    for x, d, sign in [(103, 128, 1), (264, 127, -1)]:
        place(x, floor+23, d, 0)
        rows = []
        for length, r in [(-75, 3), (-62, 6), (-40, 9), (-36, 8), (-32, 11), (2, 16),
                          (18, 19), (21, 18), (24, 20), (53, 23), (63, 22), (69, 18), (71, 9)]:
            rows.append([(length*sign, r-23-r*sin(a)*sign, -r*cos(a)) for a in
                         (2*pi*i/16 for i in range(16))])
        loft(print_on(11, 122), rows)
        box(finish((109, 146, 53), 145), (74*sign, -14, 0), (6, 9, 9), 2)

    for at, bottom in seats.items():
        assert abs(floor-bottom) < 1e-6, f"Seat produce at {at} on the crisper floor"

    result, shells = bytearray(), bytearray()
    for (clear, _, paint), faces in groups.items():
        (shells if clear else result).extend(yard.painted(faces, lambda p: paint))
    return result, shells


def fridge_interior(tri):
    # Only fittings wholly inside the liner. The original white Blender
    # boards share the case paint, so distinguish those by their height.
    points = [((13.47-z)*1000, (y-1.508)*1000, (-x-5.61)*1000)
              for x, y, z, *_ in yard.CORNER.iter_unpack(tri)]
    if not all(abs(x) < 392 and -541 < y < 542 and 26 < d < 423 for x, y, d in points):
        return False
    if tri[24:27] == bytes((246, 250, 255)):
        return any(all(lo-1 < y < hi+1 for _, y, _ in points)
                   for lo, hi in [(-537, -357), (-327, -313), (-46, -32), (227, 241)])
    return True


def stock_fridge(source, out):
    out.mkdir(parents=True, exist_ok=True)
    tool = contact_tool(out)
    raw = gzip.decompress(source.read_bytes())
    pantry_labels(out)
    labelled = subprocess.check_output([tool, "labels"], cwd=out, input=raw)
    slot = 64 + struct.unpack_from("<I", labelled, 9)[0] - 1
    base = out/"labelled.pack"
    base.write_bytes(gzip.compress(labelled, compresslevel=1, mtime=0))

    food_levels = [groceries(slot, coarse) for coarse in (False, True)]

    def stock(name, raw):
        contents, shells = food_levels[int(name.endswith("-1"))]
        kept = b"".join(raw[i:i+120] for i in range(0, len(raw), 120)
                        if not fridge_interior(raw[i:i+120]))
        return kept + (shells if name.startswith("lenses") else contents)

    (CLIENT/"assets/house_props.pack").write_bytes(edit_levels(tool, base, "kitchen", "lenses", edit=stock))


def refit_fridge(source, out):
    """Retain the other rooms and all texture mips from the original pack."""
    tool = contact_tool(out)
    place(None, out, "insert", "fridge.gltf", FRIDGE_OPENING, -pi/2)
    export(out, "insert", trim(tool, "insert", yard.batches["insert"]))
    insert = out/"insert.pack"
    subprocess.run(["cargo", "das", "import", insert, out/"insert.gltf"],
                   check=True, cwd=CLIENT.parents[2])
    subprocess.run([tool, "extract", "insert"], cwd=out, check=True,
                   input=gzip.decompress(insert.read_bytes()))

    def replace(name, raw):
        corner = struct.Struct("<3f28x")

        def keep(face):
            return not old_fridge_face([(-x, y, -z) for x, y, z in corner.iter_unpack(face)])

        size = 3*corner.size
        kept = b"".join(filter(keep, (raw[i:i+size] for i in range(0, len(raw), size))))
        if name.startswith("kitchen-"):
            if not any(5.53 < -x < 5.55 and y > 1.9 and z > 13 for x, y, z in corner.iter_unpack(raw)):
                raise ValueError(f"No fixed upper door in {name}. Supply the original house_props.pack.")
            level = name.split("-")[1]
            kept += (out/f"insert-{level}.raw").read_bytes()
        return kept

    packed = edit_levels(tool, source, "kitchen", "lenses", edit=replace)
    base = out/"fitted.pack"
    base.write_bytes(packed)
    stock_fridge(base, out)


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
    furniture(public, out)
    joinery()
    posters(out)
    tool = contact_tool(out)
    for name, groups in yard.batches.items():
        clean = trim(tool, name, groups)
        missing = [key for key in groups if key.startswith("studio_") and key not in clean]
        if missing:
            raise ValueError(f"{name} lost {missing} during trimming. Separate parallel faces by over 1 mm.")
        check_supports(name, clean)
        export(out, name, clean)
    if "--preview" in sys.argv:
        return
    path = out/"house_props.pack"
    # Lower the top mip on the shared furniture atlases. Retain the
    # prints at full resolution and inherit the caller's CPU affinity.
    subprocess.run(["cargo", "das", "import", path,
                    "most=100000", "pixels=185",
                    *(f"pixels.{name}=1200" for name in yard.batches if name.startswith("poster_")),
                    *(out/f"{name}.gltf" for name in yard.batches)], check=True, cwd=CLIENT.parents[2])
    packed = edit_levels(tool, path)
    base = out/"fitted.pack"
    base.write_bytes(packed)
    stock_fridge(base, out)
    print("house_props.pack:", (CLIENT/"assets/house_props.pack").stat().st_size, "bytes")


if __name__ == "__main__":
    if sys.argv[1] == "--stock":
        stock_fridge(Path(sys.argv[2]), Path(sys.argv[3]).resolve())
    elif sys.argv[1] == "--fridge":
        refit_fridge(Path(sys.argv[2]).resolve(), Path(sys.argv[3]).resolve())
    else:
        bake(Path(sys.argv[1]).resolve()/"public", Path(sys.argv[2]).resolve())
