"""Backyard plant nursery. Blender 5.2, metres, Z up until glTF export.

From the repository root, with OUT set to a scratch directory:
  taskset -c 0-3 blender -b --factory-startup -t 4 --python-exit-code 1 -P games/telescope/client/tools/foliage_models.py -- "$OUT" preview
  taskset -c 0-3 blender -b --factory-startup -t 4 --python-exit-code 1 -P games/telescope/client/tools/foliage_models.py -- "$OUT" export
  taskset -c 0-3 cargo das import games/telescope/client/assets/foliage.pack pixels=125 "$OUT"/{oak_tall,maple_wide,pine_spruce,pine_slim,bush_a,bush_b,grass_short,grass_lush}.gltf

All relief, leaf sprays and bark are drawn here using Blender's bundled NumPy.
"""
import json
from math import cos, pi, sin, tau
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
if bpy.context.scene.objects:
    bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.world = bpy.data.worlds.new("Dusk")
up = Vector((0, 0, 1))
rng = Random(2917)
vary = rng.uniform
N = 256
v, u = np.mgrid[:N, :N] / N
grain = np.random.default_rng(199).normal(0, 1, (N, N))


def foliage_tile(species, fringe):
    """Only fir skirts tile. Each broadleaf texture is a single forked twig."""
    needle = species == "fir"
    roll = Random(827 + 13*("oak", "maple", "fir", "holly", "privet").index(species) + fringe)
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
        if species in ("oak", "maple") and width > .02:
            # Scalloped oak margins and the more angular maple lobes.
            lobes = 4 if species == "oak" else 3
            fold += .22*across*np.cos(tau*lobes*along)
        hit = fold > 0
        if not needle:
            hit &= (xx >= 0) & (xx < N) & (yy >= 0) & (yy < N)
        p = yy[hit] % N, xx[hit] % N
        ridge = across[hit] < .10
        cover[p] = 1
        light[p] = tone * (.75 + .35*along[hit] + .25*fold[hit] + .12*ridge)
        height[p] = tone * .45 + fold[hit]*.78 + .25*ridge

    if needle and fringe:
        stroke(.5, -.02, pi/2, .96, .012, .6)
        for side in [-1, 1]:
            for j in range(6):
                y = .06 + j*.129
                angle = pi/2 + side*roll.uniform(.62, 1.17)
                length = (.40 - .23*y)*roll.uniform(.83, 1.03)
                stroke(.5, y, angle, length, .009, .68)
                count = 23
                for k in range(count):
                    t = length*(k+.5)/count
                    tilt = angle + (-1)**k * roll.uniform(.46, 1.14)
                    stroke(.5+t*cos(angle), y+t*sin(angle), tilt,
                           roll.uniform(.081, .155), .014, roll.uniform(.65, 1.5))
        stroke(.5, .82, pi/2, .17, .018, 1.22)
    elif needle:
        for _ in range(45):
            x, y, a = roll.random(), roll.random(), roll.random()*tau
            for k in range(20):
                t = k*.009
                stroke(x+t*cos(a), y+t*sin(a), a+(-1)**k*roll.uniform(.3, 1.1),
                       roll.uniform(.07, .15), .012, roll.uniform(.47, 1.19))
    else:
        stroke(.5, -.04, pi/2, .99, .014, .5)
        for side in [-1, 1]:
            for j in range(6):
                y = .05 + j*.132 + roll.uniform(-.033, .033)
                if fringe and j < 5 and roll.random() < .12:
                    continue
                a = pi/2 + side*roll.uniform(.68, 1.29)
                length = (.39 - .21*y)*roll.uniform(.87, 1.04)
                stroke(.5, y, a, length, .009, .61)
                count = roll.randint(5, 8) if fringe else 8
                for k in range(count):
                    t = length*(k+.35)/count
                    tilt = a + (-1)**k * roll.uniform(.51, 1.29)
                    stroke(.5+t*cos(a), y+t*sin(a), tilt, roll.uniform(.077, .144),
                           roll.uniform(.024, .046), roll.uniform(.66, 1.28)+.18*y)
        stroke(.5, .82, pi/2, .17, .047, 1.25)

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


