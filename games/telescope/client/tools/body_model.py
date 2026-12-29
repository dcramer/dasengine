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
    # A 144-texel iris gives mirror rays 36 texels across at mip 2.
    # The two eyes share the unused square below the hair.
    dy, dx = np.mgrid[-160:160, -160:160] + .5
    dy -= 18  # centre the iris in the opening below the lid
    r, a = np.hypot(dx, dy), np.arctan2(dy, dx)
    # Reserve white for the glint. Warm the sclera towards the sockets.
    shade = np.clip((r-84)/58, 0, 1)**2
    eye = [182, 179, 168] - shade[:, :, None]*[69, 94, 94]
    fibre = 10*np.sin(37*a+.18*r) + 7*np.sin(59*a-.08*r) + 5*np.cos(83*a)
    # Keep the upper iris dark under the lid. Let the lower fibres
    # pick up the blue of the window, away from the corneal glint.
    iris = [74, 107, 132] + (fibre+.55*dy)[:, :, None]

    def paint(distance, tint):
        eye[:] += np.clip(.5-distance, 0, 1)[:, :, None] * (tint-eye)

    paint(r-72, [4, 8, 13])
    paint(r-50, iris)
    paint(r-31, [1, 2, 3])
    # The traced lamp term is diffuse. Give the cornea a white reflection
    # at 10:30 as well as its gloss. Centre it on a mip-2 texel and leave
    # ten texels across the core before the mirror pass averages neighbours.
    paint(np.hypot(dx+26, dy+20)-20, [255, 255, 255])
    result.paste(Image.fromarray(np.clip(eye, 0, 255).astype('u1')), (704, 704))
    return result


def convert(source, folder):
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
    relax(scene, array, rig, kept, idle)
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
        # The pupils in the face atlas are at y=1.686, z=.112 in bind.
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


def corneas(scene, part, indices, eye):
    """Share the face atlas and skin weights, but give both eyes their own finish."""
    face = scene['materials'][part['material']]
    gloss = dict(face['pbrMetallicRoughness'], roughnessFactor=.02)
    cornea = len(scene['materials'])
    scene['materials'].append(dict(face, name='cornea', pbrMetallicRoughness=gloss))

    # Slice the original index buffer in place. Reordering faces here would
    # change which edges the importer collapses for the mirror mesh.
    mask = eye[indices.reshape(-1, 3)]
    assert (mask == mask[:, :1]).all(), 'A triangle crosses the eye island. Check the eyeball UV seams.'
    runs = np.flatnonzero(np.diff(mask[:, 0])) + 1
    accessors = scene['accessors']
    source = accessors[part['indices']]
    start = 0
    for end in [*runs.tolist(), len(mask)]:
        material = cornea if mask[start, 0] else part['material']
        offset = source.get('byteOffset', 0) + start * 3 * indices.itemsize
        accessors.append(dict(source, byteOffset=offset, count=(end-start)*3))
        yield dict(part, indices=len(accessors)-1, material=material)
        start = end


def relax(scene, array, rig, joints, idle):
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
                parts.extend(corneas(scene, part, array(part['indices']), eye))
                # Double the previous density over the cornea. Compress
                # only the outer sclera to fit the existing face atlas.
                x, y = 270-u[eye]*1024, v[eye]*1024-955
                radius = np.hypot(x, y)
                scale = 2 + 2*np.minimum(1, 18/np.maximum(radius, 1))
                u[eye] = (864 + x*scale)/1024
                v[eye] = (864 + y*scale)/1024
                for side in (-1, 1):
                    mask = eye & (points[:, 0]*side > 0)
                    pivot = np.array([side*.0339, 1.686, .096])
                    gaze = Rotation.from_euler('xy', [-1.2, 1.8-side*1.4], degrees=True)
                    points[mask] = pivot + gaze.apply(points[mask]-pivot)
                    normals[mask] = gaze.apply(normals[mask])
                # The scan's globe normals point below the shifted pupils.
                # Centre the steeper corneal curvature on the painted iris.
                # About 13 texels/mm at the pole, with an 8 mm radius.
                dx, dy = x*scale, y*scale-18
                cap = np.column_stack((-dx, -dy, np.full_like(dx, 104)))
                cap /= np.linalg.norm(cap, axis=1, keepdims=True)
                blend = np.clip((134-np.hypot(dx, dy))/44, 0, 1)
                normals[eye] += blend[:, None] * (cap-normals[eye])
            else:
                parts.append(part)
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


def mirror_levels(pack):
    """Keep only the close skin and its 40% reduction for rays.

    Pack::take_one registers the first level below 3000 triangles for mirrors,
    or the last available one. The former loses the fingertips and cuffs.
    40% of 29,500 stays under the ray renderer's 12,000 triangle ceiling.
    """
    data = gzip.decompress(pack.read_bytes())
    assert data.startswith(b'DAS1')
    out = bytearray(data[:4])
    pos = 4
    while pos < len(data):
        kind, length = struct.unpack_from('<BI', data, pos)
        pos += 5
        part = data[pos:pos+length]
        pos += length
        if kind == 0:
            # Contents ends in the one shape's array of level errors.
            skins, = struct.unpack_from('<I', part)
            at = 4
            for _ in range(skins):
                at += 4 + struct.unpack_from('<I', part, at)[0]
            assert struct.unpack_from('<II4s', part, at) == (1, 4, b'body')
            at += 12 + 24  # shape count, name and bounds
            assert struct.unpack_from('<I', part, at)[0] >= 2
            part = part[:at] + struct.pack('<I', 2) + part[at+4:at+12]
        elif kind == 2 and struct.unpack_from('<I', part, 4)[0] >= 2:
            continue
        out.extend(struct.pack('<BI', kind, len(part)))
        out.extend(part)
    pack.write_bytes(gzip.compress(out, mtime=0))


if __name__ == '__main__':
    if len(sys.argv) != 2:
        sys.exit('Pass the telescope-simulator public/data directory containing body.glb and moves.*')
    with tempfile.TemporaryDirectory() as scratch:
        folder = Path(scratch)
        convert(Path(sys.argv[1]), folder)
        pack = folder / 'body.pack'
        subprocess.run(['cargo', 'das', 'import', pack, f'size={SIZE}', 'pixels=2250', 'most=29500', f'body={folder}/body.gltf'],
                       cwd=CLIENT.parents[2], check=True)
        mirror_levels(pack)
        if pack.stat().st_size > 4_000_000:
            sys.exit(f'{pack.stat().st_size} bytes exceeds 4 MB. Reduce texture density with pixels=.')
        shutil.copyfile(pack, CLIENT / 'assets' / pack.name)
