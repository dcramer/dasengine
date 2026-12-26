"""Turn the 9 mm planetary eyepiece in Blender 5.2. After gear.py, run:

  taskset -c 0-3 blender -b --factory-startup -t 4 --python-exit-code 1 -P games/telescope/client/tools/eyepiece9.py -- "$OUT"
  taskset -c 0-3 cargo das import games/telescope/client/assets/gear.pack "$OUT"/{dobBase,dobBase_ra,dob,finder850,e32,e9}.glb

Dimensions below are in mm from the focuser shoulder. Blender +Z becomes
glTF +Y. The aisle is on the -X side of the open case.
"""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

import bpy


def finish(name, rgb, roughness, metal=0):
    mat = bpy.data.materials.new(name)
    inputs = mat.node_tree.nodes["Principled BSDF"].inputs
    inputs["Base Color"].default_value = (*rgb, 1)
    inputs["Roughness"].default_value = roughness
    inputs["Metallic"].default_value = metal
    return mat


def barrel():
    black = finish("Satin anodized", (.028, .033, .041), .32, .62)
    chrome = finish("Brushed chrome", (.69, .73, .77), .265, .92)
    brass = finish("Champagne brass", (.87, .59, .27), .27, .84)
    rubber = finish("Rubber", (.016, .019, .024), .73)
    baffle = finish("Black flock", (.006, .008, .01), .92)
    green = finish("Multicoat", (.021, .139, .103), .085, .44)
    violet = finish("Edge reflection", (.108, .032, .098), .115, .48)
    # Trace one continuous section from the field glass out to the lip,
    # up the barrel and back down inside the folded rubber eyecup.
    section = [
        (green, [(0, -17), (4, -16.7), (8, -15.9)]),
        (baffle, [(8, -18), (13.9, -18), (13.9, -26.1)]),
        (chrome, [(14.3, -26.5), (15.35, -26.5), (15.875, -25.975),
                  (15.875, -14), (15.25, -12.3), (15.25, -6.5),
                  (15.875, -5.875), (15.875, 0)]),
        (black, [(17.45, 0), (18, .55), (18, 2), (17.75, 2.25)]),
        (brass, [(17.75, 3.4)]),
        (black, [(18, 3.65), (18, 16), (17.7, 16.3)]),
        (rubber, [(18.15, 16.75), (18.15, 17.75), (18.15, 30.75),
                  (18.15, 31.75), (17.7, 32.2)]),
        (black, [(17.95, 32.45), (17.95, 34.3), (17.6, 34.65), (16.5, 34.65)]),
        (brass, [(16.5, 35.05)]),
        (black, [(16.5, 36.5)]),
        (rubber, [(17.2, 37.2), (17.2, 39), (16.5, 39.7), (16.5, 41),
                  (17.6, 43.8), (17.6, 45.4), (17.3, 46.05), (16.6, 46.4),
                  (15.65, 46.4), (15, 46), (14.8, 45.4), (14.8, 40.8)]),
        (black, [(13.8, 40), (9, 40), (8, 39), (8, 38.5)]),
        (baffle, [(6.5, 38.5), (6.5, 37.8)]),
        (violet, [(5.8, 38.05)]),
        (green, [(4, 38.47), (2, 38.73), (0, 38.82)]),
    ]
    mesh = bpy.data.meshes.new("e9")
    points, faces, finishes = [], [], []
    sides = 64

    def vertex(radius, height, i):
        a = tau*i/sides
        points.append((radius*cos(a)*.001, radius*sin(a)*.001, height*.001))
        return len(points)-1

    def ring(radius, height):
        if not radius:
            return [vertex(0, height, 0)]*sides
        return [vertex(radius, height, i) for i in range(sides)]

    previous = None
    for mat, profile in section:
        if mat.name not in mesh.materials:
            mesh.materials.append(mat)
        for radius, height in profile:
            # Raised pyramidal facets, with the valleys at the sleeve radius.
            knurl = height == 30.75
            rows = 8 if knurl else 1
            for row in range(rows):
                z = height - (rows-1-row)*13/rows
                current = ring(radius, z)
                if previous and height != 16:  # lettering() fills the label land
                    for i in range(sides):
                        quad = (previous[i-1], previous[i], current[i], current[i-1])
                        if knurl:
                            tip = vertex(18.5, z-6.5/rows, i-.5)
                            faces.extend((quad[j-1], quad[j], tip) for j in range(4))
                        else:
                            faces.append(tuple(dict.fromkeys(quad)))
                    finishes.extend([(mesh.materials.find(mat.name), not knurl)]*(len(faces)-len(finishes)))
                previous = current
    mesh.from_pydata(points, [], faces)
    for poly, (index, smooth) in zip(mesh.polygons, finishes):
        poly.material_index = index
        poly.use_smooth = smooth
    mesh.set_sharp_from_angle(angle=.55)
    obj = bpy.data.objects.new("e9", mesh)
    bpy.context.collection.objects.link(obj)
    return black


def lettering(black):
    # Tessellate the enamel and its background together, so even at grazing
    # angles the strokes cannot float above or disappear into the barrel.
    import bmesh
    from mathutils import Vector
    from mathutils.geometry import delaunay_2d_cdt

    label = bpy.data.curves.new("9 mm", "FONT")
    label.font = bpy.data.fonts.load("/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf")
    label.body, label.size = "9 mm", 9
    label.align_x = label.align_y = 'CENTER'
    label.resolution_u = 5
    obj = bpy.data.objects.new("9 mm", label)
    bpy.context.collection.objects.link(obj)
    bpy.context.view_layer.objects.active = obj
    obj.select_set(True)
    bpy.ops.object.convert(target="MESH")
    data = obj.data
    data.materials.append(black)
    data.materials.append(finish("Ivory enamel", (.96, .94, .83), .39))

    radius = 18
    step = pi*radius/32
    points = [Vector((v.co.x, v.co.y+10)) for v in data.vertices]
    glyphs = [list(p.vertices) for p in data.polygons]
    points.extend(Vector((i*step, y)) for i in range(-16, 17) for y in (3.65, 16))
    verts, _, faces, _, _, sources = delaunay_2d_cdt(points, [], glyphs, 0, .00001)
    mesh = bmesh.new()
    flat = [mesh.verts.new((p.x, p.y, 0)) for p in verts]
    for face, source in zip(faces, sources):
        poly = mesh.faces.new([flat[i] for i in face])
        poly.material_index = int(bool(source))
        poly.smooth = True
    # Split along the same meridians as the turned body before bending.
    for i in range(-15, 16):
        bmesh.ops.bisect_plane(mesh, geom=list(mesh.edges)+list(mesh.faces),
                               plane_co=(i*step, 0, 0), plane_no=(1, 0, 0), dist=.00001)
    for vertex in mesh.verts:
        x, y, _ = vertex.co
        a = x/radius
        vertex.co = (.018*cos(a), .018*sin(a), y*.001)
    mesh.normal_update()
    mesh.to_mesh(data)
    mesh.free()
    opposite = obj.copy()
    opposite.rotation_euler.z = pi
    bpy.context.collection.objects.link(opposite)


bpy.ops.object.select_all(action="SELECT")
bpy.ops.object.delete()
lettering(barrel())
out = Path(sys.argv[sys.argv.index("--")+1]).resolve()
bpy.ops.export_scene.gltf(filepath=str(out/"e9.glb"), export_format='GLB', export_animations=False)
