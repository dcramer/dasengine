# /// script
# dependencies = ["numpy==2.4.6", "scipy==1.17.1", "pillow==13.0.0"]
# ///
"""Bake Microsoft Rocketbox Male_Adult_04 (see ../../ROCKETBOX-LICENSE.md).

taskset -c 0-3 uv run --no-project body_model.py /tmp/telescope-ref/public/data
Inputs from telescope-simulator 9ea996b3. See src/game/body.ts and tools/build-moves.py.
"""
import gzip
import json
from dataclasses import dataclass
from io import BytesIO
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import tempfile

import numpy as np
from PIL import Image, ImageFilter
from scipy.spatial import Delaunay
from scipy.spatial.transform import Rotation

SIZE = .885
CLIENT = Path(__file__).resolve().parents[1]


@dataclass
class Skeleton:
    indices: dict
    parent: dict
    rest: dict
    axes: dict


def portrait(picture):
    sharp = picture.filter(ImageFilter.UnsharpMask(3.2, 140, 5))
    pixels = np.array(sharp, dtype=float)
    y, x = np.mgrid[:1024, :1024]
    cheeks = np.exp(-((abs(x-512)-89)/51)**2-((y-342)/46)**2)
    pixels[:, :, :3] += cheeks[:, :, None] * [12, 4, 1]
    # Strengthen the scan's own hair, lid and lip contours at the
    # spatial scale that survives reflection filtering. Leave pores alone.
    u = abs(x-512)
    brow = np.exp(-((u-74)/42)**4-((y-254)/11)**2)
    lid = np.exp(-((u-74)/34)**4-((y-281)/12)**2)
    nose = np.exp(-(u/38)**4-((y-359)/14)**2)
    mouth = np.exp(-(u/55)**4-((y-413)/17)**2)
    low = np.asarray(picture.filter(ImageFilter.GaussianBlur(6)), dtype=float)
    contrast = .58*brow + .72*lid + .54*nose + .62*mouth
    pixels += contrast[:, :, None] * np.clip(pixels-low, -32, 32)

    # Follow the upper lash roots out from each tear duct, fading at
    # both corners. Keep the fold above them and the lower lids soft.
    t = (u-69)/31
    lash = np.clip(1-t*t, 0, 1) * np.exp(-((y-(281+10*t*t+2*t))/2.1)**2)
    pixels[:, :, :3] *= 1-.42*lash[:, :, None]

    result = Image.fromarray(np.clip(pixels, 0, 255).astype('u1'))
    # Both sclerae share the unused square below the hair. The cap
    # replaces the centre of each globe, so leave no painted iris beneath it.
    dy, dx = np.mgrid[-160:160, -160:160] + .5
    # The front rim projects to a radius of 71 texels. Continue the
    # curved lash shadow across the cap and globe, with a soft penumbra
    # over the upper 1.5 mm of the opening. The glint uses no texture.
    r = np.hypot(dx, dy)
    lid = np.clip((.003*dx**2 - 22 - dy)/16, 0, 1)
    lid = lid*lid*(3-2*lid)
    shade = np.clip((r-72)/75, 0, 1)**2
    sclera = [172, 168, 157] - shade[:, :, None]*[54, 76, 77]
    # Let warm inner fibres show through the blue-grey iris. Feather
    # the value at its outer ring while retaining the dark limbal edge.
    angle = np.arctan2(dy, dx)
    grain = 6*np.sin(43*angle + .11*r) + 4*np.cos(71*angle - .14*r)
    inner = np.clip((46-r)/16, 0, 1)
    iris = [217, 221, 221] + inner[:, :, None]*[31, 14, -4] + grain[:, :, None]
    fade = np.clip((r-45)/12, 0, 1)[:, :, None]
    eye = (iris*(1-fade) + sclera*fade) * (1-.22*lid[:, :, None])
    result.paste(Image.fromarray(np.clip(eye, 0, 255).astype('u1')), (704, 704))
    return result


