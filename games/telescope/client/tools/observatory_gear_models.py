# /// script
# dependencies = ["pillow==11.3.0"]
# ///
"""taskset -c 0-3 uv run games/telescope/client/tools/observatory_gear_models.py

Use Blender 5.2.6. Add --render for Cycles views in /tmp/observatory_gear_preview
or --check to compare a temporary rebuild with the entire checked-in pack.

Millimetres in game axes throughout. No gear::IMPORT. The rail rests at
Y=0. Aim down -Z. Place the diagonal or camera at (0,146,216), or pitch
an eyepiece +90 degrees about X there. Both eyepieces seat at Y=0.
Roll the finder +45 degrees about Z. From (0,146,140) move out along the
rolled Y by 122 for finder850 or 128 for red_dot.
Seat the solar cell at (0,0,-348.001) on Larkspur, allowing 1 µm for packed
vertex rounding. The 114 mm bore slips over the 112 mm dew shield to Z=4.
"""
import json
from math import cos, exp, hypot, sin, tau
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve()
PACK = HERE.parents[1]/"assets/observatory_gear.pack"
PREVIEW = Path("/tmp/observatory_gear_preview")
NAMES = ("meridian8", "cmos_camera", "solar_filter", "eyepiece_20", "eyepiece_13")

if "bpy" in sys.modules:
    import bpy
    from mathutils import Vector
    sys.path.insert(0, str(HERE.parent))
    from house_furniture import studio, textures
    from workshop_models import prepare
    from burrow_models import inspect_plate, preview_plate
else:
    from PIL import Image, ImageDraw
    from accessories_models import band, disk, knurl, paint_grip, panel, words
    from burrow_models import (chamber, coarse_finish, corrector, finish_lip, plate, plate_material,
                               retaining_lip, socket_head, tube_levels)
    from eq_models import Model, O, V, X, Y, Z, atlas, finder_shoe, finishes, uv
    from yard_extras_models import linen

    finishes.update({
        "ember": ("ea6422", .27, .78),
        "copper": ("ffab61", .23, .83),
        "carbon": ("ffffff", .245, .62),
        "jet": ("191c24", .36, .56),
        "crimson": ("da1734", .27, .73),
        "scarlet": ("fa4150", .24, .68),
        "cobalt": ("205aff", .25, .71),
        "amber": ("ffac28", .26, .79),
        "nylon": ("fffdf6", .53, .02),
        "film": ("ffffff", .055, .98),
        "ink": ("ffffff", .33, .48),
    })


def fastener(m, p, axis, r):
    # Small perimeter bolts only need a bevel and a dark hexagonal socket.
    m.turn(p, axis, [(r, 0), (r*.85, r*.42, "edge"), (r*.5, r*.52, "nickel"),
                     (0, r*.28, "flock")], 6)


def schmidt(m, p):
    # Weak Schmidt curvature. Keep the whole clear pupil within 9 µm
    # of the Z=-193 mm plate datum, even at the central obstruction.
    corrector(m, p, 101.6, 600_000, -193, False)
    # Turn inward from the retaining ring to the secondary's central badge.
    m.turn(p, -Z, [(0, 184), (33.8, 184, "flock"), (35, 194, "jet"), (35, 197, "black"),
                   (33, 199, "edge"), (32, 199, "ember"), (32, 207, "cast"),
                   (30, 209, "edge"), (28, 209, "jet"), (27, 208, "oxide"),
                   (13, 208, "black"), (12, 210, "ember"), (11, 211, "copper"),
                   (0, 211, "jet")], 36)
    for i in range(3):
        a = tau*i/3
        socket_head(m, p+(X*sin(a)+Y*cos(a))*20-Z*208, -Z, 3.8)
    m.turn(p, Z, [(0, 134), (105, 134, "flock"), (105, -184, "flock"),
                  (101.6, -184, "jet"), *retaining_lip(101.6, -193),
                  (103.6, -196, "flock"), (105, -196, "retainer"),
                  (105, -203, "flock"), (104, -204, "black"), (105, -205, "jet"),
                  (105, -214, "flock"), (107, -214.5, "edge"), (112, -214.5, "jet"),
                  (114, -216, "ember"), (116, -214, "copper"), (116, -208, "ember"),
                  (116, -206, "jet"), (116, -202, "ember"), (114, -200, "oxide"),
                  (114, -168, "cast"), (112, -166, "edge"), (112, -163, "ember"),
                  (110, -161, "jet")], 48)
    finish_lip(m, p, 101.6, -193)
    for i in range(8):
        a = tau*(i+.5)/8
        fastener(m, p+(X*cos(a)+Y*sin(a))*109.5-Z*214.5, -Z, 2.1)


