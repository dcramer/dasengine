"""Backyard plant nursery. Blender 5.2, metres, Z up until glTF export.

From the repository root, with OUT set to a scratch directory:
  taskset -c 4-7 blender -b --factory-startup -t 4 --python-exit-code 1 -P games/telescope/client/tools/foliage_models.py -- "$OUT" preview
  taskset -c 4-7 blender -b --factory-startup -t 4 --python-exit-code 1 -P games/telescope/client/tools/foliage_models.py -- "$OUT" export
  taskset -c 4-7 cargo das import games/telescope/client/assets/foliage.pack pixels=125 "$OUT"/{oak_tall,maple_wide,pine_spruce,pine_slim,bush_a,bush_b,grass_short,grass_lush}.gltf

All relief, leaf sprays and bark are drawn here using Blender's bundled NumPy.
"""
import json
from math import cos, pi, sin, sqrt, tau
from pathlib import Path
from random import Random
import sys

import bmesh
import bpy
from mathutils import Vector
import numpy as np

folder, mode = sys.argv[sys.argv.index("--") + 1:]
out = Path(folder).resolve()
out.mkdir(exist_ok=True, parents=True)
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.world = bpy.data.worlds.new("Dusk")
up = Vector((0, 0, 1))
rng = Random(2917)
vary = rng.uniform
N = 256
v, u = np.mgrid[:N, :N] / N
grain = np.random.default_rng(199).normal(0, 1, (N, N))


def foliage_tile(needle, fringe):
    """Overlapping leaves on the inside, forked sprays at the silhouette."""
    roll = Random(827 + needle)
    height = np.zeros_like(u)
    light = np.zeros_like(u) + (0.8 if fringe else 0.38)
    cover = np.zeros_like(u)

    def stroke(x, y, angle, length, width, tone):
        # Draw an individual lanceolate leaf, including a raised midrib.
        a, b = cos(angle), sin(angle)
        r = int(length * N * .65 + 3)
        i, j = int((x + length*a/2)*N), int((y + length*b/2)*N)
        yy, xx = np.mgrid[j-r:j+r, i-r:i+r]
        dx, dy = xx/N-x, yy/N-y
        along = (a*dx + b*dy)/length
        across = abs(b*dx - a*dy)/width
        fold = 1 - across - (2*along-1)**2
        hit = fold > 0
        p = yy[hit] % N, xx[hit] % N
        ridge = across[hit] < .10
        cover[p] = 1
        light[p] = tone * (.75 + .35*along[hit] + .25*fold[hit] + .12*ridge)
        height[p] = tone * .45 + fold[hit]*.78 + .25*ridge

    if fringe:
        stroke(.5, -.02, pi/2, .96, .012, .6)
        for side in [-1, 1]:
            for j in range(6):
                y = .06 + j*.129
                angle = pi/2 + side*roll.uniform(.62, 1.17)
                length = (.40 - .23*y)*roll.uniform(.83, 1.03)
                stroke(.5, y, angle, length, .009, .68)
                count = 23 if needle else 9
                for k in range(count):
                    t = length*(k+.5)/count
                    tilt = angle + (-1)**k * roll.uniform(.46, 1.14)
                    stroke(.5+t*cos(angle), y+t*sin(angle), tilt,
                           roll.uniform(.081, .155), .014 if needle else .043, roll.uniform(.65, 1.5))
        stroke(.5, .82, pi/2, .17, .018 if needle else .043, 1.22)
    else:
        for _ in range(45 if needle else 54):
            x, y, a = roll.random(), roll.random(), roll.random()*tau
            for k in range(20 if needle else 7):
                t = k*.009 if needle else k*.023
                stroke(x+t*cos(a), y+t*sin(a), a+(-1)**k*roll.uniform(.3, 1.1),
                       roll.uniform(.07, .15), .012 if needle else .041, roll.uniform(.47, 1.19))

    return light, height, cover


