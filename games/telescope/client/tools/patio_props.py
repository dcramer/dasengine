# /// script
# dependencies = ["pillow==11.3.0"]
# ///
"""From the root, taskset -c 8-11 uv run games/telescope/client/tools/patio_props.py
Add --check for a temporary rebuild and byte comparison, --render for Cycles
stills in /tmp/patio_props_preview. Blender 5.2.6, metres, Z up, front -Y.
"""
from math import cos, pi, radians, sin, tau
from pathlib import Path
from random import Random
import subprocess
import sys
from tempfile import TemporaryDirectory

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve()
PREVIEW = Path("/tmp/patio_props_preview")
SIGNS = (-1, 1)
TILES = {"cedar": "oak", "walnut": "walnut", "navy": "cloth",
         "steel": "brush", "brass": "brush", "chart": "chart", "dial": "dial"}

if "bpy" in sys.modules:
    sys.path.insert(0, str(HERE.parent))
    import bpy
    from mathutils import Vector
    from house_furniture import board, bridge, mesh, rod, studio, turned
else:
    from PIL import Image, ImageDraw, ImageFont


def label(d, x, y, text, size, ink):
    d.text((x, y), text, font=ImageFont.load_default(size), anchor="mm", fill=ink)


def chart():
    image = Image.new("RGB", (1024, 768), "#f9f2db")
    d = ImageDraw.Draw(image)
    ink, red = "#172836", "#a24130"
    rng = Random(107)
    for i, title in enumerate(["CASSIOPEIA", "CYGNUS"]):
        x = 512*i
        d.rectangle((x+25, 87, x+487, 685), outline=ink, width=3)
        for j in range(1, 6):
            u, v = x+25+77*j, 87+100*j
            d.line((u, 90, u, 681), "#a6b6b0", 2)
            d.line((x+28, v, x+484, v), "#a6b6b0", 2)
        for _ in range(294):
            u, v = x+rng.randrange(32, 481), rng.randrange(95, 678)
            r = rng.choice([1, 2, 2, 3, 4])
            d.ellipse((u-r, v-r, u+r, v+r), ink)
        label(d, x+256, 46, "POCKET SKY ATLAS", 36, ink)
        label(d, x+255, 725, title, 26, red)
        label(d, x+53, 725, str(14+i), 24, ink)
    for path in [[(65, 258), (142, 427), (235, 297), (335, 382), (444, 181)],
                 [(870, 171), (775, 315), (688, 461), (611, 594)],
                 [(602, 204), (775, 315), (908, 406), (959, 492)]]:
        d.line(path, "#395b7c", 4)
        for x, y in path:
            d.ellipse((x-13, y-13, x+13, y+13), ink, "#f9f2db", 3)
    for x, y, name in [(152, 464, "Schedar"), (860, 133, "Deneb"), (667, 625, "Albireo")]:
        label(d, x, y, name, 24, ink)
    for x, y, name in [(373, 142, "M52"), (286, 496, "M103"), (842, 538, "M29")]:
        d.ellipse((x-11, y-11, x+11, y+11), outline=red, width=4)
        label(d, x, y+32, name, 22, red)
    return image


def dial():
    image = Image.new("RGB", (768, 768), "#f6ebcd")
    d = ImageDraw.Draw(image)
    ink, red = "#142a36", "#a6311e"
    for r in (365, 358):
        d.ellipse((384-r, 384-r, 384+r, 384+r), outline=ink, width=3)

    def scale(y, radius, start, span, low, high, big, reading):
        def point(value, r):
            angle = radians(start + span*(value-low)/(high-low))
            return 384+r*sin(angle), y-r*cos(angle)
        for n in range(low, high+1):
            major = n % big == 0
            d.line((point(n, radius), point(n, radius-(24 if major else 12))), ink, 5 if major else 2)
            if major:
                label(d, *point(n, radius-52), str(n), 34 if radius > 200 else 23, ink)
        d.polygon([point(reading, radius-21), point(reading-14, 20),
                   point(reading, -43), point(reading+14, 20)], red)
        d.ellipse((367, y-17, 401, y+17), ink)
        d.ellipse((378, y-6, 390, y+6), "#db9d51")
    scale(384, 326, -115, 230, -20, 40, 10, 6)
    scale(553, 131, -107, 214, 0, 100, 20, 68)
    label(d, 491, 263, "BOULDER", 29, ink)
    label(d, 491, 324, "6°C", 58, red)
    label(d, 384, 620, "68% RH", 42, ink)
    return image


