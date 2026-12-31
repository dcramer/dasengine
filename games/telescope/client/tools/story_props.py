# /// script
# dependencies = ["pillow==11.3.0"]
# ///
"""RUSTUP_TOOLCHAIN=1.100.1 taskset -c 8-11 uv run games/telescope/client/tools/story_props.py
--check rebuilds without writing. --render adds Cycles sheets in /tmp/story_props_preview.
Uses Blender 5.2.6 and the system URW Base 35 fonts.

Design in mm, Blender Z up, mailbox faces -Y. Moving shapes are modelled
at the origin. Add HINGE and BOLT in the post frame after applying local
+X rotations of 0..90 degrees. With gear::IMPORT, (x,y,z) becomes (x,z,-y).
"""
import gzip
import json
from math import cos, exp, hypot, pi, radians, sin, tau
from pathlib import Path
from random import Random
import subprocess
import sys
from tempfile import TemporaryDirectory

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve()
ROOT = HERE.parents[4]
PREVIEW = Path("/tmp/story_props_preview")
HINGE = (0, -370, 1099)
BOLT = (108, -240, 1190)
NAMES = ("mailbox_post", "mailbox_door", "mailbox_flag",
         "workbench_clipboard", "mail_envelope", "delivery_parcel")
TILES = ("cedar", "enamel", "number", "brush", "ticket", "mail", "carton", "lid", "fibre")
FAR = False
if "bpy" in sys.modules:
    sys.path.insert(0, str(HERE.parent))
    import bmesh
    import bpy
    from mathutils import Matrix, Vector
    from mathutils.bvhtree import BVHTree
    from house_furniture import SURFACES, board, bridge, mesh, rod, textures, turned
else:
    from PIL import Image, ImageDraw, ImageFont

# The same address, star, order number and optical house recur across the set.
INK, TEAL, RED, GOLD = "#233747", "#22595c", "#ae4933", "#ecc579"
BOLD, SERIF, HAND = "NimbusSans-Bold", "P052-Bold", "Z003-MediumItalic"


def label(d, x, y, text, size, fill=INK, face=BOLD, anchor="mm"):
    font = ImageFont.truetype("/usr/share/fonts/opentype/urw-base35/"+face+".otf", size)
    d.text((x, y), text, font=font, anchor=anchor, fill=fill,
           stroke_width=int(face == HAND and size >= 44))


def star(x, y, r):
    return [(x+r*a, y+r*b) for a, b in
            ((0, -1.32), (.21, -.24), (1, 0), (.21, .24), (0, 1.32),
             (-.21, .24), (-1, 0), (-.21, -.24))]


def orbit(d, x, y, r, ink, paper):
    d.ellipse((x-r, y-r, x+r, y+r), ink)
    for k, c in [(6, paper), (0, ink)]:
        d.polygon([(x-1.8*r, y+.7*r+k), (x-.48*r, y+.04*r+k),
                   (x+1.8*r, y-.73*r+k), (x+.32*r, y+.02*r+k)], c)
    d.polygon(star(x-r, y-r, r*.39), ink)


def ticket():
    im = Image.new("RGB", (768, 1024), "#faefd3")
    d = ImageDraw.Draw(im)
    for i in range(10):
        d.line((42, 373+i*63, 723, 373+i*63), "#aac3bf", 2)
    d.line((109, 290, 109, 964), "#dc987f", 2)
    d.line((42, 169, 722, 169), TEAL, 4)
    d.line((42, 283, 722, 283), TEAL, 3)
    orbit(d, 101, 228, 30, TEAL, "#faefd3")
    label(d, 363, 212, "OPTICAL REPAIR", 44, TEAL)
    label(d, 358, 254, "J U N I P E R    R I D G E    /    S H O P", 17, TEAL)
    label(d, 632, 224, "Nº  0317", 30, RED, SERIF)
    label(d, 319, 343, "Refractor   /   80 mm", 55, INK, HAND)
    label(d, 607, 342, "Oct. 12", 43, INK, HAND)
    for i, line in enumerate(("Clean objective", "Adjust finder", "Replace focuser knob")):
        y = 409+63*i
        d.rectangle((61, y-12, 84, y+11), outline=TEAL, width=3)
        if i < 2:
            d.line([(58, y-9), (73, y+10), (99, y-19)], RED, 6)
        label(d, 140, y, line, 44, INK, HAND, "lm")

    # Pencil construction lines and a loose pen drawing of the damaged scope.
    rng = Random(31)

    def pen(points, color=INK, w=3):
        for off, width in [(2, 1), (0, w)]:
            d.line([(x+rng.uniform(-2, 2)+off, y+rng.uniform(-2, 2)) for x, y in points],
                   color, width, joint="curve")

    pen([(121, 803), (623, 585)], "#86969a", 1)
    for a, b, h in [(0, 46, 51), (46, 261, 39), (261, 328, 48), (-30, 0, 23), (-64, -30, 14)]:
        pen([(236+u*.92+v*.4, 753-u*.4+v*.92) for u, v in
             [(a, h), (b, h), (b, -h), (a, -h), (a, h)]])
        for j in range(a+4, b, 9):
            pen([(236+j*.92+.4*h, 753-j*.4+.92*h),
                 (239+j*.92+.23*h, 751-j*.4+.6*h)], "#50637b", 1)
    pen([(328, 671), (321, 649), (407, 611), (417, 636), (328, 671)])
    pen([(335, 753), (349, 786), (394, 767), (381, 734)])
    for x in (263, 376, 482):
        pen([(370, 773), (x, 866)])
    d.ellipse((229, 776, 265, 811), outline=INK, width=4)
    d.ellipse((210, 760, 281, 824), outline=RED, width=4)
    pen([(273, 805), (302, 842), (276, 890)], RED)
    label(d, 425, 922, "new part on order!", 48, RED, HAND)
    label(d, 168, 987, "FIELD SERVICE   /   COPY  1", 16, TEAL)
    for radius in (96, 100, 104):
        d.arc((566, 727, 566+2*radius, 727+2*radius), 85, 322, "#e6cca7", 2)
    return im


