# /// script
# dependencies = ["pillow==11.3.0"]
# ///
"""taskset -c 0-3 uv run games/telescope/client/tools/workshop_models.py

Blender 5.2.6. Add --render for Cycles views in /tmp/workshop_preview,
--check to rebuild in scratch space and compare the complete pack.

Design in mm. All three seats are at zero, facing -Z. Like fasteners.pack
the packed shapes already use the game frame (do not apply gear::IMPORT).
The diagonal folds at (0, 0, 24), with the +Y eyepiece seat at (0, 48, 24).
Aim the laser along -Z, read the return from +Y. The centre of the print
is (0, 0, 38.5), facing (0, 1, -1) normalized. Roll the knob about +Z,
pitch 1 mm per turn, with the index at +X.
"""
import json
from math import cos, sin, sqrt, tau
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve()
PACK = HERE.parents[1]/"assets/workshop.pack"
PREVIEW = Path("/tmp/workshop_preview")
NAMES = ("star_diagonal", "laser_collimator", "collim_knob")

if "bpy" in sys.modules:
    import bpy
    from mathutils import Vector
    sys.path.insert(0, str(HERE.parent))
    from house_furniture import SURFACES, studio, textures
else:
    from PIL import Image, ImageDraw
    from accessories_models import band, knurl, paint_grip, words
    from eq_models import Model, O, V, X, Y, Z, atlas, finishes, uv
    from fasteners_models import ray, thread
    from yard_extras_models import linen

    finishes.update({
        "chrome": ("e4ebef", .185, .96),
        "brass": ("edb960", .31, .87),
        "oxide": ("232732", .36, .68),
        "cast": ("373d48", .44, .64),
        "wine": ("c52238", .29, .76),
        "mirror": ("a5d8ec", .045, .98),
        "ruby": ("fc190d", .14, .32),
        "plate": ("ffffff", .34, .66),
        "dial": ("ffffff", .37, .61),
        "target": ("ffffff", .68, .02),
    })


def port(m, p, axis, radius):
    """Flat face from the circular flange out to a 40 mm square."""
    for i in range(32):
        quad = []
        for j, outer in [(i, True), (i+1, True), (i+1, False), (i, False)]:
            a = tau*j/32
            r = 20/max(abs(cos(a)), abs(sin(a))) if outer else radius
            quad.append(p+(X*cos(a)+axis.cross(X)*sin(a))*r)
        m.face("oxide", quad)


def housing(m, p):
    # Profile in Y,Z. The two round ports take the place of the front
    # and top faces. The diagonal rear wall follows the mirror.
    profile = [(-20, -22), (20, -22), (22, -20), (22, 20),
               (20, 22), (11, 22), (-22, -11), (-22, -20)]
    path = [p+Y*y+Z*z for y, z in profile]
    port(m, p-Z*22, -Z, 19)
    port(m, p+Y*22, Y, 18)
    for i, b in enumerate(path):
        if i not in (1, 3):
            a = path[i-1]
            m.face("black", [a-X*20, b-X*20, b+X*20, a+X*20])
    for axis in (X, -X):
        # Turn the same profile over for the left plate. Print directly
        # on the last land, with three small recessed socket heads.
        def loop(scale, h):
            return [p+axis*h+(q-p)*scale for q in (path if axis == X else path[::-1])]

        a = loop(1, 20)
        for scale, h, mat in [(.94, 20, "oxide"), (.94, 20.65, "black"),
                              (.928, 20.9, "nickel"), (.92, 21.45, "oxide"),
                              (.886, 22, "edge")]:
            b = loop(scale, h)
            for i in range(len(a)):
                m.face(mat, [a[i-1], a[i], b[i], b[i-1]])
            a = b
        m.face("plate", a, coords=[(256-7.5*axis[0]*(q[2]-21), 340-7.5*q[1]) for q in a])
        for y, z in [(14, -14), (14, 14), (-14, -14)]:
            at = p+Y*y+Z*z
            # Raise the crown 1.3 mm above the printed plate. The plate
            # itself closes the hex socket.
            m.turn(at, axis, [(2.2, 22), (2.2, 22.85, "oxide"),
                              (1.75, 23.3, "nickel")], 12)

            def lip(j, h):
                angle = tau*j/12
                radius = 1.75 if h == 23.3 else (1.1 if j % 2 == 0 else .55*sqrt(3))
                return at+axis*h+(Y*cos(angle)+axis.cross(Y)*sin(angle))*radius

            for i in range(12):
                m.face("black", [lip(i, 23.3), lip(i+1, 23.3), lip(i+1, 23.1), lip(i, 23.1)])
                m.face("flock", [lip(i, 23.1), lip(i+1, 23.1), lip(i+1, 22), lip(i, 22)])