def convert(source, folder, for_rays=False):
    glb = (source / 'body.glb').read_bytes()
    length, = struct.unpack_from('<I', glb, 12)
    scene = json.loads(glb[20:20+length])
    data = bytearray(glb[28+length:])
    views, accessors = scene['bufferViews'], scene['accessors']

    def array(index):
        a = accessors[index]
        view = views[a['bufferView']]
        dtype = {5121: 'u1', 5123: '<u2', 5126: '<f4'}[a['componentType']]
        width = {'SCALAR': 1, 'VEC2': 2, 'VEC3': 3, 'VEC4': 4, 'MAT4': 16}[a['type']]
        offset = view['byteOffset'] + a.get('byteOffset', 0)
        return np.frombuffer(data, dtype, a['count'] * width, offset).reshape(-1, width)

    # Expand WebP for the importer, retaining the opacity atlas for the hair.
    del scene['extensionsRequired'], scene['extensionsUsed']
    for texture in scene['textures']:
        texture['source'] = texture.pop('extensions')['EXT_texture_webp']['source']
    for i, image in enumerate(scene['images']):
        view = views[image.pop('bufferView')]
        start = view['byteOffset']
        image['uri'] = f'{i}.png'
        image['mimeType'] = 'image/png'
        picture = Image.open(BytesIO(data[start:start+view['byteLength']]))
        if i == 2:
            picture = portrait(picture)
        if i == 3:
            strands = picture.convert('RGB').filter(ImageFilter.UnsharpMask(1.4, 95, 3))
            strands.putalpha(picture.getchannel('A'))
            picture = strands
        picture.save(folder / image['uri'])
    hair = scene['materials'][2]
    hair['alphaMode'] = 'MASK'
    # Duplicating the hair cards on every level prevents the importer from converging.
    hair['doubleSided'] = False
    hair['pbrMetallicRoughness']['roughnessFactor'] = .91
    hair['pbrMetallicRoughness']['baseColorFactor'] = [(v / 255)**2.2 for v in (75, 62, 53)] + [1]

    skin = scene['skins'][0]
    nodes = scene['nodes']
    names = {i: nodes[i]['name'].removeprefix('Bip01 ').replace(' ', '') for i in skin['joints']}
    parent = {names[child]: name for i, name in names.items() for child in nodes[i].get('children', [])}
    bind = array(skin['inverseBindMatrices'])
    matrices = np.linalg.inv(bind.astype(float).reshape(-1, 4, 4).transpose(0, 2, 1))
    rest = {names[i]: m[:3, 3] for i, m in zip(skin['joints'], matrices)}
    axes = {names[i]: Rotation.from_matrix(m[:3, :3]) for i, m in zip(skin['joints'], matrices)}
    indices = {name: i for i, name in names.items()}
    joints = list(indices)
    for i, name in names.items():
        nodes[i]['name'] = 'Bip01_' + name

    body = scene['meshes'][0]['primitives'][0]['attributes']
    points, uv, bones, weights = [array(body[k]) for k in ('POSITION', 'TEXCOORD_0', 'JOINTS_0', 'WEIGHTS_0')]
    tuck(points, uv, bones, weights, joints, rest)

    # UpTwist sits exactly on its parent and never moves independently in
    # these recordings. Keep its skin attached to that same pivot.
    keep = [i for i, name in enumerate(joints) if not name.endswith('UpTwist')]
    kept = [joints[i] for i in keep]
    remap = np.array([kept.index(n if n in kept else parent[n]) for n in joints])
    for mesh in scene['meshes']:
        for part in mesh['primitives']:
            ids = array(part['attributes']['JOINTS_0'])
            ids[:] = remap[ids]
            w = array(part['attributes']['WEIGHTS_0'])
            for k in range(1, 4):
                for earlier in range(k):
                    same = (ids[:, earlier] == ids[:, k]) & (w[:, k] > 0)
                    w[same, earlier] += w[same, k]
                    w[same, k] = 0
                    ids[same, k] = 0
    skin['joints'] = [indices[n] for n in kept]
    bind[:len(keep)] = bind[keep]
    accessors[skin['inverseBindMatrices']]['count'] = len(keep)

    scene['buffers'][0]['uri'] = 'model.bin'
    rig = Skeleton(indices, parent, rest, axes)
    soles = {}
    for side, sign in [('L', 1), ('R', -1)]:
        sole = (points[:, 1] < .04) & (points[:, 0]*sign > 0)
        # Only the foot and toe influence the lowest 4 cm of each boot.
        soles[side] = {}
        for n in (side+'Foot', side+'Toe0'):
            w = (weights[sole] * (bones[sole] == kept.index(n))).sum(axis=1)
            soles[side][n] = (points[sole] - rest[n], w)
    idle = animate(source, folder, scene, rig, soles)
    relax(scene, array, rig, kept, idle, folder, for_rays)
    (folder / 'model.bin').write_bytes(data)
    (folder / 'body.gltf').write_text(json.dumps(scene, allow_nan=False))