def stationery():
    paper = "#f1dfb6"
    im = Image.new("RGB", (1024, 1024), paper)
    d = ImageDraw.Draw(im)
    label(d, 160, 64, "TELEVEW   /   OPTICS", 24, TEAL, SERIF)
    label(d, 160, 97, "P.O. BOX  317    •    SUMMIT", 16, TEAL)
    for y, line in [(222, "The Astronomer"), (310, "42 Juniper Road"), (394, "Juniper Ridge")]:
        label(d, 505, y, line, 75, INK, HAND)
    d.arc((284, 427, 727, 462), 184, 344, INK, 3)
    # Perforated night landscape stamp.
    d.rectangle((793, 31, 982, 202), "#fff8e2")
    for x in range(798, 983, 12):
        for y in (31, 202):
            d.ellipse((x-3, y-3, x+3, y+3), paper)
    for y in range(35, 202, 12):
        for x in (793, 982):
            d.ellipse((x-3, y-3, x+3, y+3), paper)
    d.rectangle((804, 43, 971, 190), INK)
    d.ellipse((861, 58, 916, 113), GOLD)
    for x, y in [(836, 85), (940, 65), (928, 94)]:
        d.polygon(star(x, y, 6), "#fff6df")
    d.polygon([(805, 126), (847, 98), (902, 134), (951, 100), (970, 122),
               (970, 151), (805, 151)], "#4e8384")
    d.polygon([(805, 128), (862, 140), (913, 109), (970, 132),
               (970, 151), (805, 151)], "#bd6341")
    label(d, 888, 171, "RIDGE    68", 24, GOLD)
    for i in range(4):
        d.line([(655+x, 99+i*17+6*sin(x*.046)) for x in range(207)], "#655048", 3)
    for r in (58, 66):
        d.ellipse((756-r, 125-r, 756+r, 125+r), outline="#655048", width=3)
    # The reverse uses the lower half of this atlas.
    d.polygon([(0, 1024), (512, 694), (1024, 1024)], "#ebd6aa", "#b39970", 4)
    d.polygon([(0, 512), (490, 859), (534, 859), (1024, 512)], "#ceb892")
    d.polygon([(0, 512), (495, 852), (529, 852), (1024, 512)], "#fae9c1")
    return im


def shipping():
    kraft, white = "#b88354", "#fff9ec"
    im = Image.new("RGB", (1024, 1024), kraft)
    d = ImageDraw.Draw(im)
    # Two flaps and their common tape run lengthwise.
    for a, b, color in [(415, 609, "#cf995e"), (505, 519, "#a97344"),
                        (509, 515, "#795333"), (419, 422, "#e6b678")]:
        d.rectangle((0, a, 1024, b), color)
    for y in [30, 936]:
        for x in range(48, 1010, 62):
            d.line((x, y, x+36, y+48), "#845233", 15)
    d.rounded_rectangle((95, 131, 741, 847), 12, "#865c3c")
    d.rounded_rectangle((94, 127, 739, 842), 11, white)
    d.rectangle((109, 144, 723, 327), TEAL)
    orbit(d, 202, 232, 48, white, TEAL)
    label(d, 493, 210, "TELEVEW", 75, white, "NimbusSans-BoldItalic")
    label(d, 491, 283, "O P T I C S    P O S T", 30, white)
    label(d, 218, 380, "SHIP TO", 32, TEAL)
    label(d, 368, 442, "42 JUNIPER RD", 51)
    label(d, 342, 507, "JUNIPER RIDGE", 42)
    d.rounded_rectangle((574, 353, 704, 545), 9, RED)
    label(d, 639, 418, "2", 102, white)
    label(d, 639, 512, "DAY", 29, white)
    d.line((128, 579, 701, 579), INK, 4)
    rng = Random(317)
    x = 139
    while x < 689:
        w = rng.choice([3, 4, 5, 9, 12])
        d.rectangle((x, 617, x+w, 749), INK)
        x += w+rng.choice([5, 7, 9])
    label(d, 418, 794, "TV   0317   80     /     001   OF   001", 26)
    d.rectangle((798, 703, 973, 877), RED)
    for x in (845, 923):
        d.line((x, 840, x, 760), white, 14)
        d.polygon([(x-30, 764), (x, 730), (x+30, 764)], white)
    d.line((820, 850, 952, 850), white, 9)
    return im


def sides():
    im = Image.new("RGB", (1024, 1024), "#b88354")
    d = ImageDraw.Draw(im)
    orbit(d, 295, 253, 96, INK, "#b88354")
    label(d, 657, 232, "TELEVEW", 85, INK, "NimbusSans-BoldItalic")
    label(d, 657, 311, "P R E C I S I O N   O P T I C S", 22)
    for x in (52, 902):
        d.line((x, 57, x+69, 57), INK, 5)
        d.line((x, 64, x+69, 64), INK, 3)
    label(d, 211, 439, "TV-80    /    LOT   0317", 24)
    d.rounded_rectangle((584, 671, 925, 864), 9, outline=INK, width=6)
    label(d, 755, 816, "F R A G I L E", 37)
    for x in (708, 802):
        d.line((x, 770, x, 719), INK, 11)
        d.polygon([(x-24, 726), (x, 695), (x+24, 726)], INK)
    for y in (512, 917):
        d.rectangle((415, y, 609, y+106), "#cf995e")
        d.line((512, y, 512, y+106), "#956239", 5)
    for y in (0, 512):
        for x in (1, 1023):
            for _ in range(67):
                t = Random(y+x+_ * 101)
                v = y+t.randrange(510)
                d.line((x, v, x+(1 if x < 512 else -1)*t.randrange(3, 32), v+t.randrange(-8, 9)),
                       t.choice(["#d0a475", "#dfb681", "#93603c"]), 2)
    return im

