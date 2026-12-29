# /// script
# dependencies = ["pillow==11.3.0"]
# ///
"""ZKO HM5. Run from root with a scratch directory, e.g.
taskset -c 0-3 uv run games/telescope/client/tools/harmonic_models.py /tmp/hm5 --pack
Use --check for a byte comparison or omit both switches for studio glTFs.

Millimetres, game axes, same pre-tilt and origins as the EQ kit. No IMPORT.
The head sits on the tripod flange. Pitch the cradle about +X at HARMONIC_PIVOT
by latitude - 40 degrees. Both rotating meshes originate at the intersection
of the axes, HARMONIC_RA_OFFSET from the pivot in the pitching frame. Rotate
RA about RA and saddle about RA then local DEC. HARMONIC_DEC_OFFSET measures
to the bearing face, not a second translation of the saddle mesh. Apply the
40 degree park turn to the tube only. Add 80 mm along DEC to the bed for
Larkspur's centre origin. Burrow and Meridian already originate on the sole.
"""
from math import acos, ceil, cos, radians, sin, tau
from pathlib import Path
import subprocess
import sys

sys.dont_write_bytecode = True
from PIL import Image, ImageChops, ImageDraw, ImageFont
from eq_models import DEC, O, RA, X, Y, Z, Model, finishes

HERE = Path(__file__).resolve()
PACK = HERE.parents[1]/"assets/harmonic.pack"
HARMONIC_PIVOT = Y*135
HARMONIC_RA_OFFSET = RA*116
HARMONIC_DEC_OFFSET = DEC*64
HARMONIC_SADDLE_BED_Y = 92
BACK = -RA
finishes.update({
    "ruby": ("bf1029", .28, .68),
    "cut": ("f04950", .22, .76),
    "satin": ("23262e", .38, .64),
    "graphite": ("414752", .32, .69),
    "dial": ("ffffff", .39, .42),
    "rule": ("ffffff", .42, .48),
    "panel": ("ffffff", .38, .54),
    "badge": ("ffffff", .31, .58),
    "power": ("42f2bd", .13, .25),
})


def bolt(m, p, axis, r=3.4):
    # Recessed hex keyway, with an unbroken floor.
    radial = Y if abs(axis[0]) > .9 else X

    def key(v, z):
        if 0 < v.length() < .6*r:
            # Every second point is the midpoint of a hex flat.
            u = abs(v.unit().dot(radial))
            if u < .1 or .8 < u < .9:
                return v*cos(tau/12)

    m.turn(p, axis, [(0, 0), (r, 0, "satin"), (r, 2.2, "graphite"),
                     (r-.45, 2.7, "nickel"), (r*.49, 2.7, "satin"),
                     (r*.49, 1.2, "flock"), (0, 1.2, "black")], 12, radial, reshape=key)


def wheel(m, p, axis, r=10):
    # Brass spindle, red straight-knurl and captive black centre.
    m.turn(p, axis, [(0, -2), (4, -2, "gold"), (4, 6, "gold"),
                     (r-2, 6, "gold"), (r-1, 7, "gold"), (r-1, 9, "gold"),
                     (0, 9, "satin")], 24)
    m.drum(p, axis, 9, 22, r-.8, "ruby", 48, 1.4, .8)
    m.turn(p, axis, [(0, 22), (r-3, 22, "gold"), (r-3, 23, "gold"),
                     (r-4, 23.5, "gold"), (0, 23.5, "satin")], 24)
    bolt(m, p+axis*23.5, axis, 2.7)


def flange(m):
    # Four independent 90° sectors of the same turned flange. Fan each
    # sector around its M8 clearance hole, sharing the radial boundaries.
    def spoke(i):
        a = tau*(i % 64)/64
        return X*cos(a)-Z*sin(a)

    top = Y*22
    for i in range(0, 64, 16):
        p = spoke(i+8)*58
        boundary = [O]+[spoke(j)*64 for j in range(i, i+17)]
        hole = [p+(q-p).unit()*4.4 for q in boundary]
        for j, q in enumerate(boundary):
            a, b, c = boundary[j-1], hole[j-1], hole[j]
            # Limit the chord error at the bore even at the two long
            # radial edges. The 4 mm shank has >0.35 mm running clearance.
            u, v = (b-p).unit(), (c-p).unit()
            arc = acos(u.dot(v))
            steps = ceil(arc/radians(15))
            for k in range(1, steps+1):
                angle = arc*k/steps
                d = p+(u*cos(angle)+Y.cross(u)*sin(angle))*4.4
                m.face("satin", [a+top, d+top, b+top])
                m.face("satin", [a, b, d])
                m.face("black", [d, b, b+top, d+top])
                b = d
            m.face("satin", [a+top, q+top, c+top])
            m.face("satin", [q, a, c])
    m.turn(O, Y, [(64, 0), (65, 1, "graphite"), (65, 7, "satin"),
                  (65, 8.5, "gold"), (65, 10, "black"), (65, 20, "ruby"),
                  (64, 22, "cut")], 64)


