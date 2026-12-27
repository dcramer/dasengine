# /// script
# dependencies = ["pillow==11.3.0"]
# ///
"""Rebuild from the root with taskset -c 0-3 uv run games/telescope/client/tools/accessories_models.py

Use the equatorial kit's millimetre frame, PBR finishes, atlas and glTF
exporter (including the half turn about Y). Only the pack is kept.
Pass --check to compare a temporary rebuild to the checked-in pack.
"""
import json
from math import cos, exp, hypot, radians, sin, tau
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

from PIL import Image, ImageDraw, ImageFont

sys.dont_write_bytecode = True
from eq_models import Model, O, V, X, Y, Z, finishes


# White finishes take their colour from the illustrated part of the atlas.
finishes.update({
    "edge": ("56606d", .32, .74),
    "graphite": ("373c44", .62, .13),
    "key": ("ffffff", .56, 0),
    "print": ("ffffff", .4, .44),
    "lcd": ("ffffff", .26, .06),
    "optic": ("ffffff", .095, .39),
    "emitter": ("ffffff", .13, .28),
    "led": ("ff2011", .15, .22),
    "sapphire": ("20090e", .58, .08),
    "segment": ("ff3820", .44, 0),
    "wine": ("b21c30", .27, .74),
    "sea": ("20c9c2", .26, .68),
    "check": ("ffffff", .56, .41),
    "brass": ("dfaf5d", .39, .81),
    "patina": ("815020", .48, .73),
    "rose": ("ffffff", .65, .04),
    "north": ("ff2438", .29, .19),
    "south": ("fff2d6", .38, .63),
    "garnet": ("840d24", .13, .2),
})
LIGHT = {"lcd": .72, "key": .24, "led": .94, "emitter": .33, "segment": 1.0,
         "rose": .22, "north": .66}


def words(draw, x, y, text, size, color):
    draw.text((x, y), text, anchor="mm", fill=color, font=ImageFont.load_default(size))


def paint_lens(image, name):
    # The field shifts towards the edge of the coating. A narrow oblique
    # reflection crosses the square of sky above the instrument.
    for y in range(-128, 128):
        for x in range(-128, 128):
            r = min(1, hypot(x, y)/120)
            sheen = exp(-((y+.57*x+56)/19)**2)
            if name == "uhc_filter":
                t = (1+cos(4.8*r+.009*x-.6))/2
                color = (161-147*t, 30+145*t, 125+47*t)
            elif name == "moon_filter":
                color = (29+31*r, 31+34*r, 36+37*r)
            elif name == "red_dot":
                color = (20+39*r*r, 76-37*r*r, 98+6*r)
            else:
                core = exp(-21*r*r)
                color = (99+118*core+27*cos(20*r), 6+25*core, 14+4*core)
            image.putpixel((128+x, 272+y), tuple(int(v+25*sheen) for v in color))


def paint_filter(image, moon):
    draw = ImageDraw.Draw(image)
    draw.rectangle((0, 408, 511, 511), "#272d36")
    ink = "#ede2c4" if moon else "#8ff2e4"
    words(draw, 208, 462, "ND25  MOON" if moon else "UHC  NEBULA", 48, ink)
    draw.line((382, 441, 382, 481), ink, 3)
    words(draw, 439, 462, '1.25"', 32, "#dbdde0")
    # One label per half turn, confined to the central 25 mm.
    label = image.crop((0, 408, 512, 512)).resize((250, 104), Image.Resampling.LANCZOS)
    draw.rectangle((0, 408, 511, 511), "#272d36")
    image.paste(label, (131, 408))
    for x in (40, 386):
        draw.line((x, 461, x+86, 461), ink, 2)


def paint_finder(draw):
    for radius in (30, 60):
        for start in range(0, 360, 90):
            draw.arc((128-radius, 272-radius, 128+radius, 272+radius),
                     start+6, start+84, "#ff4930", 3)
    draw.ellipse((123, 267, 133, 277), "#ff4f39")
    draw.ellipse((272, 152, 506, 386), "#252b36")
    for i in range(8):
        a = tau*i/8
        draw.line([(389+r*sin(a), 269-r*cos(a)) for r in (80, 98)], "#b2bac0", 4)
        words(draw, 389+61*sin(a), 269-61*cos(a), str(i), 26, "#ece6d3")
    draw.ellipse((369, 249, 409, 289), "#ca4331")
    draw.ellipse((380, 260, 398, 278), "#222833")