def star_diagonal(m):
    p = Z*24
    housing(m, p)
    # Outside of the chrome spigot, including its tapered safety recess.
    m.turn(O, Z, [(13.6, -27.4), (14.2, -28, "oxide"), (15.3, -28, "steel"),
                  (15.875, -27.425, "chrome"), (15.875, -11, "chrome"),
                  (15.15, -9.5, "steel"), (15.15, -5, "nickel"), (15.875, -4.3, "chrome"),
                  (15.875, 0, "chrome"), (18.4, 0, "steel"), (19, .6, "steel"),
                  (19, 1.45, "nickel"), (19, 2, "oxide")])
    # 32.10 mm socket. Even across the flats it clears a 31.75 mm tube.
    m.turn(p, Y, [(18, 22), (18, 23, "steel"), (17, 24, "nickel"),
                  (17, 26, "oxide"), (16.65, 26.35, "edge"), (16.65, 27, "black"),
                  (17, 27.35, "black"), (17, 43.5, "cast"), (17, 44.5, "steel"),
                  (17, 47.6, "oxide"), (16.6, 48, "edge"), (16.35, 48, "steel"),
                  (16.05, 47.7, "nickel"), (16.05, 41.5, "oxide"), (16.3, 41.5, "black"),
                  (16.3, 41.2, "brass"), (16.05, 41, "brass"), (16.05, 36, "brass"),
                  (16.3, 35.8, "brass"), (16.3, 35.5, "black"), (16.05, 35.5, "oxide"),
                  (16.05, 18, "flock"), (13.6, 18, "black")])
    # Both bores end on the same ellipse, z = 24 + y.
    for i in range(32):
        a, b = ray(i, 32)*13.6, ray(i+1, 32)*13.6
        u, v = p+a+Z*a[1], p+b+Z*b[1]
        m.face("flock", [b-Z*27.4, a-Z*27.4, u, v])
        m.face("flock", [u, v, V(v[0], 18, v[2]), V(u[0], 18, u[2])])
        m.face("mirror", [p, v, u])
    at = p+Y*38.5
    m.turn(at, X, [(2, 16.7), (2, 21, "brass"), (4.7, 21, "gold"),
                   (5.15, 21.45, "brass")])
    knurl(m, at, X, 21.45, 28, 5.6, .45, 16, "brass")
    m.turn(at, X, [(5.15, 28), (4.6, 28.55, "gold"), (3.4, 28.55, "brass"),
                   (3, 28.15, "gold"), (0, 28.15, "brass")])