def material(name, rgb, light, height, roughness, alpha=None):
    """Bake the same colour, tangent normal and ORM maps that Cycles previews."""
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nodes, links = mat.node_tree.nodes, mat.node_tree.links
    shader = nodes.get("Principled BSDF")
    one = np.ones_like(u)

    def image_node(kind, channels):
        path = out / f"{name}_{kind}.png"
        image = bpy.data.images.new(path.stem, N, N, alpha=True)
        image.colorspace_settings.name = 'Non-Color'
        pixels = np.stack([*channels, alpha if kind == "color" and alpha is not None else one], axis=2)
        image.pixels.foreach_set(pixels.clip(0, 1).astype('f').ravel())
        image.filepath_raw = str(path)
        image.file_format = 'PNG'
        image.save()
        node = nodes.new("ShaderNodeTexImage")
        node.image = bpy.data.images.load(str(path))
        if kind != "color":
            node.image.colorspace_settings.name = 'Non-Color'
        return node.outputs

    color = image_node("color", [light*c/255 for c in rgb])
    links.new(color["Color"], shader.inputs["Base Color"])
    if alpha is not None:
        links.new(color["Alpha"], shader.inputs["Alpha"])
    dx, dy = [np.roll(height, 1, axis)-np.roll(height, -1, axis) for axis in [1, 0]]
    length = np.sqrt(1 + dx*dx + dy*dy)
    normal = image_node("normal", [.5+.5*c/length for c in (dx, dy, one)])
    slope = nodes.new("ShaderNodeNormalMap")
    links.new(normal["Color"], slope.inputs["Color"])
    links.new(slope.outputs[0], shader.inputs["Normal"])
    orm = image_node("orm", [one, roughness + .095*(1-light), one*0])
    split = nodes.new("ShaderNodeSeparateColor")
    links.new(orm["Color"], split.inputs[0])
    links.new(split.outputs[1], shader.inputs["Roughness"])
    links.new(split.outputs[2], shader.inputs["Metallic"])
    return mat


def skins():
    warp = u + .013*np.sin(tau*(4*u+v)) + .006*np.sin(tau*(13*u-3*v))
    furrow = abs(np.sin(tau*(9*warp+.24*np.sin(tau*2*v))))**.42
    ridges = furrow + .13*np.sin(tau*(38*warp+v)) + .085*grain
    bark = material("fissures", (112, 86, 65), .26+.84*ridges, 1.7*ridges, .88)
    blade = material("blade", (127, 150, 81), .33+.72*v+.06*np.cos(19*u)+.025*grain,
                     .3*np.sin(tau*u*6)+.02*grain, .69)
    result = {"grass": [blade]}
    for key, rgb, needle in (("oak", (78, 111, 59), False), ("maple", (106, 121, 57), False),
                             ("fir", (55, 94, 75), True), ("holly", (81, 125, 68), False),
                             ("privet", (108, 135, 65), False)):
        layers = [bark]
        for fringe in [False, True]:
            light, relief, cover = foliage_tile(needle, fringe)
            layers.append(material(key + ("_spray" if fringe else "_heart"), rgb,
                                   light*(1.04 if fringe else 1) + .03*grain, relief, .73,
                                   cover))
        result[key] = layers
    return result


palette = skins()


def radial(a):
    return Vector((cos(a), sin(a), 0))