def patterns(out):
    rng = Random(31)
    fibre = Image.new("RGB", (384, 512), "#935633")
    d = ImageDraw.Draw(fibre)
    for _ in range(9900):
        x, y = rng.randrange(384), rng.randrange(512)
        d.line((x, y, x+rng.randrange(-4, 5), y+rng.randrange(1, 4)),
               rng.choice(["#ad7048", "#864827", "#854320", "#a66239"]), 1)
    for i in range(80):
        x, y = rng.randrange(383), rng.randrange(511)
        d.line((x, y, x+30, y+37), "#aa6b47", 1)
    stamp = "#542f20"
    d.rounded_rectangle((84, 360, 300, 445), 12, outline=stamp, width=3)
    label(d, 192, 388, "JUNIPER RIDGE", 21, stamp, SERIF)
    label(d, 192, 421, "WORKSHOP   •   07", 16, stamp)
    fibre.save(out/"fibre.png")
    rng = Random(418)
    number = Image.new("RGB", (512, 512), "#344e55")
    d = ImageDraw.Draw(number)
    label(d, 256, 275, "42", 183, "#fae6b2", SERIF)
    for x, y, r in [(256, 142, 24), (197, 146, 7), (315, 146, 7)]:
        d.polygon(star(x, y, r), GOLD)
    for x in (164, 348):
        d.line((x-36, 386, x+36, 386), GOLD, 3)
    d.polygon(star(256, 386, 11), GOLD)
    for _ in range(850):
        x, y = rng.randrange(512), rng.randrange(512)
        d.line((x, y, x+rng.randrange(1, 5), y-1), "#425c61", 1)
    for name, image in [("number", number), ("mail", stationery()), ("ticket", ticket()),
                        ("carton", sides()), ("lid", shipping())]:
        # Sparse flecks survive the block compressor without filling every block.
        d = ImageDraw.Draw(image)
        for _ in range(6200 if name in ("carton", "lid") else 2000):
            x, y = rng.randrange(image.width), rng.randrange(image.height)
            rgb = image.getpixel((x, y))
            k = rng.choice((10, -12, -8))
            d.line((x, y, x+rng.randrange(1, 5), y), tuple(c+k for c in rgb))
        image.save(out/(name+".png"))
        if name in ("carton", "lid"):
            orm = Image.new("RGB", image.size, (255, 230, 0))
            d = ImageDraw.Draw(orm)
            if name == "lid":
                d.rectangle((0, 415, 1024, 609), (255, 98, 0))
                d.rounded_rectangle((94, 127, 739, 842), 11, (255, 178, 0))
            else:
                for y in (512, 917):
                    d.rectangle((415, y, 609, y+106), (255, 98, 0))
            orm.save(out/(name+"-r.png"))

    for name, base, size in [("cedar", (163, 113, 78), 256), ("enamel", (52, 78, 85), 128),
                             ("brush", (228, 227, 223), 128)]:
        color, normal, orm = [Image.new("RGB", (size, size)) for _ in range(3)]
        pores = [rng.randrange(-10, 11) for _ in range(size)]
        for y in range(size):
            for x in range(size):
                if name == "cedar":
                    u = x+2*sin(tau*y/256)+.8*sin(tau*(y+x)/128)
                    knot = 0
                    for a, b in [(67, 84), (185, 181)]:
                        r = hypot(x-a, (y-b)*1.55)
                        u += (x-a)*2*exp(-(r/20)**2)
                        knot += exp(-(r/11)**2)*(50+27*cos(r*1.9))
                    t = (u/14+sin(u*.137)*.24) % 1
                    h = round(7*sin(u*.23)+pores[int(u)%256]-knot-32*t**8+rng.uniform(-6, 6))
                    dx, dy, scatter = round(-h*.55), rng.randrange(-3, 4), 215
                elif name == "brush":
                    h = pores[y]
                    dx, dy, scatter = 0, h, 222
                else:
                    h = round(3*cos(tau*(x+y)/64)*sin(tau*x/32)+rng.uniform(-3, 3))
                    dx, dy, scatter = h, rng.randint(-4, 4), 206
                color.putpixel((x, y), tuple(v+h for v in base))
                normal.putpixel((x, y), (128+dx, 128+dy, 254))
                orm.putpixel((x, y), (255, scatter-h, 255))
        for suffix, image in [("", color), ("-n", normal), ("-r", orm)]:
            image.save(out/(name+suffix+".png"))


def finishes():
    def paint(name, rgb, rough, metal=0):
        material = bpy.data.materials.new(name)
        p = material.node_tree.nodes["Principled BSDF"].inputs
        p["Base Color"].default_value = (*rgb, 1)
        p["Roughness"].default_value = rough
        p["Metallic"].default_value = metal
        material.use_backface_culling = True

    for name, rough, metal in [("cedar", .94, 0), ("enamel", .55, .32), ("number", .46, .32),
                               ("brush", .33, .88), ("ticket", .83, 0), ("mail", .81, 0),
                               ("lid", 1, 0), ("carton", 1, 0), ("fibre", .77, 0)]:
        paint(name, (1, 1, 1), rough, metal)
    paint("fold", (.06, .107, .121), .38, .49)
    paint("rim", (.13, .20, .21), .35, .57)
    paint("black", (.019, .024, .027), .58)
    paint("nickel", (.41, .43, .42), .34, .8)
    paint("bronze", (.69, .39, .133), .32, .75)
    paint("signal", (.7, .043, .019), .39, .22)
    paint("edge", (.93, .089, .035), .35, .33)
    paint("hardboard", (.26, .112, .042), .72)
    paint("kraft", (.48, .238, .094), .86)
    paint("buff", (.68, .46, .23), .81)
    paint("paper", (.84, .71, .48), .82)
    paint("wax", (.37, .025, .009), .49)
    paint("ochre", (.96, .42, .038), .37)
    paint("eraser", (.7, .2, .12), .64)
    paint("floor", (.28, .25, .22), .89)


