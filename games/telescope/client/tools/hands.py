"""Author and pack the first-person grips.

Open a scratch copy of tools/hands/Arms.blend from telescope-simulator
63e4c03 with its neighbouring Python scripts and actions.json in Blender 5.2.
In the console, run runpy.run_path('/path/to/hands.py')['author']('/tmp/export')
after importing runpy. Then run taskset -c 0-3 python3 hands.py /tmp/export from the shell.
"""
import json
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import tempfile

client = Path(__file__).resolve().parents[1]
root = client.parents[2]
parts = ['dob', 'finder850', 'e32']
moves = ['reach', 'take', 'carry', 'put']
clips = [f'{move}.{part}' for part in parts for move in moves]


def extend_sleeves(arm, mesh):
    # Continue the existing cloth along each upper arm in bind space. Move
    # coincident seam vertices together, retaining the scan's weights and UVs.
    # Leave the elbow folds, forearm twists and wrist registration untouched.
    for side, sign in [('R', -1), ('L', 1)]:
        elbow = arm.data.bones[side + 'Forearm'].head_local
        axis = (arm.data.bones[side + 'UpperArm'].head_local - elbow).normalized()
        for vertex in mesh.data.vertices:
            if vertex.co.x * sign > 0:
                t = min(1., max(0., ((vertex.co - elbow).dot(axis) - .055) / .19))
                vertex.co += axis * (.18 * t * t * (3 - 2*t))
    mesh.data.update()


