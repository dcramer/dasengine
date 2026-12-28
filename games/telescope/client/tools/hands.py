"""Author and pack the first-person grips.

Open a scratch copy of tools/hands/Arms.blend from telescope-simulator
63e4c03 with its neighbouring Python scripts and actions.json in Blender 5.2.
In the console, run runpy.run_path('/path/to/hands.py')['author']('/tmp/export')
after importing runpy. Then run taskset -c 0-3 python3 hands.py /tmp/export from the shell.
To reuse the original imported atlas and clips before this pass:
  taskset -c 0-3 python3 -B hands.py --finish /tmp/original/arms.pack
"""
import json
from pathlib import Path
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



# Refinish in bind space so every take, including walk and reach, uses
# the same wrist seams. Use the engine's BC codecs and retain all mip sizes.
FINISH = r"""
use das_asset::{Arriving, Part, POINT_BYTES, blocks::*};
use std::io::{Read, Write};

// Average the abrupt half-weight jumps at the base of the thumb
// in bind space. Include split UV vertices so the seam stays closed.
fn soften_wrists(points: &mut [u8]) {
    let rest = |v: &[u8; POINT_BYTES]| -> [f32;3] {
        std::array::from_fn(|i| f32::from_le_bytes(v[4*i..4*i+4].try_into().unwrap()))
    };
    let skin = |v: &[u8; POINT_BYTES]| v[31] == 64 && (3..=7).contains(&(v[32]%21));
    let samples: Vec<_> = points.as_chunks::<POINT_BYTES>().0.iter()
        .filter(|v| skin(v)).map(|v| (rest(v), *v)).collect();
    for v in points.as_chunks_mut::<POINT_BYTES>().0 {
        if !skin(v) { continue; }
        let at = rest(v);
        let depth = (at[0].abs()-0.5553)*0.633 + (0.9881-at[1])*0.680 - (at[2]+0.0764)*0.369;
        let blend = ((0.062-depth)/0.016).clamp(0.,1.);
        if depth < 0.004 || blend == 0. { continue; }
        let mut sums = [0f32;42];
        let radius = 0.018;
        for (p, other) in &samples {
            let distance = (0..3).map(|i| (at[i]-p[i])*(at[i]-p[i])).sum::<f32>();
            let share = 1.-distance/(radius*radius);
            if share <= 0. { continue; }
            for j in 0..4 {
                sums[other[32+j] as usize] += share*share * other[36+j] as f32;
            }
        }
        let total = sums.iter().sum::<f32>();
        for j in 0..4 {
            sums[v[32+j] as usize] += (1.-blend)*total/blend * v[36+j] as f32/255.;
        }
        // Fade finger influence in over the heel of the palm, beyond
        // the folded lip. A hard weight cut pinches the thumb on flexion.
        let flex = ((depth-0.024)/0.021).clamp(0.,1.);
        let twist = if at[0] < 0. {3} else {24};
        let total: f32 = sums.iter().sum();
        for w in &mut sums { *w *= flex; }
        sums[twist] += total*(1.-flex);
        let mut links: Vec<_> = sums.into_iter().enumerate().filter(|(_,w)| *w>0.).collect();
        links.sort_by(|a,b| b.1.total_cmp(&a.1));
        links.truncate(4);
        let total: f32 = links.iter().map(|(_,w)| w).sum();
        let mut residual = 255;
        v[32..].fill(0);
        for (j,(bone,w)) in links.into_iter().enumerate() {
            v[32+j] = bone as u8;
            v[36+j] = (255.*w/total) as u8;
            residual -= v[36+j];
        }
        v[36] += residual;
    }
}

fn main() {
    let mut bytes = vec![];
    std::io::stdin().read_to_end(&mut bytes).unwrap();
    let mut parts = Arriving::default().more(&bytes).unwrap();
    for part in &mut parts {
        match part {
            Part::Skin { skin: 0, sizes } => for (level, size) in sizes {
                let width = das_asset::SKIN >> *level;
                let mut seed = 527u32;
                for (i, (c, n)) in size.color.as_chunks_mut::<16>().0.iter_mut()
                    .zip(size.slope.as_chunks_mut::<16>().0).enumerate() {
                    let mut color = unpack_color(c);
                    let mut slope = unpack_pair(n);
                    for j in 0..16 {
                        let x = (4*(i%(width/4))+j%4) as f32 / width as f32;
                        let y = (4*(i/(width/4))+j/4) as f32 / width as f32;
                        let [r, g, _, _] = color[j].map(f32::from);
                        // The hand islands occupy the two lower corners. Retain
                        // broad folds, attenuate the scan's baked lighting.
                        if y >= 0.836 && (x < 0.25 || x > 0.75) {
                            let shade = ((r-175.)*0.10).clamp(-5., 7.);
                            let flush = ((y-0.90)*36.).clamp(0., 2.);
                            color[j] = [181.+shade, 150.+shade-flush, 130.+shade-flush,
                                        79.-shade*0.2].map(|v| v as u8);
                            slope[j] = slope[j].map(|v| (128.+(v as f32-128.)*0.035) as u8);
                        } else {
                            // Heather yarn flecks soften into the twill at distance.
                            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                            let yarn = ((seed >> 24) as f32-128.)*0.05 / (1 << *level) as f32;
                            let base = 13.+g*0.84+yarn;
                            color[j] = [base*0.82, base, base*1.16, 111.+yarn*0.4].map(|v| v as u8);
                            slope[j] = slope[j].map(|v| (128.+(v as f32-128.)*0.42) as u8);
                        }
                    }
                    *c = pack_color(&color);
                    *n = pack_pair(&slope);
                }
            },
            Part::Level { mesh, .. } => {
                soften_wrists(&mut mesh.points);
                for v in mesh.points.as_chunks_mut::<POINT_BYTES>().0 {
                    let sign = if v[32] < 21 { -1. } else { 1. };
                    let wrist = [sign*0.5553, 0.9881, -0.0764];
                    let axis = [-sign*0.633, 0.680, 0.369];
                    let at: [f32;3] = std::array::from_fn(|k|
                        f32::from_le_bytes(v[4*k..4*k+4].try_into().unwrap()));
                    let t: f32 = (0..3).map(|k| axis[k]*(at[k]-wrist[k])).sum();
                    let radial: [f32;3] = std::array::from_fn(|k| at[k]-wrist[k]-axis[k]*t);
                    let r = radial.iter().map(|x| x*x).sum::<f32>().sqrt().max(0.001);
                    if v[31] != 0 {
                        // The scan flares out to 36 mm inside the folded hem.
                        // Keep wrist and cuff rigid on ForeTwist1 through the
                        // return, then blend out before the thumb knuckle.
                        let hand = i16::from_le_bytes([v[22],v[23]]) > 6848;
                        if hand && t > -0.039 && t < -0.006 {
                            let blend = ((t+0.039)/0.015).clamp(0.,1.);
                            let tuck = (r-0.026).max(0.)*blend/r;
                            for k in 0..3 {
                                let point = at[k] - radial[k]*tuck;
                                v[4*k..4*k+4].copy_from_slice(&point.to_le_bytes());
                            }
                        }
                        continue;
                    }
                    match &v[24..27] {
                        [46,41,37] | [62,56,50] => {
                            // Compress the raised welts toward the wrist axis.
                            // Keep the inside edge and the rigid watch seat.
                            let rib = v[24] == 62;
                            let taper = ((0.031-t)*24.).clamp(0., 1.) * if rib {0.041} else {0.026};
                            let knit = rib && r > 0.028 && t < 0.036;
                            for k in 0..3 {
                                // Blend down the scan's deep flutes, retaining the rolled lip.
                                // Continue the welt 6 mm over the joint. Fold the
                                // inside ring back 14 mm under the closed lip.
                                let hem = ((0.010-t)/0.022).clamp(0.,1.);
                                let liner = rib && t < -0.014 && r < 0.020;
                                let depth = if liner { 0.006 } else { -0.006*hem };
                                let mut point = at[k] - radial[k]*taper + axis[k]*depth;
                                if knit {
                                    point += radial[k] * (0.032 + 0.043*t - r) * 0.76 / r;
                                    let i = 12+2*k;
                                    let old = i16::from_le_bytes([v[i],v[i+1]]) as f32;
                                    let soft = (old*0.29 + 23264.*radial[k]/r) as i16;
                                    v[i..i+2].copy_from_slice(&soft.to_le_bytes());
                                }
                                v[4*k..4*k+4].copy_from_slice(&point.to_le_bytes());
                            }
                            // Project the heather from the sleeve island onto the
                            // knitted welt, keeping the watch and seam piping solid.
                            let u = 0.86 + (radial[0]+radial[2])*1.75;
                            let v_tex = 0.60 + t*2.5;
                            v[20..22].copy_from_slice(&((u*8192.) as i16).to_le_bytes());
                            v[22..24].copy_from_slice(&((v_tex*8192.) as i16).to_le_bytes());
                            v[24..27].fill(if rib { 210 } else { 164 });
                            v[28] = 245;
                            v[31] = 64;
                        }
                        [166,117,94] => v[24..27].copy_from_slice(&[199,168,155]),
                        _ => {}
                    }
                }
            },
            _ => {}
        }
    }
    std::io::stdout().write_all(&das_asset::write(&parts)).unwrap();
}
"""


def finish(source):
    import gzip
    with tempfile.TemporaryDirectory() as tmp:
        tool = Path(tmp)/'finish'
        build = subprocess.check_output(['cargo', 'build', '--release', '-p', 'das_asset',
                                         '--message-format=json-render-diagnostics'], cwd=root)
        libs = {msg['target']['name']: Path(file) for msg in map(json.loads, build.splitlines())
                for file in msg.get('filenames', []) if file.endswith('.rlib')}
        subprocess.run(['rustc', '-', '--edition=2024', '-O', '-o', tool,
                        *(f'-L{lib.parent}' for lib in libs.values()),
                        '--extern', f"das_asset={libs['das_asset']}"],
                       input=FINISH.encode(), check=True)
        raw = subprocess.check_output([tool], input=gzip.decompress(source.read_bytes()))
        (client/'assets/arms.pack').write_bytes(gzip.compress(raw, compresslevel=9, mtime=0))


if __name__ == '__main__':
    if len(sys.argv) == 3 and sys.argv[1] == '--finish':
        finish(Path(sys.argv[2]))
        sys.exit()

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
        finish(pack)
        (client / 'src' / keys.name).write_bytes(keys.read_bytes())