class Plant:
    def __init__(self, key):
        self.materials = palette[key]
        self.points, self.faces, self.uvs, self.indices = [], [], [], []

    def face(self, layer, points, uv):
        self.faces.append([len(self.points)+i for i in range(len(points))])
        self.points.extend(points)
        self.uvs.extend(uv)
        self.indices.append(layer)

    def finish(self, name, height):
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata(self.points, [], self.faces)
        for mat in self.materials:
            mesh.materials.append(mat)
        mesh.polygons.foreach_set("material_index", self.indices)
        tex = mesh.uv_layers.new()
        for corner, uv in zip(tex.uv, self.uvs):
            corner.vector = uv
        obj = bpy.data.objects.new(name, mesh)
        scene.collection.objects.link(obj)
        bpy.context.view_layer.objects.active = obj
        obj.select_set(True)
        bpy.ops.object.mode_set(mode='EDIT')
        bpy.ops.mesh.select_all(action='SELECT')
        bpy.ops.mesh.remove_doubles(threshold=.00001)
        bpy.ops.object.mode_set(mode='OBJECT')
        obj.select_set(False)
        scale = height/max(p.co.z for p in mesh.vertices)
        for p in mesh.vertices:
            p.co.z *= scale
        for poly in mesh.polygons:
            poly.use_smooth = True
        mesh.update()
        return obj

    def limb(self, path, radii, sides=6):
        # Parallel-transport the cross section through each bend.
        axis = Vector((1, 0, 0))
        distance = 0
        for i, (center, radius) in enumerate(zip(path, radii)):
            direction = (path[min(i+1, len(path)-1)] - path[max(i-1, 0)]).normalized()
            cross = direction.cross(axis).normalized()
            axis = cross.cross(direction)
            ring = [center + radius*vary(.87, 1.14)*(axis*cos(tau*j/sides)+cross*sin(tau*j/sides))
                    for j in range(sides)]
            if i:
                stop = distance+(center-path[i-1]).length/1.5
                for j in range(sides):
                    a, b = j/sides, (j+1)/sides
                    self.face(0, [last[j-1], last[j], ring[j], ring[j-1]],
                              [(a, distance), (b, distance), (b, stop), (a, stop)])
                distance = stop
            last = ring

    def spray(self, base, shoot, across):
        # Start well inside the solid crown. The cutout has its stem at u=.5.
        tip = base + shoot
        self.face(2, [base-across, base+across, tip+across, tip-across],
                  [(0, 0), (1, 0), (1, 1), (0, 1)])

    def crown(self, center, width, depth, count):
        # Staggered, fluted whorls around the end of a real woody shoot.
        phase = vary(0, tau)
        sides = 9
        bottom = center - up*depth
        top = center + up*depth
        for level, (z, r) in enumerate([(-.61, .74), (0, 1), (.63, .81)]):
            ring = []
            for i in range(sides):
                a = phase + (i+.45*level)*tau/sides
                p = center + radial(a)*width*r*vary(.81, 1.21) + up*(depth*(z+vary(-.22, .22)))
                ring.append(p)
            for i in range(sides):
                l, h = i*2/sides, (i+1)*2/sides
                if level == 0:
                    self.face(1, [bottom, ring[i], ring[i-1]], [((l+h)/2, 0), (h, .3), (l, .3)])
                else:
                    t = .3*level
                    self.face(1, [last[i-1], last[i], ring[i], ring[i-1]],
                              [(l, t), (h, t), (h, t+.3), (l, t+.3)])
                if level == 2:
                    self.face(1, [ring[i-1], ring[i], top], [(l, .9), (h, .9), ((l+h)/2, 1.2)])
            last = ring
        for i in range(count):
            a = phase + 2.4*i
            z = 1.85*(i+vary(.18, .82))/count - .90
            ray = radial(a)*(width*sqrt(1-z*z)) + up*(depth*z)
            side = radial(a+pi/2)
            bank = vary(-1.15, 1.15)
            edge = side*cos(bank) + side.cross(ray.normalized())*sin(bank)
            self.spray(center+ray*.55, ray*vary(.63, .85), edge*width*.56)