def laser_window(m):
    # Mill down to Y=-9 leaving a spine between the ferrule and switch.
    # The 45 degree cut meets the cylindrical skin in an elliptical arc.
    p = Z*37.5
    normal = (Y-Z).unit()
    up = normal.cross(X)
    # The print lies 1 mm farther along Z than the outer land.
    center = p+Z
    land = center+normal*(1/sqrt(2))
    rim = []
    for i in range(-3, 33):
        a, b = ray(i, 36), ray(i+1, 36)
        low, high = a*18+Z*3.5, b*18+Z*3.5
        if i < 21:
            u, v = p+a*18+Z*(18*a[1]), p+b*18+Z*(18*b[1])
            rim.append(u)
            m.face("oxide", [a*2+Z*3.5, low, high, b*2+Z*3.5])
        else:
            u, v = low, high
        m.face("wine", [u, v, b*18+Z*58, a*18+Z*58], [a, b, b, a])
    left, right = ray(21, 36)*18, ray(-3, 36)*18
    m.face("oxide", [right+Z*3.5, left+Z*3.5, left+Z*28.5, right+Z*28.5])
    for j in range(12):
        q = left+(right-left)*(j/12)
        r = left+(right-left)*((j+1)/12)
        rim.append(q+Z*28.5)
        m.face("oxide", [ray(21+j, 36)*2+Z*3.5, q+Z*3.5, r+Z*3.5, ray(22+j, 36)*2+Z*3.5])

    # Radial strips avoid a decal plane. The through-hole is coaxial
    # with the beam, so its intersection with the target is elliptical.
    def section(q):
        d = (q-land).unit()
        beam = V(d[0], d[1], 0).unit()
        return [q, land+d*12.4, land+d*12-normal*.4, land+d*11.6-normal*.4,
                center+d*11.3, center+beam+Z*beam[1], beam+Z*45]

    for i, q in enumerate(rim):
        a, b = section(q), section(rim[i-1])
        for j, mat in enumerate(("wine", "edge", "steel", "oxide", "target", "flock")):
            quad = [a[j], b[j], b[j+1], a[j+1]]
            coords = None
            if mat == "target":
                coords = [(136+11*t[0], 282-11*(t-center).dot(up)) for t in quad]
            m.face(mat, quad, coords=coords)
        m.face("ruby", [Z*45, a[-1], b[-1]])


def laser_collimator(m):
    m.turn(O, Z, [(2, 3.5), (2, -28.7, "flock"),
                  (4.5, -28.7, "oxide"), (5.8, -30, "black"), (14.9, -30, "black"),
                  (15.875, -29.025, "chrome"), (15.875, -7, "steel"),
                  (15.5, -6.5, "nickel"), (15.5, -4, "steel"), (15.875, -3.5, "chrome"),
                  (15.875, 0, "chrome"), (17.5, 0, "steel"), (18, .5, "edge"),
                  (18, 2.75, "oxide"), (18, 3.5, "wine")], 36)
    laser_window(m)
    m.turn(O, Z, [(18, 58), (17.35, 58.65, "wine"), (17.35, 59.3, "oxide"),
                  (18, 59.95, "edge"), (18, 61, "oxide")], 36)
    band(m, O, Z, 18, 61, 68, 36, 12, "check", (288, 168, 128, 96))
    m.turn(O, Z, [(18, 68), (18, 69.25, "oxide"), (17.25, 70, "edge"),
                  (15, 70, "wine"), (15, 71, "wine"), (15.3, 71, "oxide")], 36)
    knurl(m, O, Z, 71, 76.8, 16, .7, 18, "oxide")
    m.turn(O, Z, [(15.3, 76.8), (14.1, 78, "black"), (13.5, 78, "wine"),
                  (13, 77.5, "wine")], 36)
    for i in range(36):
        a, b = ray(i, 36), ray(i+1, 36)
        quad = [Z*77.5+d*r for d, r in [(a, 13), (b, 13), (b, 4), (a, 4)]]
        m.face("dial", quad, coords=[(394+8*t[0], 394-8*t[1]) for t in quad])
    m.turn(O, Z, [(4, 77.5), (3.6, 77.1, "nickel"), (3, 77.1, "black"),
                  (3, 75.4, "flock"), (2.4, 75.4, "oxide"), (2.4, 76.25, "wine"),
                  (2, 76.85, "ruby"), (1.2, 77.2, "ruby"), (0, 77.3, "ruby")], 36)