def harmonic_head(m):
    flange(m)
    m.drum(O, Y, 22, 36, 44, "satin", 48, 2)
    m.box(Y*40, X, Y, 116, 16, 48, "ruby", 3)
    # Opposing azimuth tangent screws and the bull's-eye vial.
    p = Y*32-Z*67
    m.box(p, X, Y, 54, 21, 24, "satin", 3)
    for side in (-X, X):
        wheel(m, p+side*27, side, 9.5)
    m.turn(p, Y, [(0, 10.5), (10, 10.5, "graphite"), (10, 13, "satin"),
                  (9, 14, "gold"), (8, 14, "black"), (8, 13, "satin"),
                  (5.1, 13.35, "level"), (4.7, 13.4, "black"), (3.4, 13.5, "level"),
                  (3, 13.6, "black"), (2.6, 13.9, "bubble"), (0, 14.1, "level")], 32)
    # Rear reduction wheel for fine latitude adjustment.
    p = Y*39+Z*52
    m.box(p, X, Y, 34, 30, 29, "satin", 3)
    wheel(m, p+Z*14.5, Z, 13)
    for side in (-X, X):
        m.prism(side*49, Y, Z, [(42, -20), (114, -32), (143, -28),
                                (155, -14), (155, 14), (143, 28), (114, 32), (42, 20)],
                12, "ruby", 2.5)
        m.drum(HARMONIC_PIVOT, side, 44.5, 57, 32, "satin", 48, 1.5)
        for z in (-12, 12):
            bolt(m, side*55+Y*62+Z*z, side)
        # Fixed index rides above the rotating scale at |X| = 64 mm.
        m.box(side*60+Y*83, Y, Z, 12, 14, 13, "satin", 1.25)
        m.prism(side*66.8+HARMONIC_PIVOT, Y, Z,
                [(-52, -4), (-43, -4), (-32, 0), (-43, 4), (-52, 4)], 2, "needle", .35)


def marked_face(m, mat, p, right, up, cx, cy, scale):
    m.faces[mat] = [(v, n, (cx+scale*(v-p).dot(right), cy-scale*(v-p).dot(up)))
                    for v, n, _ in m.faces[mat]]


def harmonic_cradle(m):
    # Polar motor with a removable connector plate at the south end.
    m.turn(O, RA, [(0, -55), (34, -55, "panel"), (36, -55, "satin"),
                   (38, -53, "cut"), (38, -48, "ruby"), (37, -47, "satin"),
                   (39, -45, "graphite"), (39, 29, "satin"), (41, 31, "cut"),
                   (41, 48, "ruby"), (39, 50, "cut"), (39, 53, "black"),
                   (39, 55, "gold"), (38, 56, "graphite"), (38, 62, "satin"),
                   (0, 62, "black")], 64)
    marked_face(m, "panel", O, X, DEC, 393, 377, 3.1)
    rear = BACK*55
    for i in range(4):
        a = tau*(i+.5)/4
        bolt(m, rear+(X*cos(a)+DEC*sin(a))*30, BACK, 2.7)
    # Barrel socket, switch and recessed six-contact handset port.
    dc = rear-X*15-DEC*4
    m.turn(dc, BACK, [(0, 0), (6, 0, "satin"), (6, 3, "satin"),
                      (5, 4, "nickel"), (3.3, 4, "black"), (3.3, 1.2, "flock"),
                      (1, 1.2, "black"), (1, 3.5, "gold"), (0, 3.5, "gold")], 24)
    m.drum(rear-DEC*4, BACK, 0, 3, 4.8, "ruby", 24, .6)
    m.drum(rear-DEC*4, BACK, 3, 4.3, 1.7, "power", 16, .3)
    port = rear+X*15-DEC*4
    m.box(port+BACK*1.2, X, DEC, 15, 12, 2.4, "flock", .5)
    for sign in (-1, 1):
        m.box(port+BACK*4.9+DEC*(sign*5), X, DEC, 16, 2, 5, "nickel", .35)
        m.box(port+BACK*4.9+X*(sign*7), X, DEC, 2, 8, 5, "nickel", .35)
    for i in range(6):
        m.box(port+X*((i-2.5)*1.65)-DEC*3+BACK*3.2, X, DEC, .8, 1.5, 2, "gold", .15)

    for sign in (-1, 1):
        side = X*sign
        m.drum(O, side, 33, 43, 24, "ruby", 40, 1.5)
        # Raised cheek, engraved disc and outboard altitude clamp.
        m.turn(O, side, [(0, 57), (36, 57, "satin"), (38, 58, "cut"),
                         (38, 61, "ruby"), (36, 63, "cut"), (35, 63, "ruby"),
                         (34.5, 61, "black"), (16, 61, "dial"),
                         (15, 63.5, "gold"), (14, 65, "ruby"), (0, 65, "satin")], 72)
        m.drum(O, side, 65, 73, 12, "graphite", 32, 1.2)
        m.prism(side*75, Y, Z, [(-6, -6), (27, -5), (31, -2), (31, 2),
                                (27, 5), (-6, 6)], 7, "satin", 1.5)
        bolt(m, side*78.5, side, 4)
    # Looking out from either side reverses the direction of the scale.
    m.faces["dial"] = [(q, n, ((127 if q[0] > 0 else 385)-3.38*q[2]*(1 if q[0] > 0 else -1),
                              140-3.38*q[1])) for q, n, _ in m.faces["dial"]]