def turf_tile():
    """One bent blade per triangle pair, with fine thatch at its foot."""
    roll = Random(413)
    cover = np.zeros_like(u)
    light = np.zeros_like(u)
    dry = np.zeros_like(u)
    # A cool, upright strip and a more sun-dried, swept one share the card.
    for strip in range(2):
        x = u*2-strip
        for i in range(27):
            central = i == 26
            top = 1. if central else roll.uniform(.39, .83)
            root = .5 if central else roll.uniform(.13, .87)
            drift = 0 if central else roll.uniform(-.23, .16) + strip*.10
            width = .034 if central else roll.uniform(.013, .029)
            t = v/top
            across = (x - root - drift*t*t)/width
            hit = (t < 1) & (abs(across) < np.maximum(1-t, 0)**.6)
            cover[hit] = 1
            light[hit] = (roll.uniform(.85, 1.11)*(.61+.49*t[hit])
                          + .07*np.cos(across[hit]*pi))
            dry[hit] = roll.random()**(6-4*strip)
    # Keep partial coverage in the smaller mip levels from averaging with
    # black outside the blades. Only the mask should fade with distance.
    light[cover == 0] = .78
    return material("turf", (106+47*dry, 144+15*dry, 91-16*dry),
                    light+.02*grain, light*.28, .78, cover)


def skins():
    warp = u + .013*np.sin(tau*(4*u+v)) + .006*np.sin(tau*(13*u-3*v))
    furrow = abs(np.sin(tau*(9*warp+.24*np.sin(tau*2*v))))**.42
    ridges = furrow + .13*np.sin(tau*(38*warp+v)) + .085*grain
    bark = material("bark", (112, 86, 65), .26+.84*ridges, 1.7*ridges, .88)
    # Sample narrow strips from cool new growth through straw-coloured ends.
    dry = u**4
    blade = material("blade", (112+92*dry, 159+27*dry+9*v, 94-24*dry+39*v),
                     .43+.81*v+.075*np.cos(19*u)+.02*grain,
                     .3*np.sin(tau*u*6)+.02*grain, .69)
    result = {"grass": [blade], "turf": [turf_tile()]}
    for key, rgb, needle in (("oak", (78, 111, 59), False), ("maple", (106, 121, 57), False),
                             ("fir", (55, 94, 75), True), ("holly", (81, 125, 68), False),
                             ("privet", (108, 135, 65), False)):
        layers = [bark]
        for fringe in (False, True):
            suffix = "_spray" if fringe else ("_heart" if needle else "_shade")
            light, relief, cover = foliage_tile(key, fringe)
            # UV height follows each twig, from its shaded stem to waxy,
            # blue-green new leaves. Keep the wrapping fir heart seamless.
            tip = v**1.6 if fringe else 0
            # Cooler undersides and lighter, uneven flushes of new leaves.
            flush = tip*(1+.36*np.sin(tau*(u+.36*v)))
            color = (rgb[0]+14*flush, rgb[1]+25*flush, rgb[2]+7+33*flush)
            tone = .89+.33*v if fringe else (.88 if needle else .68)
            layers.append(material(key + suffix, color, light*tone+.03*grain, relief, .76-.18*tip, cover))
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

    def finish(self, name, height, radius=None):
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
            # Bound even the card corners by the placement radii in foliage.rs.
            if radius and p.co.xy.length > radius:
                p.co.xy *= radius/p.co.xy.length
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

    def spray(self, base, shoot, across, layer=2, arch=None):
        # The stem follows the centreline of the cutout, including the bend.
        tip = base + shoot
        if arch is None:
            self.face(layer, [base-across, base+across, tip+across, tip-across],
                      [(0, 0), (1, 0), (1, 1), (0, 1)])
        else:
            mid = base + shoot*.5 + arch
            edge = across*.84
            self.face(layer, [base-edge, base+edge, mid+across, mid-across],
                      [(0, 0), (1, 0), (1, .5), (0, .5)])
            self.face(layer, [mid-across, mid+across, tip+edge, tip-edge],
                      [(0, .5), (1, .5), (1, 1), (0, 1)])

    def crown(self, center, width, depth, bush=False):
        # Each branch splits again. Lower leaves start partway up the wood,
        # and the longer, lighter sprays arch out from the final joint.
        phase = vary(0, tau)
        # Uneven sunward growth opens gaps between lobes. Keep each
        # twig attached and stay inside the old spread of the branch.
        vigor = .84+.16*sin(phase+center.z*2)
        for j in range(3):
            a = phase + j*tau/3 + vary(-.39, .39)
            ray = radial(a)
            side = radial(a+pi/2)
            lift = vary(.37, .61) if j == 2 else vary(-.23, .33)
            elbow = center + (ray*.24+side*vary(-.18, .18))*width + up*(lift*.36*depth)
            bud = center + ray*(width*vary(.41, .66)) + up*(lift*depth)
            self.limb([center, elbow, bud], [width*r for r in (.028, .018, .006)], 4 if bush else 3)
            for k in range(7 if bush else 5):
                outer = k >= 2
                base = bud if outer else elbow
                angle = a + 2.4*k + vary(-.44, .44)
                z = vary(-.84, .32) if k%2 == 0 else vary(.26, .98)
                shoot = (radial(angle)*.78 + ray*.33)*width + up*(depth*z)
                shoot *= vary(.75, 1.12)
                if outer:
                    shoot *= vigor if j != 2 else 1
                    shoot.z += depth*(.17 if j == 2 else -.16)*cos(angle*2+phase)
                if not bush:
                    shoot *= min(1, 1.58/shoot.length)
                across = radial(angle+pi/2)
                bank = vary(-1.21, 1.21)
                edge = across*cos(bank) + across.cross(shoot.normalized())*sin(bank)
                arch = (up+side*.42*sin(a))*(depth*vary(.10, .24)) if k in (2, 3) else None
                spread = width*vary(.41, .65)
                if outer:
                    spread *= .85+.15*cos(phase+angle)
                self.spray(base, shoot, edge*spread, 2 if outer else 1, arch)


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
        # A low spreading maple scaffold and an oak with a high fork
        # and a shortened limb. Yaw exposes different gaps between them.
        reach, rise = ([(3.48, 3.54), (2.46, 4.85), (3.24, 4.24),
                        (2.98, 5.88), (2.18, 5.19)] if wide else
                       [(2.67, 4.61), (1.56, 5.45), (2.28, 6.94),
                        (2.71, 5.78), (1.74, 7.86)])[i]
        fork = root + ray*reach*.49 + up*vary(1, 1.48)
        end = ray*reach + up*rise
        plant.limb([root, root+ray*.63+up*.48, fork, end], [.231, .19, .14, .05], 7)
        plant.crown(end, 1.19+.09*reach, 1.06 if wide else 1.57)
        for sign in [-1, 1]:
            bud = end*.72 + fork*.28 + side*sign*vary(.74, 1.67) + up*vary(-.93, .78)
            plant.limb([fork, fork.lerp(bud, .6)+ray*.23, bud], [.107, .07, .022], 5)
            plant.crown(bud, vary(1.12, 1.49), vary(1.06, 1.42))
    for j in range(3):
        offset = ((1.61, .97, 1.22) if wide else (.92, 1.32, .64))[j]
        lift = ((-.63, .35, -.42) if wide else (.84, -.79, -.24))[j]
        end = trunk[-1]+radial(j*2.09)*offset+up*(lift+vary(-.22, .44))
        plant.limb([trunk[-1], end], [.084, .03], 5)
        plant.crown(end, 1.57 if wide else 1.31, 1.05 if wide else 1.56)
    return plant.finish("maple_wide" if wide else "oak_tall", 7.72 if wide else 9.7, 5.56 if wide else 5.14)