def author(output):
    """Rekey the View armature in memory using the original Blender rig and IK."""
    import bpy
    from dataclasses import replace

    folder = Path(bpy.data.filepath).parent
    output = Path(output).resolve()
    if output == folder:
        raise ValueError("Choose a scratch export folder separate from the source rig.")
    output.mkdir(parents=True, exist_ok=True)
    actions = json.loads((folder / 'actions.json').read_text())['actions']

    # As in the rig's make.py, the Blender scripts share one namespace.
    rig = {'__name__': 'hands', 'replace': replace}

    def load(script):
        path = folder / script
        exec(compile(path.read_text(), str(path), 'exec'), rig)

    load('rig.py')
    load('poses.py')
    load('export.py')
    load('glb.py')
    mm, rx, ry, rz = (rig[k] for k in ('mm', 'rx', 'ry', 'rz'))
    poses = rig['poses']
    extend_sleeves(rig['arm'], bpy.data.objects['Sleeves'])
    home = poses['idle']
    for side, sign in rig['sides'].items():
        home.hands[side].p += mm(62 * sign, -24, 0)
        home.hands[side].q = ry(14 * sign) @ rx(17) @ rz(-14 * sign)

    # Degrees relative to the scan. Index through little finger (MCP, PIP,
    # DIP), then thumb opposition, abduction, knuckle and interphalangeal bend.
    rig['shapes'].update(
        easy=((-2, 14, 7), (2, 17, 9), (5, 19, 11), (7, 21, 13), (-26, 4, 6, 10)),
        open=((-4, 7, 4), (-5, 6, 4), (-3, 9, 4), (-1, 10, 7), (3, 4, 2, 4)),
        slideUnder=((-11, -5, 2), (-10, -5, 0), (-9, -4, 2), (-11, -1, 3), (58, 26, -10, -9)),
        cradle=((7, 13, 6), (7.5, 13, 6), (7, 16, 6), (2, 14, 7), (72, 44, -21, -12)),
        finder=((17, 34, 19), (23, 39, 21), (17, 37, 21), (4, 33, 17), (-18, 32, 26, 18)),
        eyepiece=((23, 45, 31), (32, 54, 30), (27, 47, 30), (21, 58, 32), (-5, 13.5, 14, 17)),
    )

    # Aim the fingers toward the middle as they close. Rotate the knuckles
    # in the scanned palm frame so the hinges still follow each phalanx.
    fingers = rig['fingers']

    def gathered(side, shape):
        basis = rig['axes'](side)
        convergence = {'Finger1': 6, 'Finger2': 2, 'Finger3': -1, 'Finger4': -1}
        for name, rotation in fingers(side, shape):
            if name[1:] in convergence:
                tilt = rz(convergence[name[1:]] * rig['sides'][side])
                rotation = basis.inverted() @ tilt @ basis @ rotation
            yield name, rotation

    rig['fingers'] = gathered

    # Wrist and palm points in prop space, in mm. Keep the bracket and
    # bottom of the eyepiece free. Turn the finder across the forearm.
    grips = {part: {} for part in parts}

    def hold(part, side, wrist, turn, shape, point):
        pose = poses[part]
        pose.hands[side] = rig['Hand'](pose.p + pose.q @ wrist, pose.q @ turn, shape,
                                      .16 if side == 'L' else .19)
        grips[part][side] = dict(wrist=rig['vector'](wrist), point=rig['vector'](point))

    for part in parts:
        key = actions['carry.' + part]['propKeys'][0]
        turn = rig['Quaternion']((key[7], *key[4:7])).normalized()
        if part == 'finder850':
            turn = rx(-18) @ ry(-82) @ rz(-44)
        poses[part] = replace(home, prop=part, p=rig['V'](key[1:4]), q=turn, hands=home.hands.copy())
    for side, z, sign in [('R', 162, 1), ('L', -156, -1)]:
        turn = ry(-90 - 6.5 * sign) @ rx(-16) @ rz(-171.7 * sign)
        hold('dob', side, mm(-132.7, -5.5, z), turn, 'cradle', mm(11, .626, z))
    hold('finder850', 'R', mm(75.4, 20.2, -70.7), ry(78.2) @ rx(1.65) @ rz(-185.5),
         'finder', mm(5.2, 82, -79.2))
    hold('e32', 'R', mm(72.3, -14.7, 50.5), ry(30.3) @ rx(11.5) @ rz(-95.65),
         'eyepiece', mm(19, 24, 19))

    rig['arm'].animation_data_clear()
    for name in clips + ['idle', 'walk']:
        bpy.data.actions.remove(bpy.data.actions[name])
    rig.update(inventory=parts, grips=grips, contactFrames={},
               parts={'dob': {'mass': 9.5}, 'finder850': {'mass': .48}, 'e32': {'mass': .14}})
    load('clips.py')

    # As the mount turns the load into its socket, dip under the rotating
    # barrel, then withdraw around the lip. These are offsets of the whole
    # right arm in camera mm. Return to the authored wrist at seat (20).
    def release(part, via):
        action = bpy.data.actions['put.' + part]
        path = rig['bones']['RUpperArm'].path_from_id('location')
        arc = [(t, mm(x, y, z)) for t, x, y, z in via]
        for curve in action.layers[0].strips[0].channelbags[0].fcurves:
            if curve.data_path == path:
                for key in curve.keyframe_points:
                    key.co.y += rig['easeTrack'](arc, key.co.x)[curve.array_index]
                curve.update()

    release('finder850', [
        (0, 0, 0, 0), (3, .5, -16, -4), (5, 1, -15.5, -7.5), (6, 3.5, -15, -8),
        (8, 12, 5, 2), (11, 4, -1, 3), (20, 0, 0, 0), (27, -1, 1, -.5), (39, 0, 0, 0),
    ])
    release('e32', [
        (0, 0, 0, 0), (1, -2.5, -21, -6), (2, -10.5, -35, -13), (4, -11, -25, -4),
        (7, -4, 3, 13), (10, 2, -2, 6), (20, 0, 0, 0), (26, -2, -11, 0),
        (33, 12, -13, 0), (39, 0, 0, 0),
    ])

    for name in clips:
        clip = rig['clips'][name]
        action = actions[name]
        action['grips'] = grips[clip['prop']]
        action['propKeys'] = [[t, *key['p'], *key['q']] for t, key in zip(clip['times'], clip['keys'])]
    rig['write_glb'](output / 'Arms.glb')
    (output / 'actions.json').write_text(json.dumps({'actions': actions}))


def stretch(source):
    data = (source / 'Arms.glb').read_bytes()
    size, kind = struct.unpack_from('<II', data, 12)
    scene = json.loads(data[20:20+size])
    keep = set(clips + ['idle', 'walk'])
    scene['animations'] = [a for a in scene['animations'] if a['name'] in keep]
    missing = keep.difference(a['name'] for a in scene['animations'])
    if missing:
        raise SystemExit(f"Re-export the full Blender scene. Missing clips {sorted(missing)}")
    # The engine samples glTF at 30 Hz. Double the time base so that contact on
    # odd frames (e.g. frame 49 of reach.dob) survives import. Play at twice the rate.
    times = {s['input'] for a in scene['animations'] for s in a['samplers']}
    data = bytearray(data)
    for index in sorted(times):
        acc = scene['accessors'][index]
        view = scene['bufferViews'][acc['bufferView']]
        assert acc['componentType'] == 5126 and acc['type'] == 'SCALAR'
        start = 28 + size + view.get('byteOffset', 0) + acc.get('byteOffset', 0)
        for i in range(acc['count']):
            at = start + i * view.get('byteStride', 4)
            t, = struct.unpack_from('<f', data, at)
            struct.pack_into('<f', data, at, 2*t)
        for bound in ['min', 'max']:
            acc[bound][0] *= 2
    chunk = json.dumps(scene, separators=(',', ':')).encode()
    chunk += b' ' * (-len(chunk) % 4)
    payload = struct.pack('<II', len(chunk), kind) + chunk + data[20+size:]
    return struct.pack('<4sII', b'glTF', 2, 12+len(payload)) + payload