def harmonic_ra(m):
    # Polar flange at -54 from the cross. Compact orthogonal gear case
    # terminates in an inspection hatch instead of a counterweight bar.
    m.turn(O, RA, [(0, -54), (38, -54, "satin"), (40, -52, "graphite"),
                   (40, -47, "satin"), (42, -45, "cut"), (42, -36, "ruby"),
                   (40, -34, "cut"), (0, -34, "satin")], 64)
    m.turn(O, DEC, [(0, -45), (33, -45, "satin"), (36, -42, "ruby"),
                    (36, -39, "black"), (42, -39, "ruby"), (45, -36, "cut"),
                    (45, -29, "ruby"), (43, -27, "black"), (43, 27, "satin"),
                    (45, 29, "cut"), (45, 45, "ruby"), (43, 47, "cut"),
                    (41, 47, "black"), (41, 50, "satin"), (41, 51.5, "gold"),
                    (41, 58, "graphite"), (39, 60, "black"), (39, 64, "satin"),
                    (0, 64, "black")], 64)
    # Milled flats tie both circular castings together.
    m.box(BACK*15, X, DEC, 77, 76, 48, "satin", 6)
    for side in (-X, X):
        m.drum(O, side, 36, 45, 25, "graphite", 40, 1.5)
        m.turn(O, side, [(0, 45), (22, 45, "ruby"), (22, 47, "ruby"),
                         (21, 48, "cut"), (19, 48, "gold"), (18, 46.5, "black"),
                         (0, 46.5, "badge")], 48)
    m.faces["badge"] = [(q, n, (132+5*q.dot(RA)*(1 if q[0] > 0 else -1), 377-5*q.dot(DEC)))
                        for q, n, _ in m.faces["badge"]]
    for i in range(6):
        a = tau*i/6
        bolt(m, -DEC*45+(X*cos(a)+RA*sin(a))*26, -DEC)


def harmonic_saddle(m):
    bed = HARMONIC_SADDLE_BED_Y
    m.turn(O, DEC, [(0, 64), (38.8, 64, "satin"), (39, 66, "graphite"),
                    (39, 74, "ruby"), (37, 76, "cut"), (0, 76, "satin")], 64)
    m.box(DEC*(bed-8), X, DEC, 80, 16, 110, "satin", 2.5)
    for sign in (-1, 1):
        # 43 mm sole, 0.275 taper on each flank, 0.15 mm sliding allowance.
        path = [(21.65, 0), (37, 0), (37, 13), (33, 17), (16.975, 17)]
        m.prism(DEC*bed, X*sign, DEC, path, 103, "ruby" if sign > 0 else "graphite", 1.4)
        for shift in (-31, 31):
            p = DEC*(bed+7)+RA*shift+X*(sign*37)
            if sign > 0:
                wheel(m, p, X, 10)
            else:
                bolt(m, p, -X)

    # The fixed jaw carries the balance scale. Keep the marks flush with
    # the machined face so a rail sliding into the saddle cannot catch.
    plain, rule = [], []
    strip = m.faces["graphite"]
    for i in range(0, len(strip), 3):
        tri = strip[i:i+3]
        p, normal, _ = tri[0]
        if p[0] < 0 and normal.dot(DEC) > .999 and abs(p.dot(DEC)-bed-17) < .01:
            rule.extend(tri)
        else:
            plain.extend(tri)
    m.faces["graphite"], m.faces["rule"] = plain, rule
    marked_face(m, "rule", -X*25, BACK, X, 256, 245, 4.6)