def evergreen(slim):
    plant = Plant("fir")
    height = 8.64 if slim else 10.62
    tiers = 12 if slim else 13

    def leader(z):
        # A bent leader on the fir, a wind-broken top on the spruce.
        bend = max(0, z/height-.78)/.22
        sweep = (.48 if slim else -.33)*(z/height)**2 + (.55 if slim else -.41)*bend**2
        curl = (.42 if slim else -.6)*bend*(1.4-bend)
        return up*z + Vector((.13*sin(.76*z)+sweep, .12*sin(1.13*z)+curl, 0))

    plant.limb([leader(i*height/8-.09) for i in range(9)],
               [.25*(1-i/8)+.018 for i in range(9)], 7)
    for k in range(tiers):
        t = k/tiers
        base = 2.36 if slim else 1.34
        z = base+t*(height-base)+.12*sin(k*2.64)
        root = leader(z)
        # A high, columnar crown with missing whorls beside a low
        # skirted spruce. Short leeward boughs break rotational symmetry.
        spread = 1.37*(1-t)**.50 if slim else 2.46*(1-t)**.65
        if not slim and k in (3, 7, 10):
            spread *= .62
        radius = (.18+spread)*vary(.83, 1.06)
        if slim and k in (1, 5):
            radius *= .54
        apex = leader(min(height, z+1.19))
        if not slim and k >= tiers-2:
            apex += radial(k*2.33)*.47 - up*.29
        keel = leader(z-.36)
        # The entire tier is closed. Deep notches split the skirt into
        # low, arching boughs and the next tier starts inside its apex.
        lobes = 7 if slim else 8
        shoulder, hem = [], []
        for i in range(3*lobes):
            a = k*2.4 + i*tau/(3*lobes) + vary(-.052, .052)
            ray = radial(a)
            length = radius*vary(.79, 1.13)*(.88+.16*cos(a+2.8*t)+.08*sin(3*a+k))
            # Project occasional long shoulders past the next whorl.
            if i % 3 == 1 and (i+2*k) % 5 < 2:
                length *= 1.39
            # A run of lost branches along one side, with a longer
            # opposite shoulder. Keep the whole whorl joined at its root.
            lee = cos(a-(1.2 if slim else 3.9)+.42*sin(k))
            notch = max(0, 1-abs(t-(.66 if slim else .43))/.32)
            length *= 1-notch*(.58*max(0, lee)**2+.17*lee)
            length = min(length, (2.14 if slim else 2.84) - root.xy.length*.35)
            tip = i % 3 == 1
            drop = length*(vary(.18, .42) if tip else vary(-.06, .19))
            # Weighed-down skirts, then short, upturned new growth near
            # the leader. Stagger adjacent boughs instead of a level hem.
            drop += length*(.12*sin(2*a+k)-.25*t**3)
            mid = root + ray*length*(.61 if tip else .38) + up*vary(.06, .39)
            end = root + ray*length*(1 if tip else .65) - up*(drop - (.25 if slim else .09)*length*sin(a+k))
            shoulder.append(mid)
            hem.append(end)
            side = radial(a+pi/2)
            if tip:
                for sign in [-1, 1]:
                    reach = 1.51+.28*sin(a+sign*k)
                    shoot = (end-mid)*reach + length*(side*sign*.21 - up*vary(.04, .24))
                    shoot.z += length*(.15*sign+.14*t)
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
    return plant.finish("pine_slim" if slim else "pine_spruce", height, 2.35 if slim else 3.0)