def paint_grip(image, slope):
    # Slopes on the four facets of each diamond. Repeat the 8x8 tile
    # around the grip, with a gutter across each wrap for the mip chain.
    for y in range(144):
        for x in range(144):
            a, b = (x+y) % 16 - 8, (x-y) % 16 - 8
            depth = max(abs(a), abs(b))
            tone = 53-2*depth
            dx, dy = (a, a) if abs(a) > abs(b) else (b, -b)
            image.putpixel((280+x, 160+y), (tone, tone+4, tone+10))
            slope.putpixel((280+x, 160+y), (128+8*dx, 128-8*dy, 238))


def paint_controller(draw):
    # Five columns per cell on a red negative LCD.
    glyphs = {
        "G": (14, 17, 16, 23, 17, 17, 14), "O": (14, 17, 17, 17, 17, 17, 14),
        "T": (31, 4, 4, 4, 4, 4, 4), "R": (30, 17, 17, 30, 20, 18, 17),
        "E": (31, 16, 16, 30, 16, 16, 31), "A": (14, 17, 17, 31, 17, 17, 17),
        "D": (30, 17, 17, 17, 17, 17, 30), "Y": (17, 17, 10, 4, 4, 4, 4),
        "/": (1, 1, 2, 4, 8, 16, 16), "C": (14, 17, 16, 16, 16, 17, 14),
    }
    draw.rectangle((0, 144, 511, 321), "#42060c")
    for top, line in [(170, "GOTO READY"), (247, "RA/DEC")]:
        for i, letter in enumerate(line):
            for j, row in enumerate(glyphs.get(letter, [0]*7)):
                for k in range(5):
                    x, y = 49+42*i+7*k, top+7*j
                    color = "#ff5138" if row & (16 >> k) else "#590910"
                    draw.rectangle((x, y, x+5, y+5), color)
    for i in range(4):
        x = 414+13*i
        draw.rectangle((x, 278-i*8, x+7, 293), "#ff5138")
    draw.rectangle((0, 330, 511, 511), "#272932")
    for i, text in enumerate(KEYS):
        x, y = key_center(i)
        words(draw, x, y, text, 23 if len(text) > 1 else 34, "#ff7859")
    x, y = key_center(13)
    draw.polygon([(x-15, y+9), (x, y-11), (x+15, y+9)], "#ff7451")


KEYS = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "ESC", "0", "ENT", "OK"]