def engraving(out, name):
    # Both scales are read from the outside. The latitude mark which
    # reaches the stationary pointer after a +X pitch is at 40-latitude.
    size = 1024, 1024
    color = Image.new("RGB", size, "white")
    cuts = Image.new("L", size)
    ink = ImageDraw.Draw(cuts)
    base = ImageDraw.Draw(color)

    def write(x, y, text, height):
        ink.text((x, y), text, anchor="mm", font=ImageFont.load_default(height), fill=255)

    if name == "harmonic_cradle":
        base.rectangle((0, 0, 1023, 530), "#151923")
        for sign, cx in [(1, 254), (-1, 770)]:
            write(cx-95, 159, "LAT °", 25)
            for degree in range(91):
                angle = sign*(40-degree)
                a = radians(angle)

                def at(r):
                    return cx+r*sin(a), 280+r*cos(a)

                big = degree % 10 == 0
                ink.line([at(179 if big else 194 if degree % 5 == 0 else 203), at(216)],
                         fill=255, width=4 if big else 2)
                if big:
                    label = Image.new("L", (64, 42))
                    ImageDraw.Draw(label).text((32, 21), str(degree), anchor="mm",
                                               font=ImageFont.load_default(25), fill=255)
                    glyph = label.crop(label.getbbox())
                    glyph = glyph.resize((10 if degree == 0 else 19, 25), Image.Resampling.LANCZOS)
                    glyph = glyph.rotate(angle, expand=True, resample=Image.Resampling.BICUBIC)
                    x, y = at(156)
                    cuts.paste(255, (round(x-glyph.width/2), round(y-glyph.height/2)), glyph)
        base.ellipse((554, 522, 1018, 986), "#20242b")
        write(786, 640, "ZKO HM5", 39)
        base.line((687, 668, 885, 668), "#eeb951", 4)
        write(786, 694, "S T R A I N   W A V E", 20)
        write(693, 845, "12 V", 21)
        write(786, 845, "ON", 21)
        write(879, 845, "HC", 21)
    if name == "harmonic_ra":
        base.ellipse((54, 544, 474, 964), "#161920")
        # Match the five spectral bars on the cooled camera. Both
        # cheeks read from the outside, with the model below the maker.
        for i, height in enumerate((18, 34, 55, 27, 12)):
            x = 236+i*14
            base.line((x, 650-height/2, x, 650+height/2), "#f0bc58", 8)
        write(264, 737, "ZKO", 94)
        base.line((174, 794, 354, 794), "#f0bc58", 5)
        write(264, 840, "HM5", 67)
    if name == "harmonic_saddle":
        base.rectangle((0, 395, 1023, 569), "#262a32")
        for mm in range(-45, 46):
            x = round(512+9.2*mm)
            major = mm % 10 == 0
            ink.line((x, 447, x, 482 if major else 470 if mm % 5 == 0 else 458),
                     fill=255, width=4 if major else 2)
            if major:
                write(x, 507, str(abs(mm)), 26)
        base.polygon([(499, 540), (525, 540), (512, 524)], "#ff4257")
    color.paste("#f7f7ef", mask=cuts)
    color.save(out/f"{name}_color.png")

    def relief(dx, dy):
        return ImageChops.subtract(ImageChops.offset(cuts, dx, dy),
                                   ImageChops.offset(cuts, -dx, -dy), 5, 128)

    normal = Image.merge("RGB", (relief(-1, 0), relief(0, 1), Image.new("L", size, 255)))
    normal.save(out/f"{name}_normal.png")
    Image.new("RGB", (4, 4), "white").save(out/f"{name}_orm.png")


if __name__ == "__main__":
    from house_props import contact_tool, edit_levels

    out = Path(sys.argv[1]).resolve()
    out.mkdir(exist_ok=True, parents=True)
    shapes = harmonic_head, harmonic_cradle, harmonic_ra, harmonic_saddle
    for build in shapes:
        model = Model()
        build(model)
        name = build.__name__
        # The white gutter between the badges is common to all bare metal.
        for mat, vertices in model.faces.items():
            if mat not in ("badge", "panel", "dial", "rule"):
                model.faces[mat] = [(p, n, (256, 380)) for p, n, _ in vertices]
        model.export(out, name)
        engraving(out, name)

    if "--pack" in sys.argv or "--check" in sys.argv:
        path = out/PACK.name
        subprocess.run(["cargo", "das", "import", path, "pixels=24000",
                        *(out/f"{f.__name__}.gltf" for f in shapes)], cwd=HERE.parents[4], check=True)
        data = edit_levels(contact_tool(out), path)
        if "--check" in sys.argv:
            if data != PACK.read_bytes():
                sys.exit(f"Run {HERE} {out} --pack to regenerate {PACK}.")
            print("Rebuilt pack matches byte for byte.")
        else:
            PACK.write_bytes(data)