def shrub(low):
    plant = Plant("privet" if low else "holly")
    for j in range(8):
        ray = radial(j*2.4)
        foot = ray*.084-up*.04
        head = ray*vary(.23, .46)+up*vary(.19, .44) if j < 6 else up*.62+ray*.17
        # Spreading privet with a sloping top beside upright holly.
        head.x += head.z*(.31 if low else -.18)
        head.z *= (1+.55*ray.y) if low else (1+.28*ray.x-.21*ray.y)
        plant.limb([foot, head*.58-up*.07, head], [.034, .022, .01], 5)
        plant.crown(head, vary(.29, .38), vary(.23, .36), bush=True)
    return plant.finish("bush_b" if low else "bush_a", .77 if low else 1.22, 1.06)


def grass(lush):
    plant = Plant("grass" if lush else "turf")
    for i in range(22 if lush else 20):
        # An irregular fan reads as a short sweep when neighbouring copies
        # share a heading. Let a few stems break away from the prevailing lean.
        root = radial(i*2.4+vary(-.65, .65))*((i+.5)/22)**.5
        root *= vary(.068, .098) if lush else vary(.238, .315)
        root.x *= .86
        root -= up*.012
        a = vary(0, tau)
        length = vary(.061, .145) if lush else vary(.041, .069)
        wind = radial(pi/2+root.x*4.6+vary(-.35, .35))*vary(.21, .49)
        bend = (radial(a)*vary(.18, .67)+wind)*length
        # Keep the broad part low. The buried triangle anchors a wide base
        # at ground level and the longer triangle tapers into the breeze.
        mid = root + up*length*.32 + bend*.11
        across = radial(a+pi/2+vary(-.84, .84))*vary(.0044, .0069)
        tip = root + up*length + bend
        s = vary(.06, .97)
        if lush:
            # A few upright seed stems above the bent, wider blades.
            if i % 5 == 1:
                tip = root + up*length*1.22 + bend*.46
                across *= .64
            else:
                mid += bend*.16 + up*length*.11
                tip += wind*(.27*length)
            half = .025
        else:
            # The cutout narrows above the thatch. Its widest point
            # follows the bend, and the bottom triangle sinks into soil.
            across *= 10.8
            s = (i%2+.5)/2
            half = .249
            mid = root + up*length*.49 + bend*.21
        # Keep every card inside its clearance cylinder, including long tips.
        radius = .132 if lush else .27
        extent = max(p.xy.length for p in (root, mid+across, mid-across, tip))
        if extent > radius:
            for p in (root, mid, tip, across):
                p.xy *= radius/extent
        left, right = mid-across, mid+across
        plant.face(0, [root, right, left], [(s, 0), (s+half, .42), (s-half, .42)])
        plant.face(0, [left, right, tip], [(s-half, .42), (s+half, .42), (s, 1)])
    return plant.finish("grass_lush" if lush else "grass_short", .128 if lush else .058)


