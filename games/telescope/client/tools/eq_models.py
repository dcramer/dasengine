# /// script
# dependencies = ["pillow==11.3.0"]
# ///
"""Build the equatorial kit. From the repository root, with OUT a scratch directory:

    taskset -c 0-3 uv run games/telescope/client/tools/eq_models.py "$OUT" --pack

Use --check instead to verify the checked-in pack. Omit both for glTF only.

Dimensions are in mm in the game's frame until export. North and the objective
are along -Z. eq_head starts at the tripod flange O (Y=920).
Place eq_cradle at PIVOT = (0,153,0) from O, then pitch about local +X by
latitude - 40 degrees. This takes RA to (0, sin latitude, -cos latitude).
In the cradle frame (metres), CROSS - PIVOT = 0.121 RA = (0, 0.0777773,
-0.09269138), ClutchRa = (0.054, 0.037281681, -0.044430578), facing +X.
RA = (0, sin 40°, -cos 40°), DEC = (0, cos 40°, sin 40°). Place eq_ra at
CROSS relative to the pivot with rotation R about RA, and eq_saddle there with R * D (D about DEC).
The 40° tilt is already in these meshes. Only cw5 and larkspur80 need the
extra X tilt: apply it first, then R or R * D respectively. Their centres
are CROSS + R(-d*DEC), 110 <= d <= 382, and CROSS + R(184*DEC).

cw25 and cw15 use the same frame as cw5, through-bore along Y and lock on +X.

LARKSPUR_VISUAL_BACK = (0, 0, 0.390001) metres, 1 µm beyond the nominal
390 mm face for packed vertex rounding. Seat the star diagonal or
camera along +Z, or turn an eyepiece +90 degrees about X at this shoulder.
Both finder feet face -Z with +45 degrees about Z in the larkspur80 frame.
After packing, use (-a, a, 0.3315) metres with a = 0.02969911 for finder850
or 0.03394172 for red_dot. Apply gear::IMPORT to the raw finder850 mesh only.
"""
import json
from math import cos, radians, sin, sqrt, tau
from pathlib import Path
from random import Random
import struct
import sys

from PIL import Image, ImageChops, ImageDraw, ImageFont


class V(tuple):
    def __new__(cls, x, y, z):
        return tuple.__new__(cls, (x, y, z))

    def __add__(self, other):
        return V(*(a+b for a, b in zip(self, other)))

    def __sub__(self, other):
        return V(*(a-b for a, b in zip(self, other)))

    def __mul__(self, k):
        return V(*(a*k for a in self))

    def __neg__(self):
        return self * -1

    def cross(self, other):
        x, y, z = self
        a, b, c = other
        return V(y*c-z*b, z*a-x*c, x*b-y*a)

    def dot(self, other):
        return sum(a*b for a, b in zip(self, other))

    def length(self):
        return sqrt(self.dot(self))

    def unit(self):
        return self * (1/self.length())


O, X, Y, Z = V(0, 0, 0), V(1, 0, 0), V(0, 1, 0), V(0, 0, 1)

# sRGB, roughness, metallic factor. All finishes on one object share
# a single colour / normal / metallic-roughness atlas.
finishes = {
    "cast": ("414752", .52, .39),
    "iron": ("30333a", .79, .26),
    "black": ("303540", .33, .66),
    "rubber": ("23252a", .78, 0),
    "flock": ("10141c", .96, 0),
    "steel": ("c2cad1", .29, .91),
    "nickel": ("939da7", .34, .86),
    "gold": ("e4b967", .28, .84),
    "blue": ("172f54", .27, .53),
    "green": ("258060", .34, .58),
    "pearl": ("f6f5ef", .21, .16),
    "level": ("99dc35", .16, .06),
    "bubble": ("edffad", .1, .08),
    "index": ("ec6136", .4, .2),
    "latitude": ("ffffff", .48, .35),
    "needle": ("ff3021", .31, .42),
    "scale": ("ffffff", .39, .38),
    "stamp": ("ffffff", .73, .32),
    "brushed_brass": ("eac073", .31, .86),
    "stencil": ("ffffff", .79, .26),
    "label": ("ffffff", .23, .16),
    "glass": ("ffffff", .085, .43),
}


# Looking at +X, screen right is -Z. Around +X the parked needle (-Y)
# swings towards -Z. Reverse only the tick order on the opposite cheek.
def latitude_uv(side, angle, radius):
    # Planar projection keeps each tick radial across triangle boundaries.
    return 256 + 8*radius*sin(angle), (43 if side > 0 else 222) + 8*radius*cos(angle)


def latitude_scale(rgb, normal):
    # The silver cuts start at the needle tips. Leave the numbers outside
    # the sweep so the indicated value always stays legible.
    # Use all 1024 texels of the imported skin. Atlas UVs are in 512 units.
    cuts = Image.new("L", (1024, 1024))
    draw = ImageDraw.Draw(cuts)
    draw.text((845, 128), "LATITUDE", font=ImageFont.load_default(36), fill=255, anchor="mm")
    draw.ellipse((939, 112, 950, 123), outline=255, width=3)
    for side in (-1, 1):
        for degree in range(71):
            delta = side*(degree-40)
            angle = radians(delta)
            major = degree % 10 == 0
            outer = 27 if major else 25 if degree % 5 == 0 else 23.5
            width = 11 if degree == 40 else 8 if major else 5 if degree % 5 == 0 else 3
            ends = [latitude_uv(side, angle, r) for r in (22, outer)]
            draw.line([(round(2*x), round(2*y)) for x, y in ends], 255, width)
            if major:
                # Condensed tabular figures, even for the narrow 1.
                glyph = Image.new("L", (224, 160))
                ImageDraw.Draw(glyph).text((112, 80), str(degree), font=ImageFont.load_default(128),
                                           anchor="mm", fill=255, stroke_width=4, stroke_fill=255)
                w = 32 if degree == 0 else 68
                label = glyph.crop(glyph.getbbox()).resize((w, 80), Image.Resampling.LANCZOS)
                label = label.rotate(delta, resample=Image.Resampling.BICUBIC, expand=True)
                x, y = latitude_uv(side, angle, 31)
                cuts.paste(255, (round(2*x-label.width/2), round(2*y-label.height/2)), label)
    # A shallow bevel on each engraved edge catches the raking light.
    def slope(dx, dy):
        return ImageChops.subtract(ImageChops.offset(cuts, dx, dy),
                                   ImageChops.offset(cuts, -dx, -dy), 6, 128)

    rgb = rgb.resize(cuts.size, Image.Resampling.BILINEAR)
    normal = normal.resize(cuts.size, Image.Resampling.BILINEAR)
    relief = Image.merge("RGB", (slope(-1, 0), slope(0, 1), Image.new("L", rgb.size, 255)))
    for area in [(0, 272, 1024, 1024), (704, 0, 1024, 256)]:
        rgb.paste("#0b1018", area)
        normal.paste(relief.crop(area), area)
    rgb.paste("#f5f8ff", mask=cuts)
    return rgb, normal