def coordinates(row):
    return str([float(v) for v in row]).replace('0.707107', 'FRAC_1_SQRT_2')


def write_keys(out, actions):
    print('//! Generated by client/tools/hands.py from the matching actions.json, at 60 Hz.', file=out)
    print('use std::f32::consts::FRAC_1_SQRT_2;', file=out)
    print('use crate::gear::Clip;', file=out)
    # Face centres in the carry.e32 hand frame (mm), with XYZ rotations
    # in degrees. Roll the mask to seat a nylon clip under the middle finger.
    from math import radians
    origin = actions['carry.e32']['propKeys'][0][1:4]
    for name, centre, angles in [
        ('MASK_RIM', (-25.59, -144.42, -434.38), (-13.994, 3.75, -50)),
        ('CAP_RIM', (-24.88, -144.71, -441.92), (-11.382, .105, 0)),
    ]:
        offset = [round(x*.001 - o, 6) for x, o in zip(centre, origin)]
        rotation = [round(radians(x), 6) for x in angles]
        print(f'pub const {name}: ([f32; 3], [f32; 3]) = ({offset}, {rotation});', file=out)
    print('pub const CLIPS: [Clip; 12] = [', file=out)
    for name in clips:
        action = actions[name]
        grips = action['grips']
        left = 'Some(' + coordinates(grips['L']['wrist']) + ')' if 'L' in grips else 'None'
        print(f'Clip {{ name: "{name}", #[cfg(test)] contact: {float(action["frame"])},', file=out)
        print(f'palm: {coordinates(grips["R"]["point"])},', file=out)
        print(f'right: {coordinates(grips["R"]["wrist"])}, left: {left}, keys: &[', file=out)
        for row in action['propKeys']:
            print(coordinates(row), ',', file=out)
        print(']},', file=out)
    print('];', file=out)


if __name__ == '__main__':
    if len(sys.argv) != 2:
        raise SystemExit("Pass the directory containing matching Arms.glb and actions.json exports.")
    source = Path(sys.argv[1]).resolve()
    actions = json.loads((source / 'actions.json').read_text())['actions']
    # Stage the pack, timing and prop keys together and never write in the export folder.
    with tempfile.TemporaryDirectory() as scratch:
        glb, keys, pack, times = (Path(scratch) / f for f in ['arms.glb', 'grips.rs', 'arms.pack', 'timing.rs'])
        glb.write_bytes(stretch(source))
        with keys.open('w') as out:
            write_keys(out, actions)
        with times.open('w') as out:
            print('//! Generated by client/tools/hands.py. Server ticks at 60 Hz.', file=out)
            print('use crate::handling::Timing;', file=out)
            print('pub const TIMING: [Timing; 3] = [', file=out)
            for part in parts:
                reach, take, carry, put = [actions[f'{move}.{part}'] for move in moves]
                frames = lambda clip: int(clip['propKeys'][-1][0])
                if reach['frame'] != frames(reach) or take['frame'] or carry['frame']:
                    raise ValueError(f'Re-export {part} with contact at the end of reach and start of take and carry.')
                print(f'Timing {{ reach: {frames(reach)}, take: {frames(take)}, '
                      f'seat: {put["frame"]}, put: {frames(put)} }},', file=out)
            print('];', file=out)
        subprocess.run(['cargo', 'das', 'import', pack, f'arms={glb}'], cwd=root, check=True)
        subprocess.run(['rustfmt', '--edition', '2024', '--config-path', root, keys, times], cwd=root, check=True)
        if times.read_bytes() != (client.parent / 'shared' / 'src' / times.name).read_bytes():
            raise ValueError("Handling times changed. Re-export with the shared server timing.")
        shutil.copyfile(pack, client / 'assets' / pack.name)
        shutil.copyfile(keys, client / 'src' / keys.name)