def animate(source, folder, scene, rig, soles):
    indices, parent, rest, axes = rig.indices, rig.parent, rig.rest, rig.axes
    nodes, views, accessors = scene['nodes'], scene['bufferViews'], scene['accessors']
    moves = json.loads((source / 'moves.json').read_text())
    rows = np.fromfile(source / 'moves.bin', '<i2').reshape(-1, 3 + 4*len(moves['bones']))
    # Write animation arrays separately so the source buffer views stay valid.
    tracks = bytearray()

    def floats(values, kind):
        block = np.asarray(values, dtype='<f4').tobytes()
        views.append(dict(buffer=1, byteOffset=len(tracks), byteLength=len(block)))
        tracks.extend(block)
        a = dict(bufferView=len(views)-1, componentType=5126, count=len(values), type=kind)
        if kind == 'SCALAR':
            a.update(min=[0], max=[float(values[-1])])
        accessors.append(a)
        return len(accessors)-1

    scene['animations'] = []
    for name in ('idle', 'walk', 'run', 'crouch'):
        clip = moves['clips'][name]
        start, count = clip['from'], clip['frames']
        frames = rows[start:start+count]
        times = floats(np.arange(count+1) / moves['fps'], 'SCALAR')
        channels, samplers = [], []
        scene['animations'].append(dict(name=name, channels=channels, samplers=samplers))

        def track(bone, path, values):
            target = dict(node=indices[bone], path=path)
            channels.append(dict(sampler=len(samplers), target=target))
            loop = np.concatenate([values, values[:1]])
            samplers.append(dict(input=times, output=floats(loop, 'VEC4' if path == 'rotation' else 'VEC3')))

        # Recorded quaternions are world-space deltas from bind. glTF wants
        # absolute local rotations. The importer itself turns +Z into -Z.
        turns = {n: Rotation.from_quat(frames[:, 3+4*i:7+4*i]) for i, n in enumerate(moves['bones'])}
        turns['Head'] = Rotation.identity(count)  # look straight along the player's yaw
        if name == 'idle':
            # Small, periodic changes in attention. Start at identity so
            # rebinding the idle pose leaves the eye and hair anchors intact.
            phase = np.arange(count) * (2*np.pi/count)
            look = np.column_stack((.38*np.sin(2*phase), .95*np.sin(phase)-.28*np.sin(3*phase),
                                    .64*np.sin(phase)))
            turns['Head'] = Rotation.from_euler('xyz', look, degrees=True)
            # The take swivels the neck under the fixed gaze. A mirror skins
            # a whole triangle on one joint, so that counter-rotation opens
            # cracks below the beard. Let the collar and neck sway together
            # with the moving spine, preserving the first frame's orientation.
            for bone in ('Spine2', 'Neck'):
                turns[bone] = Rotation.from_quat(np.tile(turns[bone][0].as_quat(), (count, 1)))
            # World-space deltas, +Z forward. Drop the relaxed shoulder
            # slightly more, elbows back, forearms forward and in. Carry the
            # wrist rotation through all digits so the recorded curl survives.
            for side, sign in [('L', 1), ('R', -1)]:
                drop = -5 if sign > 0 else 2
                bend = -8 if sign > 0 else -13
                for n in turns:
                    if n == side+'Clavicle':
                        angles = [0, 0, drop]
                    elif n == side+'UpperArm':
                        angles = [6, 0, sign*1.5]
                    elif n == side+'Forearm':
                        angles = [bend, 0, -sign*5]
                    elif n == side+'Hand' or n.startswith(side+'Finger'):
                        angles = [bend*.48, -sign*8, -sign*4]
                    else:
                        continue
                    turns[n] = Rotation.from_euler('xyz', angles, degrees=True) * turns[n]
            idle = {n: turn[0] for n, turn in turns.items()}
        at = {'Pelvis': frames[:, :3] / 10000}
        for n, turn in turns.items():
            local = turn * axes[n]
            if n in parent:
                p = parent[n]
                at[n] = at[p] + turns[p].apply(rest[n] - rest[p])
                local = (turns[p] * axes[p]).inv() * local
            track(n, 'rotation', local.as_quat())

        # Use the weighted soles, not the ankle pivots. Retain airborne
        # frames of a run. For stationary takes settle both boots.
        floors = {}
        for side, boot in soles.items():
            heights = sum((turns[n].as_matrix()[:, 1] @ offsets.T + at[n][:, 1:2]) * w
                          for n, (offsets, w) in boot.items())
            floors[side] = heights.min(axis=1)
        floor = np.minimum(floors['L'], floors['R'])
        if name == 'run':
            floor = np.minimum(floor, 0.)
        # The globe poles are at y=1.686, z=.112 in bind.
        # Centre their mean over the spot, keeping the recording's natural bob.
        eyes = at['Head'] + ([0, 1.686, .112] - rest['Head'])
        lift = (.86 if name == 'crouch' else 1.54) / SIZE - (eyes[:, 1] - floor).mean()
        root = at['Pelvis'].copy()
        root[:, [0, 2]] -= eyes[:, [0, 2]].mean(axis=0)
        root[:, 1] += lift - floor
        track('Pelvis', 'translation', root)

        # Share the height adjustment between thighs and shins so the
        # soles stay put and the jacket and collar stay together.
        for side, y in floors.items():
            shift = np.zeros_like(root)
            shift[:, 1] = -lift if clip['speed'] else floor - y - lift
            for n in (side+'Calf', side+'Foot'):
                p = parent[n]
                local = (turns[p] * axes[p]).inv().apply(shift / 2)
                track(n, 'translation', nodes[indices[n]]['translation'] + local)

    scene['buffers'].append(dict(uri='clips.bin', byteLength=len(tracks)))
    (folder / 'clips.bin').write_bytes(tracks)
    return idle