def hardwood(wide):
    plant = Plant("maple" if wide else "oak")
    trunk = [Vector(p) for p in [(0, 0, -.14), (.02, .02, .35), (-.17, .11, 1.3),
                                  (.07, .06, 2.15), (.25, -.18, 3.2), (.04, -.28, 4.2),
                                  (-.34, -.07, 5.6), (-.1, .22, 7.4)]]
    if wide:
        for p in trunk:
            p.z *= .81
            p.x *= -1
    plant.limb(trunk, [.61, .43, .35, .33, .29, .24, .17, .05], 10)
    for j in range(6):
        ray = radial(j*2.4)
        plant.limb([trunk[1], ray*.53+up*.1, ray*.93-up*.08], [.24, .14, .04], 5)
    for i in range(5):
        a = i*2.4+vary(-.24, .24)
        ray, side = radial(a), radial(a+pi/2)
        root = trunk[3+i//2]
        fork = root + ray*(1.68 if wide else 1.15) + up*vary(1, 1.48)
        end = ray*(3.14 if wide else 2.44) + up*(4.3+i*.41 if wide else 5.1+i*.59)
        plant.limb([root, root+ray*.63+up*.48, fork, end], [.231, .19, .14, .05], 7)
        plant.crown(end, 1.47, 1.25 if wide else 1.58, 14)
        for sign in [-1, 1]:
            bud = end*.72 + fork*.28 + side*sign*vary(1.06, 1.65) + up*vary(-.8, .91)
            plant.limb([fork, fork.lerp(bud, .6)+ray*.23, bud], [.107, .07, .022], 5)
            plant.crown(bud, vary(1.18, 1.58), vary(1.06, 1.49), 15)
    plant.crown(trunk[-2], 2.24, 1.83, 6)
    for j in range(3):
        end = trunk[-1]+radial(j*2.09)*1.03+up*vary(-.22, .44)
        plant.limb([trunk[-1], end], [.084, .03], 5)
        plant.crown(end, 1.67, 1.45, 16)
    return plant.finish("maple_wide" if wide else "oak_tall", 8.1 if wide else 9.7)


def evergreen(slim):
    plant = Plant("fir")
    height = 8.64 if slim else 10.62
    tiers = 12 if slim else 13

    def leader(z):
        return up*z + Vector((.13*sin(.76*z), .08*sin(1.13*z), 0))

    plant.limb([leader(i*height/8-.09) for i in range(9)],
               [.25*(1-i/8)+.018 for i in range(9)], 7)
    for k in range(tiers):
        t = k/tiers
        z = 1.78+t*(height-1.78)
        root = leader(z)
        radius = (.18+(1.38 if slim else 2.14)*(1-t)**.78)*vary(.87, 1.1)
        apex = leader(min(height, z+1.19))
        keel = leader(z-.36)
        # The entire tier is closed. Deep notches split the skirt into
        # low, arching boughs and the next tier starts inside its apex.
        lobes = 7 if slim else 8
        shoulder, hem = [], []
        for i in range(3*lobes):
            a = k*2.4 + i*tau/(3*lobes) + vary(-.052, .052)
            ray = radial(a)
            length = radius*vary(.84, 1.18)
            tip = i % 3 == 1
            drop = length*(vary(.18, .42) if tip else vary(-.06, .19))
            mid = root + ray*length*(.61 if tip else .38) + up*vary(.06, .39)
            end = root + ray*length*(1 if tip else .65) - up*drop
            shoulder.append(mid)
            hem.append(end)
            side = radial(a+pi/2)
            if tip:
                for sign in [-1, 1]:
                    shoot = (end-mid)*1.43 + length*(side*sign*.16 - up*vary(.04, .24))
                    plant.spray(mid.lerp(root, .24), shoot, (side+up*sign*.65)*length*.23)
            else:
                edge = (side+up*vary(-.9, .9))*length*.19
                # The last whorl has little space between its boughs.
                if k < tiers-1 or i % 3 == 0:
                    plant.spray(mid.lerp(root, .23), end-mid+length*(ray*.24-up*.27), edge)
        for i in range(len(hem)):
            l, h = i/6, (i+1)/6
            plant.face(1, [keel, hem[i], hem[i-1]], [((l+h)/2, 0), (h, .49), (l, .49)])
            plant.face(1, [hem[i-1], hem[i], shoulder[i], shoulder[i-1]],
                       [(l, .49), (h, .49), (h, .81), (l, .81)])
            plant.face(1, [shoulder[i-1], shoulder[i], apex], [(l, .81), (h, .81), ((l+h)/2, 1.38)])
    return plant.finish("pine_slim" if slim else "pine_spruce", height)


def shrub(low):
    plant = Plant("privet" if low else "holly")
    for j in range(8):
        ray = radial(j*2.4)
        foot = ray*.084-up*.04
        head = ray*vary(.23, .46)+up*vary(.28, .47) if j < 6 else up*.62+ray*.17
        plant.limb([foot, head*.58-up*.07, head], [.034, .022, .01], 5)
        plant.crown(head, vary(.31, .42), vary(.28, .42), 39)
    return plant.finish("bush_b" if low else "bush_a", .81 if low else 1.22)


def grass(lush):
    plant = Plant("grass")
    for i in range(22 if lush else 20):
        a = i*2.4+vary(-.35, .35)
        ray = radial(a)
        spread = vary(.006, .058)
        root = ray*spread-up*.012
        length = vary(.079, .128) * (1.18-spread*5)
        bend = ray*(spread*.64+vary(.007, .031))
        mid = root+up*length*.55+bend*.19
        across = radial(a+pi/2+vary(-1.1, 1.1))*vary(.0032, .0058)
        tip = root+up*length+bend
        s = vary(.12, .88)
        # Two curved segments, with a reverse face for backface culling.
        left, right = mid-across, mid+across
        plant.face(0, [root, right, left], [(s, .03), (s+.07, .52), (s-.07, .52)])
        plant.face(0, [left, right, tip], [(s-.07, .52), (s+.07, .52), (s, .97)])
    return plant.finish("grass_lush" if lush else "grass_short", .134 if lush else .082)


plants = [hardwood(False), hardwood(True), evergreen(False), evergreen(True),
          shrub(False), shrub(True), grass(False), grass(True)]


def preview():
    scene.render.engine = 'CYCLES'
    scene.cycles.samples = 6
    scene.cycles.max_bounces = 2
    scene.cycles.use_denoising = True
    scene.world.color = (.42, .49, .72)
    bpy.ops.object.light_add(type='SUN', rotation=(.83, -.42, -.42))
    bpy.context.object.data.energy = 2.1
    bpy.context.object.data.color = (1, .78, .51)
    bpy.ops.object.camera_add()
    cam = scene.camera = bpy.context.object
    cam.data.type = 'ORTHO'
    bpy.ops.mesh.primitive_plane_add(size=1, location=(0, 18, 0), rotation=(pi/2, 0, 0))
    sky = bpy.context.object
    sky.scale = (60, 1, 1)
    dusk = bpy.data.materials.new("Afterglow")
    sky.data.materials.append(dusk)
    dusk.use_nodes = True
    nodes, links = dusk.node_tree.nodes, dusk.node_tree.links
    coords = nodes.new("ShaderNodeTexCoord")
    split = nodes.new("ShaderNodeSeparateXYZ")
    ramp = nodes.new("ShaderNodeValToRGB")
    ramp.color_ramp.elements[0].color = (2.6, 1.15, .63, 1)
    ramp.color_ramp.elements[1].color = (.19, .32, .87, 1)
    ramp.color_ramp.elements.new(.52).color = (.96, .88, 1.2, 1)
    emit = nodes.new("ShaderNodeEmission")
    links.new(coords.outputs["Generated"], split.inputs[0])
    links.new(split.outputs[1], ramp.inputs[0])
    links.new(ramp.outputs[0], emit.inputs[0])
    links.new(emit.outputs[0], nodes.get("Material Output").inputs[0])
    for obj in plants:
        obj.hide_render = True
    for name, group, span, centers, tilt in [
            ("trees", plants[:4], 32, [-11, -.45, 8.6, 14], 0),
            ("shrubs", plants[4:6], 4.6, [-1.15, 1.15], .09),
            ("blades", plants[6:], .72, [-.18, .18], .24)]:
        cam.location = (0, -8, span*.157+8*sin(tilt)/cos(tilt))
        cam.rotation_euler = (pi/2-tilt, 0, 0)
        cam.data.ortho_scale = span
        sky.location.z = span*.157-18*sin(tilt)/cos(tilt)
        sky.scale.y = span*.46
        scene.render.resolution_x = 1792 if name == "trees" else 1080
        scene.render.resolution_y = int(scene.render.resolution_x*.41)
        for view in range(2):
            for obj, x in zip(group, centers):
                obj.location.x = x
                obj.rotation_euler.z = view*1.63
                obj.hide_render = False
            scene.render.filepath = str(out / f"{name}{view}.png")
            bpy.ops.render.render(write_still=True)
        for obj in group:
            obj.hide_render = True


def export(obj):
    # Explicit backs keep the triangle count used for LOD reduction
    # identical to the count drawn. Only sprays and blades are thin.
    mesh = bmesh.new()
    mesh.from_mesh(obj.data)
    thin = [face for face in mesh.faces if face.material_index == 2 or obj.name.startswith("grass")]
    backs = bmesh.ops.duplicate(mesh, geom=thin)["geom"]
    bmesh.ops.reverse_faces(mesh, faces=[f for f in backs if isinstance(f, bmesh.types.BMFace)])
    mesh.to_mesh(obj.data)
    mesh.free()
    obj.data.update()
    path = out / (obj.name+".gltf")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    bpy.ops.export_scene.gltf(filepath=str(path), export_format='GLTF_SEPARATE',
                              use_selection=True, export_animations=False)
    obj.select_set(False)
    data = json.loads(path.read_text())
    for mat in data["materials"]:
        name = mat["name"]
        assert "normalTexture" in mat and "metallicRoughnessTexture" in mat["pbrMetallicRoughness"]
        mat["doubleSided"] = False
        if name.endswith(("_heart", "_spray")):
            mat.update(alphaMode="MASK", alphaCutoff=.5)

    # CopyPoint interprets the first two weights as bend and phase. Write
    # them in this order after export because Blender sorts by strength.
    data["nodes"][0]["skin"] = 0
    data["nodes"].extend([{"name": "bend"}, {"name": "root"}])
    data["scenes"][0]["nodes"].extend([1, 2])
    data["skins"] = [{"joints": [1, 2]}]
    buffer = data["buffers"][0]
    binary = out / buffer["uri"]
    raw = binary.read_bytes()

    def append(values, kind):
        nonlocal raw
        raw += bytes(-len(raw) % 4)
        data["bufferViews"].append(dict(buffer=0, byteOffset=len(raw), byteLength=values.nbytes))
        data["accessors"].append(dict(bufferView=len(data["bufferViews"])-1, componentType=kind,
                                      count=len(values), type="VEC4"))
        raw += values.tobytes()
        return len(data["accessors"])-1

    height = max(p.co.z for p in obj.data.vertices)
    for primitive in data["meshes"][0]["primitives"]:
        attrs = primitive["attributes"]
        acc = data["accessors"][attrs["POSITION"]]
        view = data["bufferViews"][acc["bufferView"]]
        start = view.get("byteOffset", 0)+acc.get("byteOffset", 0)
        count = acc["count"]
        xyz = np.frombuffer(raw, "<f4", 3*count, start).reshape(count, 3)
        bend = (xyz[:, 1]/height).clip(0, 1)**1.5
        if height < .2:
            bend *= .42
        weights = np.zeros((count, 4), dtype="<f4")
        weights[:, 0], weights[:, 1] = bend, 1-bend
        attrs["JOINTS_0"] = append(np.tile(np.array([0, 1, 0, 0], dtype="u1"), (count, 1)), 5121)
        attrs["WEIGHTS_0"] = append(weights, 5126)
    buffer["byteLength"] = len(raw)
    binary.write_bytes(raw)
    path.write_text(json.dumps(data, indent=2))


if mode == "preview":
    preview()
elif mode == "export":
    for plant in plants:
        export(plant)
else:
    raise ValueError("Choose preview or export after the output directory")
