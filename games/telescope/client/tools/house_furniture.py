"""Astronomer's furniture. Blender 5.2.6, metres, Z up, front towards -Y.

house_props.py prepares the surface maps in OUT and launches this script.
To iterate on individual pieces after that:
  taskset -c 0-3 blender -b -t 4 --factory-startup --python-exit-code 1 \
    -P games/telescope/client/tools/house_furniture.py -- OUT --render desk chair
"""
import sys
from math import cos, exp, hypot, pi, radians, sin
from pathlib import Path
from random import Random

# The packer also imports the surface assignments, outside Blender.
if "bpy" in sys.modules or __name__ == "__main__":
    import bmesh
    import bpy
    from mathutils import Matrix, Vector

SURFACES = {
    "heartwood": "walnut", "white oak": "oak", "soapstone": "stone",
    "oatmeal": "cloth", "cotton": "quilted", "slate quilt": "waffle", "saffron": "cloth",
    "binding": "binding", "planetarium": "planetarium", "atlas": "atlas",
    "satin brass": "brush", "aluminium": "brush",
}
W, O, B = "heartwood", "white oak", "satin brass"
SIDES = (-1, 1)


def finishes():
    def paint(name, color, rough=.56, metal=0):
        mat = bpy.data.materials.new(name)
        mat.use_nodes = True
        bsdf = mat.node_tree.nodes.get("Principled BSDF")
        bsdf.inputs["Base Color"].default_value = (*color, 1)
        bsdf.inputs["Metallic"].default_value = metal
        bsdf.inputs["Roughness"].default_value = rough
        if name == "planetarium":
            bsdf.inputs["Emission Color"].default_value = (1, 1, 1, 1)
            bsdf.inputs["Emission Strength"].default_value = .38
        if metal:
            bsdf.inputs["Anisotropic"].default_value = .35

    white = (1, 1, 1)
    paint(W, (.82, .66, .57), .83)
    paint(O, (1, .97, .92), .85)
    paint("soapstone", white, .95)
    paint(B, (.86, .51, .18), .28, .88)
    paint("aluminium", (.58, .65, .7), .34, .92)
    paint("slate", (.023, .033, .046), .64)
    paint("reveal", (.032, .014, .008))
    paint("oatmeal", (1, .85, .68), 1)
    paint("cotton", (1, .965, .875), 1)
    paint("slate quilt", (.066, .159, .245), 1)
    paint("saffron", (1, .44, .079), 1)
    paint("ivory", (.85, .75, .56), .23)
    paint("celadon", (.123, .39, .37), .19)
    paint("sienna", (.52, .145, .052), .39)
    paint("paper", (.81, .71, .55), .86)
    paint("binding", white, .65)
    paint("planetarium", white, .18)
    paint("atlas", white, .86)
    paint("liner", (.92, .96, 1), .26)
    paint("frost", (.55, .81, .87), .22)
    paint("lapis", (.045, .23, .61), .39)
    paint("citrus", (1, .42, .048), .36)
    paint("apple", (.72, .024, .013), .32)
    paint("granny", (.42, .63, .055), .34)
    paint("diffuser", (.77, .92, 1), .32)
    led = bpy.data.materials["diffuser"].node_tree.nodes["Principled BSDF"].inputs
    led["Emission Color"].default_value = (.77, .92, 1, 1)
    led["Emission Strength"].default_value = 2.4


def mesh(mat, verts, faces, bevel=0, segments=2, smooth=False, uv=None):
    data = bpy.data.meshes.new(mat)
    data.from_pydata(verts, [], faces)
    if bevel:
        bm = bmesh.new()
        bm.from_mesh(data)
        bmesh.ops.bevel(bm, geom=list(bm.edges), offset=bevel, segments=segments,
                        affect='EDGES', clamp_overlap=True, profile=.5)
        bm.to_mesh(data)
        bm.free()
    data.update()
    obj = bpy.data.objects.new(mat, data)
    bpy.context.collection.objects.link(obj)
    data.materials.append(bpy.data.materials[mat])
    if bevel:
        obj.modifiers.new("Polished edges", 'WEIGHTED_NORMAL')
    # Quarter-sawn grain runs along each board's longest dimension.
    layer = data.uv_layers.new()
    spans = [max(p[k] for p in verts)-min(p[k] for p in verts) for k in range(3)]
    offset = (len(bpy.context.collection.objects)*.127) % 1
    for face in data.polygons:
        face.use_smooth = smooth or bool(bevel)
        side = max(range(3), key=lambda k: abs(face.normal[k]))
        u, v = sorted((k for k in range(3) if k != side), key=spans.__getitem__)
        for i in face.loop_indices:
            j = data.loops[i].vertex_index
            p = data.vertices[j].co
            layer.data[i].uv = uv[j] if uv else (p[u]+offset, p[v]+offset)
    return obj