def patterns(out):
    chart().save(out/"chart.png")
    dial().save(out/"dial.png")
    rng = Random(827)
    for tile, rgb in [("oak", (162, 115, 79)), ("walnut", (102, 68, 49)),
                      ("cloth", (46, 63, 76)), ("brush", (228, 228, 227))]:
        maps = [Image.new("RGB", (256, 256)) for _ in range(3)]
        pores = [rng.uniform(-10, 10) for _ in range(256)]
        for y in range(256):
            for x in range(256):
                if tile == "cloth":
                    tone = round(10*cos(pi*x/2)*sin(pi*y/2))
                    normal = (128+tone, 128-tone//2, 254)
                    orm = (255, 207-tone, 0)
                elif tile == "brush":
                    # Shallow horizontal machining marks. The slope runs
                    # across the scratches and the troughs scatter more light.
                    tone = round(pores[y])
                    normal = (128, 128+round((pores[y-1]-pores[(y+1)%256])*.45), 255)
                    orm = (255, 210-tone, 255)
                else:
                    # Long grain follows the board UV. Bend the closely
                    # spaced latewood rings around two small pin knots.
                    u = x + 1.5*sin(tau*(y+x)/256)
                    knot = 0
                    for cx, cy in ((53, 82), (178, 179)):
                        dx, dy = x-cx, (y-cy)*.38
                        falloff = max(0, 1-(dx*dx+dy*dy)/400)
                        u += dx*falloff**3
                        knot += falloff**12
                    annual = sin(tau*19*u/256)
                    relief = (pores[int(u)%256]+11*sin(tau*5*u/256)
                              + 8*annual-19*annual**8-28*knot)
                    tone = 3*round(relief/3)
                    normal = (128+round(14*annual**5), 128, 254)
                    orm = (255, 190-tone//2, 0)
                maps[0].putpixel((x, y), tuple(max(0, c+tone) for c in rgb))
                maps[1].putpixel((x, y), normal)
                maps[2].putpixel((x, y), orm)
        for image, suffix in zip(maps, ("", "-n", "-r")):
            image.save(out/(tile+suffix+".png"))


def finishes():
    def paint(name, color, rough=.56, metal=0):
        mat = bpy.data.materials.new(name)
        inputs = mat.node_tree.nodes["Principled BSDF"].inputs
        inputs["Base Color"].default_value = (*color, 1)
        inputs["Roughness"].default_value = rough
        inputs["Metallic"].default_value = metal
        if name == "lens":
            inputs["Emission Color"].default_value = (1, .008, .002, 1)
            inputs["Emission Strength"].default_value = .7

    for name in ("cedar", "walnut", "navy", "chart", "dial"):
        paint(name, (1, 1, 1), .88)
    paint("steel", (.70, .73, .75), .5, .91)
    paint("brass", (.84, .51, .21), .46, .86)
    paint("iron", (.064, .074, .078), .39, .76)
    paint("anodized", (.20, .26, .30), .41, .78)
    paint("rubber", (.018, .023, .029), .74)
    paint("claret", (.45, .048, .027), .37, .6)
    paint("lens", (.96, .016, .003), .16)
    paint("clothbound", (.023, .112, .124))
    paint("vellum", (.79, .7, .51))
    paint("coffee", (.027, .008, .003), .12)
    paint("soil", (.073, .036, .021), .95)
    paint("pine", (.037, .126, .059), .68)
    paint("sage", (.115, .235, .098), .66)
    paint("lime", (.202, .338, .105), .64)


def beam(mat, a, b, width, depth):
    a, b = Vector(a), Vector(b)
    obj = board(mat, (a+b)/2, (width, depth, (b-a).length), .0025)
    obj.rotation_euler = (b-a).to_track_quat('Z', 'Y').to_euler()


def bolt(at, side, radius=.011):
    # A dished iron washer behind a small six-sided brass head.
    rim = radius+.002  # The lamp clamp ends exactly at the table footprint.
    washer = turned("iron", at, [(-.002, rim), (.0005, rim), (.0015, rim-.001)], 16)
    washer.rotation_euler.y = side*pi/2
    obj = turned("brass", at, [(.001, radius), (.005, radius), (.006, radius*.81)], 6)
    obj.rotation_euler.y = side*pi/2


def observing_chair():
    # Twin stiles rake back from the front shoe. A ladder of open
    # mortises accepts the sliding walnut seat carriage at 52 mm steps.
    def spine(z):
        return -.028+.132*z

    for s in SIGNS:
        x = .055*s
        beam("cedar", (x, spine(.028), .028), (x, spine(1.065), 1.065), .04, .068)
        beam("walnut", (x, .204, .031), (x, spine(.943)+.033, .943), .034, .049)
        # The runners extend under the seat so the sitter's weight is
        # between the feet, even on the lowest rung.
        board("walnut", (.138*s, -.106, .043), (.046, .219, .034), .005)
        for y, width in [(-.189, .328), (.204, .231)]:
            board("rubber", ((width/2-.026)*s, y, .013), (.05, .064, .026), .006)
        for z in (.946, 1.034, .439, .491):
            bolt((s*(.076 if z > .9 else .105), spine(z), z), s)
        # Slotted cheeks, sliding lock and two triangular braces.
        board("walnut", (.091*s, .003, .452), (.028, .131, .09), .006)
        beam("cedar", (.09*s, -.046, .422), (.09*s, -.193, .487), .022, .03)
        for t in SIGNS:
            board("brass", (.115*s, spine(.439)+.013*t, .439+.01*t),
                  (.009, .031, .014), .004).rotation_euler.x = .65
        # Folding stays.
        rod("steel", (.075*s, -.01, .132), (.075*s, .190, .192), .006)
        for y, z in [(-.01, .132), (.190, .192)]:
            bolt((.078*s, y, z), s, .009)
    for y, width in [(-.021, .235), (.204, .231)]:
        board("cedar", (0, y, .043), (width, .051, .034), .005)
    for i in range(14):
        z = .179+.052*i
        board("walnut", (0, spine(z), z), (.071, .047, .027), .004).rotation_euler.x = -.131
    board("cedar", (0, .107, 1.026), (.212, .063, .102), .015).rotation_euler.x = -.131
    board("walnut", (0, .113, 1.067), (.216, .067, .026), .009).rotation_euler.x = -.131
    # A rounded cushion with contrasting welt and a plywood support pan.
    board("walnut", (0, -.12, .492), (.321, .244, .019), .008)
    board("navy", (0, -.12, .521), (.336, .25, .039), .018, 5)
    board("clothbound", (0, -.12, .519), (.337, .251, .004), .0018)


def atlas():
    # Two halves share the same UV spread. Model the fore edges and
    # gutter with the same height samples as the printing surface.
    cx, cy = -.065, -.033
    board("clothbound", (cx, cy, .683), (.352, .254, .006), .002)
    for side in SIGNS:
        points, uv, rim, faces = [], [], [], []
        for i in range(17):
            t = i/16
            x = cx+side*(.001+.167*t)
            z = .699+.015*sin(pi*t)**.7+.003*t
            for j in range(2):
                y = cy+(j-.5)*.24
                points.append((x, y, z))
                uv.append((.5+side*t/2, j))
                rim.extend([(x, y, .686), (x, y, z)])
            if i:
                k = i*4
                faces.extend([(k-4, k, k+1, k-3), (k-2, k-1, k+3, k+2),
                              (k-4, k-2, k+2, k)])
        faces.extend([(0, 1, 3, 2), (64, 66, 67, 65)])
        pages = [(k, k+2, k+3, k+1) for k in range(0, 32, 2)]
        mesh("chart", points, [p[::side] for p in pages], smooth=True, uv=uv)
        mesh("vellum", rim, [p[::side] for p in faces])
    board("claret", (cx, cy-.137, .689), (.012, .034, .003), .001)


def coffee():
    # Revolve the return lip and inner liner too. The coffee ends flush
    # with the inner wall of the upturned screw cup.
    p = (.194, .068, .68)
    turned("rubber", p, [(0, .037), (.003, .042), (.015, .042)], 32)
    turned("steel", p, [(.015, .042), (.018, .043), (.176, .043), (.19, .041),
                        (.202, .034), (.206, .027), (.226, .027)], 40)
    for z in (.032, .166, .211, .218):
        r = .044 if z < .2 else .029
        turned("brass", p, [(z, r-.002), (z+.001, r), (z+.004, r), (z+.005, r-.002)], 32)
    turned("rubber", p, [(.226, .028), (.229, .031), (.238, .031), (.24, .028)], 32)
    turned("steel", p, [(.24, .016), (.243, .014)], 24)
    cup = (.184, -.067, .68)
    turned("steel", cup, [(0, .031), (.004, .036), (.057, .041), (.059, .04),
                          (.059, .037), (.057, .036), (.046, .036)], 40)
    turned("coffee", cup, [(.046, .036), (.047, .035), (.048, .033)], 40)
    turned("anodized", cup, [(.008, .037), (.014, .038)], 32)


def lamp():
    # Spring jaws wrap the rear slat. The lens faces straight down, 150 mm
    # above the tabletop. A continuous swept tube forms the flexible neck.
    for z in (.654, .686):
        board("claret", (.024, .202, z), (.044, .066, .012), .004)
    board("claret", (.024, .227, .669), (.042, .014, .032), .003)
    bolt((.046, .226, .671), 1, .007)
    turned("anodized", (.024, .2, .692), [(0, .014), (.012, .014), (.022, .008)])
    controls = list(map(Vector, [(.024, .2, .714), (.024, .2, .973),
                                 (.012, 0, .938), (.012, 0, .874)]))
    points = []
    a, b, c, d = controls
    for i in range(33):
        t, u = i/32, 1-i/32
        p = a*u**3+3*b*u*u*t+3*c*u*t*t+d*t**3
        tangent = ((b-a)*u*u+2*(c-b)*u*t+(d-c)*t*t).normalized()
        y = tangent.cross(Vector((1, 0, 0))).normalized()
        x = y.cross(tangent)
        for j in range(10):
            angle = tau*j/10
            points.append(p+(x*cos(angle)+y*sin(angle))*.005)
    mesh("anodized", points, bridge(10, 33), smooth=True)
    p = (.012, 0, .83)
    turned("claret", p, [(0, .027), (.003, .028), (.009, .027),
                         (.032, .016), (.041, .014), (.044, .008)], 32)
    turned("brass", p, [(.011, .0265), (.014, .0255)], 32)
    turned("lens", p, [(-.002, .017), (0, .021)], 24)


def eyepiece_case():
    for z in (.08, .097):
        board("steel", (0, 0, z), (.354, .207, .009), .004)
    for s in SIGNS:
        for t in SIGNS:
            board("rubber", (.14*s, .072*t, .006), (.039, .031, .012), .004)
    board("anodized", (0, 0, .049), (.351, .204, .074), .011, 3)
    board("rubber", (0, 0, .089), (.347, .203, .006), .002)
    board("anodized", (0, 0, .111), (.351, .204, .038), .009, 3)
    for i in range(-4, 5):
        board("steel", (.033*i, 0, .132), (.014, .165, .006), .0025)
    for s in SIGNS:
        x = .119*s
        board("brass", (x, -.105, .081), (.036, .011, .047), .003)
        board("anodized", (x, -.112, .084), (.021, .006, .029), .002)
        rod("brass", (x-.016, -.114, .095), (x+.016, -.114, .095), .004)
        board("brass", (x, -.116, .078), (.018, .005, .028), .002)
        board("steel", (s*.055, -.105, .056), (.025, .01, .024), .003)
        board("rubber", (s*.055, -.128, .056), (.016, .039, .016), .005)
    board("rubber", (0, -.149, .056), (.122, .021, .023), .009)


def chart_table():
    for i in range(8):
        y = (i-3.5)*.0555
        # Preserve the full flat contact patch and ease only the 3 mm edge.
        board("cedar", (0, y, .67), (.62, .0515, .02), .003, 3)
        for s in SIGNS:
            turned("iron", (.285*s, y, .68), [(0, .0048), (.001, .0042), (.0015, .0034)], 10)
    for s in SIGNS:
        board("walnut", (s*.25, 0, .645), (.064, .418, .03), .004)
        for t in SIGNS:
            x = s*(.25+t*.014)
            beam("steel", (x, t*.185, .023), (x, -t*.182, .643), .023, .029)
            board("rubber", (x, t*.185, .018), (.032, .054, .036), .006)
        rod("anodized", (.219*s, .0015, .333), (.279*s, .0015, .333), .017)
        bolt((.28*s, .0015, .333), s)
    rod("anodized", (-.264, .142, .096), (.264, .142, .096), .009)
    atlas()
    coffee()
    lamp()
    eyepiece_case()


def deck_planters():
    rng = Random(291)
    for cx in (-1.97, 1.97):
        for s in SIGNS:
            board("walnut", (cx+s*.171, 0, .023), (.062, .314, .046), 0)
            board("walnut", (cx+s*.215, 0, .19), (.026, .346, .29), .004)
            for i in range(5):
                z = .073+.058*i
                board("cedar", (cx, .185*s, z), (.47, .024, .054), .003)
                board("cedar", (cx+.24*s, 0, z), (.024, .342, .054), .003)
                for t in SIGNS:
                    x = cx+.215*t
                    rod("brass", (x, .197*s, z), (x, .199*s, z), .004)
            board("walnut", (cx, .185*s, .347), (.516, .038, .024), .004)
            board("walnut", (cx+.239*s, 0, .347), (.038, .33, .024), .004)
        board("soil", (cx, 0, .18), (.402, .345, .272), .007)
        # Paired lanceolate leaves with a raised fold and paler new growth.
        leaves = {m: ([], []) for m in ("pine", "sage", "lime")}
        for i in range(39):
            angle = i*2.4
            r = (i/39)**.5
            base = Vector((cx+.161*r*cos(angle), .117*r*sin(angle), .308))
            tip = base+Vector((.053*r*cos(angle), .042*r*sin(angle), rng.uniform(.275, .41)-r*r*.17))
            rod("pine", base, tip, .0038, .0016, 6)
            for j in range(8):
                origin = base.lerp(tip, .12+.122*j)
                for s in SIGNS:
                    a = angle+j*1.42
                    direction = Vector((s*cos(a), s*sin(a), 0))
                    end = origin+direction*rng.uniform(.027, .05)+Vector((0, 0, .033+.004*j))
                    middle = origin.lerp(end, .54)
                    cross = Vector((-s*sin(a), s*cos(a), 0))*.012
                    verts, faces = leaves[rng.choice(("sage", "lime") if j > 5 else ("pine", "pine", "sage"))]
                    n = len(verts)
                    verts.extend([origin, middle-cross, end, middle+cross, middle+Vector((0, 0, .007))])
                    faces.extend((n+k, n+(k+1)%4, n+4) for k in range(4))
                    faces.append((n+3, n+2, n+1, n))
        for mat, (points, faces) in leaves.items():
            mesh(mat, points, faces)


def weather_post():
    # A flat-cut shoe keeps its full footprint when the bevels simplify.
    board("cedar", (0, 0, .558), (.11, .099, .92), .005)
    board("anodized", (0, 0, .049), (.117, .106, .098), 0)
    board("walnut", (0, 0, 1.027), (.156, .145, .018), .004)
    board("brass", (0, 0, 1.045), (.148, .138, .018), .003, taper=.018)
    # Machined stepped brass bezel. The dial is inset into the return.
    p = (0, -.0495, .887)
    for mat, profile in [
        ("walnut", [(0, .096), (.006, .106), (.024, .106), (.03, .099)]),
        ("brass", [(.03, .097), (.034, .101), (.049, .101), (.055, .096),
                   (.055, .091), (.051, .087), (.045, .087)]),
    ]:
        turned(mat, p, profile, 64).rotation_euler.x = pi/2
    points = [(.0868*cos(tau*i/64), -.096, .887+.0868*sin(tau*i/64)) for i in range(64)]
    mesh("dial", points, [tuple(range(64))],
         uv=[(.5+x/.1736, .5+(z-.887)/.1736) for x, _, z in points])
    for s in SIGNS:
        rod("brass", (0, -.0495, .887+.117*s), (0, -.054, .887+.117*s), .006, .004)


DESIGNS = {
    "observing_chair": ((0, 0, .535), (1.36, -1.94, .81)),
    "chart_table": ((0, 0, .47), (1.02, -1.86, 1.12)),
    "deck_planters": ((-1.97, 0, .373), (.89, -1.52, .72)),
    "weather_post": ((0, 0, .53), (.9, -2.16, .62)),
}


def build(out, render=False):
    from house_furniture import SURFACES, textures
    if bpy.app.version != (5, 2, 6):
        raise RuntimeError("Use Blender 5.2.6 to reproduce patio_props.pack")
    SURFACES.clear()
    SURFACES.update(TILES)
    for name, view in DESIGNS.items():
        for obj in list(bpy.context.scene.objects):
            bpy.data.objects.remove(obj, do_unlink=True)
        bpy.data.orphans_purge(do_recursive=True)
        finishes()
        globals()[name]()
        bpy.ops.export_scene.gltf(filepath=str(out/(name+".gltf")), export_format="GLTF_SEPARATE",
                                  export_apply=True, export_yup=True, export_animations=False)
        if render:
            textures(out)
            board("walnut", (0, 0, -.025), (30, 30, .05), 0)
            studio(*view, PREVIEW/(name+".png"), 960, 7)
            if name in ("chart_table", "weather_post"):
                camera = bpy.context.scene.camera
                target, offset = (((-.015, -.035, .695), (.085, -.51, .85)) if name == "chart_table"
                                  else ((0, -.095, .887), (.031, -.46, .025)))
                camera.location = Vector(target)+Vector(offset)
                camera.rotation_euler = Vector(offset).to_track_quat('Z', 'Y').to_euler()
                bpy.context.scene.render.filepath = str(PREVIEW/(name+"_detail.png"))
                bpy.ops.render.render(write_still=True)


def bake(out):
    import house_props as house
    from yard_models import batches

    patterns(out)
    args = ["blender", "-b", "-t", "4", "--factory-startup", "--python-exit-code", "1",
            "-P", HERE, "--", out]
    if "--render" in sys.argv:
        PREVIEW.mkdir(exist_ok=True)
        args.append("--render")
    run = subprocess.run(args, stdout=subprocess.PIPE)
    if run.returncode:
        sys.exit(run.stdout.decode() + "Check Blender 5.2.6 and the model definitions above.")
    # The house exporter flattens Blender transforms, binds PBR maps,
    # and clips any coincident patches introduced by LOD simplification.
    house.SURFACES.update(TILES)
    tool = house.contact_tool(out)
    files = []
    for name, angle in zip(DESIGNS, (pi, 0, 0, -pi/2)):
        house.place(None, out, name, name+".gltf", yaw=angle)
        for key in ("studio_steel", "studio_brass"):
            if key in batches[name]:
                house.materials[key]["normalTexture"] = "brush-n.png"
                house.materials[key]["pbrMetallicRoughness"]["metallicRoughnessTexture"] = "brush-r.png"
        clean = house.trim(tool, name, batches[name])
        house.export(out, name, clean)
        files.append(out/(name+".gltf"))
    path = out/"patio_props.pack"
    subprocess.run(["cargo", "das", "import", path, "pixels=285",
                    "pixels.chart_table=5500", "pixels.weather_post=6500", *files],
                   cwd=HERE.parents[4], check=True)
    return house.edit_levels(tool, path)


if __name__ == "__main__":
    if "bpy" in sys.modules:
        build(Path(sys.argv[sys.argv.index("--")+1]), "--render" in sys.argv)
    else:
        dest = HERE.parents[1]/"assets/patio_props.pack"
        with TemporaryDirectory() as folder:
            data = bake(Path(folder))
        if "--check" in sys.argv:
            if data != dest.read_bytes():
                sys.exit(f"{dest} differs. Run {HERE} without --check to regenerate it.")
            print("Rebuilt pack matches byte for byte.")
        else:
            dest.write_bytes(data)
