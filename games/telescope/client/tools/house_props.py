"""Bake the five rooms from telescope-simulator 9ea996b, in Y-up metres.

With Blender 5.2.6, Pillow (WebP, FreeType), DejaVu Serif Bold and Node:
  taskset -c 0-3 npm install --prefix "$OUT" meshoptimizer@1.1.1
  NODE_PATH="$OUT/node_modules" taskset -c 0-3 python3 -B games/telescope/client/tools/house_props.py "$REF" "$OUT"

To replace only the fridge using the original house_props.pack in OLD:
  taskset -c 0-3 blender -b -t 4 --factory-startup --python-exit-code 1 -P games/telescope/client/tools/house_furniture.py -- "$OUT" fridge
  taskset -c 0-3 python3 -B games/telescope/client/tools/house_props.py --fridge "$OLD" "$OUT"

To replace just groceries on the already fitted fridge, use the pack before this pass:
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
        // Append the paper and peel atlas without repacking any existing mesh.
        let mut parts = Arriving::default().more(&data).unwrap();
        let Part::Contents(contents) = &mut parts[0] else { unreachable!() };
        let skin = contents.skins.len();
        assert!(!contents.skins.iter().any(|n| n == "kitchen pantry"),
                "Use the original house pack before the grocery pass");
        contents.skins.push("kitchen pantry".into());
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
        let start = 9 + u32::from_le_bytes(data[5..9].try_into().unwrap()) as usize;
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
    """Eight two-ink labels, then a strip of stippled peel for the fruit."""
    image = Image.new("RGB", (1024, 1024), "#fff7de")
    pen = ImageDraw.Draw(image)
    for i, (title, caption, ink, accent) in enumerate([
        ("OAT", "ROLLED OATS", "#284962", "#d99b48"),
        ("JUICE", "VALENCIA", "#b83e1a", "#fa9b26"),
        ("MILK", "WHOLE • 3.5%", "#27557d", "#66a5ad"),
        ("Jam", "RASPBERRY", "#792645", "#cc4152"),
        ("DILL", "PICKLES", "#244d3a", "#82a349"),
        ("Fizz", "BLOOD ORANGE", "#a43329", "#e27341"),
        ("Lime", "SPARKLING", "#275e58", "#80b762"),
        ("PEAR", "NECTAR", "#455937", "#dbac37"),
    ]):
        x, y = 256*(i%4), 384*(i//4)
        reverse = i in (1, 4, 5, 7)
        if reverse:
            pen.rectangle((x, y, x+255, y+383), ink)
            ink = "#fff5dc"
        def text(label, v, size, color):
            font = ImageFont.truetype("DejaVuSans-Bold.ttf" if i in (0, 4, 6) else "DejaVuSerif-Bold.ttf", size)
            pen.text((x+128, y+v), label, color, font, anchor="mm")
        for v in (12, 361):
            pen.rectangle((x+6, y+v, x+250, y+v+9), ink)
        text(["NORTH FIELD", "Sun Grove", "DAIRY", "June’s", "BRINED", "BUBBLES", "FRESH", "ORCHARD"][i],
             51, 22, ink)
        text(title, 118, 60, ink)
        if i == 0:
            for j in range(4):
                for side in (-1, 1):
                    u = x+128+side*19
                    pen.ellipse((u-15, y+166+j*31, u+15, y+203+j*31), accent)
        elif i in (1, 5, 6):
            pen.ellipse((x+60, y+170, x+196, y+306), accent, outline=ink, width=7)
            for j in range(8):
                a = j*pi/4+.15
                pen.line((x+128, y+238, x+128+63*cos(a), y+238+63*sin(a)), ink, 5)
        elif i == 3:
            for row in range(4):
                for j in range(4-row):
                    u, v = x+128+34*(j-1.5+row*.5), y+196+26*row
                    pen.ellipse((u-20, v-20, u+20, v+20), accent, outline=ink, width=3)
        elif i == 4:
            for j in range(3):
                u = x+63+46*j
                pen.rounded_rectangle((u, y+173, u+37, y+302), 18, accent)
        else:
            pen.ellipse((x+70, y+193, x+186, y+303), accent)
            pen.polygon([(x+128, y+156), (x+78, y+221), (x+178, y+221)], accent)
            pen.ellipse((x+89, y+213, x+104, y+241), "#fffce4")
        text(caption, 330, 21, ink)
    roll = Random(430)
    pen.rectangle((0, 768, 1023, 1023), "#fbfaf5")
    for _ in range(9200):
        x, y = roll.randrange(1024), roll.randrange(770, 1024)
        pen.ellipse((x, y, x+1, y+1), (roll.randrange(216, 251), 226, 206))
    (out/"labels.rgba").write_bytes(image.convert("RGBA").tobytes())


def groceries(slot, coarse):
    # Coordinates in mm from the front of the liner. Local +Z faces the
    # viewer. The icebox and shelves remain the original Blender surfaces.
    groups = defaultdict(list)
    cream, ice, silver = (249, 238, 205), (171, 211, 201), (181, 184, 180)
    teal, ochre = (40, 102, 106), (213, 131, 43)
    count = 18 if coarse else 36
    pivot, yaw = ZERO, 0
    glass = "glass"

    def place(x, z, degrees):
        nonlocal pivot, yaw
        pivot, yaw = (x, 0, z), degrees*pi/180

    def emit(material, points, uv):
        def vertex(p, tex):
            offset = tuple(a-b for a, b in zip(p, pivot))
            x, y, z = add(pivot, rotate(offset, Y, yaw))
            return (x*.001, y*.001, z*.001, *tex)
        groups[material].append([vertex(p, tex) for p, tex in zip(points, uv)])

    def swatch(rgb, rough=160, metal=0, skin=0):
        return (*rgb, 255, rough, metal, 0, skin)

    def box(rgb, at, size, bevel=1, rough=165, angle=0):
        yard.board(lambda _, pts, uv: emit(swatch(rgb, rough), pts, [(0, 0)]*len(pts)),
                   "cream", at, size, bevel, yard.X, angle)

    def lathe(rgb, at, rings, rough=60, metal=0):
        yard.turned(lambda _, pts, uv: emit(glass if rgb == glass else swatch(rgb, rough, metal), pts, [(0, 0)]*len(pts)),
                    "cream", at, rings, count)

    def label(index, at, height, width, radius=None):
        # Constant arc length around a jar keeps the type undistorted.
        def strip(t, v):
            d = (t-.5)*width
            x, z = (d, 0) if not radius else (radius*sin(d/radius), radius*cos(d/radius))
            return add(at, (x, (.5-v)*height, z))
        def tex(t, v):
            return ((256*(index%4)+5+t*246)/1024, (384*(index//4)+4+v*376)/1024)
        n = count//2 if radius else 1
        for j in range(n):
            corners = [(j/n, 0), (j/n, 1), ((j+1)/n, 1), ((j+1)/n, 0)]
            emit(swatch((255, 255, 255), 183, 0, slot), [strip(*p) for p in corners], [tex(*p) for p in corners])

    # Folded gables, crimped seals, uncoated stock and coloured side seams.
    for i, (x, z, color) in enumerate([(-272, -161, (55, 99, 132)), (-138, -219, ochre)]):
        place(x, z, (-11, 19)[i])
        box(cream, (x, -223, z), (95, 180, 94), 2)
        box(color, (x, -297, z), (96, 17, 95), 1)
        label(i, (x, -211, z+48.6), 142, 91)
        for side in (-1, 1):
            box(color, (x, -113, z+side*23), (96, 3, 63), .6, 184, side*.75)
            # End folds sit just inside each roof panel.
            emit(swatch(color), [(x+side*47, -133, z+side*46), (x+side*47, -133, z-side*46),
                                 (x+side*47, -91, z)], [(0, 0)]*3)
        box(cream, (x, -86, z), (96, 15, 6))
        box(color, (x, -81, z), (97, 3, 7), .6)

    # Porcelain butter keeper with a thin contrasting lip and top pull.
    place(98, -166, -9)
    for center, size, color, bevel in [
        ((98, -306, -166), (224, 14, 128), ice, 5), ((98, -270, -166), (193, 59, 108), cream, 11),
        ((98, -291, -166), (196, 6, 111), teal, 2), ((98, -234, -166), (56, 15, 19), teal, 5)]:
        box(color, center, size, bevel, 49)

    # Blown milk glass. Thick aqua foot and collar, folded paper cap.
    milk = (-275, 241, -161)
    place(milk[0], milk[2], -14)
    lathe(ice, milk, [(0, 41), (3, 46), (9, 48), (13, 47)], 34)
    # Decant into a separate opaque mesh inside the clear lenses batch.
    lathe((250, 243, 220), milk, [(9, 43), (133, 43), (135, 44), (136, 42)], 76)
    lathe(glass, milk, [(12, 47), (140, 47), (147, 46), (155, 43), (171, 31),
                                 (178, 27), (188, 25), (211, 25)], 35)
    lathe(ice, milk, [(209, 25), (212, 29), (218, 30), (221, 28)], 26)
    lathe((62, 112, 147), milk, [(220, 28), (224, 30), (231, 29), (232, 25)], 137)
    label(2, (-275, 327, -161), 99, 111, 48.5)

    # Potted preserves and brined dill with rolled tin lids.
    for i, (x, z, h, color, lid) in enumerate([
            (-142, -204, 114, (111, 23, 43), (172, 41, 41)), (-14, -147, 166, (92, 107, 46), (176, 140, 62))]):
        place(x, z, (22, -17)[i])
        jar = (x, 241, z)
        lathe(ice, jar, [(0, 43), (4, 48), (10, 49)], 35)
        fill = h-(36 if i == 0 else 49)
        lathe(color, jar, [(7, 45), (fill, 45), (fill+2, 46), (fill+3, 44)], 64)
        lathe(glass, jar, [(9, 49), (h-25, 49), (h-20, 47), (h-15, 42), (h-8, 42)], 34)
        lathe(lid, jar, [(h-9, 45), (h-7, 47), (h+3, 47), (h+5, 44)], 76, 159)
        lathe(silver, jar, [(h-8, 47), (h-6, 48), (h-4, 47)], 68, 207)
        label(i+3, (x, 241+h*.38, z), h*.44, 109, 50.55)

    for i, (x, z, color) in enumerate([(152, -130, (185, 63, 43)), (258, -194, (62, 142, 117)), (183, -217, ochre)]):
        place(x, z, (-21, 12, 18)[i])
        can = (x, 241, z)
        lathe(silver, can, [(0, 27), (3, 30), (8, 33)], 64, 219)
        lathe(color, can, [(7, 33), (123, 33), (132, 29)], 94, 112)
        lathe(silver, can, [(131, 29), (133, 30), (136, 30), (136, 27), (134, 26)], 66, 224)
        box(silver, (x, 377, z), (12, 2, 25), .8, 65)
        label(i+5, (x, 307, z), 99, 87, 34.5)

    # A flared stoneware fruit bowl, a shallow citrus tray and loose fruit.
    place(0, 0, 0)
    lathe(teal, (-159, -32, -213), [(0, 69), (7, 74), (15, 92), (45, 126), (56, 129),
                                   (58, 124), (52, 120), (12, 77)], 52)
    lathe(ice, (150, -32, -192), [(0, 83), (6, 88), (24, 119), (28, 118), (28, 111), (8, 78)], 48)
    fruit = [
        (-211, -13, -181, 43, 0), (-119, -17, -188, 45, 0), (-175, -19, -267, 39, 0),
        (101, -23, -167, 39, 1), (188, -24, -159, 41, 1), (169, -24, -238, 36, 2),
        (298, -32, -161, 35, 2),
    ]
    for k, (x, y, z, r, species) in enumerate(fruit):
        place(x, z, (-17, 8, 12, -21, 13, 20, -16)[k])
        n = 16 if coarse else 32
        def surface(i, j):
            a = 2*pi*i/n
            t = pi*(j+.04)/(n//2+.08)
            lobe = cos(5*a+k)*.044
            width = r*sin(t)*(1+lobe-.09*cos(t) if not species else 1+lobe*.25)
            h = r*(1-cos(t))
            if not species:
                h += r*(.24*cos(t)**9 + .035*sin(a*5)*cos(t)**6 - .16)
            if species == 2:
                h *= .92
            u, v = .01+.98*i/n, .77+.22*j/(n//2)
            return (x+width*cos(a)*(1.34 if species==2 else 1)+.05*h, y+h, z+width*sin(a)), (u, v)
        for j in range(n//2):
            for i in range(n):
                points, uv = zip(*(surface(a, b) for a, b in ((i, j), (i, j+1), (i+1, j+1), (i+1, j))))
                emit(("fruit", 3 if k == 1 else species), points, uv)
        if species == 0:
            box((97, 64, 30), (x+4, y+r*1.84, z), (4, 26, 4), .8, 190, .34)
        elif species == 1:
            lathe((91, 111, 45), (x+4, y+r*2-1, z),[(0, 6), (3, 2)], 142)

    def peel(p, species):
        a, b = p[3:]
        blush = sin(6*pi*a+11*b)*.5+.5
        color = [(181+45*blush, 43+22*blush, 35), (245, 117+37*blush, 21), (247, 196+22*blush, 42),
                 (139+34*blush, 180, 53)][species]
        return swatch(tuple(map(round, color)), [78, 121, 108, 81][species], 0, slot)

    result, shells = bytearray(), bytearray()
    for mat, faces in groups.items():
        # Leave the front 110 mm completely clear for the swinging bins.
        world = [[(*add(FRIDGE_OPENING, (.044-z, y, x)), u, v) for x, y, z, u, v in face] for face in faces]
        if mat == glass:
            shells.extend(yard.painted(world, lambda p: swatch((215, 239, 235), 22)))
        else:
            result.extend(yard.painted(world, lambda p: peel(p, mat[1]) if mat[0] == "fruit" else mat))
    assert all(-x > FRIDGE_OPENING[0]+.110 for x, *_ in yard.CORNER.iter_unpack(result+shells)), (
        "Move groceries back past the 110 mm door-bin clearance.")
    return result, shells


def stock_fridge(source, out):
    out.mkdir(parents=True, exist_ok=True)
    tool = contact_tool(out)
    raw = gzip.decompress(source.read_bytes())
    slot = 64 + struct.unpack_from("<I", raw, 9)[0]
    pantry_labels(out)
    labelled = subprocess.check_output([tool, "labels"], cwd=out, input=raw)
    base = out/"labelled.pack"
    base.write_bytes(gzip.compress(labelled, compresslevel=1, mtime=0))

    food_levels = [groceries(slot, coarse) for coarse in (False, True)]

    def stock(name, raw):
        contents, shells = food_levels[int(name.endswith("-1"))]
        if name.startswith("lenses"):
            return raw + shells
        # Only faces wholly within the three shelf interiors. Keep the
        # wall diffusers, shelf edges, ventilation slots and crisper.
        def food(tri):
            return all(5.665 < -x < 5.99 and abs(z-13.47) < .35 and
                       any(lo < y < hi for lo, hi in ((1.194, 1.46), (1.475, 1.73), (1.748, 1.999)))
                       for x, y, z,*_ in yard.CORNER.iter_unpack(tri))
        kept = b"".join(tri for i in range(0, len(raw), 120) if not food(tri := raw[i:i+120]))
        return kept + contents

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