# Preserve the original conifer stream independently of broadleaf edits.
for _ in range(4820):
    rng.random()
firs = [evergreen(False), evergreen(True)]
rng.seed(2917)
plants = [hardwood(False), hardwood(True), *firs, shrub(False), shrub(True), grass(False), grass(True)]


def preview():
    scene.render.engine = 'CYCLES'
    scene.render.threads_mode = 'FIXED'
    scene.render.threads = 4
    scene.cycles.samples = 4
    scene.cycles.transparent_max_bounces = 32
    scene.render.resolution_percentage = 100
    scene.cycles.max_bounces = 2
    scene.cycles.use_denoising = True
    scene.world.color = (.19, .24, .49)
    bpy.ops.object.light_add(type='SUN', rotation=(.83, -.42, -.42))
    bpy.context.object.data.energy = 1.65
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
    ramp.color_ramp.elements[1].color = (.045, .082, .36, 1)
    ramp.color_ramp.elements.new(.52).color = (.47, .45, .86, 1)
    emit = nodes.new("ShaderNodeEmission")
    links.new(coords.outputs["Generated"], split.inputs[0])
    links.new(split.outputs[1], ramp.inputs[0])
    links.new(ramp.outputs[0], emit.inputs[0])
    links.new(emit.outputs[0], nodes.get("Material Output").inputs[0])
    bpy.ops.mesh.primitive_plane_add(size=3)
    soil = bpy.context.object
    lawn = bpy.data.materials.new("Lawn")
    lawn.use_nodes = True
    lawn.node_tree.nodes.get("Principled BSDF").inputs["Base Color"].default_value = (.063, .115, .041, 1)
    soil.data.materials.append(lawn)
    for obj in plants:
        obj.hide_render = True
    for name, group, span, centers, tilt, aspect in [
            ("trees", plants[:2], 21, [-5.3, 5], 0, .51),
            ("firs", plants[2:4], 12, [-3, 3], 0, .94),
            ("shrubs", plants[4:6], 4.6, [-1.15, 1.15], .09, .37),
            ("blades", plants[6:], .88, [-.19, .25], .43, .41)]:
        soil.hide_render = name != "blades"
        focus = .064 if name == "blades" else span*aspect*.46
        cam.location = (0, -8, focus+8*sin(tilt)/cos(tilt))
        cam.rotation_euler = (pi/2-tilt, 0, 0)
        cam.data.ortho_scale = span
        sky.location.z = focus-18*sin(tilt)/cos(tilt)
        sky.scale.y = span*aspect*1.1
        scene.render.resolution_x = 1792 if name == "trees" else 1080
        scene.render.resolution_y = int(scene.render.resolution_x*aspect)
        for view in range(1 if name == "firs" else 2):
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
    thin = [face for face in mesh.faces
            if obj.data.materials[face.material_index].name.endswith(("_spray", "_shade", "blade", "turf"))]
    backs = bmesh.ops.duplicate(mesh, geom=thin)["geom"]
    bmesh.ops.reverse_faces(mesh, faces=[f for f in backs if isinstance(f, bmesh.types.BMFace)])
    mesh.to_mesh(obj.data)
    mesh.free()
    obj.data.update()
    if obj.name == "grass_short":
        # The two faces represent the same translucent blades. Bias both
        # toward the lawn normal so backlit cards don't read as black dots.
        obj.data.normals_split_custom_set([
            Vector((n.x*.24, n.y*.24, 1)).normalized()
            for n in (corner.vector for corner in obj.data.corner_normals)
        ])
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
        if name.endswith(("_heart", "_spray", "_shade", "turf")):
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