def mm(v):
    return Vector(v)*.001


def block(mat, center, size, bevel=0):
    return board(mat, mm(center), mm(size), 0 if FAR else bevel*.001)


def pin(mat, a, b, radius, end=None, sides=20):
    return rod(mat, mm(a), mm(b), radius*.001, (end or radius)*.001,
               max(6, sides//2) if FAR else sides)


def profile(mat, at, rings, axis=(0, 0, 1), sides=24):
    obj = turned(mat, mm(at), [(z*.001, r*.001) for z, r in rings], sides//2 if FAR else sides)
    obj.rotation_euler = Vector(axis).to_track_quat("Z", "Y").to_euler()
    return obj


def slab(mat, outline, low, high, axis=2, bevel=0):
    """Extrude a CCW polygon in XY, YZ or ZX. Keep the two end caps planar."""
    n = len(outline)
    xyz = [(x, y, z) for z in (low, high) for x, y in outline]
    # Map XY -> YZ (+X extrusion) or ZX (+Y extrusion).
    verts = [mm(((z, x, y), (y, z, x), (x, y, z))[axis]) for x, y, z in xyz]
    faces = bridge(n, 2)+[tuple(reversed(range(n))), tuple(range(n, 2*n))]
    return mesh(mat, verts, faces, 0 if FAR else bevel*.001)


def printed(obj, tile, direction, uv):
    data = obj.data
    data.materials.append(bpy.data.materials[tile])
    for face in data.polygons:
        if face.normal.dot(Vector(direction)) < .9999:
            continue
        face.material_index = len(data.materials)-1
        for i in face.loop_indices:
            v = data.vertices[data.loops[i].vertex_index].co*1000
            data.uv_layers.active.data[i].uv = uv(*v)


def arch(r, base):
    # Front outline clockwise in XZ, so the cut ends face outwards along Y.
    n = 12 if FAR else 32
    return [(-r, base)]+[(-r*cos(pi*i/n), 145+r*sin(pi*i/n)) for i in range(n+1)]+[(r, base)]


def shell(mat, rings, z):
    """Roll the sheet around the opening, including the returns on all four edges."""
    n = len(arch(1, 0))
    verts = [mm((x, y, z+h)) for y, r, bottom in rings for x, h in arch(r, bottom)]
    faces = bridge(n, len(rings)+1)
    obj = mesh(mat, verts, [tuple(i % len(verts) for i in f) for f in faces])
    for i, face in enumerate(obj.data.polygons):
        face.use_smooth = 0 < i % n < n-2 and abs(face.normal.y) < .1
    return obj


def mailbox_post():
    block("cedar", (0, 0, 514), (96, 96, 1028), 5)
    block("cedar", (0, -115, 1060), (118, 476, 70), 4)
    slab("cedar", [(-286, 1028), (-46, 788), (-46, 882), (-192, 1028)], -36, 36, 0, 4)
    # Through bolts with aged brass washers and dark hex heads.
    for s in (-1, 1):
        for y, z, w in [(0, 1060, 59), (0, 984, 48), (-239, 1010, 36), (-69, 839, 36)]:
            pin("bronze", (s*(w-.8), y, z), (s*(w+2), y, z), 12)
            pin("black", (s*(w+1), y, z), (s*(w+8), y, z), 8, 7.5, 6)
    shell("enamel", [(-362, 95, 0), (138, 95, 0), (138, 91, 8), (-362, 91, 8)], 1095)
    for y in (-357, 128):
        shell("rim", [(y-5, 94, 1.6), (y-3, 97.5, -2.5), (y+3, 97.5, -2.5),
                      (y+5, 94, 1.6), (y+3, 92.8, 2.6), (y-3, 92.8, 2.6)], 1095)
    slab("fold", [(1095+h, x) for x, h in arch(92, 6)], 132, 139.5, 1)
    for s in (-1, 1):
        block("fold", (s*95.5, -114, 1111), (6, 469, 14), 1.6)
        for y in (-324, -146, 96):
            pin("bronze", (s*96, y, 1111), (s*100, y, 1111), 4.3, 3.7)
        block("fold", (s*80, -354, 1095), (17, 34, 10), 1.3)
        pin("nickel", (s*70, -370, 1099), (s*91, -370, 1099), 6)
        pin("bronze", (s*90, -370, 1099), (s*94, -370, 1099), 4)
    block("fold", (0, -333, 1335), (36, 61, 6), 2)
    pin("bronze", (0, -318, 1337), (0, -318, 1340), 5, 4)
    profile("black", (94, -240, 1190), [(0, 18), (5, 18), (7, 16), (9, 14)], (1, 0, 0))
    pin("nickel", (102, -240, 1190), (105.35, -240, 1190), 7)
    pin("bronze", (111, -240, 1190), (117, -240, 1190), 12, 10)
    pin("black", (116, -240, 1190), (121, -240, 1190), 7, 6, 6)


def mailbox_door():
    door = slab("fold", [(h-4, x) for x, h in arch(94, 11)], -4, 6, 1)
    printed(door, "number", (0, -1, 0), lambda x, y, z: (.5+x/192, z/242))
    shell("rim", [(-7, 92, 13), (-3, 92, 13), (-3, 87, 18), (-7, 87, 18)], -4)
    pin("fold", (-68, 0, 0), (68, 0, 0), 6)
    block("fold", (0, 0, 6), (129, 4, 9), 1.3)
    # Rolled pull, with a recess behind the return for a fingertip.
    slab("bronze", [(-37, 218), (-31, 218), (-31, 229), (-1, 229), (-1, 235),
                    (-37, 235)], -16, 16, 0, 1.9)
    block("fold", (0, -6, 212), (37, 8.6, 32), 2)
    for s in (-1, 1):
        pin("bronze", (s*9, -8, 205), (s*9, -12, 205), 3.5, 3)


def mailbox_flag():
    slab("signal", [(-13, -8), (-7, -13), (213, -13), (217, -9), (217, 54),
                    (213, 58), (159, 58), (155, 54), (155, 10), (-9, 10), (-13, 6)],
         -2.5, 2.5, 0, 1.1)
    block("edge", (3, 85, -2), (3.5, 126, 5), 1.3)
    pin("edge", (-2, 217, -8), (-2, 217, 54), 4)
    pin("edge", (-2, 155, 14), (-2, 155, 54), 3.5)

def workbench_clipboard():
    base = block("hardboard", (0, 0, 3.3), (230, 320, 6.6), 3)
    printed(base, "fibre", (0, 0, -1), lambda x, y, z: (.5-x/230, .5+y/320))
    printed(base, "fibre", (0, 0, 1), lambda x, y, z: (.5+x/230, .5+y/320))
    block("buff", (-1, -7, 7.4), (199, 278, 2), .6).rotation_euler.z = -.014
    page = block("paper", (-2, -7, 9.2), (196, 275, 2), .55)
    printed(page, "ticket", (0, 0, 1), lambda x, y, z: (.5+x/196, .5+y/275))
    # Pressed-steel spring clip. The rolled back edge encloses a transverse pin.
    block("brush", (0, 141, 8.4), (106, 29, 6.2), 2)
    for s in (-1, 1):
        profile("nickel", (s*44, 143, 11), [(0, 5), (1.5, 5), (2.5, 4), (3, 2)])
        block("black", (s*44, 143, 14.35), (5, 1.3, 1.8), .3).rotation_euler.z = .52*s
    pin("nickel", (-39, 133, 17), (39, 133, 17), 3.2)
    for x in (-34, 34):
        pin("brush", (x-4, 133, 17), (x+4, 133, 17), 6)
    for i in range(-5, 6):
        x = i*3.3
        pin("black", (x-1.45, 133, 17), (x+1.45, 133, 17), 4.9)
    for x in (-25, 25):
        slab("brush", [(103, 11), (107, 11), (109, 15), (152, 23), (152, 26),
                       (106, 18)], x-5, x+5, 0, .75)
    block("brush", (0, 147, 24), (48, 13, 6), 1.8).rotation_euler.x = .17
    block("nickel", (0, 112, 17), (47, 8, 8.5), 1.7).rotation_euler.x = .17
    block("brush", (0, 106, 14.8), (97, 11, 4.4), 1.8)
    for s in (-1, 1):
        block("black", (s*46, 106, 14.5), (15, 14, 9), 2)
    # Hexagonal lacquer, exposed wood, graphite, crimped ferrule and rubber.
    parts = []
    for mat, y0, y1, r, end, sides in [
            ("black", -90, -86.5, .32, 1.12, 10), ("buff", -86.5, -70, 1, 4.3, 6),
            ("ochre", -71, 64, 4.25, 4.25, 6), ("bronze", 63, 76, 4.48, 4.48, 16),
            ("eraser", 75, 84, 4.15, 4.05, 16)]:
        obj = pin(mat, (0, y0, 0), (0, y1, 0), r, end, sides)
        if sides == 6:
            for p in obj.data.polygons:
                p.use_smooth = False
        parts.append(obj)
    for y in (65, 69, 73):
        parts.append(pin("nickel", (0, y, 0), (0, y+1.5, 0), 4.8))
    for obj in parts:
        obj.location = mm((78, 47, 14.55))+Matrix.Rotation(-.13, 3, "Z") @ obj.location
        obj.rotation_euler = (Matrix.Rotation(-.13, 3, "Z") @ obj.rotation_euler.to_matrix()).to_euler()


def mail_envelope():
    letter = block("paper", (0, 0, 4.2), (220, 110, 3.6), 1.1)
    printed(letter, "mail", (0, 0, 1), lambda x, y, z: (.5+x/220, .75+y/220))
    printed(letter, "mail", (0, 0, -1), lambda x, y, z: (.5+x/220, .25-y/220))
    # A little irregularity in the pooled sealing wax, with a pressed star.
    n = 16 if FAR else 36
    rim = [(cos(a)*r, 15+sin(a)*r) for i in range(n) for a in [tau*i/n]
           for r in [12.8+.7*sin(5*a)+.33*cos(9*a)]]
    slab("wax", rim, 1.16, 2.7, bevel=.46)
    slab("bronze", star(0, 15, 6.8), 0, 1.25)


def delivery_parcel():
    box = block("kraft", (0, 0, 110.8), (360, 280, 218.4), 5)
    for s in (-1, 1):
        printed(box, "carton", (0, s, 0), lambda x, y, z: (.5-s*x/360, .75+z/440))
        printed(box, "carton", (s, 0, 0), lambda x, y, z: (.5+s*y/280, .25+z/440))
    printed(box, "lid", (0, 0, 1), lambda x, y, z: (.5+x/360, .5+y/280))
    # Folded lower seam and exposed compressed corrugation along the shoulders.
    for s in (-1, 1):
        block("buff", (s*179.9, 0, 213), (3.6, 261, 4.5), 1.2)
        block("buff", (s*179.9, 0, 7), (3.6, 261, 4.5), 1.2)
    block("buff", (0, 0, 1.5), (353, 51, 3), .7)


def prepare():
    for obj in list(bpy.context.scene.objects):
        bpy.data.objects.remove(obj, do_unlink=True)
    bpy.data.orphans_purge(do_recursive=True)
    SURFACES.clear()
    SURFACES.update({k: k for k in TILES})
    finishes()


def make(name):
    before = set(bpy.context.scene.objects)
    globals()[name]()
    bpy.context.view_layer.update()
    objects = [o for o in bpy.context.scene.objects if o not in before]
    for obj in objects:
        bm = bmesh.new()
        bm.from_mesh(obj.data)
        if (not all(e.is_manifold and e.is_contiguous for e in bm.edges)
                or not all(v.is_manifold for v in bm.verts) or bm.calc_volume(signed=True) <= 0):
            raise ValueError(f"Check winding and close {name} {obj.name} at {obj.location}")
        bm.free()
        mat = obj.data.materials[0].name
        if mat in ("cedar", "brush", "enamel"):
            for i, loop in enumerate(obj.data.uv_layers.active.data):
                u, v = loop.uv
                if mat == "cedar":
                    corner = obj.data.loops[i]
                    x, y, z = obj.data.vertices[corner.vertex_index].co
                    across = abs(corner.normal.x) > .7
                    if obj.location.z == 0:  # Mitred brace, grain along the diagonal.
                        u = (y+z)*.707 if across else x
                        v = (z-y)*.707
                    loop.uv = (.5+(u-.5)*2.1, v+(.29 if across else 0))
                elif mat == "brush":
                    loop.uv = (v*2, u*3)
                else:
                    loop.uv = (u*2, v*2)
    return objects


def sweep(fixed, door, flag):
    def tree(objs):
        verts, faces = [], []
        for obj in objs:
            base = len(verts)
            verts.extend(obj.matrix_world @ v.co for v in obj.data.vertices)
            faces.extend(tuple(base+i for i in f.vertices) for f in obj.data.polygons)
        return BVHTree.FromPolygons(verts, faces)

    stationary = tree(fixed)
    for angle in range(91):
        for parts, origin in ((door, HINGE), (flag, BOLT)):
            move = Matrix.Translation(mm(origin)) @ Matrix.Rotation(radians(angle), 4, "X")
            for obj, rest in parts:
                obj.matrix_world = move @ rest
        bpy.context.view_layer.update()
        for parts in (door, flag):
            if stationary.overlap(tree([o for o, _ in parts])):
                for o in fixed:
                    for p, _ in parts:
                        if tree([o]).overlap(tree([p])):
                            print(o.name, o.location, p.name, p.location)
                raise ValueError(f"Clear {parts[0][0].name} from post at {angle} degrees")
    print("Sweep clear at 0..90 degrees", flush=True)

def build(out):
    global FAR
    if bpy.app.version != (5, 2, 6):
        raise RuntimeError("Use Blender 5.2.6 to regenerate story_props.pack")
    for FAR in (False, True):
        for name in NAMES:
            prepare()
            make(name)
            path = out/(name+("-far" if FAR else "")+".gltf")
            bpy.ops.export_scene.gltf(filepath=str(path), export_format="GLTF_SEPARATE",
                                      export_apply=True, export_yup=True, export_animations=False)
        prepare()
        fixed, door, flag = (make(name) for name in NAMES[:3])
        sweep(fixed, [(o, o.matrix_world.copy()) for o in door],
              [(o, o.matrix_world.copy()) for o in flag])


def bind(path):
    doc = json.loads(path.read_text())
    doc["images"], doc["textures"] = [], []

    def texture(name):
        index = len(doc["images"])
        doc["images"].append({"uri": name+".png"})
        doc["textures"].append({"source": index})
        return {"index": index}

    for mat in doc["materials"]:
        name = mat["name"]
        if name not in TILES:
            continue
        pbr = mat.setdefault("pbrMetallicRoughness", {})
        pbr["baseColorTexture"] = texture(name)
        if (path.parent/(name+"-n.png")).exists():
            mat["normalTexture"] = texture(name+"-n")
        if (path.parent/(name+"-r.png")).exists():
            pbr["metallicRoughnessTexture"] = texture(name+"-r")
    path.write_text(json.dumps(doc))


def bake(out):
    patterns(out)
    subprocess.run(["blender", "-b", "-t", "4", "--factory-startup", "--python-exit-code", "1",
                    "-P", HERE, "--", out], check=True)
    for suffix in ("", "-far"):
        files = []
        for name in NAMES:
            path = out/(name+suffix+".gltf")
            bind(path)
            files.append(f"{name}={path}")
        subprocess.run(["cargo", "das", "import", out/("story"+suffix+".pack"), "pixels=1950",
                        "pixels.workbench_clipboard=3800", "pixels.mail_envelope=4900",
                        "pixels.delivery_parcel=2400", *files], cwd=ROOT, check=True)
    return assemble(out)

# Use the same das_asset reader and writer as house_props. Keep the two
# authored versions, since automatic edge collapses can pinch a folded
# sheet shut. Audit the actual quantized data after the last write.
LEVELS = r"""
use das_asset::{Arriving, Part, POINT_BYTES, write};
use das_math::Vec3;
use std::{collections::BTreeSet, fs};

fn load(path: &str) -> Vec<Part> {
    Arriving::default().more(&fs::read(path).unwrap()).unwrap()
}

fn main() {
    let mut near = load("near");
    let far = load("far");
    let Part::Contents(a) = &mut near[0] else { unreachable!() };
    let Part::Contents(b) = &far[0] else { unreachable!() };
    assert_eq!(a.skins, b.skins, "Match material order and texture density across LODs");
    let names: Vec<_> = a.shapes.iter().map(|s| s.name.clone()).collect();
    for (shape, other) in a.shapes.iter_mut().zip(&b.shapes) {
        assert_eq!(shape.name, other.name);
        println!("{} packed bounds {:?} {:?}", shape.name, shape.low, shape.high);
        shape.errors = vec![0., match shape.name.as_str() {
            "mailbox_post" => 0.004, "delivery_parcel" => 0.005,
            "mail_envelope" => 0.0012, _ => 0.002,
        }];
    }
    let mut parts = Vec::new();
    let mut coarse = far.into_iter().filter_map(|p| match p {
        Part::Level { shape, level: 0, mesh } => Some(Part::Level { shape, level: 1, mesh }),
        _ => None,
    });
    for p in near {
        if let Part::Level { level, .. } = p {
            parts.extend(&mut coarse);
            if level != 0 { continue; }
        }
        parts.push(p);
    }
    let data = write(&parts);
    let mut errors = 0;
    let mut seen = BTreeSet::new();
    for part in Arriving::default().more(&data).unwrap() {
        let Part::Level { shape, level, mesh } = part else { continue };
        assert!(seen.insert((shape, level)));
        let overlaps = mesh.coplanar_overlaps();
        let mut edges = BTreeSet::new();
        let (mut bad, mut duplicate) = (0, 0);
        let points = mesh.points.as_chunks::<POINT_BYTES>().0;
        for tri in mesh.order.as_chunks::<3>().0 {
            let v = tri.map(|i| points[i as usize]);
            let [a,b,c] = v.map(|p| Vec3::from_array(std::array::from_fn(|i|
                f32::from_le_bytes(p[i*4..i*4+4].try_into().unwrap()))));
            let normal = (b-a).cross(c-a);
            if v[0][31] >= das_asset::FIRST_SKIN {
                let [a,b,c] = v.map(|p| [20,22].map(|i| i16::from_le_bytes([p[i],p[i+1]]) as i64));
                assert_ne!((b[0]-a[0])*(c[1]-a[1]), (b[1]-a[1])*(c[0]-a[0]),
                           "Unwrap collapsed UV in {} LOD{level}", names[shape]);
            }
            for i in 0..3 {
                let n = Vec3::from_array(std::array::from_fn(|j|
                    i16::from_le_bytes([v[i][12+2*j], v[i][13+2*j]]) as f32 / 32767.));
                if normal.dot(n) <= 0. || (n.length()-1.).abs() > 0.001 { bad += 1; }
                // Weld split UV/normal seams by exact decoded position.
                if !edges.insert((v[i][..12].to_vec(), v[(i+1)%3][..12].to_vec())) { duplicate += 1; }
            }
        }
        let open = edges.iter().filter(|(a,b)| !edges.contains(&(b.clone(),a.clone()))).count();
        println!("{} LOD{level}: {} triangles, {} pairs, {open} open, {duplicate} duplicate, {bad} bad normals",
                 names[shape], mesh.order.len()/3, overlaps.len());
        for hit in overlaps.iter().take(4) { println!("{hit:?}"); }
        errors += overlaps.len() + open + duplicate + bad;
    }
    assert_eq!(seen.len(), 2*names.len());
    assert_eq!(errors, 0, "Separate faces and repair windings before exporting");
    fs::write("joined", data).unwrap();
}
"""


def assemble(out):
    build = subprocess.check_output(["cargo", "build", "--release", "-p", "das_asset",
                                     "--message-format=json-render-diagnostics"], cwd=ROOT)
    libs = {item["target"]["name"]: Path(path) for item in map(json.loads, build.splitlines())
            for path in item.get("filenames", []) if path.endswith(".rlib")}
    subprocess.run(["rustc", "-", "--edition=2024", "-O", "-o", out/"levels",
                    *(f"-L{p.parent}" for p in libs.values()),
                    "--extern", f"das_math={libs['das_math']}", "--extern", f"das_asset={libs['das_asset']}"],
                   input=LEVELS.encode(), cwd=ROOT, check=True)
    for name, suffix in [("near", ""), ("far", "-far")]:
        (out/name).write_bytes(gzip.decompress((out/("story"+suffix+".pack")).read_bytes()))
    subprocess.run([out/"levels"], cwd=out, check=True)
    return gzip.compress((out/"joined").read_bytes(), compresslevel=9, mtime=0)

def light(out):
    textures(out)
    block("floor", (0, 0, -25), (50000, 50000, 50))
    sc = bpy.context.scene
    sc.render.engine = "CYCLES"
    sc.render.threads_mode = "FIXED"
    sc.render.threads = 4
    sc.cycles.samples = 12
    sc.cycles.use_denoising = True
    sc.cycles.max_bounces = 5
    sc.render.resolution_percentage = 100
    sc.world = bpy.data.worlds.new("Bounce")
    sc.world.color = (.32, .36, .42)
    sc.view_settings.exposure = -.33
    sc.view_settings.look = "AgX - Medium High Contrast"
    bpy.ops.object.camera_add()
    sc.camera = bpy.context.object
    sc.camera.data.type = "ORTHO"
    sc.camera.data.clip_start = .001
    for vec, energy, size, color in [
            ((-2, -2, 3.6), 310, 2.5, (1, .86, .71)),
            ((2, -1, 2), 83, 2, (.84, .93, 1)),
            ((1.2, 2.2, 2.5), 240, 1.5, (1, .88, .74))]:
        bpy.ops.object.light_add(type="AREA", location=vec)
        lamp = bpy.context.object
        lamp.data.energy = energy
        lamp.data.color = color
        lamp.data.size = size
        lamp.rotation_euler = Vector(vec).to_track_quat("Z", "Y").to_euler()


def shot(name, focus, view, width, size=(900, 720)):
    sc = bpy.context.scene
    sc.camera.location = mm(focus)+Vector(view).normalized()*4
    sc.camera.rotation_euler = ((0, 0, 0) if view == (0, 0, 1) else
                                Vector(view).to_track_quat("Z", "Y").to_euler())
    sc.camera.data.ortho_scale = width*.001
    sc.render.resolution_x, sc.render.resolution_y = size
    sc.render.filepath = str(PREVIEW/(name+".png"))
    bpy.ops.render.render(write_still=True)


def preview(out):
    prepare()
    make(NAMES[0])
    parts = [(o, o.matrix_world.copy(), offset) for name, offset in zip(NAMES[1:3], (HINGE, BOLT))
             for o in make(name)]
    letter = make("mail_envelope")
    for o in letter:
        o.matrix_world = Matrix.Translation(mm((0, -233, 1103))) @ Matrix.Rotation(pi/2, 4, "Z") @ o.matrix_world
        o.hide_render = True
    light(out)
    for angle in (0, pi/2):
        for o, rest, offset in parts:
            o.matrix_world = Matrix.Translation(mm(offset)) @ Matrix.Rotation(angle, 4, "X") @ rest
        if angle == 0:
            shot("post", (0, -83, 675), (1, -1, .24), 1580, (600, 1440))
            shot("front", (0, -190, 1197), (.13, -1, .12), 475)
            shot("rear", (0, -90, 1160), (-1.3, 1, .56), 740)
            shot("side", (0, -122, 1177), (1, -.72, .37), 738)
        else:
            for o in letter:
                o.hide_render = False
            shot("open", (0, -232, 1210), (.62, -1, .54), 820)
    prepare()
    clipboard = make("workbench_clipboard")
    light(out)
    shot("page", (0, 0, 12), (0, 0, 1), 445)
    shot("angle", (0, 0, 12), (.56, -.9, .95), 432)
    shot("clip", (13, 118, 13), (-.21, -1, .78), 199)
    for o in clipboard:
        o.matrix_world = (Matrix.Translation(mm((0, 0, 17.45))) @ Matrix.Rotation(.068, 4, "X")
                          @ Matrix.Rotation(pi, 4, "Y") @ o.matrix_world)
    shot("board", (0, 0, 12), (-.8, -1, .7), 462)
    prepare()
    envelope = make("mail_envelope")
    light(out)
    shot("address", (0, 0, 3), (0, 0, 1), 255)
    shot("letter", (0, 0, 3), (.47, -1, .94), 275)
    for o in envelope:
        o.matrix_world = Matrix.Translation(mm((0, 0, 6))) @ Matrix.Rotation(pi, 4, "X") @ o.matrix_world
    shot("flap", (0, 0, 3), (0, 0, 1), 255)
    shot("seal", (0, -15, 4), (.44, -1, .95), 95)
    prepare()
    make("delivery_parcel")
    light(out)
    shot("box", (0, 0, 110), (0, -1, .13), 459)
    shot("parcel", (0, 0, 110), (.73, -1, .84), 595)
    shot("back", (0, 0, 110), (-1, .49, .36), 554)
    shot("label", (0, 0, 220), (0, 0, 1), 420)


def sheets():
    for key, title, tiles in [
            ("01", "Roadside mailbox", ["front", "side", "rear", "open"]),
            ("02", "Workbench clipboard", ["page", "angle", "clip", "board"]),
            ("03", "Kraft envelope", ["address", "letter", "flap", "seal"]),
            ("04", "Delivery parcel", ["box", "parcel", "back", "label"])]:
        left = 614 if key == "01" else 0
        sheet = Image.new("RGB", (left+1842, 1566), "#192b30")
        d = ImageDraw.Draw(sheet)
        label(d, 28, 52, key+"     /     "+title, 40, "#faf0d7", SERIF, "lm")
        label(d, sheet.width-28, 52, "J U N I P E R    R I D G E      •      T E L E S C O P E",
              20, GOLD, BOLD, "rm")
        if left:
            sheet.paste(Image.open(PREVIEW/"post.png"), (14, 98))
        for i, tile in enumerate(tiles):
            sheet.paste(Image.open(PREVIEW/(tile+".png")), (left+14+i%2*914, 98+i//2*734))
        sheet.save(PREVIEW/(key+".jpg"), quality=96, subsampling=0)


if __name__ == "__main__":
    if "bpy" in sys.modules:
        out = Path(sys.argv[sys.argv.index("--")+1])
        if "--preview" in sys.argv:
            preview(out)
        else:
            build(out)
    else:
        dest = HERE.parents[1]/"assets/story_props.pack"
        with TemporaryDirectory() as folder:
            out = Path(folder)
            data = bake(out)
            if "--render" in sys.argv:
                PREVIEW.mkdir(exist_ok=True)
                subprocess.run(["blender", "-b", "-t", "4", "--factory-startup", "--python-exit-code", "1",
                                "-P", HERE, "--", out, "--preview"], check=True)
                sheets()
        if len(data) >= 2_000_000:
            sys.exit("Reduce texture density to keep story_props.pack below 2 MB.")
        if "--check" in sys.argv:
            if data != dest.read_bytes():
                sys.exit(f"{dest} differs. Run without --check to regenerate.")
            print("Rebuilt pack matches byte for byte.")
        else:
            dest.write_bytes(data)
        print(len(data), "bytes")