def collim_knob(m):
    # The M6 x 1 helix includes a half-millimetre runout at either end.
    n = 48
    r = thread(m, 18, 3, 16, "nickel", n)
    m.turn(O, Z, [(r, 0), (7.5, 0, "nickel"), (8, .5, "steel"), (8, 1.6, "steel"),
                  (7.5, 2.1, "nickel"), (7.5, 3, "oxide"), (9.4, 3, "black")], n)

    def scallop(i):
        r = 13-[0, .3, 2, 2.8, 2, .3][i % 6]
        return [ray(i, n)*radius+Z*h for radius, h in [
            (9.4, 3), (r-.45, 4.1), (r, 4.8), (r, 20), (r-.5, 20.65), (9.4, 21.5)]]

    for i in range(n):
        a, b = scallop(i), scallop(i+1)
        for j, mat in enumerate(("black", "edge", "cast", "black", "oxide")):
            if i in (0, n-1) and j == 4:
                mat = "brass"
            m.face(mat, [a[j], b[j], b[j+1], a[j+1]])
        quad = [Z*21.5+d*r for d, r in [(ray(i, n), 9.4), (ray(i+1, n), 9.4),
                                          (ray(i+1, n), 6.3), (ray(i, n), 6.3)]]
        m.face("dial", quad, coords=[(256+18*t[0], 320-18*t[1]) for t in quad])
    m.turn(O, Z, [(6.3, 21.5), (5.8, 21, "edge"), (5.3, 21, "flock"),
                  (5.3, 21.55, "brass"), (4.85, 22, "gold"), (0, 22, "brass")], n)


def artwork(out, name):
    atlas(out, name)
    ink, white, gold = "#121924", "#f6f6f0", "#edba68"
    # Preserve the kit's brushed finish. Modulate the matte blast with
    # fine relief from the Poly Haven CC0 scan already in house_props.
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

    def point(x, y, r, a):
        return x+r*cos(a), y+r*sin(a)

    if name == "star_diagonal":
        draw.rectangle((0, 136, 511, 511), "#323944")
        for x in (218, 294):
            draw.line((x-22, 277, x+22, 277), gold, 3)
        draw.polygon([point(256, 277, 20 if i % 2 == 0 else 5, tau*i/8) for i in range(8)], gold)
        words(draw, 256, 313, "DIELECTRIC", 26, white)
        words(draw, 256, 342, '90°   /   1.25"', 17, gold)
    elif name == "laser_collimator":
        paint_grip(color, normal)
        draw.rectangle((0, 144, 270, 420), white)
        for j in range(-5, 6):
            x, y = 136+22*j, 282+22*j
            draw.line((x, 150, x, 414), "#adb5ba", 2)
            draw.line((4, y, 268, y), "#adb5ba", 2)
        for r in (26, 48, 70, 92, 114):
            draw.ellipse((136-r, 282-r, 136+r, 282+r), outline=ink, width=5)
        for i in range(4):
            a = tau*i/4
            draw.line([point(136, 282, r, a) for r in (16, 124)], ink, 5)
        normal.paste((128, 128, 255), (280, 280, 512, 512))
        draw.rectangle((280, 280, 511, 511), "#212632")
        for i in range(17):
            a = tau*(i-8)/48
            draw.line([point(394, 394, r, a) for r in (84 if i % 4 else 77, 96)], white, 3)
        draw.polygon([(458, 394), (444, 388), (444, 400)], "#ff4437")
        words(draw, 394, 331, "ON", 20, white)
        words(draw, 394, 457, "OFF", 20, white)
    else:
        draw.rectangle((0, 140, 511, 511), "#212632")
        for i in range(32):
            a = tau*i/32
            draw.line([point(256, 320, r, a) for r in (142 if i % 4 else 126, 162)],
                      white if i % 4 else gold, 4 if i % 4 else 8)
    color.save(out/f"{name}.png")
    normal.save(out/f"{name}-n.png")