def tube(m, p):
    # The twill and the silk screen share the same satin clear coat. Read
    # from objective to eyepiece on the left, reverse on the opposite flank.
    for i in range(48):
        side = 1 if i < 24 else -1
        # Outside the print, repeat the unlettered atlas patch twice
        # down the length. Shift by whole periods of the 24 px twill.
        printed = 8 <= i%24 < 16
        for start, end in [(-161, -25), (-25, 111)]:
            points, normals, coords = [], [], []
            for j, z in [(i, start), (i+1, start), (i+1, end), (i, end)]:
                ray = X*sin(tau*j/48)-Y*cos(tau*j/48)
                points.append(p+ray*110+Z*z)
                normals.append(ray)
                u = 256-240*(z+25)*side/136
                v = 418-21*(j-i//24*24-12)*side
                if not printed:
                    if (end+start+50)*side > 0:
                        u += 240
                    v -= 24 if (i%24-12)*side > 0 else 360
                coords.append((u, v))
            m.face("carbon", points, normals, coords)
    m.turn(p, Z, [(110, 111), (112, 113, "edge"), (112, 116, "ember"),
                  (116, 120, "oxide"), (116, 156, "cast"), (115, 157, "edge"),
                  (115, 161, "ember"), (112, 164, "copper"), (105, 164, "ember"),
                  (103, 162, "oxide"), (98, 162, "jet"), (94, 166, "black"),
                  (42, 166, "cast"), (38, 170, "edge"), (32, 170, "jet"),
                  (30, 172, "ember"), (26, 172, "oxide"), (0, 150, "flock")], 48)
    for i in range(8):
        a = tau*(i+.5)/8
        fastener(m, p+(X*cos(a)+Y*sin(a))*108+Z*164, Z, 3.6)


def visual_back(m, p):
    m.turn(p, Z, [(0, 148), (24, 167, "flock"), (26, 172, "oxide"), (26, 181, "black"), (24, 183, "edge"),
                  (20, 183, "jet"), (20, 187, "steel"), (22, 189, "oxide"),
                  (22, 210, "black"), (22, 212, "ember"), (22, 215, "oxide"),
                  (21, 216, "edge"), (16.6, 216, "jet"), (16.15, 215.55, "steel"),
                  (16.15, 210, "oxide"), (16.15, 205, "brass"), (16.15, 182, "jet"),
                  (13, 182, "black"), (13, 165, "flock"), (0, 165, "flock")], 32)
    # Captive compression screw.
    at = p+Z*206
    m.turn(at, Y, [(2, 21), (2, 27, "steel"), (5, 27, "brass")], 24)
    knurl(m, at, Y, 27, 34, 5.7, .7, 12, "brass")
    m.turn(at, Y, [(5, 34), (0, 34, "brass")], 24)
    focus = p+V(68, -20, 166)
    m.turn(focus, Z, [(17, 0), (17, 2, "oxide"), (15, 4, "edge"),
                      (10, 4, "jet"), (10, 10, "brass"), (13, 10, "brass"),
                      (14, 11, "champagne"), (14, 15, "brass")], 24)
    knurl(m, focus, Z, 15, 40, 15, 1, 12, "rubber")
    m.turn(focus, Z, [(14, 40), (14, 43, "brass"), (12, 45, "champagne"),
                      (10, 45, "brass"), (9, 44, "oxide"), (0, 44, "jet")], 24)
    socket_head(m, focus+Z*44, Z, 3)


def meridian8(m):
    p = Y*146
    schmidt(m, p)
    chamber(m, p, 101.6, -190, 126, 33.8, -190, "primary_indigo")
    tube(m, p)
    visual_back(m, p)
    # Sink the existing stepped shoe into the rear casting. Keep the
    # recessed socket heads and the finder feet's 20 micron clearance.
    shoe = Model()
    finder_shoe(shoe)
    offset = p+(Y-X).unit()*80+Z*(140-331.5)
    for mat, corners in shoe.faces.items():
        m.faces.setdefault(mat, []).extend((q+offset, n, t) for q, n, t in corners)

    m.prism(-Z*21, X, Y, [(-21.5, 0), (21.5, 0), (16, 20), (-16, 20)], 364, "ember", 2)
    m.box(Y*21-Z*21, X, Y, 29, 4, 356, "copper", .8)
    for z in (-184, 140):
        m.box(Y*28+Z*z, X, Y, 27, 13, 30, "oxide", 2)
    for z, axis in [(-203, -Z), (161, Z)]:
        for x in (-10, 10):
            fastener(m, V(x, 9, z), axis, 3.5)


def fan(m):
    # A recessed impeller under three concentric wire guards. The stays
    # are lower than the wires, protruding just far enough to join them.
    hub = V(0, 7, 68)
    m.turn(hub, Z, [(24, 0), (24, 4, "jet"), (23, 5, "edge"),
                    (21, 5, "oxide"), (21, 0, "flock")])
    for i in range(7):
        a = tau*i/7
        ray = X*cos(a)+Y*sin(a)
        m.prism(hub+Z*1.3, ray, Z.cross(ray), [(4, -2), (19, 0), (17, 8),
                                                (10, 5), (4, 2)], 1.7, "rubber", .4)
    for i in range(4):
        a = tau*(i+.5)/4
        ray = X*cos(a)+Y*sin(a)
        m.box(hub+ray*13+Z*3.1, ray, Z.cross(ray), 17, 1.6, 1.4, "jet", .3)
    for r in (9.5, 14, 18.5):
        m.turn(hub, Z, [(r-.65, 3.6), (r+.65, 3.6, "jet"), (r, 5.3, "black"), (r-.65, 3.6, "jet")], 24)
    m.turn(hub, Z, [(6, 0), (6, 5, "jet"), (5, 6, "black"),
                    (4.4, 6, "crimson"), (0, 6, "oxide")], 24)


def ports(m):
    usb = V(-9, -22, 68)
    panel(m, usb, X, Y, [(18, 10, 2, 0, None), (18, 10, 2, 4.9, "jet"),
                         (17, 9, 1.5, 5.4, "edge"), (14, 6, .75, 5.4, "black"),
                         (13, 5, .5, 4.9, "steel"), (13, 5, .5, 1.2, "nickel")],
          "flock", steps=2)
    m.box(usb+V(0, 1, 2.7), X, Y, 11.6, 1.4, 3.3, "cobalt", .2)
    # Four contact springs curve down from inside the blue tongue.
    for x in (-4.2, -1.4, 1.4, 4.2):
        p = usb+X*x
        for a, b in [((.4, 1.3), (-.14, 3.3)), ((-.14, 3.3), (.4, 4.1))]:
            m.face("gold", [p+V(dx, y, z) for dx, (y, z) in
                            [(-.4, a), (.4, a), (.4, b), (-.4, b)]])
    dc = V(10, -22, 68)
    m.turn(dc, Z, [(5.8, 0), (5.8, 5, "jet"), (5, 5.8, "black"),
                   (3.6, 5.8, "oxide"), (3.1, 5.3, "steel"), (3.1, 0, "flock")], 24)
    m.drum(dc, Z, -.3, 4.4, 1, "brass", 12, .25)


def cmos_camera(m):
    # Hollow T2 adapter with a coated sensor window inside.
    disk(m, Z*2, -Z, X, 12, 40, (128, 229), 86)
    m.turn(O, Z, [(12, 2), (12, -3, "flock"), (14, -5, "jet"),
                  (14, -23, "flock"), (14.6, -24, "edge"), (15.5, -24, "jet"),
                  (15.875, -23.5, "black"), (15.875, 0, "jet"), (21, 0, "oxide"),
                  (22, 1, "edge"), (22, 2, "black"), (34, 2, "scarlet"),
                  (37, 0, "crimson"), (38, 0, "scarlet"), (39, 1, "scarlet"),
                  (39, 4, "crimson"), (38.5, 4.5, "jet"), (39, 5, "crimson")], 40)
    band(m, O, Z, 39, 5, 27, 40, 2, "ink", (8, 365, 496, 90))
    m.turn(O, Z, [(39, 27), (39, 30, "crimson"), (38, 31, "scarlet"),
                  (31, 31, "crimson"), (31, 60, "jet"), (38, 60, "crimson"),
                  (39, 61, "scarlet"), (39, 72, "crimson"), (37, 74, "scarlet"),
                  (35, 74, "crimson"), (34, 73, "jet"), (34, 68, "oxide"),
                  (0, 68, "flock")], 40)
    for i in range(32):
        a = tau*i/32
        ray = X*cos(a)+Y*sin(a)
        m.prism(O, ray, Z, [(30, 30), (37, 30), (38.98, 33), (38.98, 58),
                            (37, 61), (30, 61)], 2.4, "crimson", .42)
    for x in (-26, 26):
        for y in (-15, 15):
            fastener(m, V(x, y, 68), Z, 3)
    fan(m)
    ports(m)


def solar_filter(m):
    from eq_models import port

    # Centre one flat on each screw so both walls can meet the stem exactly.
    half = tau/96
    spoke = X*cos(half)-Y*sin(half)
    # Parallel reflection vectors across both sides of the 90 mm silver foil.
    for axis, z in [(-Z, 0), (Z, .25)]:
        for i in range(48):
            points, coords = [Z*z], [(204, 316)]
            for j in (i, i+1):
                a = tau*j/48-half
                points.append(Z*z+(X*cos(a)+axis.cross(X)*sin(a))*45)
                coords.append((204+166*cos(a), 316+166*sin(a)))
            m.face("film", points, [axis]*3, coords)
    m.turn(O, Z, [(45, 0), (46.5, 0, "jet"), (47, .5, "nickel"),
                  (49, .5, "steel"), (50, 0, "chrome"), (59, 0, "pearl"),
                  (61, 2, "steel"), (61, 5, "pearl"), (61, 6.5, "nickel"),
                  (61, 8, "pearl"), (61, 16, "pearl"), (61, 31, "pearl"),
                  (61, 34, "steel"), (60, 36, "chrome"), (57.7, 36, "pearl"),
                  (57, 35.3, "nickel"), (57, 16, "cast"), (57, 8, "cast"),
                  (57, 4, "cast"), (46, 4, "oxide"), (45, 3, "jet"),
                  (45, .25, "flock")], 48, spoke,
           omit=lambda z, r, i: (r, z) in ((61, 8), (57, 16)) and i in (12, 28, 44))

    # Clamp 8 mm behind the lip, on the full-diameter band. The lower
    # screws bear on the nearest vertex of the 64-sided shield, one third
    # of a facet off-centre. Allow 3 µm for the two packs' vertex rounding.
    at = Z*12
    screw = Model()
    screw.turn(O, Y, [(2.4, 61*cos(half)), (2.4, 65, "nylon"), (5.6, 65, "nylon")], 24)
    knurl(screw, O, Y, 65, 72, 6.5, .9, 12, "nylon")
    screw.turn(O, Y, [(5.6, 72), (0, 72, "nylon")], 24)
    for i in range(3):
        a = tau*i/3
        right, up = X*cos(a)+Y*sin(a), Y*cos(a)-X*sin(a)
        for radius, normal in [(61, up), (57, -up)]:
            port(m, at+up*(radius*cos(half)), normal, right, radius*sin(half), 4, 2.4)
        tip = 56*cos(tau/192 if i else 0)+.003
        m.turn(at, up, [(0, tip), (2.1, tip, "nylon"), (2.4, tip+.3, "nylon"),
                         (2.4, 57*cos(half), "nylon")], 24, right)

        def roll(q):
            return right*q[0]+up*q[1]+Z*q[2]

        for q, n, t in screw.faces["nylon"]:
            m.faces.setdefault("nylon", []).append((at+roll(q), roll(n), t))


def eyepiece(m, ultra):
    eye, top, accent = (16, 88, "amber") if ultra else (12, 76, "cobalt")
    disk(m, -Y*19, -Y, X, 12, 28, (128, 229), 86)
    m.turn(O, Y, [(12, -19), (12, -21, "flock"), (14, -21, "jet"),
                  (14, -25.5, "flock"), (14.5, -26, "black"), (15.5, -26, "steel"),
                  (15.875, -25.5, "chrome"), (15.875, -12, "chrome"),
                  (15.2, -10, "steel"), (15.2, -5, "nickel"),
                  (15.875, -4, "chrome"), (15.875, 0, "chrome"),
                  (18.5, 0, "oxide"), (19.5, 1, "edge"), (19.5, 4, "jet")], 28)
    if ultra:
        # The heavy upper group flares out from the field barrel. A pair
        # of relief cuts separate three wide rubber tread bands.
        m.turn(O, Y, [(19.5, 4), (19.5, 6, "amber"), (19, 7, "black"),
                      (19, 13, "jet"), (23, 18, "oxide"), (26, 24, "cast"),
                      (27, 28, "black")], 28)
        for y in (28, 37, 46):
            if y != 28:
                m.turn(O, Y, [(27, y-2), (26, y-1, "rubber"), (27, y, "graphite")], 28)
            band(m, O, Y, 27, y, y+7, 28, 7, "check", (288, 168, 128, 48))
        m.turn(O, Y, [(27, 53), (26, 54, "graphite"), (26, 57, "amber"),
                      (25, 58, "gold")], 28)
        radius, label = 25, 58
    else:
        m.turn(O, Y, [(19.5, 4), (19.5, 10, "black"), (20.5, 11, "edge"),
                      (20.5, 13, "cobalt"), (21.5, 14, "rubber")], 28)
        band(m, O, Y, 21.5, 14, 39, 28, 7, "check", (288, 168, 128, 128))
        m.turn(O, Y, [(21.5, 39), (21, 40, "rubber"), (21, 44, "cobalt"),
                      (20.5, 45, "steel")], 28)
        radius, label = 20.5, 45
    band(m, O, Y, radius, label, label+14, 28, 2, "ink", (8, 358, 496, 103))
    r = radius-1
    m.turn(O, Y, [(radius, label+14), (radius, label+15, accent),
                  (r-1, label+17, "oxide"), (r-1, top-12, "jet"),
                  (r, top-13, "rubber"), (r+1, top-12, "graphite"),
                  (r+1, top-5, "rubber"), (r, top-2, "rubber"),
                  (r-2, top, "graphite"), (r-3.5, top, "rubber"),
                  (r-5, top-2, "rubber"), (r-5, top-6, "flock"),
                  (eye+1, top-6, "black"), (eye, top-7, "edge"),
                  (eye, top-9, "jet")], 28)
    disk(m, Y*(top-9), Y, X, eye, 28, (128, 229), 86)


def coating(image):
    # A cool sky streak crossing the blue/green interference coating.
    for x in range(-94, 95):
        for y in range(-94, 95):
            r = min(1, hypot(x, y)/86)
            teal = sin(4.3*r+.5)**2
            glare = exp(-((y+.58*x+38)/16)**2)
            image.putpixel((128+x, 229+y), (int(13+31*glare+11*r),
                                            int(30+54*teal+39*glare),
                                            int(70+22*r+41*glare)))


def silver(image):
    # Broad, reflected bands of sky across the tensioned film.
    for x in range(-178, 179):
        for y in range(-178, 179):
            t = y+.46*x+2*sin(.18*x+.07*y)
            v = 199+43*exp(-((t-32)/48)**2)-81*exp(-((t+48)/30)**2)
            v += 9*sin(t*.048)+3*cos(.22*t)
            image.putpixel((204+x, 316+y), (int(v*.94), int(v*.97), int(v)))


def carbon(image, draw):
    # Diagonal two-over-two weave. Same pattern behind the flank artwork.
    for y in range(136, 512):
        for x in range(0 if y >= 324 else 244, 512):
            over = ((x//6-y//6) % 4) < 2
            t = (x if over else y) % 6
            v = 27+int(7*sin(t*.6))+(6 if over else 0)
            image.putpixel((x, y), (v, v+4, v+11))
    white, orange = "#fff3de", "#ff8535"
    draw.ellipse((48, 382, 119, 453), outline=orange, width=5)
    draw.ellipse((70, 382, 97, 453), outline=orange, width=3)
    draw.line((33, 431, 132, 404), white, 4)
    draw.ellipse((95, 383, 111, 399), fill=white)
    words(draw, 302, 369, "S O L E S T R O N", 24, orange)
    words(draw, 275, 413, "M E R I D I A N", 38, white)
    words(draw, 433, 411, "8", 54, orange)
    # Double prime, drawn explicitly for the bundled font.
    for x in (455, 465):
        draw.line((x, 393, x-4, 406), orange, 4)
    words(draw, 302, 458, "S C T    /    2032 mm     f/10", 22, orange)


def artwork(out, name):
    # The same brushed stock and Poly Haven CC0 scan as the workshop kit.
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
    color = Image.open(out/f"{name}.png").convert("RGB")
    normal = Image.open(out/f"{name}-n.png").convert("RGB")
    draw = ImageDraw.Draw(color)
    if name == "solar_filter":
        silver(color)
    elif name == "meridian8":
        plate(out)
        carbon(color, draw)
    else:
        coating(color)
        if name == "cmos_camera":
            # Clock both repeats towards the bench viewing angle, clear
            # of the UV seam and the fins.
            draw.rectangle((0, 332, 511, 511), "#da1734")
            for i, height in enumerate([18, 34, 55, 27, 12]):
                x = 160+i*10
                draw.line((x, 410-height/2, x, 410+height/2), "white", 5)
            words(draw, 348, 396, "ZKO ZKI533", 45, "white")
            words(draw, 348, 434, "C O O L E D    C M O S", 20, "white")
        else:
            paint_grip(color, normal)
            ultra = name == "eyepiece_13"
            ink = "#ffb942" if ultra else "#63a0ff"
            draw.rectangle((0, 330, 511, 511), "#171a21")
            words(draw, 134, 407, "13 mm" if ultra else "20 mm", 54, "white")
            draw.line((241, 377, 241, 443), ink, 5)
            words(draw, 353, 394, "ULTRA" if ultra else "ERFLE", 30, "white")
            words(draw, 354, 429, "82°   FIELD" if ultra else "WIDE FIELD", 21, ink)
    color.save(out/f"{name}.png")
    normal.save(out/f"{name}-n.png")


def design(out):
    linen(out)
    shapes = (meridian8, cmos_camera, solar_filter, lambda m: eyepiece(m, False), lambda m: eyepiece(m, True))
    for name, shape in zip(NAMES, shapes, strict=True):
        m = Model()
        shape(m)
        artwork(out, name)
        # Use the scanned grain on moulded surfaces too. Keep brushed
        # striations on the anodised stock and plated insertion barrels.
        for mat in ("brass", "chrome", "ember", "crimson", "amber", "cobalt", "rubber"):
            if mat in m.faces:
                patch = "cast" if mat == "rubber" else "steel"
                m.faces[mat] = [(p, n, uv(patch, (u-272)/64, (v-24)/64))
                                for p, n, (u, v) in m.faces[mat]]
        data = {key: (finishes[key], corners) for key, corners in m.faces.items()}
        (out/f"{name}.json").write_text(json.dumps(data))
        print(name, sum(len(c) for c in m.faces.values())//3, "triangles", flush=True)


# Hero and macro targets, followed by camera offsets in the game frame.
VIEWS = {
    "meridian8": [((0, 135, -15), (675, 314, -600)),
                  ((0, 146, -194), (56, 46, -492)),
                  ((0, 146, 168), (-252, 178, 500))],
    "cmos_camera": [((0, 0, 31), (164, 85, 149)),
                    ((0, 0, 46), (151, 44, 22)),
                    ((0, 0, 70), (20, 14, 168)),
                    ((0, 0, 17), (116, 84, -166))],
    "solar_filter": [((0, 3, 16), (139, 95, -213)),
                     ((0, 0, 0), (-47, 29, -173))],
    "eyepiece_20": [((0, 26, 0), (-29, 92, 214)), ((0, 3, 0), (25, -66, 123))],
    "eyepiece_13": [((0, 32, 0), (-24, 118, 245)), ((0, 6, 0), (31, -75, 140)),
                    ((0, 79, 0), (27, 112, 49))],
}


def preview(out, name):
    textures(out)
    if name == "meridian8":
        preview_plate()
    PREVIEW.mkdir(exist_ok=True)
    scene = bpy.context.scene
    # The long softbox gives polished barrels and silvering a reference
    # reflection in addition to the two overhead studio lights.
    offset = Vector((.35, -2, -.62) if name == "solar_filter" else (.48, -2, -.25))
    bpy.ops.object.light_add(type="AREA", location=offset)
    light = bpy.context.object
    light.data.energy = 75
    light.data.shape = "RECTANGLE"
    light.data.size = 2.5 if name == "solar_filter" else .65
    light.data.size_y = 2.6
    light.rotation_euler = offset.to_track_quat("Z", "Y").to_euler()
    if name != "solar_filter":
        offset = Vector((-1.55, 1.9, -.3))
        bpy.ops.object.light_add(type="AREA", location=offset)
        fill = bpy.context.object
        fill.data.energy = 115
        fill.data.shape = "RECTANGLE"
        fill.data.size = 1.45
        fill.data.size_y = 3
        fill.rotation_euler = offset.to_track_quat("Z", "Y").to_euler()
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
    if name == "meridian8":
        inspect_plate(PREVIEW, name, 146, -214.5, 260)


def build(out, render):
    if bpy.app.version != (5, 2, 6):
        raise RuntimeError("Use Blender 5.2.6 to reproduce observatory_gear.pack")
    for name in NAMES:
        prepare(out, name)
        bpy.ops.export_scene.gltf(filepath=str(out/f"{name}.gltf"), export_format="GLTF_SEPARATE",
                                  export_apply=True, export_yup=True, export_animations=False)
        if render:
            preview(out, name)


def bake(out):
    from house_props import contact_tool, edit_levels

    design(out)
    args = ["blender", "-b", "-t", "4", "--factory-startup", "--python-exit-code", "1",
            "-P", HERE, "--", out]
    if "--render" in sys.argv:
        args.append("--render")
    run = subprocess.run(args, stdout=subprocess.PIPE)
    if run.returncode:
        sys.exit(run.stdout.decode()+"Check Blender 5.2.6 and the observatory_gear geometry.")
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
    subprocess.run(["cargo", "das", "import", path, "pixels=38000", *files],
                   cwd=HERE.parents[4], check=True)
    tube_levels(path, NAMES[0])
    return edit_levels(contact_tool(out), path, edit=coarse_finish)


if __name__ == "__main__":
    if "bpy" in sys.modules:
        build(Path(sys.argv[sys.argv.index("--")+1]), "--render" in sys.argv)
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