def key_center(i):
    return 43+85*(i % 6), 360+60*(i//6)


def paint_rose(image):
    # X right, -Z up. Leave space between the letters and the scale so
    # the needle can point to a bearing without hiding the whole legend.
    draw = ImageDraw.Draw(image)
    cream, red, gold = "#fff3cf", "#ff4035", "#d6aa64"

    def polar(degrees, r):
        a = radians(degrees)
        return 256+r*sin(a), 256-r*cos(a)

    def circle(r, ink, width):
        draw.ellipse((256-r, 256-r, 256+r, 256+r), outline=ink, width=width)

    draw.ellipse((26, 26, 486, 486), "#121d28")
    circle(220, gold, 3)
    circle(166, "#806643", 2)
    circle(96, "#806643", 2)
    for deg in range(0, 360, 5):
        major = deg % 15 == 0
        draw.line([polar(deg, 198 if major else 209), polar(deg, 217)],
                  red if not deg else cream, 4 if major else 2)
        if deg % 30 == 0:
            # Tangential lettering keeps the scale clear even at 270°.
            label = Image.new("L", (64, 64))
            words(ImageDraw.Draw(label), 32, 32, f"{deg}°", 22, 255)
            angle = -deg if deg <= 90 or deg >= 270 else 180-deg
            mask = label.rotate(angle, Image.Resampling.BICUBIC)
            x, y = polar(deg, 182)
            image.paste(cream if deg % 90 == 0 else gold, (round(x)-32, round(y)-32), mask)

    # Split each point of the wind rose into a light and a shadow facet.
    for deg in range(0, 360, 45):
        tip = polar(deg, 110 if deg % 90 == 0 else 88)
        for side, ink in [(-1, gold), (1, "#785333")]:
            draw.polygon([(256, 256), polar(deg+side*22.5, 40), tip], ink)
    circle(39, cream, 2)
    for i, letter in enumerate("NESW"):
        # Wide capitals leave both sides visible behind an aligned lance.
        mask = Image.new("L", (64, 64))
        ImageDraw.Draw(mask).text((32, 32), letter, fill=255, anchor="mm",
                                  font=ImageFont.load_default(51 if i else 56), stroke_width=1 if i else 2)
        width = 86 if i % 2 == 0 else 64
        x, y = polar(90*i, 138)
        image.paste(cream if i else red, (round(x)-width//2, round(y)-32),
                    mask.resize((width, 64), Image.Resampling.LANCZOS))


def compass_finish(m):
    # Reserve the full centre of the atlas for the dial. The upper
    # corners hold brushed metal on the left and plain enamel on the right.
    for mat, vertices in m.faces.items():
        if mat != "rose":
            x = 40 if mat in ("brass", "south") else 472
            vertices[:] = [(p, n, (x+(u-304)*.75, 40+(v-56)*.75)) for p, n, (u, v) in vertices]


def export(model, folder, name):
    model.export(folder, name)
    # Keep the two original finish patches at upper left. Limit the
    # stochastic grain to the resolution these small pieces can show.
    maps = {}
    for channel in ("color", "normal", "orm"):
        image = Image.open(folder / f"{name}_{channel}.png").convert("RGB")
        grain = image.crop((0, 0, 256, 128)).resize((64, 32) if name.startswith("watch_") else (128, 64))
        image.paste(grain.resize((256, 128), Image.Resampling.NEAREST))
        maps[channel] = image

    color, normal = maps["color"], maps["normal"]
    draw = ImageDraw.Draw(color)
    if name in ("compass", "compass_needle"):
        color.paste("white", (0, 0, 256, 128))
        normal.paste((128, 128, 255), (0, 0, 256, 128))
        maps["orm"].paste("white", (0, 0, 256, 128))
        slope = ImageDraw.Draw(normal)
        for y in range(80):
            brush = round(9*sin(2.4*y) + 5*sin(.91*y))
            draw.line((0, y, 79, y), (238+brush,)*3)
            slope.line((0, y, 79, y), (128, 128+brush, 254))
        if name == "compass":
            paint_rose(color)
    elif name == "hand_pad":
        paint_controller(draw)
    elif name in ("red_dot", "flashlight", "moon_filter", "uhc_filter"):
        paint_lens(color, name)
        if name.endswith("_filter"):
            paint_filter(color, name == "moon_filter")
            # The engraved band catches light along the cuts in the anodizing.
            for y in range(416, 504):
                for x in range(8, 504):
                    dx = color.getpixel((x+1, y))[1] - color.getpixel((x-1, y))[1]
                    dy = color.getpixel((x, y+1))[1] - color.getpixel((x, y-1))[1]
                    normal.putpixel((x, y), (128+dx//5, 128-dy//5, 255))
        elif name == "red_dot":
            paint_finder(draw)
        elif name == "flashlight":
            paint_grip(color, normal)
    for channel, image in maps.items():
        image.save(folder / f"{name}_{channel}.png")

    path = folder / f"{name}.gltf"
    data = json.loads(path.read_text())
    for mat in data["materials"]:
        if mat["name"] in LIGHT:
            mat["emissiveFactor"] = [LIGHT[mat["name"]], 0, 0]
    path.write_text(json.dumps(data))
    return str(path)


def disk(m, p, axis, right, radius, count, center=(128, 272), scale=120, mat="optic"):
    up = axis.cross(right)
    x, y = center
    rim = []
    for i in range(count):
        a = tau*i/count
        ray = right*cos(a) + up*sin(a)
        rim.append((p+ray*radius, (axis+ray*.084).unit(), (x+scale*cos(a), y-scale*sin(a))))
    for i, point in enumerate(rim):
        m.face(mat, *zip((p, axis, center), rim[i-1], point))


def band(m, p, axis, radius, bottom, top, sides, repeats, mat, rect):
    """Wrap the artwork with a separate UV seam at each repeat."""
    left, y, width, height = rect
    across = axis.cross(X)
    for i in range(sides):
        points, normals, coords = [], [], []
        for j, h, v in [(i, bottom, 1), (i+1, bottom, 1), (i+1, top, 0), (i, top, 0)]:
            a = tau*j/sides
            ray = X*cos(a)+across*sin(a)
            points.append(p+axis*h+ray*radius)
            normals.append(ray)
            coords.append((left+width*(j*repeats/sides-i*repeats//sides), y+height*v))
        m.face(mat, points, normals, coords)


def knurl(m, p, axis, bottom, top, radius, cut, teeth, mat):
    # Straight-cut flutes with a chamfer that dies into each smooth rim.
    rings = []
    for h, amount in [(bottom, 0), (bottom+cut, cut), (top-cut, cut), (top, 0)]:
        right = Y if axis == X else X
        up = axis.cross(right)
        rings.append([p+axis*h+(right*cos(i*tau/teeth/2)+up*sin(i*tau/teeth/2))
                      * (radius-cut+(amount if i % 2 == 0 else 0)) for i in range(2*teeth)])
    for a, b in zip(rings, rings[1:]):
        for i in range(len(a)):
            m.face(mat, [a[i-1], a[i], b[i], b[i-1]])


def thread(m, sides):
    # M28.5 x 0.75. Run the crest down to the root at both ends.
    pitch, turns = .75, 4
    count = sides*turns

    def section(i):
        a = tau*i/sides
        ray = X*cos(a)-Z*sin(a)
        rise = pitch*i/sides
        depth = .34*min(1, rise/.25, (pitch*turns-rise)/.25)
        return [ray*(13.91+r)+Y*(-5.22+rise+h) for r, h in
                [(0, 0), (depth, .3), (depth, .45), (0, pitch)]]

    # Fill the wedges to the level rims. Share the vertices of both
    # tapered ends so the triangles stay joined after quantization.
    for i in range(count):
        a, b = section(i), section(i+1)
        for j in range(3):
            m.face("edge" if j == 1 else "black", [a[j], b[j], b[j+1], a[j+1]])
        if i < sides:
            wedge = [a[0]-Y*(pitch*i/sides), b[0]-Y*(pitch*(i+1)/sides)]
            if i+1 == sides:
                wedge.extend(section(0)[1:3])
            wedge.append(b[0])
            if i:
                wedge.append(a[0])
            m.face("black", wedge, coords=[(300, 48)]*len(wedge))
        if i >= count-sides:
            wedge = [b[-1]]
            if i+1 < count:
                wedge.append(b[-1]+Y*(pitch*(count-i-1)/sides))
            wedge.append(a[-1]+Y*(pitch*(count-i)/sides))
            if i == count-sides:
                wedge.extend(section(count)[2:0:-1])
            wedge.append(a[-1])
            m.face("black", wedge, coords=[(300, 48)]*len(wedge))


def filter_ring(m, accent):
    n = 80
    thread(m, n)
    # A single turned section up to each edge of the printed band. Leave
    # the centre free for the glass, including the view through the nose.
    m.turn(O, Y, [(12.6, 2.45), (12.6, -5.18, "flock"), (12.92, -5.5, "black"),
                  (13.63, -5.5, "edge"), (13.91, -5.22, "black")], n)
    m.turn(O, Y, [(13.91, -1.47), (15.25, -1.47, "black"),
                  (15.55, -1.17, "edge"), (15.55, -.95, accent)], n)
    band(m, O, Y, 15.55, -.95, 2.2, n, 2, "print", (12, 420, 488, 80))
    m.turn(O, Y, [(15.55, 2.2), (15.55, 2.63, accent), (15.47, 2.71, "edge")], n)
    knurl(m, O, Y, 2.71, 5.18, 15.85, .38, n//2, "black")
    m.turn(O, Y, [(15.47, 5.18), (15.15, 5.5, "edge"), (14.43, 5.5, "black"),
                  (14.24, 5.31, accent), (14.24, 4.55, "black"), (13.5, 4.55, "flock"),
                  (13.3, 4.35, "edge"), (13.3, 3.28, "flock")], n)
    disk(m, Y*3.28, Y, X, 13.3, n)
    disk(m, Y*2.45, -Y, X, 12.6, n)


def moon_filter(m):
    filter_ring(m, "steel")


def uhc_filter(m):
    filter_ring(m, "sea")


def flashlight(m):
    # The optical axis is -Z. The checkered grip spans -35 to +35 mm
    # about the hand. The broader hex section stops the light rolling.
    axis = -Z
    n = 48
    m.turn(O, axis, [(0, -54), (6.2, -54, "rubber"), (7, -53.2, "rubber"),
                     (7, -51, "rubber"), (8, -51, "flock"), (8, -52, "black"),
                     (8.5, -52.5, "edge"), (10.6, -52.5, "black"),
                     (11.7, -51.4, "black"), (11.7, -50, "black")], n)
    knurl(m, O, axis, -50, -39, 12.3, .6, n//2, "rubber")
    m.turn(O, axis, [(11.7, -39), (11.7, -38, "black"), (11.1, -37.4, "edge"),
                     (10.5, -37.4, "flock"), (10.5, -36.6, "flock"),
                     (11.5, -36.6, "wine"), (11.5, -35, "wine")], n)
    for start, end in [(-35, -1.5), (1.5, 35)]:
        band(m, O, axis, 11.5, start, end, n, 3, "check", (288, 168, 128, 128))
    m.turn(O, axis, [(11.5, -1.5), (11.12, -1.12, "black"), (11.12, 1.12, "black"),
                     (11.5, 1.5, "edge")], n)
    profile = [(11.5, 35), (11.5, 37, "black"), (12.8, 38.3, "edge"),
               (12.8, 40, "black"), (13.7, 43, "black")]
    for h in (44, 47, 50):
        profile.extend([(13.7, h, "black"), (12.7, h, "flock"), (12.7, h+1.55, "black"),
                        (13.7, h+1.55, "edge")])
    m.turn(O, axis, profile+[(13.7, 53, "black")], n)
    # Join the cylindrical neck to the six flats without open edges.
    prev = None
    for h, radius, flat, mat in [(53, 13.7, False, None), (55, 17, True, "edge"),
                                 (62, 17, True, "black"), (64, 14.25, False, "edge")]:
        ring = []
        for i in range(n):
            a = tau*i/n
            r = radius*cos(tau/12)/cos(a % (tau/6)-tau/12) if flat else radius
            ring.append(axis*h + (X*cos(a)-Y*sin(a))*r)
        if prev:
            for i in range(n):
                m.face(mat, [prev[i-1], prev[i], ring[i], ring[i-1]])
        prev = ring
    m.turn(O, axis, [(14.25, 64), (15.5, 65.25, "black"), (15.5, 68, "black"),
                     (16.2, 68.7, "edge"), (16.2, 75, "black"), (15.75, 75.45, "black"),
                     (15.75, 76, "flock"), (16.6, 76, "wine"), (17, 76.4, "wine"),
                     (17, 82.9, "wine"), (15.9, 84, "wine"), (13.9, 84, "wine"),
                     (13.55, 83.65, "edge"), (13.55, 81, "black"), (12.3, 81, "flock"),
                     (11.8, 80.5, "nickel"), (11.8, 79.6, "black")], n)
    disk(m, axis*79.6, axis, X, 11.8, n, mat="emitter")


def rounded(w, h, r, steps):
    for corner in range(4):
        x = (w/2-r) * (1 if corner in (0, 3) else -1)
        y = (h/2-r) * (1 if corner < 2 else -1)
        for i in range(steps+1):
            a = tau*(corner+i/steps)/4
            yield x+r*cos(a), y+r*sin(a)


def panel(m, p, right, up, profile, front, rect=None, back=None, steps=4):
    """Join rounded contours, including inset faces and the walls of recesses."""
    axis = right.cross(up)
    last = None
    for w, h, r, z, mat in profile:
        path = list(rounded(w, h, r, steps))
        ring = [p+right*x+up*y+axis*z for x, y in path]
        if last is None:
            if back:
                m.face(back, ring[::-1], coords=[(300, 48)]*len(path))
        else:
            for i in range(len(ring)):
                m.face(mat, [last[i-1], last[i], ring[i], ring[i-1]])
        last = ring
    if front:
        x0, y0, dx, dy = rect or (272, 24, 64, 64)
        m.face(front, last, coords=[(x0+dx*(.5+x/w), y0+dy*(.5-y/h)) for x, y in path])


def hand_pad(m):
    controller(m)
    # Include the boot when centring the full 175 mm assembly.
    for vertices in m.faces.values():
        vertices[:] = [(p+Y*10, n, uv) for p, n, uv in vertices]


def controller(m):
    # Two injection-moulded halves meet through a recessed rubber gasket.
    panel(m, O, X, Y, [
        (62, 144, 11, -11.3, None), (69, 150, 13, -10.2, "graphite"),
        (75, 154, 14, -7, "rubber"), (77, 155, 14, -3, "rubber"),
        (75, 153, 13, -2, "rubber"), (75, 153, 13, -.7, "flock"),
        (78, 155, 14, .6, "graphite"), (78, 155, 14, 4.2, "graphite"),
        (74, 152, 12, 7, "cast"), (68, 148, 10, 8, "graphite"),
    ], "cast", (136, 8, 112, 112), "graphite", 7)

    # Each rear screw sits in a rubber foot.
    for x in (-25, 25):
        for y in (-63, 63):
            m.turn(V(x, y, 0), -Z, [(4, 10), (4, 12.5, "rubber"),
                                    (3.5, 13, "rubber"), (2.4, 13, "rubber"),
                                    (2.4, 12.45, "flock"), (0, 12.45, "nickel")], 16)
    panel(m, Y*52, X, Y, [
        (64, 33, 5, 7.6, None), (64, 33, 5, 10.7, "black"),
        (62, 31, 4, 11.7, "edge"), (57, 25, 2, 11.7, "black"),
        (54, 22, 1, 9.4, "flock"),
    ], "lcd", (12, 152, 488, 160))

    def key(p, right, up, w, h, i):
        x, y = key_center(i)
        panel(m, p, right, up, [
            (w+1, h+1, 3.4, 7.5, None), (w+1, h+1, 3.4, 10.25, "flock"),
            (w, h, 3, 10.25, "flock"), (w, h, 3, 11.7, "rubber"),
            (w-1.8, h-1.8, 2.2, 12.6, "graphite"), (w-3, h-3, 1.8, 13, "rubber"),
        ], "key", (x-36, y-24, 72, 48), steps=3)

    # Four separately rounded rocker keys and a recessed circular surround.
    pivot = Y*10
    m.turn(pivot, Z, [(23, 7.8), (23, 8.9, "black"), (22.3, 9.6, "edge"),
                      (21.5, 9.6, "wine"), (21, 9.1, "black"), (0, 9.1, "black")], 48)
    for up in (Y, X, -Y, -X):
        key(pivot+up*14, up.cross(Z), up, 14.2, 10, 13)
    key(pivot, X, Y, 13.5, 12, 12)
    for i in range(12):
        key(V(20*(i % 3-1), -23-13.3*(i//3), 0), X, Y, 16, 10, i)

    # RJ12 strain relief. The alternating bellows flex at each root.
    boot = [(7.2, 74), (7.2, 80, "rubber"), (5.6, 80, "graphite")]
    for i in range(5):
        r, h = 5.6-.48*i, 80+3*i
        boot.extend([(r, h+1.8, "rubber"), (r-1.1, h+1.8, "rubber"),
                     (r-1.1, h+3, "flock"), (r-.48, h+3, "rubber")])
    m.turn(-Z*2, -Y, boot+[(3.2, 97.5, "rubber"), (2, 97.5, "flock"),
                            (0, 97.5, "flock")], 24)


def watch_dial(m):
    # Keep the original minute track, whose innermost ticks start at
    # radius 14.8. Sink the skirt through the old raised segments.
    panel(m, O, X, Y, [(27.6, 12.6, 3.5, -.6, None),
                       (27.6, 12.6, 3.5, -.18, "black"),
                       (27.24, 12.24, 3.32, 0, "wine")], "sapphire")


def watch_seg(m):
    # Mitred ends leave a dark diagonal cut even at three-way junctions.
    path = [(-2.1, 0), (-1.52, -.58), (1.52, -.58),
            (2.1, 0), (1.52, .58), (-1.52, .58)]
    m.face("segment", [X*x + Y*y for x, y in path],
           coords=[(300+10*x, 48-10*y) for x, y in path])


def watch_dot(m):
    disk(m, O, Z, X, .71, 12, (300, 48), 12, "segment")


def pad_cradle(m):
    # Local Y runs up the 28-sided upper tube. Terminate the annuli
    # directly on its facets, without a coincident inner cylinder.
    m.turn(O, Y, [(22, -14), (24, -14, "rubber"), (27, -14, "black"),
                  (28, -13, "edge"), (28, 13, "black"), (27, 14, "edge"),
                  (24, 14, "black"), (22, 14, "rubber")], 28)
    m.turn(O, X, [(7, 26), (7, 31, "cast"), (4, 31, "nickel"),
                  (4, 34, "steel"), (10, 34, "black")], 32)
    knurl(m, O, X, 34, 44, 10.8, .8, 16, "black")
    m.turn(O, X, [(10, 44), (9, 45, "edge"), (6, 45, "black"),
                  (5.5, 44.5, "rubber"), (0, 44.5, "rubber")], 32)
    # Flared bracket and rubber-lined back. The pad centre is 72 mm
    # out, resting on its two lower rubber feet at 72 - 13.
    m.prism(O, Y, Z, [(-20, 56), (-11, 26), (11, 26), (20, 56)], 19, "black", 1.5)
    panel(m, -Y*13, X, Y, [(81, 92, 7, 54, None), (84, 95, 8, 55.5, "edge"),
                           (84, 95, 8, 58, "black"), (82, 93, 7, 59, "rubber")],
          "rubber", back="black")
    for side in (-1, 1):
        # Retaining lips clear both the keypad and the display. Leave a
        # slot between the two bottom shelves for the RJ12 boot.
        m.box(V(side*41.5, -21, 69), X, Y, 5, 72, 28, "black", 1.1)
        m.box(V(side*37, -22, 82.5), X, Y, 12, 66, 5, "black", 1.1)
        m.box(V(side*20, -70, 69), X, Y, 20, 5, 24, "black", 1)
        m.box(V(side*20, -62, 55), X, Y, 17, 16, 5.5, "black", .8)
        for y in (-41, 0):
            m.turn(V(0, y, 67), X*side, [(4, 43), (4, 45.4, "black"),
                                         (3.5, 45.9, "edge"), (1.7, 45.9, "nickel"),
                                         (1.7, 45.3, "flock"), (0, 45.3, "black")], 16)


def compass(m):
    # One continuous section from the sole up to the fluted bezel,
    # then down through the sighting notch to the recessed card.
    n = 112
    m.turn(O, Y, [(0, 0), (25.7, 0, "brass"), (27.3, 1.6, "gold"),
                  (27.3, 7.4, "brass"), (26.95, 7.75, "patina"),
                  (27.55, 8.35, "gold")], n)
    knurl(m, O, Y, 8.35, 11.4, 28, .45, n//2, "brass")

    def notch(ray, h):
        if h >= 12 and ray[2] < 0 and abs(ray[0]) < .01:
            return ray-Y*(1.36 if h == 13 else .9)

    m.turn(O, Y, [(27.55, 11.4), (27.55, 12.4, "brass"), (26.95, 13, "gold"),
                  (24.7, 13, "brass"), (24.1, 12.4, "gold"), (24.1, 6.5, "patina")],
           n, reshape=notch)
    disk(m, Y*6.5, Y, X, 24.1, n, (256, 256), 224, "rose")
    m.turn(O, Y, [(1.4, 6.5), (1.4, 10.4, "brass"), (1.3, 10.5, "gold"),
                  (0, 10.5, "brass")], 24)
    m.drum(Y*11.74, -Z, 21.6, 27.35, .22, "gold", 8, .07)

    # The centre knuckle moves with the lid. Its inner face looks
    # toward -Z after a 108 degree swing from closed.
    hinge = V(0, 11.25, 28.65)
    m.turn(hinge, X, [(0, -9), (1.4, -9, "gold"), (1.75, -8.65, "brass"),
                      (1.75, -4.4, "brass"), (1.45, -4.1, "patina"),
                      (1.75, -3.8, "gold"), (1.75, 3.8, "brass"),
                      (1.45, 4.1, "patina"), (1.75, 4.4, "gold"),
                      (1.75, 8.65, "brass"), (1.4, 9, "gold"), (0, 9, "brass")], 16)
    a = radians(108)
    up = Y*sin(a)-Z*cos(a)
    front = up.cross(X)
    lid = hinge+up*28.3
    m.turn(lid, front, [(0, -1.5), (25.6, -1.5, "brass"), (27.8, -.5, "gold"),
                        (27.8, .8, "brass"), (27.2, 1.4, "gold"), (25.2, 1.4, "brass"),
                        (24.5, .4, "patina"), (22.8, .4, "gold"), (22.25, 0, "patina"),
                        (0, 0, "brass")], 64)
    # Low relief eight-point star on the inside of the cover.
    star = []
    for i in range(16):
        angle = tau*i/16
        r = 5 if i % 2 else 11 if i % 4 else 17
        star.append(lid+(X*cos(angle)-up*sin(angle))*r)
    for i, point in enumerate(star):
        m.face("gold" if i % 2 else "patina", [lid+front*1.1, star[i-1], point])

    # Rolled wire bow and its ferrule at the free edge.
    m.drum(lid, up, 27.3, 29.8, 2, "gold", 16, .35)
    bow = [(6.7+1.1*cos(tau*i/8), 1.1*sin(tau*i/8), "brass") for i in range(9)]
    m.turn(lid+up*35.5, front, bow, 32)
    compass_finish(m)


def compass_needle(m):
    # Place O at (0, 8.5, 0) mm. The open jewel bearing clears the
    # 1.4 mm spindle even at the midpoints of its polygonal facets.
    n, shoulder = 24, 3
    m.turn(O, Y, [(1.55, -.6), (2.75, -.6, "brass"), (2.75, .6, "gold"),
                  (2.2, .6, "gold"), (1.85, .32, "garnet"), (1.55, .32, "garnet"),
                  (1.55, -.6, "patina")], n,
           omit=lambda h, r, i: h == -.6 and r == 2.75 and shoulder <= i % (n//2) < n//2-shoulder)
    # Join the lances directly to the arcs left open in the hub. The
    # two faces taper symmetrically to a common tip in the pivot plane.
    for sign, mat in [(1, "north"), (-1, "south")]:
        tip = -Z*(sign*21)
        arc = [(X*cos(tau*i/n)-Z*sin(tau*i/n))*(sign*2.75) for i in range(shoulder, n//2-shoulder+1)]
        d = Y*.6
        for a, b in zip(arc, arc[1:]):
            m.face(mat, [a+d, tip, b+d])
            m.face(mat, [b-d, tip, a-d])
        m.face(mat, [arc[0]-d, tip, arc[0]+d])
        m.face(mat, [arc[-1]+d, tip, arc[-1]-d])
    compass_finish(m)


def red_dot(m):
    # Dovetail, slim tapered web and sight rail. The eye is at +Z.
    m.prism(Y*4, X, Y, [(-14, -4), (14, -4), (10, 4), (-10, 4)], 70, "black", .8)
    m.prism(O, Y, Z, [(7, -29), (23, -42), (23, 40), (7, 26)], 14, "cast", 1.4)
    m.prism(O, Y, Z, [(21, -45), (26, -51), (32, -51), (32, 57.5),
                      (25, 57.5), (21, 44)], 29, "black", 1.2)
    m.box(V(0, 32.2, -1), X, Z, 18, 82, 3, "rubber", .7)
    for side in (-1, 1):
        for z in (-17, 17):
            m.turn(V(0, 14, z), X*side, [(3.4, 6), (3.4, 8, "black"),
                                        (2.9, 8.5, "edge"), (1.45, 8.5, "nickel"),
                                        (1.45, 8.18, "flock"), (0, 8.18, "black")], 16)

    # Raked combiner, shaded by an overhanging lip on each side.
    a = radians(16)
    up = Y*cos(a)-Z*sin(a)
    center = V(0, 70-19*cos(a)-7*sin(a), -57.5+18*sin(a)+8*cos(a))
    panel(m, center, X, up, [
        (33, 27, 7, -.9, None), (33, 27, 7, -7, "flock"),
        (35, 29, 8, -8, "edge"), (42, 36, 10, -8, "black"),
        (44, 38, 11, -7, "edge"), (44, 38, 11, 7, "black"),
        (42, 36, 10, 8, "edge"), (35, 29, 8, 8, "black"),
        (33, 27, 7, 7, "edge"), (33, 27, 7, 1, "flock"),
    ], "optic", (8, 174, 240, 196), "blue", 7)
    m.box(V(0, 34, -40), X, Z, 36, 18, 9, "black", 2)

    # LED turret, projected toward the combiner.
    m.prism(O, Y, Z, [(32, 24), (42, 29), (42, 47), (38, 54), (32, 54)],
            21, "black", 1.2)
    m.turn(V(0, 37, 28), -Z, [(4.1, -3), (4.1, 2, "black"), (3.5, 2.6, "edge"),
                             (2.5, 2.6, "flock"), (1.6, 1.2, "flock"), (0, 1.2, "led")])

    # Indexed brightness wheel. The pointer stays on the rail.
    dial = V(0, 27, -8)
    m.turn(dial, X, [(5.5, 12), (5.5, 15.25, "black"), (9.9, 15.25, "edge"),
                     (9.9, 16.5, "black")], 64)
    knurl(m, dial, X, 16.5, 21.3, 10.45, .55, 32, "rubber")
    m.turn(dial, X, [(9.9, 21.3), (9.2, 22, "edge"), (8.8, 22, "black")], 64)
    disk(m, dial+X*22, X, -Z, 8.8, 64, (389, 269), 105, "print")
    m.box(V(14.7, 27, -21), Y, Z, 1.6, 4, 2.3, "index", .3)

    for p, axis, start in [(V(0, 27, 39), X, 14), (V(0, 41, 39), Y, 0)]:
        m.turn(p, axis, [(3.5, start), (3.5, start+2.45, "black"),
                         (5.15, start+2.45, "gold")], 40)
        knurl(m, p, axis, start+2.45, start+7.1, 5.6, .45, 20, "gold")
        m.turn(p, axis, [(5.15, start+7.1), (4.55, start+7.7, "gold"),
                         (2.6, start+7.7, "gold"), (2.35, start+7.45, "black"),
                         (0, start+7.45, "black")], 40)


if __name__ == "__main__":
    pack = Path(__file__).resolve().parents[1] / "assets/accessories.pack"
    with TemporaryDirectory() as folder:
        files = []
        for build in (red_dot, moon_filter, uhc_filter, hand_pad, flashlight,
                      watch_dial, watch_seg, watch_dot, pad_cradle, compass, compass_needle):
            model = Model()
            build(model)
            files.append(export(model, Path(folder), build.__name__))
        output = Path(folder) / pack.name if "--check" in sys.argv else pack
        # Use the two spare quarters of the filter atlas, keeping all
        # previous skin numbers and texture coordinates unchanged.
        subprocess.run(["cargo", "das", "import", str(output), "pixels=38000",
                        "pixels.compass=3000", "pixels.compass_needle=3000", *files], check=True)
        if output != pack and output.read_bytes() != pack.read_bytes():
            sys.exit(f"{pack} differs from this build. Run {__file__} without --check to regenerate it.")