def design(out):
    linen(out)
    for name in NAMES:
        m = Model()
        globals()[name](m)
        artwork(out, name)
        # The shared turner lays out steel in the upper left of the atlas.
        # Give the brass the same striations, with its own metallic tint.
        m.faces["brass"] = [(p, n, uv("steel", (u-272)/64, (v-24)/64))
                            for p, n, (u, v) in m.faces.get("brass", [])]
        data = {key: (finishes[key], corners) for key, corners in m.faces.items() if corners}
        (out/f"{name}.json").write_text(json.dumps(data))
        print(name, sum(len(c) for c in m.faces.values())//3, "triangles")


def prepare(out, name):
    for obj in list(bpy.context.scene.objects):
        bpy.data.objects.remove(obj, do_unlink=True)
    bpy.data.orphans_purge(do_recursive=True)
    SURFACES.clear()
    mesh = bpy.data.meshes.new(name)
    verts, normals, coords, slots = [], [], [], []
    for slot, (key, ((rgb, rough, metal), corners)) in enumerate(json.loads((out/f"{name}.json").read_text()).items()):
        mat = bpy.data.materials.new(key)
        inputs = mat.node_tree.nodes["Principled BSDF"].inputs
        inputs["Base Color"].default_value = tuple((v/255)**2.2 for v in bytes.fromhex(rgb))+(1,)
        inputs["Metallic"].default_value = metal
        inputs["Roughness"].default_value = rough
        if key == "ruby":
            inputs["Emission Color"].default_value = (1, .005, .002, 1)
            inputs["Emission Strength"].default_value = .6
        SURFACES[key] = name
        mesh.materials.append(mat)
        # Blender Z up, pre-rotate for the same import as Model.export.
        for (x, y, z), (nx, ny, nz), (u, v) in corners:
            verts.append((-x*.001, z*.001, y*.001))
            normals.append((-nx, nz, ny))
            coords.append((u/512, 1-v/512))
        slots.extend([slot]*(len(corners)//3))
    mesh.from_pydata(verts, [], [(i, i+1, i+2) for i in range(0, len(verts), 3)])
    mesh.polygons.foreach_set("material_index", slots)
    mesh.uv_layers.new().data.foreach_set("uv", [x for pair in coords for x in pair])
    mesh.normals_split_custom_set(normals)
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(obj)
    bpy.context.view_layer.update()


# Game frame. Hero, macro and a view along the target normal.
VIEWS = {
    "star_diagonal": [((1, 11, 11), (118, 93, -111)), ((5, 37, 24), (45, 75, 36))],
    "laser_collimator": [((0, 0, 24), (123, 144, -88)), ((0, 0, 69), (43, 45, 65)),
                         ((0, 0, 38.5), (0, 58, -58))],
    "collim_knob": [((0, 0, 4), (91, 70, 58)), ((0, 0, 18), (14, 26, 51))],
}


def preview(out, name):
    textures(out)
    PREVIEW.mkdir(exist_ok=True)
    scene = bpy.context.scene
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


def build(out, render):
    if bpy.app.version != (5, 2, 6):
        raise RuntimeError("Use Blender 5.2.6 to reproduce workshop.pack")
    for name in NAMES:
        prepare(out, name)
        bpy.ops.export_scene.gltf(filepath=str(out/f"{name}.gltf"), export_format="GLTF_SEPARATE",
                                  export_apply=True, export_yup=True, export_animations=False)
        if render:
            preview(out, name)


def bake(out):
    from house_props import contact_tool, two_levels

    design(out)
    args = ["blender", "-b", "-t", "4", "--factory-startup", "--python-exit-code", "1",
            "-P", HERE, "--", out]
    if "--render" in sys.argv:
        args.append("--render")
    run = subprocess.run(args, stdout=subprocess.PIPE)
    if run.returncode:
        sys.exit(run.stdout.decode()+"Check Blender 5.2.6 and the workshop geometry.")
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
        path.write_text(json.dumps(doc))
        files.append(path)
    path = out/PACK.name
    subprocess.run(["cargo", "das", "import", path, "pixels=38000", *files],
                   cwd=HERE.parents[4], check=True)
    return two_levels(contact_tool(out), path)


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