def iris_layout(segments, for_rays):
    # Work in finished millimetres. The glTF importer turns +X to -X,
    # so the offset glint lands to the left of the pupil in the mirror.
    angle = (np.arange(segments)+.5) * (2*np.pi/segments) - np.pi
    circle = np.column_stack((np.cos(angle), np.sin(angle)))
    glint, radius, spread = np.array([2.24, 2.24]), .8, .8
    outer, limbus, iris, pupil = 7.5, 6.1, 4.95, 3.05
    glint_angle = angle
    if for_rays:
        # The vanity scatters rays by up to 1.86 mm at 1.06 m. Only the
        # dim rim should cross the pupil, even before mirror filtering.
        glint, radius, spread = np.array([4.75, 1.05]), 1.80, 2.43
        assert np.linalg.norm(glint) - radius > pupil, 'Move the bright core clear of the pupil.'
        # Budget the two glint rings together. Extra protected edges here
        # cost the reducer an upper lid vertex and hide the right glint.
        glint_angle = np.arange(16) * (2*np.pi/16) + np.pi/16

    # Cut the glint through the rings it crosses. Triangulate as a single
    # surface so the white dot has no gap or depth conflict at any angle.
    xy = np.vstack((outer*circle, limbus*circle, iris*circle, pupil*circle, [0, .7]))
    assert np.linalg.norm(glint) + spread + .09 < outer, 'Move the glint inside the sclera seam.'
    xy = xy[np.linalg.norm(xy-glint, axis=1) > spread+.09]
    rim = np.column_stack((np.cos(glint_angle), np.sin(glint_angle)))
    rim_start = len(xy)
    if for_rays:
        xy = np.vstack((xy, glint + spread*rim))
    core_start = len(xy)
    xy = np.vstack((xy, glint + radius*rim, glint))
    triangles = Delaunay(xy).simplices
    centres = xy[triangles].mean(axis=1)
    distance = np.linalg.norm(centres, axis=1)
    reflection = (triangles >= rim_start).all(axis=1)
    core = (triangles >= core_start).all(axis=1)
    band = np.select([core, reflection, distance < pupil, distance < iris, distance < limbus],
                     ['catchlight', 'fringe', 'pupil', 'iris', 'limbus'], default='sclera')
    centres[reflection] -= glint
    theta = np.arctan2(centres[:, 1], centres[:, 0])
    start = np.where(reflection, glint_angle[0], angle[0])
    count = np.where(reflection, len(glint_angle), segments)
    fibre = np.floor((theta-start)*count/(2*np.pi)).astype(int) % 2
    return xy, triangles, band, fibre