def bridge(n, rows, closed=True):
    return [(i*n+j, i*n+k, (i+1)*n+k, (i+1)*n+j)
            for i in range(rows-1) for j in range(n if closed else n-1) for k in [(j+1)%n]]


def board(mat, at, size, bevel=.004, segments=2, taper=0):
    x, y, z = (a/2 for a in size)
    # A positive taper narrows the upper face for a mitre or a raked rail.
    verts = [(i*(x-k*taper), j*y, k*z) for k in SIDES
             for i, j in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    obj = mesh(mat, verts, bridge(4, 2)+[(3, 2, 1, 0), (4, 5, 6, 7)], bevel, segments)
    obj.location = at
    return obj


def turned(mat, at, profile, sides=16):
    verts = [(r*cos(2*pi*i/sides), r*sin(2*pi*i/sides), z)
             for z, r in profile for i in range(sides)]
    faces = bridge(sides, len(profile))
    faces.extend([tuple(reversed(range(sides))), tuple(range(len(verts)-sides, len(verts)))])
    obj = mesh(mat, verts, faces, smooth=True)
    for cap in list(obj.data.polygons)[-2:]:
        cap.use_smooth = False
    obj.location = at
    return obj


def rod(mat, a, b, r, end=None, sides=10):
    axis = Vector(b)-Vector(a)
    obj = turned(mat, a, [(0, r), (axis.length, end or r)], sides)
    obj.rotation_euler = axis.to_track_quat('Z', 'Y').to_euler()
    return obj


def leg(x, y, z, dx, dy, r=.021):
    foot = Vector((x+dx, y+dy, 0))
    # Horizontal cut at the floor even on the splayed feet.
    axis = Vector((-dx, -dy, z))
    split = min(.044/z, .26)
    for mat, start, stop, r0, r1 in [(B, 0, split, .014, .016), (W, split, 1, .016, r)]:
        obj = turned(mat, foot+axis*start, [(0, r0), (z*(stop-start), r1)], 12)
        for v in obj.data.vertices:
            v.co.x -= dx*v.co.z/z
            v.co.y -= dy*v.co.z/z


def feet(w, d, bottom, cx=0, spread=.042):
    for i in SIDES:
        for j in SIDES:
            leg(cx+i*(w/2-.046-spread), j*(d/2-.066), bottom+.006, spread*i, .029*j)


def case(w, d, base, top, cx=0):
    t = .026
    for s in SIDES:
        board(W, (cx, 0, base+t/2 if s < 0 else top-t/2),
              (w-t, d, t), .003, taper=-s*t/2)
        stile = board(W, (cx+s*(w-t)/2, 0, (top+base)/2),
                      (top-base-t, d, t), .003, taper=-t/2)
        stile.rotation_euler.y = s*pi/2


def drawer(x, z, width, height, front, handle=.148):
    board("reveal", (x, front+.038, z), (width, .026, height), .001, 1)
    board(O, (x, front+.017, z), (width-.007, .022, height-.007), .004)
    for sign in SIDES:
        a = x+sign*(handle/2-.019)
        rod(B, (a, front+.007, z), (a, front-.02, z), .006, .004)
    rod(B, (x-handle/2, front-.019, z), (x+handle/2, front-.019, z), .0065, sides=14)


def plate(mat, at, width, height, angle=0):
    obj = mesh(mat, [(-width/2, -height/2, 0), (width/2, -height/2, 0),
                     (width/2, height/2, 0), (-width/2, height/2, 0)], [(0, 1, 2, 3)],
               uv=[(0, 0), (1, 0), (1, 1), (0, 1)])
    obj.location = at
    obj.rotation_euler.z = angle
    return obj


def folio(x, y, z, angle, color="sienna", chart=False):
    for h in (.002, .031):
        board(color, (x, y, z+h), (.265, .193, .004), .001, 1).rotation_euler.z = angle
    board("paper", (x, y, z+.016), (.259, .184, .025), .001, 1).rotation_euler.z = angle
    if chart:
        plate("atlas", (x, y, z+.0345), .251, .179, angle)


def console():
    case(1.10, .34, .616, .82)
    feet(1.10, .34, .616, spread=.071)
    for s in SIDES:
        drawer(.262*s, .718, .524, .152, -.17)
        board(W, (.48*s, 0, .193), (.032, .268, .034))
    board(W, (0, 0, .219), (.974, .212, .021))
    folio(-.115, 0, .2295, .035)
    folio(-.115, 0, .2625, -.12, "slate", True)


def bedside():
    case(.46, .46, .16, .5185)
    feet(.46, .46, .16)
    board(W, (0, .207, .34), (.412, .018, .314), .002, 1)
    board(O, (0, 0, .339), (.41, .448, .019))
    drawer(0, .4205, .408, .144, -.23, .112)
    folio(-.023, -.076, .186, .09, "celadon", True)


def lowboy():
    case(1.36, .46, .184, .86)
    feet(1.36, .46, .184)
    leg(0, 0, .19, 0, 0)
    for i in range(3):
        for s in SIDES:
            drawer(.327*s, .314+i*.208, .654, .208, -.23, .184)
    tray = turned("ivory", (.335, .025, .86),
                  [(0, .08), (.003, .086), (.009, .103), (.031, .11),
                   (.033, .107), (.031, .103), (.013, .095), (.008, .08)], 32)
    tray.scale.x = 1.48


def volume(jacket, x, z, w, d, h, lean=0, y=0):
    # Rounded cloth spine around an inset page block. Reserve a narrow
    # unprinted margin of the binding texture for the boards.
    a = w/2
    section = [(-a, d), (-a, .007), (-a+.003, .001), (0, 0),
               (a-.003, .001), (a, .007), (a, d)]
    verts, uv, faces = [], [], []
    for i in range(len(section)-1):
        for j, k in [(i, 0), (i+1, 0), (i+1, 1), (i, 1)]:
            u, v = section[j]
            verts.append((u, v, k*h))
            across = .5+.464*u/a if 1 <= i <= 4 else .085
            uv.append(((jacket+across)/8, .01+.98*k))
        faces.append(tuple(range(len(verts)-4, len(verts))))
    cover = mesh("binding", verts, faces, uv=uv)
    pages = board("paper", (0, 0, 0), (w-.004, d-.009, h-.005), 0)
    base = Vector((x, y, z+abs(sin(lean))*a))
    cover.location = base
    pages.location = base+Matrix.Rotation(lean, 3, 'Y') @ Vector((0, d/2+.004, h/2))
    cover.rotation_euler.y = pages.rotation_euler.y = lean


def orrery(x, z):
    turned("soapstone", (x, 0, z), [(0, .088), (.012, .088), (.02, .078)], 24)
    rod(B, (x, 0, z+.016), (x, 0, z+.148), .01, .004)
    for i, (r, h, angle, planet) in enumerate([
        (.073, .103, .83, "celadon"), (.115, .077, 3.6, "sienna"), (.148, .05, -.24, "ivory"),
        (0, .152, 0, B),
    ]):
        a, b = x+r*cos(angle), r*sin(angle)
        if r:
            rod(B, (x, 0, z+h), (a, b, z+h), .003)
            rod(B, (a, b, z+h), (a, b, z+h+.044), .0025)
        size = (.017, .014, .023, .046)[i]
        turned(planet, (a, b, z+h+(.044 if r else 0)),
               [(size*sin(j*pi/10), size*cos(j*pi/10)) for j in range(-4, 5)])
    # Inclined ecliptic ring.
    verts = [(.152*cos(a), .135*sin(a), .149+.07*sin(a)+dz)
             for dz in (-.003, .003) for a in (i*pi/20 for i in range(40))]
    ring = mesh(B, verts, bridge(40, 2), smooth=True)
    ring.location = (x, 0, z)
    ring.modifiers.new("Rim", "SOLIDIFY").thickness = .003


def shelves(seed, width=1.05, low=False):
    rand = Random(seed)
    height, count = (1.115, 3) if low else (2.08, 5)
    base = .137 if low else .173
    case(width, .32, base, height)
    feet(width, .32, base)
    pitch = (height-base-.052+.024)/count
    edge = width/2-.026
    for i in range(count):
        z = base+.026+i*pitch
        if i == 0:
            z += .009
            board(O, (0, 0, z-.005), (width-.051, .296, .01), .003)
        else:
            board(O, (0, 0, z-.012), (width-.051, .304, .024))
        board(W, (0, .134, z+.049), (width-.049, .02, .098))
        sign = rand.choice(SIDES)
        x = sign*(edge-.006)
        binders = i == 0 and seed%2
        for j in range(rand.randint(6, 8)):
            w = .056 if binders else rand.uniform(.036, .057)
            h = pitch-.067 if binders else (pitch-.045)*rand.uniform(.69, .965)
            d = .227 if binders else rand.uniform(.17, .214)
            volume(7 if binders else rand.randrange(7), x-sign*w/2, z, w, d, h,
                   y=-.13 if binders else rand.uniform(-.142, -.109))
            x -= sign*(w+.002)
            if abs(x-sign*edge) > width*.35:
                break
        accent = -sign*(edge-.178)
        if (i+seed)%2:
            # Lean inwards until the upper corner rests against the row.
            angle = sign*.224
            h = pitch-.097
            volume(rand.randrange(7), x-sign*(.023+h*sin(.224)-.002), z, .046,
                   .205, h, angle, -.136)
        else:
            board(B, (x, -.021, z+.078), (.006, .175, .156), .002)
            board(B, (x-.039*sign, -.021, z+.003), (.078, .175, .006), .002)
            rod(B, (x, -.055, z+.116), (x-.065*sign, -.055, z+.004), .004)
        if i == 2 and seed == 2:
            orrery(accent, z)
        elif i == (1 if low else 3) and seed in (0, 1, 3):
            turned("celadon" if seed == 0 else "sienna", (accent, 0, z),
                   [(0, .052), (.01, .059), (.053, .081), (.098, .087), (.135, .076),
                    (.19, .039), (.222, .036), (.233, .041), (.236, .037), (.231, .03),
                    (.19, .028), (.103, .062)], 24)
        elif (seed+i)%4:
            for k, cover in enumerate(rand.sample(range(7), rand.randrange(2, 5))):
                volume(cover, accent+.129, z+k*.045, .045, .215,
                       rand.uniform(.232, .279), -pi/2, rand.uniform(-.125, -.103))
        else:
            for k in range(4):
                volume(rand.randrange(7), -sign*(edge-.037-k*.06), z, .057, .195,
                       rand.uniform(.195, .257), y=-.112)


def patch(mat, rows, thickness=0):
    verts = [p[:3] for row in rows for p in row]
    uv = [p[3:] for row in rows for p in row]
    obj = mesh(mat, verts, bridge(len(rows[0]), len(rows), False), smooth=True, uv=uv)
    if thickness:
        obj.modifiers.new("Return", 'SOLIDIFY').thickness = thickness
    return obj


def welt(mat, at, size, radius, cord=.003):
    # Continuous piping around the rounded rectangle.
    verts = []
    for j in range(6):
        for corner in range(4):
            for i in range(6):
                a, b = (corner+i/5)*pi/2, j*pi/3
                r = radius+cord*cos(b)
                x = (size[0]/2-radius)*(1 if corner in (0, 3) else -1)
                y = (size[1]/2-radius)*(1 if corner < 2 else -1)
                verts.append((x+r*cos(a), y+r*sin(a), cord*sin(b)))
    faces = [tuple(index%len(verts) for index in face) for face in bridge(24, 7)]
    mesh(mat, verts, faces, smooth=True).location = at


def duvet():
    def fold(x, length, loft):
        side = max(0, abs(x)-.752)
        end = max(0, length-.92)
        fall = hypot(side, end)
        gather = min(side, end)
        tuck = .014*sin(8*x+.6)+.011*cos(13*x)
        ripple = sin(24*length+6*x)+.56*sin(47*length-7*x)+.3*cos(68*length+11*x)
        wave = sin(19*x+2*length)+.52*sin(41*x-7*length)
        z = .561+loft+.009*ripple+.008*wave+.009*abs(sin(10*x+length)*sin(13*length+x))
        z -= fall-.102*(1-exp(-fall/.102))
        length += (.151+.011*wave)*(1-exp(-end/.103))-end+tuck*max(0, .5-length)
        x += (1 if x > 0 else -1)*((.102+.008*ripple)*(1-exp(-side/.088))-side+.023*gather)
        return x, -length-.024*gather, z

    def panel(mat, profile):
        patch(mat, [[(*fold(x, length, loft), x, length+loft)
                     for x in (i*1.073/29 for i in range(-29, 30))]
                    for length, loft in reversed(profile)], .009)

    panel("slate quilt", [(-.206+i*1.436/46, 0) for i in range(47)])
    panel("oatmeal", [(-.169, -.029), (-.29, -.03), (-.345, -.01), (-.357, .023),
                      (-.31, .05), (-.238, .057), (-.18, .05), (-.137, .023), (-.131, -.004)])
    panel("saffron", [(-.244, .059), (-.215, .0565)])


def bed():
    feet(1.64, 1.98, .203, spread=.061)
    for s in SIDES:
        rail = board(W, (.792*s, -.015, .244), (.057, 1.991, .143), .006, 3)
        rail.rotation_euler.y = s*.076
        board(W, (0, -.015+.978*s, .244), (1.62, .059, .143), .006, 3)
    board(O, (0, -.015, .307), (1.63, 2.002, .028), .006)
    board(W, (0, 1.048, .66), (1.7, .049, .946), .022, 4)
    # The channels swell between stitch lines. Their ends compress into
    # the frame, with smaller diagonal puckers along each seam.
    rows = []
    for j in range(19):
        row = []
        z = .316+.791*j/18
        for i in range(97):
            x = (i/96-.5)*1.65
            puff = abs(sin(i*pi/8))**.54
            pucker = .0025*sin(i*2.5+j*2)*(1-puff)
            edge = min(1, i/2, (96-i)/2, j/1.7, (18-j)/1.7)**.5
            y = 1.025-(.027+.025*puff+pucker)*edge
            row.append((x, y, z, x, z))
        rows.append(row)
    patch("oatmeal", rows)
    board("cotton", (0, -.017, .419), (1.592, 1.977, .198), .055, 6)
    for z in (.352, .486):
        welt("oatmeal", (0, -.017, z), (1.584, 1.969), .055)
    duvet()


def laptop():
    al = "aluminium"
    board(al, (0, 0, .005), (.384, .255, .01), .004, 3)
    # Inset the keyboard into the four lands of the palm rest.
    board("slate", (0, .039, .0103), (.348, .132, .001), .0003, 1)
    for side in SIDES:
        board(al, (.182*side, .039, .0115), (.019, .132, .0034), .001)
    # Slightly lower glass trackpad with a dark perimeter reveal.
    for side in SIDES:
        board(al, (side*.1295, -.077, .0115), (.124, .100, .0034), .0006, 1)
    for y in (-.122, -.032):
        board(al, (0, y, .0115), (.135, .01, .0034), .0006, 1)
    board(al, (0, .116, .0115), (.383, .022, .0034), .001)
    board("slate", (0, -.077, .0109), (.135, .08, .0018), 0)
    board(al, (0, -.077, .0124), (.131, .076, .0014), 0)
    for j in range(6):
        keys = [1]*15
        if j == 0:
            keys = [1.5, 1, 1, 6, 1.5, 1, 1, 1, 1]
        elif j in (1, 2, 3):
            keys = [1.25+(3-j)*.25]+[1]*11+[1.75+(j-1)*.25]
        x = -.169
        for units in keys:
            w = .338*units/sum(keys)
            board("slate", (x+w/2, -.013+.021*j, .0125), (w-.002, .018, .004), .00085, 1)
            x += w

    hinge = Vector((0, .117, .017))
    rod("slate", (-.161, .117, .016), (.161, .117, .016), .007)
    angle = radians(72)
    axis = Matrix.Rotation(angle, 3, 'X')
    for mat, size, lift in [(al, (.382, .242, .008), 0), ("slate", (.378, .238, .003), .004)]:
        lid = board(mat, hinge+axis @ Vector((0, .119, lift)), size, .0014)
        lid.rotation_euler.x = angle
    screen = plate("planetarium", hinge+axis @ Vector((0, .121, .00695)), .367, .221)
    screen.rotation_euler.x = angle


def desk():
    board(W, (0, 0, .739), (1.66, .7, .042), .006, 3)
    case(.445, .632, .144, .718, .549)
    feet(.445, .632, .144, .549)
    for i in range(3):
        drawer(.549, .257+i*.174, .393, .174, -.316)
    for sign in SIDES:
        leg(-.673, sign*.21, .72, -.096, sign*.081)
    rod(W, (-.739, -.267, .229), (-.739, .267, .229), .015)
    board(W, (-.184, .239, .66), (1.04, .035, .119))
    board(W, (-.67, 0, .694), (.058, .512, .059))
    placement = Matrix.Translation((.01, .012, .76)) @ Matrix.Rotation(-.078, 4, 'Z')
    start = len(bpy.context.collection.objects)
    laptop()
    bpy.context.view_layer.update()
    for obj in list(bpy.context.collection.objects)[start:]:
        obj.matrix_world = placement @ obj.matrix_world

    # Open clothbound atlas with cambered leaves and a stitched gutter.
    board("sienna", (.456, -.112, .763), (.358, .251, .006), .002)
    for s in SIDES:
        board("paper", (.456+.086*s, -.112, .77), (.17, .238, .009), .003)
    patch("atlas", [[(.456+x, y, .775+.009*abs(sin(x*pi/.172))**.52, .5+x/.344, v)
                    for x in (.172*j/12 for j in range(-12, 13))]
                   for y, v in ((-.231, 0), (.007, 1))], .002)
    rod(B, (.689, -.218, .766), (.712, -.067, .766), .0058)
    rod("slate", (.712, -.067, .766), (.714, -.053, .766), .0058, .001)
    rod(B, (.693, -.214, .772), (.701, -.167, .772), .0018)

    x, y = -.338, -.115
    turned("celadon", (x, y, .76), [(0, .038), (.006, .043), (.084, .048),
            (.097, .046), (.098, .043), (.094, .041), (.013, .037)], 24)
    turned("reveal", (x, y, .834), [(0, .041), (.002, .041)], 24)
    handle = []
    for j in range(17):
        a = j*pi/16
        handle.append([(-.041-.038*sin(a)+.007*sin(b)*sin(a), .007*cos(b),
                        .813+.034*cos(a)-.007*sin(b)*cos(a), a, b)
                       for b in (i*pi/4 for i in range(9))])
    patch("celadon", handle).location = (x, y, 0)


def chair():
    feet(.48, .476, .398, spread=.053)
    board(W, (0, 0, .399), (.453, .433, .036), .016, 4)
    board("oatmeal", (0, -.012, .447), (.47, .452, .086), .042, 6)
    welt("oatmeal", (0, -.012, .452), (.469, .451), .044)
    for s in SIDES:
        rod(W, (s*.168, .149, .38), (s*.174, .22, .778), .021, .016, 14)
        rod(B, (s*.174, .179, .731), (s*.174, .233, .731), .009)
    # Steam-bent shell. Pull the tips in and ease the four corners.
    rows = []
    for j in range(13):
        row = []
        t = j/12
        for i in range(-16, 17):
            a = i/16*(.762-.077*(2*t-1)**8)
            x = .362*sin(a)
            y = .215+.064*t-.362*(1-cos(a))
            z = .668+.239*t+.026*a*a-.012*cos(a*4)*t
            row.append((x, y, z, z, x))
        rows.append(row)
    shell = patch(W, rows, .021)
    bevel = shell.modifiers.new("Rolled lip", "BEVEL")
    bevel.width = .005
    bevel.segments = 3
    shell.modifiers.new("Polished edges", "WEIGHTED_NORMAL")


def fridge():
    # Local origin at the centre of the opening. In the kitchen, +X
    # runs along world +Z, +Y goes into the cabinet and +Z points up.
    white, ice, teal = "liner", "frost", "celadon"
    board(white, (0, .437, 0), (.796, .034, 1.088), .008)
    board(white, (0, .28, .566), (.823, .56, .052), .005)
    for side in SIDES:
        board(white, (side*.396, .215, 0), (.012, .43, 1.082), .002)
        # Diffusers behind the front lip. yard.rs supplies the point light.
        board("diffuser", (side*.386, .044, .086), (.01, .026, .868), .004)
    board(ice, (0, .235, .526), (.406, .138, .03), .012)
    board("diffuser", (0, .232, .508), (.354, .094, .01), .004)
    for i in range(-6, 7):
        board("slate", (.021*i, .419, .438), (.009, .004, .042), .001, 1)

    # Three full-width shelves with rolled front edges and cool blue trim.
    for top in (-.313, -.032, .241):
        board(white, (0, .239, top-.007), (.782, .366, .014), .004)
        board(ice, (0, .059, top-.011), (.772, .022, .027), .005)
        for side in SIDES:
            board(ice, (side*.382, .246, top-.022), (.018, .332, .018), .003, 1)

    # Open crisper with a fluted front and a finger pull.
    board(white, (0, .236, -.521), (.724, .34, .032), .009)
    board(ice, (0, .068, -.443), (.744, .032, .172), .012)
    board(ice, (0, .402, -.437), (.728, .018, .158), .004)
    for side in SIDES:
        board(ice, (side*.36, .232, -.44), (.018, .334, .164), .004)
    for i in range(-14, 15):
        board(white, (i*.024, .052, -.466), (.008, .006, .085), .002, 1)
    board(teal, (0, .052, -.389), (.26, .013, .035), .006)
    board(white, (0, .044, -.376), (.282, .035, .016), .006)

    # Gable-top cartons with contrasting folded seams and milk bands.
    for x, y, color in [(-.264, .172, "lapis"), (-.143, .214, "citrus")]:
        board(white, (x, y, -.216), (.098, .098, .194), .004)
        board(color, (x, y, -.235), (.102, .102, .068), .003)
        board(color, (x, y, -.287), (.102, .102, .009), .002, 1)
        verts = [(i*.049, j*r, z) for z, r in [(-.12, .049), (-.077, .003)]
                 for i, j in [(-1, -1), (1, -1), (1, 1), (-1, 1)]]
        mesh(color, verts, bridge(4, 2), .001, 1).location = (x, y, 0)
        board(white, (x, y, -.073), (.099, .009, .015), .002)
    # Chilled lemonade and a pair of tumblers.
    turned("citrus", (.222, .243, -.313), [(0, .055), (.01, .068), (.145, .068),
           (.184, .034), (.217, .034), (.22, .038), (.227, .038)], 24)
    turned(teal, (.222, .243, -.087), [(0, .036), (.012, .036), (.014, .032)], 24)
    for x, y in [(.04, .158), (.104, .254)]:
        turned(ice, (x, y, -.313), [(0, .032), (.111, .044), (.111, .039), (.01, .028)])

    # Glazed bowl with a rolled lip and red and green apples.
    turned(teal, (-.134, .204, -.032), [(0, .071), (.008, .075), (.015, .091),
           (.061, .132), (.09, .143), (.096, .14), (.095, .132), (.02, .065)], 32)
    for x, y, z, color in [(-.185, .164, -.005, "apple"), (-.091, .165, -.005, "granny"),
                           (-.143, .245, -.005, "apple"), (-.14, .185, .069, "apple")]:
        turned(color, (x, y, z), [(0, .015), (.007, .028), (.042, .045),
               (.067, .042), (.079, .028), (.082, .018), (.074, .007)])
        rod("sienna", (x, y, z+.072), (x+.009, y, z+.098), .003)
    # Stacked leftovers and three swing-top bottles.
    for z in (-.032, .047):
        board(ice, (.201, .216, z+.035), (.224, .186, .07), .018)
        board(teal, (.201, .216, z+.074), (.23, .192, .012), .005)
    for i, color in enumerate((teal, teal, "sienna")):
        x = .024+.112*i
        turned(color, (x, .214, .241), [(0, .039), (.009, .045), (.147, .045),
               (.161, .041), (.182, .022), (.22, .019), (.227, .022)], 20)
        turned(white, (x, .214, .303), [(0, .047), (.063, .047)], 20)
        turned("citrus", (x, .214, .466), [(0, .023), (.014, .023)], 16)
    turned(white, (-.211, .216, .241), [(0, .088), (.092, .112), (.099, .112)], 24)
    turned("sienna", (-.211, .216, .338), [(0, .115), (.013, .115), (.016, .105)], 24)


DESIGNS = {
    "fridge": (fridge, (0, .16, 0), (.24, -2.37, .21)),
    "console": (console, (0, 0, .42), (.86, -2.02, .61)),
    "bedside": (bedside, (0, 0, .25), (.79, -1.16, .46)),
    "lowboy": (lowboy, (0, 0, .46), (-1.22, -2.2, .77)),
    "library": (lambda: shelves(0), (0, 0, 1.04), (1.44, -4.18, .56)),
    "west": (lambda: shelves(1, 1.02, True), (0, 0, .56), (-1.12, -2.34, .62)),
    "east0": (lambda: shelves(2), (0, 0, 1.04), (-1.38, -4.18, .57)),
    "east1": (lambda: shelves(3), (0, 0, 1.04), (1.38, -4.18, .57)),
    "south0": (lambda: shelves(4, .85), (0, 0, 1.04), (1.38, -4.18, .57)),
    "south1": (lambda: shelves(5, .85), (0, 0, 1.04), (-1.38, -4.18, .57)),
    "bed": (bed, (0, 0, .485), (2.79, -3.18, 1.87)),
    "desk": (desk, (0, 0, .485), (-1.24, -2.68, 1.34)),
    "chair": (chair, (0, 0, .464), (.93, -1.74, .71)),
}


def textures(out):
    for name, tile in SURFACES.items():
        nodes = bpy.data.materials[name].node_tree
        inputs = nodes.nodes.get("Principled BSDF").inputs

        def sample(suffix=""):
            tex = nodes.nodes.new("ShaderNodeTexImage")
            tex.image = bpy.data.images.load(str(out/(tile+suffix+".png")), check_existing=True)
            if suffix:
                tex.image.colorspace_settings.name = "Non-Color"
            return tex.outputs[0]

        color = sample()
        tint = nodes.nodes.new("ShaderNodeMixRGB")
        tint.blend_type = "MULTIPLY"
        tint.inputs[0].default_value = 1
        tint.inputs[1].default_value = inputs["Base Color"].default_value
        nodes.links.new(color, tint.inputs[2])
        nodes.links.new(tint.outputs[0], inputs["Base Color"])
        if name == "planetarium":
            nodes.links.new(color, inputs["Emission Color"])
        if (out/(tile+"-n.png")).exists():
            normal = nodes.nodes.new("ShaderNodeNormalMap")
            nodes.links.new(sample("-n"), normal.inputs["Color"])
            nodes.links.new(normal.outputs[0], inputs["Normal"])
        if (out/(tile+"-r.png")).exists():
            split = nodes.nodes.new("ShaderNodeSeparateColor")
            nodes.links.new(sample("-r"), split.inputs[0])
            mul = nodes.nodes.new("ShaderNodeMath")
            mul.operation = "MULTIPLY"
            mul.inputs[1].default_value = inputs["Roughness"].default_value
            nodes.links.new(split.outputs[1], mul.inputs[0])
            nodes.links.new(mul.outputs[0], inputs["Roughness"])


def studio(target, offset, file, width=800, samples=5):
    sc = bpy.context.scene
    sc.render.engine = 'CYCLES'
    sc.cycles.samples = samples
    sc.cycles.use_denoising = True
    sc.cycles.max_bounces = 4
    sc.render.threads_mode = 'FIXED'
    sc.render.threads = 4
    sc.render.resolution_percentage = 100
    sc.render.resolution_x = width
    sc.render.resolution_y = width*3//4
    sc.world = bpy.data.worlds.new('Sky')
    sc.world.color = (.36, .4, .45)
    for vec, energy, size, color in [
        ((-2, -2, 3), 260, 2.2, (1, .84, .67)),
        ((2, 1, 2), 180, 1.7, (1, .92, .85)),
    ]:
        bpy.ops.object.light_add(type='AREA', location=Vector(target)+Vector(vec))
        light = bpy.context.object
        light.data.energy = energy
        light.data.color = color
        light.data.size = size
        light.rotation_euler = Vector(vec).to_track_quat('Z', 'Y').to_euler()
    bpy.ops.object.camera_add(location=Vector(target)+Vector(offset))
    sc.camera = bpy.context.object
    sc.camera.data.lens = 52
    sc.camera.rotation_euler = Vector(offset).to_track_quat('Z', 'Y').to_euler()
    sc.render.filepath = str(file)
    bpy.ops.render.render(write_still=True)


def build(out, render=False, pieces=()):
    unknown = set(pieces)-DESIGNS.keys()
    if unknown:
        raise ValueError(f"Unknown furniture {sorted(unknown)}. Choose from {list(DESIGNS)}.")
    for name, (model, target, offset) in DESIGNS.items():
        if pieces and name not in pieces:
            continue
        for obj in list(bpy.context.scene.objects):
            bpy.data.objects.remove(obj, do_unlink=True)
        bpy.data.orphans_purge(do_recursive=True)
        finishes()
        model()
        # Keep transforms and split normals. The packer binds the shared
        # maps by material name, so the glTFs need no duplicate images.
        bpy.ops.export_scene.gltf(filepath=str(out/(name+".gltf")), export_format="GLTF_SEPARATE",
                                  export_apply=True, export_yup=True, export_animations=False)
        if render:
            if name != "fridge":
                textures(out)
                board("paper", (0, 0, -.026), (60, 60, .052), 0)
            studio(target, offset, out/(name+".png"))


if __name__ == "__main__":
    args = sys.argv[sys.argv.index("--")+1:]
    build(Path(args[0]), "--render" in args, [arg for arg in args[1:] if not arg.startswith("--")])
