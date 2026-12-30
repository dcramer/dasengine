"""Blender 5.2. Run in a scratch scene, see body_model.py for build order."""
from pathlib import Path
from math import cos, sin, pi

import bpy
import numpy as np
from mathutils import Vector


def clear():
    for obj in list(bpy.context.scene.objects):
        bpy.data.objects.remove(obj, do_unlink=True)
    bpy.data.orphans_purge(do_recursive=True)


def project(source, folder):
    """Cast onto the sculpt from outside, keeping the visible layer at folds.

    The source has its own 20 degree presentation turn. Work in mesh space
    (nose +X), in thousandths of the reference height. Allocate half the
    circumference map to the front 114 degrees, with the seam down the back.
    """
    clear()
    folder.mkdir(parents=True, exist_ok=True)
    bpy.ops.import_scene.gltf(filepath=str(source), import_shading='NORMALS')
    obj, = [o for o in bpy.context.scene.objects if o.type == 'MESH']
    mesh = obj.data
    layer = mesh.uv_layers.active.data
    coords = np.empty(len(layer)*2, 'f')
    layer.foreach_get("uv", coords)
    uv = coords.reshape(-1, 3, 2)
    assert len(uv) == len(mesh.polygons), 'Triangulate the reference before projection.'
    image, = [node.image for node in mesh.materials[0].node_tree.nodes
              if node.type == 'TEX_IMAGE' and node.image.colorspace_settings.name == 'sRGB']
    (folder/'albedo.jpg').write_bytes(image.packed_file.data)
    # A radial chart for the crown needs a moving axis under the slouch.
    for name, high, low, height in [('head', 491, -55, 1024), ('collar', -35, -310, 512)]:
        pixels = np.zeros((height, 1024, 3), 'f')
        for j in range(1024):
            a = np.interp(j+.5, [0, 256, 768, 1024], [-pi, -1., 1., pi])
            d = Vector((cos(a), sin(a), 0.))
            for i in range(height):
                y = high + (low-high)*(i+.5)/height
                axis = np.interp(y, [390, 480, 491], [0, -52, -55])
                centre = Vector((axis, 0, y)) * .001
                hit, p, _, index = obj.ray_cast(centre + .55*d, -d, distance=.55)
                if hit:
                    # Barycentric weights from areas in the triangle plane.
                    a0, b, c = (mesh.vertices[k].co - p for k in mesh.polygons[index].vertices)
                    s, t, u = b.cross(c).length, c.cross(a0).length, a0.cross(b).length
                    pixels[i, j, :2] = (s*uv[index, 0]+t*uv[index, 1]+u*uv[index, 2]) / (s+t+u)
                    pixels[i, j, 2] = (p-centre).length*1000
        np.save(folder/(name+'.npy'), pixels)
    clear()


def studio():
    sc = bpy.context.scene
    sc.render.engine = 'CYCLES'
    sc.cycles.device = 'CPU'
    sc.render.threads_mode = 'FIXED'
    sc.render.threads = 4
    sc.cycles.samples = 6
    sc.cycles.max_bounces = 4
    sc.cycles.use_denoising = True
    sc.world = bpy.data.worlds.new('Cloudy dusk')
    sc.world.use_nodes = True
    sc.world.node_tree.nodes['Background'].inputs[0].default_value = (.23, .29, .38, 1)
    sc.render.image_settings.file_format = 'PNG'
    sc.render.resolution_percentage = 100
    sc.view_settings.view_transform = 'AgX'
    sc.view_settings.look = 'AgX - Medium High Contrast'
    for loc, color, power in [((-1.55, -1.9, 3), (1, .85, .73), 135),
                              ((1.5, -1.3, 1.85), (.76, .85, 1), 52),
                              ((.75, 1, 2.7), (.82, .9, 1), 155)]:
        bpy.ops.object.light_add(type='AREA', location=loc)
        obj = bpy.context.object
        obj.data.color = color
        obj.data.energy = power
        obj.data.shape = 'DISK'
        obj.data.size = 1.4
        obj.rotation_euler = (Vector((0, 0, 1.15))-obj.location).to_track_quat('-Z', 'Y').to_euler()
    bpy.ops.object.camera_add()
    sc.camera = bpy.context.object
    return sc


def review(folder, views):
    clear()
    bpy.ops.import_scene.gltf(filepath=str(folder/'body.gltf'), import_shading='NORMALS')
    for obj in bpy.context.scene.objects:
        if obj.type == 'ARMATURE':
            obj.data.pose_position = 'REST'
    sc = studio()
    camera = sc.camera
    camera.data.type = 'ORTHO'
    for name, angle, height, span, w, h in views:
        target = Vector((-.012, -.07 if span < .8 else 0, height))
        camera.location = target + Vector((sin(angle), -cos(angle), .035))*3
        camera.rotation_euler = (target-camera.location).to_track_quat('-Z', 'Y').to_euler()
        camera.data.ortho_scale = span
        sc.render.resolution_x, sc.render.resolution_y = w, h
        sc.render.filepath = str(folder/(name+'.png'))
        bpy.ops.render.render(write_still=True)


VIEWS = [('front', 0, .92, 2, 480, 1080), ('turn', .67, .92, 2, 480, 1080),
         ('back', pi, .92, 2, 480, 1080), ('face', .17, 1.653, .38, 800, 920),
         ('eyes', 0, 1.68, .157, 840, 380)]