def corneas(scene, part, indices, eye, points, normals, head, folder, for_rays):
    """Keep the textured sclera and replace its front fan with a skinned cap."""
    face = scene['materials'][part['material']]
    gloss = dict(face['pbrMetallicRoughness'], roughnessFactor=.24)
    cornea = len(scene['materials'])
    scene['materials'].append(dict(face, name='cornea', pbrMetallicRoughness=gloss))

    face_triangles = indices.reshape(-1, 3)
    mask = eye[face_triangles]
    assert (mask == mask[:, :1]).all(), 'A triangle crosses the eye island. Check the eyeball UV seams.'
    materials = np.where(mask[:, 0], cornea, part['material'])

    segments = 18
    xy, triangles, band, fibre = iris_layout(segments, for_rays)
    x, y = xy.T
    height = y - 1.4  # centre the iris in the opening below the lid
    middle = points[eye, 0].mean()
    caps = []
    for side in (-1, 1):
        # Each globe ends in an 18-triangle fan. Replace it right up to
        # the shared rim so there is no second surface behind the pupil.
        candidates = np.flatnonzero(eye & ((points[:, 0]-middle)*side > 0))
        pole = candidates[points[candidates, 2].argmax()]
        fan = (face_triangles == pole).any(axis=1)
        materials[fan] = -1
        rim = np.setdiff1d(face_triangles[fan], pole)
        assert len(rim) == segments, 'Check the Rocketbox eye fan before fitting the iris.'
        delta = points[rim] - points[pole]
        rim = rim[np.argsort(np.arctan2(delta[:, 1], delta[:, 0]))]
        # Fit the scan's 15 mm globe and outward slope. Raise the pole
        # 0.45 mm and use an 8 mm corneal radius for the glossy normals.
        depth = .45 - (x*x + height*height)/30 - side*.104*x
        gaze = eye_turn(side)
        cap = points[pole] + gaze.apply(np.column_stack((x, height, depth))) / (1000*SIZE)
        facing = gaze.apply(np.column_stack((x, y, np.full_like(x, 8))))
        facing /= np.linalg.norm(facing, axis=1, keepdims=True)
        points[rim], normals[rim] = cap[:segments], facing[:segments]
        caps.append((cap, facing))

    # Keep the remaining face and sclera triangles in source order.
    runs = np.flatnonzero(np.diff(materials)) + 1
    accessors = scene['accessors']
    source = accessors[part['indices']]
    start = 0
    for end in [*runs.tolist(), len(materials)]:
        material = int(materials[start])
        if material < 0:
            start = end
            continue
        offset = source.get('byteOffset', 0) + start * 3 * indices.itemsize
        accessors.append(dict(source, byteOffset=offset, count=(end-start)*3))
        yield dict(part, indices=len(accessors)-1, material=material)
        start = end

    texture = gloss['baseColorTexture']
    yield from iris_mesh(scene, folder, head, caps, triangles, band, fibre, xy, texture)