def atlas(folder, name):
    rgb, normal, orm = [Image.new("RGB", (512, 512), color)
                        for color in ["white", (128, 128, 255), (255, 255, 255)]]
    rng = Random(704)
    # Two repeatable patches. Longitudinal brushed grain on the tubing,
    # pebbled powder coat on the castings. Keep a gutter around each.
    for x in range(128):
        streak = rng.randrange(-10, 11)
        for y in range(128):
            grain = rng.randrange(-4, 5) + streak
            fleck = rng.randrange(-20, 21)
            for i, tone, dx, dy in [
                (x, grain, streak, 0),
                (x+128, fleck, rng.randrange(-17, 18), rng.randrange(-17, 18)),
            ]:
                rgb.putpixel((i, y), (234+tone,)*3)
                normal.putpixel((i, y), (128+dx, 128+dy, 254))
                orm.putpixel((i, y), (255, 229-tone, 255))
    draw = ImageDraw.Draw(rgb)

    def text(x, y, words, size, ink):
        draw.text((x, y), words, fill=ink, font=ImageFont.load_default(size), anchor="mm")

    if name == "eq_head":
        rgb, normal = latitude_scale(rgb, normal)
    elif name == "eq_cradle":
        # Separate hour and declination circles, each with a labelled
        # half-turn on each row so the ticks stay fine in the pack.
        for j in range(4):
            y = 152 + j*84
            draw.rectangle((0, y, 511, y+76), "#d7d9d7")
            for i in range(121):
                x = 16+4*i
                length = 29 if i % 10 == 0 else 20 if i % 5 == 0 else 12
                draw.line((x, y, x, y+length), "#1b2530", 2)
                if i % 10 == 0:
                    mark = (12*j+i//10) % 24 if j < 2 else abs(90-15*(i//10))
                    text(x, y+48, str(mark), 21, "#202831")
    elif name == "larkspur80":
        draw.rectangle((0, 144, 511, 311), "#f6f5ef")
        text(278, 208, "L A R K S P U R", 43, "#172f54")
        draw.line((98, 242, 457, 242), "#bf9443", 3)
        text(278, 266, "80 ED     /     600 mm     f/7.5", 24, "#283f63")
        draw.polygon([(57, 186), (64, 220), (88, 228), (64, 236),
                      (57, 270), (50, 236), (26, 228), (50, 220)], "#b58a39")
        # Radial interference colour on a shallow convex element.
        for y in range(320, 512):
            for x in range(192):
                r = min(1, ((x-96)**2+(y-416)**2)/88**2)
                rgb.putpixel((x, y), (15+int(25*r*r), 43+int(69*sin(3*r)),
                                      80+int(35*sin(4*r))))
    elif name in ("cw5", "cw25", "cw15"):
        # Leave room above the 5 kg face for the existing side stencil.
        label, y, size = ("5 KG", 463, 26) if name == "cw5" else (name[2]+".5 KG", 421, 33)
        # Cut into the powder coat with a bright floor and sloping sides.
        cuts = Image.new("L", rgb.size)
        ImageDraw.Draw(cuts).text((256, y), label, font=ImageFont.load_default(size),
                                  anchor="mm", fill=255, stroke_width=1)
        draw.rectangle((72, 148, 440, 511), "#2c2f35")
        rgb.paste("#d4cfc0", mask=cuts)
        def relief(dx, dy):
            return ImageChops.subtract(ImageChops.offset(cuts, dx, dy),
                                       ImageChops.offset(cuts, -dx, -dy), 3, 128)
        bevel = Image.merge("RGB", (relief(-1, 0), relief(0, 1), Image.new("L", rgb.size, 255)))
        normal.paste(bevel.crop((72, 148, 441, 512)), (72, 148))
        orm.paste((255, 120, 255), mask=cuts)
    if name == "cw5":
        for y in range(136, 244):
            for x in range(512):
                fleck = rng.randrange(-4, 5)
                rgb.putpixel((x, y), (44+fleck, 47+fleck, 53+fleck))
                normal.putpixel((x, y), (rng.randrange(111, 146), rng.randrange(111, 146), 254))
        stencil = Image.new("L", (512, 176))
        ImageDraw.Draw(stencil).text((256, 88), "5 kg", font=ImageFont.load_default(100), anchor="mm", fill=255)
        rgb.paste("#dfded3", (0, 146), stencil.resize((512, 88), Image.Resampling.LANCZOS))
    for suffix, image in zip(("color", "normal", "orm"), (rgb, normal, orm)):
        image.save(folder / f"{name}_{suffix}.png")


def uv(mat, u, v):
    if mat in ("steel", "nickel", "brushed_brass"):
        return (8+112*u, 8+112*v)
    if mat in ("iron", "cast"):
        return (136+112*u, 8+112*v)
    return (272+64*u, 24+64*v)


class Model:
    def __init__(self):
        self.faces = {}

    def face(self, mat, points, normals=None, coords=None):
        if normals is None:
            a, b, c = points[:3]
            normals = [(b-a).cross(c-a).unit()]*len(points)
        if coords is None:
            coords = [uv(mat, u, v) for u, v in [(0, 1), (1, 1), (1, 0), (0, 0)]]
        vertices = list(zip(points, normals, coords))
        for j in range(2, len(vertices)):
            self.faces.setdefault(mat, []).extend([vertices[0], vertices[j-1], vertices[j]])

    def turn(self, p, axis, profile, sides=32, radial=None, flutes=0, reshape=None, omit=None):
        """Revolve (radius, height, finish from previous station) pairs.
        Winding runs up the outside and down the bore. No stacked end plates.
        """
        if radial is None:
            radial = (Y if abs(axis[0]) > .9 else X)
            radial = axis.cross(radial).cross(axis).unit()
        across = axis.cross(radial)
        spoke = [radial*cos(tau*i/sides) + across*sin(tau*i/sides) for i in range(sides)]
        for prev, (r, h, profile_mat) in zip(profile, profile[1:]):
            old, start = prev[:2]
            dr, dh = r-old, h-start
            # Stretch the grain along tubing but keep cast textures roughly
            # square. End each repetition exactly at a meridian.
            repeats = 1
            if dh and not dr and profile_mat in ("cast", "iron", "stencil"):
                repeats = max(n for n in (1, 2, 4, 8) if sides % n == 0 and n <= max(1, tau*r/abs(dh)))
            for i in range(sides):
                if omit and omit(start, old, i):
                    continue
                mat = profile_mat
                if mat == "label" and not 11 <= i % 32 < 21:
                    mat = "pearl"
                if mat == "stamp5":
                    mat = "stamp"
                if mat == "stencil" and not 24 <= i < 40:
                    mat = "iron"

                points, normals, coords = [], [], []
                flat = bool(flutes)
                for j, radius, z, t in [(i, old, start, 0), (i+1, old, start, 0),
                                        (i+1, r, h, 1), (i, r, h, 1)]:
                    if not radius and j != i:
                        continue
                    ray = spoke[j % sides]
                    bump = flutes if j % 2 and radius else 0
                    offset = ray*(radius+bump)
                    if reshape and (changed := reshape(offset, z)) is not None:
                        offset = changed
                        flat = True
                    points.append(p + axis*z + offset)
                    normal = axis + ray*(radius/160) if mat == "glass" else ray*dh-axis*dr
                    normals.append(normal.unit())
                    u = j/sides
                    if mat == "latitude":
                        # -Y is the starting spoke. Map the rest of the
                        # annulus to the unmarked black gutter.
                        if min(i, sides-1-i) < sides//8:
                            coord = latitude_uv(axis[0], tau*u, radius)
                        elif sides//2 - sides//12 <= i < sides//2 + sides//12:
                            coord = (426+4*radius*sin(tau*u), 64+4*(26+radius*cos(tau*u)))
                        else:
                            coord = (8, 156)
                    elif mat == "scale":
                        row = (2 if axis == DEC else 0) + 2*i//sides
                        coord = (16+480*(2*u-2*i//sides), 155+84*row+69*(1-t))
                    elif mat == "glass":
                        coord = (96+2.2*radius*cos(tau*u), 416-2.2*radius*sin(tau*u))
                    elif mat == "label":
                        # Read along the tube, upright on both flanks.
                        side = 2*i//sides
                        coord = (16+480*(t if side == 1 else 1-t),
                                 228-960*(u-.25-side*.5)*(-1)**side)
                    elif mat == "stamp":
                        centre, reach = (378, 124) if profile_mat == "stamp5" else (330, 174)
                        f = reach*radius/max(old, r)
                        coord = (256+f*cos(tau*u), centre-f*sin(tau*u))
                    elif mat == "stencil":
                        coord = (8+496*(u-.375)*4, 146+88*(1-t))
                    elif dh == 0:
                        f = .48*radius/max(old, r)
                        coord = uv(mat, .5+f*cos(tau*u), .5-f*sin(tau*u))
                    else:
                        coord = uv(mat, u*repeats-i*repeats//sides, 1-t)
                    coords.append(coord)
                self.face(mat, points, None if flat else normals, coords)

    def drum(self, p, axis, lo, hi, radius, mat, sides=24, bevel=1, flutes=0):
        section = [(0, lo), (radius-bevel, lo, mat), (radius, lo+bevel, mat),
                   (radius, hi-bevel, mat), (radius-bevel, hi, mat), (0, hi, mat)]
        self.turn(p, axis, section, sides, flutes=flutes)

    def knob(self, p, axis, radius, length, mat="black", flutes=1):
        self.drum(p, axis, 0, length, radius-flutes, mat, 40, 1.3, flutes)
        self.drum(p, axis, length, length+1.6, radius*.62, "rubber", 20, .45)

    def prism(self, p, a, b, path, depth, mat, bevel=1, windows=None):
        """Extrude a convex section with mitred bevels at both ends."""
        axis = a.cross(b)
        ring = [p + a*x + b*y for x, y in path]
        inside = []
        for i, q in enumerate(ring):
            left, right = (ring[i-1]-q).unit(), (ring[(i+1) % len(ring)]-q).unit()
            inside.append(q + (left+right)*(bevel/left.cross(right).length()))
        front = [q+axis*(depth/2) for q in inside]
        back = [q-axis*(depth/2) for q in inside]
        self.face(mat, front, coords=[uv(mat, .5, .5)]*len(path))
        self.face(mat, back[::-1], coords=[uv(mat, .5, .5)]*len(path))
        for i in range(len(path)):
            a0, a1 = ring[i-1], ring[i]
            d = axis*(depth/2-bevel)
            # Break a side wall around square ports hidden by round bosses.
            if windows and i in windows:
                bottom, top, ports = windows[i]
                low = a0 + (a1-a0).unit()*bottom
                high = a0 + (a1-a0).unit()*top
                cuts = [-d] + [axis*x for x in ports] + [d]
                for j, (u, v) in enumerate(zip(cuts, cuts[1:])):
                    self.face(mat, [a0+u, low+u, low+v, a0+v])
                    if j % 2 == 0:
                        self.face(mat, [low+u, high+u, high+v, low+v])
                    self.face(mat, [high+u, a1+u, a1+v, high+v])
            else:
                self.face(mat, [a0-d, a1-d, a1+d, a0+d])
            self.face(mat, [a0+d, a1+d, front[i], front[i-1]])
            self.face(mat, [back[i-1], back[i], a1-d, a0-d])

    def box(self, p, a, b, w, h, depth, mat, bevel=1):
        x, y = w/2, h/2
        self.prism(p, a, b, [(-x, -y), (x, -y), (x, y), (-x, y)], depth, mat, bevel)

    def export(self, folder, name):
        skin = "eq_cradle" if name in ("eq_ra", "eq_saddle") else name
        if skin == name:
            atlas(folder, skin)
        buf = bytearray()
        views, accessors, materials, primitives = [], [], [], []

        def attribute(rows, kind):
            start = len(buf)
            for row in rows:
                buf.extend(struct.pack("<" + "f"*len(row), *row))
            views.append(dict(buffer=0, byteOffset=start, byteLength=len(buf)-start))
            accessors.append(dict(bufferView=len(views)-1, componentType=5126, count=len(rows),
                                  type=kind, min=list(map(min, zip(*rows))), max=list(map(max, zip(*rows)))))
            return len(accessors)-1

        for mat, vertices in self.faces.items():
            color, rough, metal = finishes[mat]
            pbr = dict(baseColorFactor=[(c/255)**2.2 for c in bytes.fromhex(color)]+[1],
                       metallicFactor=metal, roughnessFactor=rough,
                       baseColorTexture=dict(index=0), metallicRoughnessTexture=dict(index=2))
            materials.append(dict(name=mat, pbrMetallicRoughness=pbr, normalTexture=dict(index=1)))
            # Undo the importer's half turn from glTF forward to engine forward.
            pos = [(-x/1000, y/1000, -z/1000) for (x, y, z), _, _ in vertices]
            normals = [(-x, y, -z) for _, (x, y, z), _ in vertices]
            tex = [(u/512, v/512) for _, _, (u, v) in vertices]
            attrs = dict(POSITION=attribute(pos, "VEC3"), NORMAL=attribute(normals, "VEC3"),
                         TEXCOORD_0=attribute(tex, "VEC2"))
            primitives.append(dict(material=len(materials)-1, attributes=attrs))
        (folder / f"{name}.bin").write_bytes(buf)
        gltf = dict(asset=dict(version="2.0"), scene=0, scenes=[dict(nodes=[0])],
                    nodes=[dict(mesh=0, name=name)], meshes=[dict(primitives=primitives)],
                    buffers=[dict(uri=name+".bin", byteLength=len(buf))],
                    bufferViews=views, accessors=accessors, materials=materials,
                    images=[dict(uri=f"{skin}_{s}.png") for s in ("color", "normal", "orm")],
                    textures=[dict(source=i) for i in range(3)])
        (folder / f"{name}.gltf").write_text(json.dumps(gltf))


def tray(m, out, across):
    # Each third is a fan between a clipped triangle and a through-hole.
    # Walk the perimeter in order so both skins meet the same bore wall.
    corners = [(0, 0), (51, -51*sqrt(3)), (177, -19),
               (185, -12), (185, 12), (177, 19), (51, 51*sqrt(3))]
    center = Y*581 + out*102
    rim, hole = [], []
    steps = 8
    for (x0, y0), (x, y) in zip(corners, corners[1:]+corners[:1]):
        for j in range(steps):
            p = out*(x0+(x-x0)*j/steps) + across*(y0+(y-y0)*j/steps) + Y*581
            rim.append(p)
            hole.append(center + (p-center).unit()*16.25)
    d = Y*3
    for i, q in enumerate(rim):
        p, h, k = rim[i-1], hole[i-1], hole[i]
        a, b = (h-center).unit(), (k-center).unit()
        outer, inner = h+a*2.4, k+b*2.4
        lip = Y*5
        top = [p+d, q+d, inner+d, outer+d]
        m.face("cast", top, coords=[uv("cast", .5+x/390, .5+z/390) for x, _, z in top])
        m.face("black", [p-d, h-d, k-d, q-d])
        m.face("black", [k-d, h-d, h+lip, k+lip], [-b, -a, -a, -b])
        m.face("nickel", [outer+lip, inner+lip, k+lip, h+lip])
        m.face("black", [outer+d, inner+d, inner+lip, outer+lip], [a, b, b, a])
        if steps < i <= len(rim)-steps:
            m.face("black", [p-d, q-d, q+d, p+d])


def tripod(m):
    # The centre bolt pulls the spreader against all three legs.
    m.turn(O, Y, [(0, 562), (17, 562, "black"), (17, 576, "black"), (24, 576, "cast"),
                  (24, 588, "cast"), (22, 590, "cast"), (6, 590, "black"),
                  (6, 869, "steel"), (28, 869, "black"), (53, 875, "cast"),
                  (78, 897, "cast"), (78, 912, "cast"), (75, 915, "black"),
                  (65, 915, "black"), (65, 920, "nickel"), (0, 920, "nickel")])
    m.knob(Y*562, -Y, 23, 21)
    for i in range(3):
        a = i*tau/3
        out = V(sin(a), 0, cos(a))
        across = Y.cross(out)
        tray(m, out, across)
        foot = out*430
        m.turn(foot, Y, [(0, 0), (21, 0, "rubber"), (24, 3, "rubber"),
                         (24, 8, "rubber"), (22, 9, "rubber"), (24, 11, "rubber"),
                         (24, 15, "rubber"), (22, 21, "rubber"), (17, 25, "rubber"),
                         (0, 25, "rubber")], 24)
        bottom, hinge = foot+Y*17, out*83+Y*876
        leg = (hinge-bottom).unit()
        m.turn(bottom, leg, [(0, -2), (18, -2, "black"), (20, 4, "rubber"),
                             (20, 32, "rubber"), (18, 36, "rubber"), (16, 36, "black"),
                             (16, 322, "steel"), (23, 322, "black"), (26, 326, "cast"),
                             (26, 365, "cast"), (24, 369, "black"), (22, 369, "black"),
                             (22, 842, "steel"), (25, 842, "black"), (26, 845, "black"),
                             (26, 887, "cast"), (20, 905, "cast"), (0, 905, "cast")], 28)
        clamp = bottom + leg*346
        normal = across.cross(leg)
        m.drum(clamp, normal, 17, 39, 11, "black", 16)
        m.knob(clamp+normal*39, normal, 15, 19)
        m.drum(hinge, across, -29, 29, 23, "cast")
        for side in [-1, 1]:
            # Clevis ears, axle washers and hex heads.
            m.prism(hinge+across*(side*29), out, Y,
                    [(-44, 5), (-8, -18), (13, -16), (21, -4), (16, 35), (-41, 35)],
                    12, "cast", 2.5)
            axis = across*side
            m.drum(hinge, axis, 35, 38, 14, "nickel", 20, .7)
            m.drum(hinge, axis, 38, 45, 10, "steel", 6)
        # Raised ribs along the edges act as lips on the tray.
        for side in [-1, 1]:
            start = out*51 + across*(side*51*sqrt(3))
            end = out*177 + across*(side*19)
            along = (end-start).unit()
            m.box((start+end)*.5 + Y*587, along, Y, (end-start).length()-5, 8, 5, "black")

    # Bull's-eye vial sunk below the protective bezel, clear of the mount.
    vial = Z*(-89)
    m.turn(vial, Y, [(0, 896), (13, 896, "cast"), (16, 899, "cast"),
                     (16, 917, "cast"), (14, 919, "black"), (11, 919, "black"),
                     (11, 916, "nickel"), (6.2, 916, "level"), (5.4, 916, "black"),
                     (4, 916, "level"), (3.5, 916.6, "bubble"), (0, 917, "bubble")])


def cw5(m):
    # Symmetric recessed faces, chamfered bore entrances and a raised boss.
    m.turn(O, Y, [(10, -22), (12, -24, "nickel"), (24, -24, "iron"),
                  (27, -21, "iron"), (61, -21, "iron"), (64, -24, "iron"),
                  (68, -24, "iron"), (71, -22, "iron"), (72.5, -18, "iron"),
                  (72.5, 18, "stencil"), (71, 22, "iron"), (68, 24, "iron"),
                  (64, 24, "iron"), (61, 21, "iron"), (27, 21, "stamp5"),
                  (24, 24, "iron"), (12, 24, "iron"), (10, 22, "nickel"),
                  (10, -22, "black")], 64)
    m.drum(O, X, 68, 77, 12, "iron", 24, 2)
    m.drum(O, X, 77, 83, 9, "gold", 6)
    m.drum(O, X, 83, 96, 5, "gold", 20)
    m.knob(X*96, X, 17, 19, flutes=1.3)
    m.drum(O, X, 116.6, 119, 7, "gold", 24, .6)


def trim_weight(m, r, half):
    # One closed casting. Raised feet protect both the engraving and bore.
    h = half
    m.turn(O, Y, [(10, 1-h), (11, -h, "nickel"), (17, -h, "iron"),
                  (19, 2-h, "iron"), (r-8, 2-h, "iron"), (r-6, -h, "iron"),
                  (r-3, -h, "iron"), (r-1, 1-h, "iron"), (r, 3-h, "iron"),
                  (r, h-3, "iron"), (r-1, h-1, "iron"), (r-3, h, "iron"),
                  (r-6, h, "iron"), (r-8, h-2, "iron"), (19, h-2, "stamp"),
                  (17, h, "iron"), (11, h, "iron"), (10, h-1, "nickel"),
                  (10, 1-h, "black")], 64)
    m.drum(X*r, X, -3, 4, 9, "iron", 24, 1.3)
    m.drum(X*r, X, 4, 8, 7, "brushed_brass", 6, .5)
    m.drum(X*r, X, 8, 16, 4, "brushed_brass", 16, .4)
    m.knob(X*(r+16), X, 11.5, 13, "brushed_brass", .8)
    m.drum(X*r, X, 30.6, 32.6, 4.7, "gold", 20, .35)


def cw25(m):
    trim_weight(m, 62, 17)


def cw15(m):
    trim_weight(m, 52, 14)


# Polar axis points at the north celestial pole. The declination axis is
# perpendicular, with its positive end under the dovetail.
RA = V(0, sin(radians(40)), -cos(radians(40)))
DEC = RA.cross(-X)
PIVOT = Y*153
CROSS = PIVOT + RA*121


# Fastener contact centres and outward normals in each parent's mm frame.
# eq_head:   (±58/sqrt(2),22,±58/sqrt(2)), +Y (all four sign pairs)
# eq_cradle: (54,0,0) + 58 RA, +X
# eq_ra:     (-54,0,0) - 21 DEC, -X
# eq_saddle: (54,0,0) + 113 DEC ± 31 RA, +X
# The moving parts are already in engine axes. Align local +Z with the
# indicated normal without IMPORT. Keep the fixed contact pads in the jaws.
def socket(m, p, axis, outer, bore, depth, mat, foot):
    # Blind tapped bore with a bright lead-in and dark thread roots.
    profile = [(outer-1, -foot), (outer, 1-foot, mat),
               (outer, -1, mat), (outer-1, 0, mat),
               (bore+.8, 0, "nickel"), (bore, -.8, "steel")]
    if axis == Y:  # Close the underside where the ear overhangs the flange.
        profile[:1] = [(bore+1, -foot), (outer-1, -foot, mat)]
    for i in range(1, int(depth-1), 2):
        profile.extend([(bore+.4, -i-.5, "black"), (bore, -i-1, "nickel")])
    profile.extend([(bore, -depth, "black"), (0, -depth, "flock")])
    m.turn(p, axis, profile, 32)


def pier(m):
    # Mill the top of the 65 mm flange down to Y=19 around the four
    # raised ears. Each 11.25° port lies inside the foot of its boss.
    def ports(y, r, i):
        return y == 19 and r == 65 and i % 16 in (7, 8)

    m.turn(O, Y, [(0, 0), (61, 0, "black"), (63, 2, "black"), (63, 10, "black"),
                  (64, 12, "nickel"), (64, 15, "nickel"), (65, 15, "cast"),
                  (65, 19, "cast"), (52, 19, "cast"), (44, 19, "cast"),
                  (44, 33, "cast"), (41, 36, "cast"), (0, 36, "cast")], 64, omit=ports)
    for x in (-1, 1):
        for z in (-1, 1):
            p = (X*x + Z*z)*(58/sqrt(2)) + Y*22
            socket(m, p, Y, 12, 4.4, 14, "cast", 8.5)


def eq_head(m):
    from fasteners_models import altitude_jack

    pier(m)
    # Keep the bridge low under the rear finder. Splay the ears above
    # the pier bolt travel (Y=22..50) and leave the bearing free to turn.
    m.prism(O, Z, Y, [(-60, 28), (60, 28), (53, 43), (-46, 43)],
            55, "cast", 4)
    for sign in [-1, 1]:
        side = X*sign
        # The cheek ends in the annular boss, below the 22 mm axle bore.
        m.prism(side*50.5, Y, Z, [(17, -19), (100, -35), (138, -30),
                                  (138, 30), (100, 36), (17, 19)], 11, "cast", 3)
        m.turn(PIVOT, side, [(11, 47.5), (33, 47.5, "black"), (36, 49, "cast"),
                             (36, 59, "cast"), (35, 60, "nickel"),
                             (18, 60, "latitude"), (11, 60, "flock"), (11, 47.5, "black")], 72, -Y)
        alt = Y*54 + Z*(sign*49)
        if sign > 0:
            # Rake the rear housing outside the eyecup's 107 mm sweep.
            m.prism(alt, Z, Y, [(-12, -22), (12, -22), (12, 9), (-12, -4)], 36, "cast", 2)
        else:
            m.box(alt, X, Y, 36, 44, 24, "cast", 3)
        altitude_jack(m, alt, Z*sign)
        # Carry the tangent screws around the outside of the pier bolts.
        az = Y*21 - Z*45
        m.box(side*60 + Y*18 - Z*31, X, Y, 10, 17, 30, "cast", 2)
        m.drum(az, side, 54, 67, 9, "cast", 20)
        m.drum(az, side, 67, 74, 4, "nickel", 16)
        m.knob(az+side*74, side, 11, 17)


def eq_cradle(m):
    for sign in (-1, 1):
        side = X*sign
        # Rotating pivot cap and index tab. The tab's underside is
        # 0.8 mm proud of the fixed scale at |X|=60 mm.
        m.turn(O, side, [(0, 42), (10, 42, "black"), (10, 62.5, "black"),
                         (9, 63.5, "nickel"), (0, 63.5, "black")])
        m.drum(O, side, 63.5, 69, 8, "black", 6)
        m.prism(side*61.6, Y, Z, [(-22, 0), (-11, -2.8), (-8, -2.8),
                                  (-8, 2.8), (-11, 2.8)], 1.6, "needle", .18)
    # Rear polar finder cap, RA circle, clutch and main bearing casting.
    m.turn(O, RA, [(0, -105), (18, -105, "rubber"), (23, -101, "rubber"),
                   (23, -85, "rubber"), (21, -83, "black"), (27, -83, "black"),
                   (31, -79, "black"), (31, -73, "black"), (37, -73, "nickel"),
                   (37, -57, "scale"), (38, -57, "black"), (41, -54, "black"),
                   (41, -40, "black"), (44, -35, "cast"), (44, 44, "cast"),
                   (47, 51, "cast"), (47, 67, "cast"), (45, 69, "black"),
                   (41, 69, "black"), (41, 75, "nickel"), (38, 79, "black"),
                   (38, 102, "black"), (0, 102, "black")], 48,
           omit=lambda h, r, i: h == 51 and i in (47, 0))
    m.box(-RA*49+DEC*41, X, RA, 2.5, 11, 3, "index", .5)
    socket(m, RA*58+X*54, X, 12, 5.35, 12, "black", 18)


def eq_ra(m):
    # Mill a flat on the back of the cross casting. The 38 mm radius RA
    # bearing ends 19 mm behind CROSS. The flat spans at least 38.8 mm
    # either side (42*cos(22.5°)) and clears the wider shoulder at RA*75.
    seat = PIVOT + RA*102 - CROSS

    def bearing_seat(offset, height):
        # Include the spokes at 67.5° from the rear, leave those at 75° round.
        if abs(height) <= 42 and offset.dot(RA) < -15:
            return X*offset[0] + seat

    # Toe saver, 320 mm of exposed 18 mm shaft, DEC casting and circle.
    m.turn(O, DEC, [(0, -421), (12, -421, "black"), (16, -418, "black"),
                    (16, -408, "black"), (14, -406, "black"), (9, -406, "black"),
                    (9, -86, "steel"), (21, -86, "black"), (25, -82, "black"),
                    (25, -69, "black"), (36, -69, "black"), (42, -63, "cast"),
                    (42, -44, "cast"), (42, -42, "cast"), (42, 32, "cast"),
                    (46, 36, "cast"), (46, 42, "cast"), (46, 44, "cast"),
                    (46, 48, "cast"), (43, 51, "black"), (40, 51, "nickel"),
                    (40, 67, "scale"), (42, 67, "black"), (42, 78, "black"),
                    (0, 78, "black")], 48, reshape=bearing_seat)
    m.box(DEC*43+X*46, RA, DEC, 3, 10, 3, "index", .6)
    socket(m, -DEC*21-X*54, -X, 11, 5.35, 10.8, "black", 18)


def eq_saddle(m):
    # Only the housing caps the joint. The open collar rim stays inside
    # the 48-sided flange (apothem 41.91 mm) at every declination.
    m.turn(O, DEC, [(41.8, 78), (37, 82, "black"), (37, 94, "cast"), (0, 94, "cast")], 48)
    # Vixen saddle bed at +104. The jaws overhang a 44 mm channel.
    m.box(DEC*98, X, DEC, 84, 12, 108, "black", 2)
    for side in [-1, 1]:
        path = [(22, 104), (40, 104), (40, 119), (36, 123), (17, 123)]
        if side == -1:
            path = [(-x, y) for x, y in path[::-1]]
        ports = {2: (4, 14, [-36, -26, 26, 36])} if side == 1 else None
        m.prism(O, X, DEC, path, 103, "black", 1.5, windows=ports)
    for shift in [-31, 31]:
        p = DEC*113 + RA*shift
        m.drum(p, X, 18.5, 26, 4, "gold", 16)
        socket(m, p+X*54, X, 9, 4.35, 20, "black", 18)


def port(m, p, normal, radial, w, h, radius):
    """A rectangular face with a round opening for a turned fastener."""
    across = normal.cross(radial)
    corners = [p + radial*x + across*y for x, y in [(w, -h), (w, h), (-w, h), (-w, -h)]]

    def rim(i):
        a = tau*i/24
        return p + (radial*cos(a) + across*sin(a))*radius

    for i, corner in enumerate(corners):
        j = 6*i
        m.face("black", [corner, corners[(i+1) % 4], rim(j)])
        for k in range(j-3, j+3):
            q = corner if k < j else corners[(i+1) % 4]
            m.face("black", [q, rim(k+1), rim(k)])


def finder_shoe(m):
    # Looking along -Z from the diagonal, roll +45° about Z. The lower
    # bed is 42 mm from the optical axis, the upper ledges 48 mm.
    up, right = (Y-X).unit(), (X+Y).unit()
    center = Z*331.5
    d = Z*14.5
    width = 36*sin(radians(36))
    bed = center + up*42

    # M4 socket heads, recessed 0.4 mm with a 3 mm hex keyway.
    def hexagon(offset, height):
        if 0 < offset.length() < 2:
            ray = offset.unit()
            flat = max(abs(ray.dot(right*cos(a)+Z*sin(a))) for a in (tau/12, tau/4, 5*tau/12))
            return offset*(cos(tau/12)/flat)

    for z in (-7.25, 7.25):
        p = bed + Z*z
        port(m, p, up, right, 12.02, 7.25, 4.2)
        m.turn(p, up, [(4.2, 0), (3.85, -.35, "black"), (3.85, -1, "flock"),
                       (3.5, -1, "flock"), (3.5, -.7, "nickel"), (3.2, -.4, "steel"),
                       (1.95, -.4, "nickel"), (sqrt(3), -.62, "steel"),
                       (sqrt(3), -2.4, "black"), (0, -2.4, "flock")], 24, right, reshape=hexagon)

    for side in (-1, 1):
        out = right*side

        def at(x, y):
            return center + out*x + up*y

        def wall(a, b):
            m.face("black", [a-d, a+d, b+d, b-d][::side])

        def cap(*points):
            m.face("black", [p+d for p in points][::side])
            m.face("black", [p-d for p in points][::-side])

        # Replace eight facets of the 40-sided focuser with the flange.
        # Its lower contour shares the barrel vertices, even at the bevels.
        arc = [at(36*sin(radians(a)), 36*cos(radians(a))) for a in range(0, 37, 9)]
        root, edge = at(12.02, 42), at(width, 42)
        for a, b in zip(arc, arc[1:]):
            cap(a, b, root)
        cap(arc[-1], edge, root)
        if side == 1:
            cap(arc[0], root, bed-right*12.02)
        wall(edge, arc[-1])

        # Both feet taper 1:2 per flank. Nest the 24 x 6 mm optical
        # rail below the 28 x 8 mm reflex rail. Break the sharp lips.
        lip, top = at(9.55, 48), at(10.7, 56)
        shoulder, bevel = at(width, 54.5), at(width-1.5, 56)
        lower, ledge, upper = at(9.27, 47.5), at(14.02, 48), at(10.32, 55.4)
        # Share the centre vertex where the two counterbore panels meet.
        for a, b in [(root+d, lower+d), (lower+d, lower-d), (lower-d, root-d)]:
            m.face("black", [root, a, b][::side])
        path = [lower, lip, ledge, upper, top, bevel, shoulder]
        for a, b in zip(path, path[1:]):
            wall(a, b)
        cap(root, edge, lower)
        cap(lower, edge, lip)
        cap(lip, edge, ledge)
        cap(ledge, edge, shoulder)
        cap(ledge, shoulder, upper)
        cap(upper, shoulder, bevel, top)
        if side == 1:
            wall(shoulder, edge)

    # Silver spindle and straight-knurled brass thumb wheel on the outer jaw.
    p = center - right*width + up*48.25
    port(m, p, -right, up, 6.25, 14.5, 3.8)
    m.turn(p, -right, [(3.8, 0), (3.8, .7, "black"), (3.4, 1.1, "nickel"),
                       (2, 1.1, "black"), (2, 5, "steel"), (5.7, 5, "gold")], 24, up)

    def tooth(j):
        angle = tau*j/48
        ray = up*cos(angle) - Z*sin(angle)
        return [p - right*h + ray*r for h, r in
                [(5, 5.7), (5.8, 6.3+.5*(j % 2)), (12.2, 6.3+.5*(j % 2)), (13, 5.7)]]

    for i in range(24):
        a, b, c = [tooth(2*i+j) for j in range(3)]
        for left, right_edge in [(a, b), (b, c)]:
            m.face("gold", [left[1], right_edge[1], right_edge[2], left[2]])
        for j, k, winding in [(0, 1, 1), (3, 2, -1)]:
            m.face("gold", [a[j], c[j], b[k]][::winding])
            m.face("gold", [a[j], b[k], a[k]][::winding])
            m.face("gold", [c[j], c[k], b[k]][::winding])
    m.turn(p, -right, [(5.7, 13), (4.3, 13, "gold"), (4, 12.7, "black"),
                       (2.5, 12.7, "black"), (2.2, 13, "nickel"), (0, 13, "steel")], 24, up)


def larkspur80(m):
    # The white 96 x 560 tube continues inside the sliding dew shield.
    # Follow the shield back down its flocked interior to the lens cell.
    m.turn(O, Z, [(0, -280), (48, -280, "pearl"), (48, -77, "pearl"),
                  (48, 77, "label"), (48, 280, "pearl"), (0, 280, "black")], 64, -Y)
    m.turn(O, -Z, [(49, 166), (54, 166, "black"), (56, 168, "blue"),
                   (56, 175, "blue"), (56, 177, "gold"), (56, 185, "blue"),
                   (55, 186, "pearl"), (55, 329, "pearl"), (56, 330, "blue"),
                   (56, 336, "blue"), (56, 338, "gold"), (56, 342, "blue"),
                   (54, 344, "blue"), (51, 344, "black"), (50, 343, "black"),
                   (50, 296, "flock"), (47, 296, "flock"), (47, 299, "black"),
                   (45, 301, "black"), (40, 301, "black"), (40, 296, "flock"),
                   (32, 297.8, "glass"), (24, 299.2, "glass"), (16, 300.2, "glass"),
                   (8, 300.8, "glass"), (0, 301, "glass")], 64)
    m.turn(O, Z, [(49, -166), (49, -275, "black"), (48, -275, "black")], 48)
    # Saddle contact at Y=-80. Each ring has a hinge, catch, captive
    # thumb nut and two socket heads on its mounting foot.
    m.prism(O, X, Y, [(-21.5, -80), (21.5, -80), (16, -60), (-16, -60)],
            260, "green", 2)
    m.box(-Y*58, X, Y, 30, 4, 248, "black", .8)
    for z in [-91, 91]:
        p = Z*z
        m.turn(p, Z, [(47.9, -10), (52.5, -10, "black"), (54, -8.5, "black"),
                      (54, 8.5, "black"), (52.5, 10, "black"), (47.9, 10, "black"),
                      (47.9, -10, "rubber")], 64)
        m.box(p-Y*52, X, Y, 26, 8, 24, "black", 1.5)
        m.drum(p-X*54, Z, -13, 13, 5, "black", 16)
        m.drum(p-X*54, Z, 13, 15, 3, "nickel", 12, .5)
        for side in [-1, 1]:
            m.box(p+X*57+Y*(side*5), X, Y, 14, 8, 16, "black")
            m.drum(p+X*(side*10), -Y, 80, 83, 4, "black", 6, .5)
        m.drum(p+X*59, Y, -12, 12, 3, "nickel", 12)
        m.knob(p+X*59+Y*11, Y, 8, 9, flutes=.6)

    # Rotator and reducer, Crayford body, polished drawtube and visual back.
    m.turn(O, Z, [(0, 280), (48, 280, "blue"), (48, 288, "blue"), (48, 290, "gold"),
                  (48, 295, "blue"), (42, 301, "black"), (38, 301, "black"),
                  (38, 315, "black"), (36, 317, "black"), (36, 346, "black"),
                  (33, 349, "black"), (27, 349, "black"), (27, 369, "nickel"),
                  (28.5, 369, "black"), (28.5, 371, "blue"), (26, 373, "blue"),
                  (22, 373, "black"), (22, 377, "black"), (22, 385, "black"), (22, 386, "gold"),
                  (22, 389, "blue"), (21, 390, "nickel"), (16.6, 390, "black"),
                  (16.15, 389.55, "steel"), (16.15, 384, "black"),
                  # Recessed brass ring around the 1.25 inch barrel.
                  (16.5, 383.8, "flock"), (16.15, 383.3, "gold"),
                  (16.15, 378.7, "gold"), (16.5, 378.2, "gold"),
                  (16.15, 378, "black"), (16.15, 354, "flock"), (13, 354, "black"),
                  (13, 349, "flock"), (0, 349, "flock")], 40,
           omit=lambda z, r, i: (z == 317 and 11 <= i < 19) or (z == 377 and r == 22 and i in (4, 15)))
    finder_shoe(m)
    m.drum(Z*309, Y, 36, 45, 3, "nickel", 12)
    m.knob(Z*309+Y*45, Y, 7.5, 9, flutes=.6)
    p = Z*329 - Y*33
    m.box(p, Y, Z, 20, 34, 72, "black", 3)
    for side in [-1, 1]:
        axle = X*side
        m.drum(p, axle, 36, 50, 7, "nickel", 16)
        m.drum(p, axle, 50, 54, 14, "black")
        m.knob(p+axle*54, axle, 19, 17, flutes=1.1)
    m.drum(p, X, 72.6, 77, 7, "black")
    m.knob(p+X*77, X, 12, 14, "gold", .85)

    # Turn the two thumbscrews on the normals of the missing collar flats.
    # Each stem fills its port and stops outside the open bore.
    for i in (4, 15):
        a = tau*(i+.5)/40
        axis = X*cos(a)+Y*sin(a)
        at = Z*381
        base = 22*cos(tau/80)
        port(m, at+axis*base, axis, Z, 4, 22*sin(tau/80), 1.5)
        m.turn(at, axis, [(1.5, base), (1.5, 27, "steel"), (5, 27, "gold")], 24, Z)
        m.turn(at, axis, [(5, 27), (5, 27.65, "gold"), (5, 33.35, "gold"), (5, 34, "gold")],
               24, Z, flutes=.65, reshape=lambda ray, h: ray.unit()*5 if h in (27, 34) else None)
        m.turn(at, axis, [(5, 34), (3.7, 34, "gold"), (3.35, 33.65, "black"),
                          (0, 33.65, "nickel")], 24, Z)


if __name__ == "__main__":
    sys.dont_write_bytecode = True
    out = Path(sys.argv[1]).resolve()
    out.mkdir(exist_ok=True, parents=True)
    shapes = (tripod, eq_head, eq_cradle, eq_ra, eq_saddle, cw5, larkspur80, cw25, cw15)
    for build in shapes:
        model = Model()
        build(model)
        model.export(out, build.__name__)

    if "--pack" in sys.argv or "--check" in sys.argv:
        import subprocess
        from house_props import contact_tool, edit_levels

        here = Path(__file__).resolve()
        pack = here.parents[1]/"assets/eq_gear.pack"
        path = out/pack.name
        subprocess.run(["cargo", "das", "import", path, "pixels=2250", "pixels.eq_head=24000",
                        "pixels.cw5=4300", "pixels.cw25=4300", "pixels.cw15=4300",
                        *(out/f"{shape.__name__}.gltf" for shape in shapes)],
                       cwd=here.parents[4], check=True)
        # Simplification can fold the collar and shoe onto adjacent faces.
        # Trim only Larkspur, preserving the other eight meshes at every level.
        data = edit_levels(contact_tool(out), path, "larkspur80")
        if "--check" in sys.argv:
            if data != pack.read_bytes():
                sys.exit(f"{pack} differs. Run {here} {out} --pack to regenerate it.")
            print("Rebuilt pack matches byte for byte.")
        else:
            pack.write_bytes(data)