def iris_mesh(scene, folder, head, caps, triangles, band, fibre, xy, texture):
    # Alternate adjacent radial fibres. The material seams also keep the
    # reducer from collapsing the concentric rings in the mirror level.
    white = [(255, 255, 255), (254, 254, 254)]
    bands = [
        ('limbus', [(31, 43, 52), (40, 55, 64)]),
        ('iris', [(87, 125, 149), (107, 146, 167)]),
        ('pupil', [(0, 0, 0), (1, 1, 2)]),
        ('catchlight', white),
        ('sclera', [(247, 247, 247), (250, 250, 250)]),
    ]
    if 'fringe' in band:
        bands.append(('fringe', white))
    buffer = bytearray()
    accessors = scene['accessors']
    scene['extensionsUsed'] = ['KHR_materials_emissive_strength']

    def attribute(values, kind, component=5126):
        block = np.asarray(values, dtype='<f4' if component == 5126 else '<u2').tobytes()
        views = scene['bufferViews']
        views.append(dict(buffer=len(scene['buffers']), byteOffset=len(buffer), byteLength=len(block)))
        buffer.extend(block)
        a = dict(bufferView=len(views)-1, componentType=component, count=len(values), type=kind)
        if kind == 'VEC3':
            a.update(min=values.min(axis=0).tolist(), max=values.max(axis=0).tolist())
        accessors.append(a)
        return len(accessors)-1

    xyz, facing = (np.vstack(pair) for pair in zip(*caps))
    attrs = dict(POSITION=attribute(xyz, 'VEC3'), NORMAL=attribute(facing, 'VEC3'),
                 JOINTS_0=attribute(np.tile([head, 0, 0, 0], (len(xyz), 1)), 'VEC4', 5123),
                 WEIGHTS_0=attribute(np.tile([1, 0, 0, 0], (len(xyz), 1)), 'VEC4'))

    uv = (864 + xy * [9.45, -9.45])/1024
    shaded = dict(attrs, TEXCOORD_0=attribute(np.tile(uv, (2, 1)), 'VEC2'))

    def surface(name, color, order, strength=0):
        pbr = dict(baseColorFactor=[(v/255)**2.2 for v in color]+[1], metallicFactor=0, roughnessFactor=.02)
        tint = name.startswith(('limbus', 'iris', 'sclera'))
        if tint:
            pbr.update(baseColorTexture=texture, roughnessFactor=.24)
        material = dict(name=name, pbrMetallicRoughness=pbr)
        if strength:
            material.update(emissiveFactor=[1, 1, 1],
                            extensions=dict(KHR_materials_emissive_strength=dict(emissiveStrength=strength)))
        scene['materials'].append(material)
        both = np.concatenate((order, order + len(xyz)//2))
        return dict(attributes=shaded if tint else attrs, indices=attribute(both, 'SCALAR', 5123),
                    material=len(scene['materials'])-1)

    # The importer packs strengths from 0 to 8 into one byte for rays.
    strength = {'catchlight': 8, 'fringe': 1.25}
    for name, colors in bands:
        for k, color in enumerate(colors):
            order = triangles[(band == name) & (fibre == k)].ravel()
            yield surface(name+str(k), color, order, strength=strength.get(name, 0))
    scene['buffers'].append(dict(uri='eyes.bin', byteLength=len(buffer)))
    (folder / 'eyes.bin').write_bytes(buffer)


def eye_turn(side):
    return Rotation.from_euler('xy', [-1.2, 1.8-side*1.4], degrees=True)


def relax(scene, array, rig, joints, idle, folder, for_rays):
    # Mirror rays attach each triangle to just one bone. Starting the arms
    # at rest by the sides keeps the shoulder seams together in reflection.
    # Rebind to the new rest pose. The recorded local tracks stay unchanged.
    nodes = scene['nodes']
    bind = array(scene['skins'][0]['inverseBindMatrices'])
    posed = {}
    transforms = []
    for i, n in enumerate(joints):
        old = rig.rest[n]
        parent = rig.parent.get(n)
        if parent:
            idle.setdefault(n, idle[parent])  # unrecorded twist joints
            posed[n] = posed[parent] + idle[parent].apply(old - rig.rest[parent])
        else:
            posed[n] = old
        turn = idle[n] * rig.axes[n]
        local = (idle[parent] * rig.axes[parent]).inv() * turn if parent else turn
        nodes[rig.indices[n]]['rotation'] = local.as_quat().tolist()
        matrix = np.eye(4)
        matrix[:3, :3] = turn.as_matrix()
        matrix[:3, 3] = posed[n]
        transforms.append(matrix @ bind[i].reshape(4, 4).T)
        bind[i] = np.linalg.inv(matrix).T.ravel()

    for mesh in scene['meshes']:
        parts = []
        for part in mesh['primitives']:
            attr = part['attributes']
            indices = array(attr['JOINTS_0'])
            weights = array(attr['WEIGHTS_0'])
            skin = np.einsum('ij,ijkl->ikl', weights, np.array(transforms)[indices])
            points = array(attr['POSITION'])
            normals = array(attr['NORMAL'])
            if part['material'] == 1:
                # Feather a mild smile into the cheeks and lift one brow.
                u, v = array(attr['TEXCOORD_0']).T
                corner = np.exp(-((abs(u-.5)-.049)/.025)**2-((v-.404)/.026)**2)
                brow = np.exp(-((u-.56)/.045)**2-((v-.246)/.018)**2)
                lid = np.exp(-((abs(u-.5)-.065)/.025)**2-((v-.274)/.009)**2)
                points[:, 1] += .0034*corner + .0019*brow - .0008*lid
                # Both eyeballs share a mirrored island. Orient their window
                # reflections alike, then turn the corneas slightly inward
                # toward the viewer and a fraction to the observer's left.
                eye = (v > .86) & (u > .20) & (u < .33) & (points[:, 1] > 1.66)
                # Compress the outer sclera to fit the existing face atlas.
                x, y = 270-u[eye]*1024, v[eye]*1024-955
                radius = np.hypot(x, y)
                scale = 2 + 2*np.minimum(1, 18/np.maximum(radius, 1))
                u[eye] = (864 + x*scale)/1024
                v[eye] = (864 + y*scale)/1024
                for side in (-1, 1):
                    mask = eye & (points[:, 0]*side > 0)
                    pivot = np.array([side*.0339, 1.686, .096])
                    gaze = eye_turn(side)
                    points[mask] = pivot + gaze.apply(points[mask]-pivot)
                    normals[mask] = gaze.apply(normals[mask])
            # The original hair rises 16.1 cm above the pupils. Keep it
            # under 1.70 m even at the top of the running stride. Blend
            # into a 25% reduction above the brows on scalp and hair alike.
            above = np.maximum(points[:, 1] - 1.715, 0.)
            blend = np.minimum(above / .04, 1.)
            points[:, 1] -= .25 * blend * (above - .02 * blend)
            normals[:, 1] /= 1 - .25 * blend
            points[:] = np.einsum('ijk,ik->ij', skin[:, :3, :3], points) + skin[:, :3, 3]
            normals[:] = np.einsum('ijk,ik->ij', skin[:, :3, :3], normals)
            normals[:] /= np.linalg.norm(normals, axis=1, keepdims=True)
            if part['material'] == 1:
                parts.extend(corneas(scene, part, array(part['indices']), eye, points, normals,
                                     joints.index('Head'), folder, for_rays))
            else:
                parts.append(part)
            scene['accessors'][attr['POSITION']].update(min=points.min(axis=0).tolist(),
                                                        max=points.max(axis=0).tolist())
        mesh['primitives'] = parts


def tuck(points, uv, bones, weights, joints, rest):
    """Taper the jacket at each wrist without touching the palm UV island."""
    def ease(t):
        t = np.clip(t, 0., 1.)
        return t*t*(3-2*t)

    for side in 'LR':
        hand = rest[side+'Hand']
        axis = rest[side+'Forearm'] - hand
        axis /= np.linalg.norm(axis)
        t = (points - hand) @ axis
        offset = points - hand - np.outer(t, axis)
        radius = np.linalg.norm(offset, axis=1)
        sleeve = (radius < .11) & (t > -.039) & (t < .23) & (uv[:, 1] <= .83)
        tip = sleeve & (t < .055)
        bones[tip] = [joints.index(side+'ForeTwist1'), 0, 0, 0]
        weights[tip] = [1, 0, 0, 0]
        # Keep the folds distinct. Clamping the whole hem to one radius
        # and depth would lay the inside and outside on top of each other.
        taper = .13 * (1-ease((t-.15)/.08)) + .16 * (1-ease((t-.038)/.029))
        points[sleeve] -= offset[sleeve] * taper[sleeve, None]


def chunks(pack):
    data = gzip.decompress(pack.read_bytes())
    assert data.startswith(b'DAS1')
    pos = 4
    while pos < len(data):
        kind, length = struct.unpack_from('<BI', data, pos)
        pos += 5
        yield kind, data[pos:pos+length]
        pos += length


def mirror_levels(pack, mirror):
    """Keep only the close skin and its 40% reduction for rays.

    Pack::take_one registers the first level below 3000 triangles for mirrors,
    or the last available one. The former loses the fingertips and cuffs.
    40% of 29,500 stays under the ray renderer's 12,000 triangle ceiling.
    """
    reflected = chunks(mirror)
    _, header = next(reflected)
    fallback = next(part for kind, part in reflected
                    if kind == 2 and struct.unpack_from('<I', part, 4)[0] == 1)
    out = bytearray(b'DAS1')
    for kind, part in chunks(pack):
        if kind == 0:
            # Contents ends in the one shape's array of level errors.
            skins, = struct.unpack_from('<I', part)
            at = 4
            for _ in range(skins):
                at += 4 + struct.unpack_from('<I', part, at)[0]
            assert struct.unpack_from('<II4s', part, at) == (1, 4, b'body')
            at += 12 + 24  # shape count, name and bounds
            assert struct.unpack_from('<I', part, at)[0] >= 2
            assert header[:at] == part[:at], 'Check that both imports have the same skins and bounds.'
            # Keep each level's own simplification error.
            part = part[:at] + struct.pack('<I', 2) + part[at+4:at+8] + header[at+8:at+12]
        elif kind == 2:
            level, = struct.unpack_from('<I', part, 4)
            if level >= 2:
                continue
            if level == 1:
                part = fallback
        out.extend(struct.pack('<BI', kind, len(part)))
        out.extend(part)
    pack.write_bytes(gzip.compress(out, mtime=0))


if __name__ == '__main__':
    if len(sys.argv) != 2:
        sys.exit('Pass the telescope-simulator public/data directory containing body.glb and moves.*')
    with tempfile.TemporaryDirectory() as scratch:
        folder = Path(scratch)
        pack, mirror = folder / 'body.pack', folder / 'mirror.pack'
        for target in (pack, mirror):
            convert(Path(sys.argv[1]), folder, for_rays=target == mirror)
            subprocess.run(['cargo', 'das', 'import', target, f'size={SIZE}', 'pixels=2250',
                            'most=29500', f'body={folder}/body.gltf'], cwd=CLIENT.parents[2], check=True)
        mirror_levels(pack, mirror)
        if pack.stat().st_size > 4_000_000:
            sys.exit(f'{pack.stat().st_size} bytes exceeds 4 MB. Reduce texture density with pixels=.')
        shutil.copyfile(pack, CLIENT / 'assets' / pack.name)
