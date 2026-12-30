"""Author and pack the first-person grips.

Open a scratch copy of tools/hands/Arms.blend from telescope-simulator
63e4c03 with its neighbouring Python scripts and actions.json in Blender 5.2.
In the console, run runpy.run_path('/path/to/hands.py')['author']('/tmp/export')
after importing runpy. Then run taskset -c 4-7 python3 hands.py /tmp/export from the shell.
To reuse the original imported atlas and clips before this pass:
  taskset -c 4-7 python3 -B hands.py --finish /tmp/original/arms.pack  # from b8a4f4fe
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
use das_asset::{Arriving, Part, POINT_BYTES, Take, small_turn, blocks::*};
use das_math::{Quat, Vec3};
use std::io::{Read, Write};

// The compass uses the left cradle of carry.dob. Both tripod hands
// start from the right e32 curl. Apply local rotation vectors (radians)
// before the prop-specific world turns, preserving the contact anchors.
fn ease_digits(take: &mut Take) {
    let changes: &[(usize, [f32; 3])] = if take.name.ends_with(".dob") {
        // Lower the gloved fingertips
        // onto the knurl with the middle and ring pads side by side.
        &[
            (8, [-0.03743, -0.07660, -0.06132]), (9, [-0.05440, 0.03617, 0.07666]), (10, [0.14030, 0.10153, -0.23681]),
            (11, [-0.11471, -0.03185, -0.09180]), (12, [-0.02760, -0.02273, 0.15276]), (13, [0.01351, 0.13028, -0.54716]),
            (14, [0.11073, -0.25236, -0.09281]), (15, [-0.28476, -0.05118, 0.13680]), (16, [0.06714, 0.01752, -0.14222]),
            (17, [-0.04547, 0.01344, 0.03220]), (18, [-0.00270, 0.00478, 0.10015]), (19, [0.07612, 0.10038, -0.24803]),
        ]
    } else if take.name.ends_with(".e32") {
        // Lower the thumb from its root and let the pad flatten back at the tip.
        &[(26, [-0.041,0.,-0.006]), (27, [-0.037,0.,0.008]), (28, [0.056,0.008,0.])]
    } else { return };
    let end = (take.moments-1) as f32;
    let load: Vec<_> = (0..take.moments).map(|i| {
        let frame = i as f32;
        let strength = if take.name.starts_with("reach.") {
            (frame - end + 14.) / 14.
        } else if take.name == "put.e32" {
            // The eyepiece seats on frame 20. Release the added
            // load over the approach, returning to the scanned pad.
            1. - frame/20.
        } else if take.name.starts_with("put.") {
            (end - frame) / 22.
        } else { 1. }.clamp(0.,1.);
        strength*strength*(3.-2.*strength)
    }).collect();
    if take.name.ends_with(".dob") {
        // Let the palm arch under load. Set the four knuckles back
        // together in hand space so the pads can reach with less curl.
        let arch = Vec3::new(-0.00257, 0.00384, 0.00038);
        for joint in [8, 11, 14, 17] {
            assert!(!take.shifts.iter().any(|(i,_)| *i == joint));
            take.shifts.push((joint, load.iter().map(|&w| arch*w).collect()));
        }
    }
    for &(joint, axis) in changes {
        let v = Vec3::from_array(axis);
        let keys = load.iter().enumerate().map(|(i,&w)| {
            let frame = i as f32;
            let turn = Quat::around(v.direction_or(Vec3::X), v.length()*w);
            small_turn(take.turn(joint, frame/das_asset::PER_SECOND) * turn)
        }).collect();
        take.turns[joint] = keys;
    }
}

// Average the abrupt half-weight jumps at the base of the thumb
// in bind space. Include split UV vertices so the seam stays closed.
fn soften_joints(points: &mut [u8], bones: &[das_asset::Bone]) {
    let rest = |v: &[u8; POINT_BYTES]| -> [f32;3] {
        std::array::from_fn(|i| f32::from_le_bytes(v[4*i..4*i+4].try_into().unwrap()))
    };
    let skin = |v: &[u8; POINT_BYTES]| v[24] == 255 && v[31] == 64 && i16::from_le_bytes([v[22],v[23]]) > 6848;
    let samples: Vec<_> = points.as_chunks::<POINT_BYTES>().0.iter()
        .filter(|v| skin(v)).map(|v| (rest(v), *v)).collect();
    for v in points.as_chunks_mut::<POINT_BYTES>().0 {
        if !skin(v) { continue; }
        let at = rest(v);
        let depth = (at[0].abs()-0.5553)*0.633 + (0.9881-at[1])*0.680 - (at[2]+0.0764)*0.369;
        // Spread the hinge over the dorsal pad rather than one row of
        // vertices. Restrict the kernel to one digit to keep webs apart.
        let digit = (v[32]%21) as usize;
        let middle = (8..20).contains(&digit);
        let mut blend = ((0.062-depth)/0.016).clamp(0.,1.);
        if middle {
            let pivot = v[32] as usize + 1 - (digit-8)%3;
            let distance = bones[pivot].at.distance(Vec3::from_array(at));
            blend = ((0.017-distance)/0.009).clamp(0.,1.) * 0.78;
        }
        if depth < 0.004 || blend == 0. { continue; }
        let mut sums = [0f32;42];
        let radius = if middle { 0.012 } else { 0.018 };
        for (p, other) in &samples {
            if middle && (other[32] < 8 || (other[32]-8)/3 != (v[32]-8)/3) { continue; }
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
        // Keep the seam under the welt rigid, then bring in the
        // palm before the thumb. This avoids dragging the wrist with
        // the thumb when it swings around the compass or the camera.
        let twist = if at[0] < 0. {3} else {24};
        let r = Vec3::from_array(at).distance(bones[twist].at);
        let flex = ((r-0.033)/0.020).min((depth-0.0301)/0.020).clamp(0.,1.);
        let total: f32 = sums.iter().sum();
        for w in &mut sums { *w *= flex; }
        // Keep the full 30 mm return on ForeTwist1. Ease over the
        // following 14 mm of glove so the hinge has no hard end rows.
        let heel = ((depth-0.0302)/0.014).clamp(0.,1.);
        let heel = heel*heel*(3.-2.*heel);
        let covered = sums[twist]+total*(1.-flex);
        sums[twist] = covered*(1.-heel);
        sums[twist+1] += covered*heel;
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

// Relax the scan's long triangles where the palm fans out from the cuff
// and over the outside knuckles. Weld split UVs for the neighbourhood
// only, keeping the actual triangles and fingertip pads unchanged.
fn round_palm(mesh: &mut das_asset::Packed, bones: &[das_asset::Bone]) {
    let points = mesh.points.as_chunks_mut::<POINT_BYTES>().0;
    let mut ids = std::collections::BTreeMap::new();
    let mut pos = Vec::new();
    let mut neighbours = Vec::new();
    let mut blend = Vec::new();
    let index: Vec<_> = points.iter().map(|v| {
        let key: [u8;12] = v[..12].try_into().unwrap();
        *ids.entry(key).or_insert_with(|| {
            let p = Vec3::from_array(std::array::from_fn(|k|
                f32::from_le_bytes(v[4*k..4*k+4].try_into().unwrap())));
            let side = if p.x < 0. {0} else {21};
            let depth = (p.x.abs()-0.5553)*0.633 + (0.9881-p.y)*0.680 - (p.z+0.0764)*0.369;
            let mut amount = 0.;
            if v[31] == 64 && i16::from_le_bytes([v[22],v[23]]) > 6848 {
                amount = ((depth-0.029)/0.008).min((0.068-depth)/0.013).clamp(0.,1.);
                for joint in [14,15,17,18] {
                    let d = p.distance(bones[side+joint].at);
                    amount = amount.max(((0.016-d)/0.007).clamp(0.,1.)*0.7);
                }
            }
            blend.push(amount * 0.52);
            neighbours.push(Vec::new());
            pos.push(p);
            pos.len()-1
        })
    }).collect();
    for tri in mesh.order.as_chunks::<3>().0 {
        let [a,b,c] = tri.map(|i| index[i as usize]);
        for (i,j) in [(a,b),(b,c),(c,a)] {
            if blend[i] > 0. { neighbours[i].push(j); }
        }
    }
    for _ in 0..5 {
        let prev = pos.clone();
        for (i,adj) in neighbours.iter().enumerate() {
            if adj.is_empty() { continue; }
            let mean = adj.iter().fold(Vec3::ZERO, |sum,&j| sum+prev[j])/adj.len() as f32;
            pos[i] = prev[i].blend(mean, blend[i]);
        }
    }
    // When the tube rolls onto the left palm, even the next row of
    // triangles folds back over the cuff. Limit the flare on the little
    // finger side after smoothing so long edges stay under the return.
    let axis = Vec3::new(-0.633, -0.680, -0.369).direction_or(Vec3::Y);
    for (p, &amount) in pos.iter_mut().zip(&blend) {
        if amount == 0. || p.x > 0. { continue; }
        let d = *p - Vec3::new(-0.5553, 0.9881, -0.0764);
        let depth = d.dot(axis);
        let radial = d - axis * depth;
        let radius = radial.length();
        let side = ((p.z + 0.089)/0.022).clamp(0.,1.);
        let limit = 0.0215 + (depth - 0.031).max(0.)*0.82;
        if radius > limit {
            *p -= radial * (side*(radius-limit)/radius);
        }
    }
    // A shallow seat in the heel where the brass case bears on the palm.
    for p in &mut pos {
        let r = p.distance(Vec3::new(-0.563,0.941,-0.093))/0.011;
        let w = (1.-r*r).max(0.);
        *p += Vec3::new(-0.00052,0.00056,0.00008)*(w*w);
    }
    // Compress the thumb pulp over a broad contact patch. The two
    // chains have mirrored bind frames, including the distal pad.
    for (p, amount) in pos.iter_mut().zip(&mut blend) {
        let side = p.x.signum();
        let centre = Vec3::new(side*0.56716, 0.91357, -0.15098);
        let d = *p - centre;
        let w = (1. - d.dot(d)/0.000144).max(0.);
        if w > 0. {
            let compression = if side > 0. { 0.00076 } else { 0.00052 };
            *p += Vec3::new(-side*0.91, -0.19, 0.37) * (compression*w*w);
            *amount = amount.max(0.5*w);
        }
    }
    // Share the new surface normals across the split seams as well.
    let mut normals = vec![Vec3::ZERO; pos.len()];
    for tri in mesh.order.as_chunks::<3>().0 {
        let [a,b,c] = tri.map(|i| index[i as usize]);
        let n = (pos[b]-pos[a]).cross(pos[c]-pos[a]).direction_or(Vec3::ZERO);
        for j in [a,b,c] { normals[j] += n; }
    }
    for (v,i) in points.iter_mut().zip(index) {
        if blend[i] == 0. { continue; }
        let old = Vec3::from_array(std::array::from_fn(|k|
            i16::from_le_bytes([v[12+2*k],v[13+2*k]]) as f32/32767.));
        let smooth = old.blend(normals[i].direction_or(old), 1.6*blend[i]).direction_or(old);
        for (dst,x) in v[12..18].chunks_exact_mut(2).zip(smooth.to_array()) {
            dst.copy_from_slice(&((32767.*x) as i16).to_le_bytes());
        }
        for (dst,x) in v[..12].chunks_exact_mut(4).zip(pos[i].to_array()) {
            dst.copy_from_slice(&x.to_le_bytes());
        }
    }
}

// Revolve a folded fabric profile (axial mm, radius mm, weave tint).
// Overlap the rounded folds of the closed skinned panels at the
// elbow and wrist instead of stretching a row of stitches across a hinge.
fn panel(mesh: &mut das_asset::Packed, bone: Option<usize>, origin: Vec3, axis: Vec3,
         profile: &[(f32,f32,u8)], sides: usize, folds: f32) {
    let u = axis.cross(Vec3::Z).direction_or(Vec3::X);
    let v = axis.cross(u);
    let first = (mesh.points.len()/POINT_BYTES) as u32;
    let extension = bone.is_none();
    let joint = bone.unwrap_or(0);
    for (row,&(depth,radius,tint)) in profile.iter().enumerate() {
        // Ease out the ripples on both sides of the shoulder. The skin
        // turns about the widest ring, 70 mm behind the fold pivot.
        let distance = if extension { -depth } else if joint%21 == 20 { (depth+70.).abs() } else { 100. };
        let folds = folds*(distance/90.).min(1.);
        let (a,b,_) = profile[row.saturating_sub(1)];
        let (c,d,_) = profile[(row+1).min(profile.len()-1)];
        // Split the chart down the inside of each panel. The extra
        // column shares the first column's positions and normals.
        for j in 0..=sides {
            let theta = std::f32::consts::TAU*(j%sides) as f32/sides as f32;
            let (s,t) = das_math::sin_cos(theta);
            let radial = u*t+v*s;
            let ripple = folds * (das_math::sin(3.*theta+depth*0.035)
                                +0.5*das_math::sin(7.*theta-depth*0.046));
            let r = radius * (1.+ripple*0.022);
            let z = depth + ripple*2.5*(radius/45.).min(1.);
            let at = origin + (axis*z+radial*r)*0.001;
            // On broad cloth panels the fold runs diagonally across the
            // grain. Include its circumferential slope in the normal.
            let slope = folds * 0.022 * (3.*das_math::cos(3.*theta+depth*0.035)
                                      +3.5*das_math::cos(7.*theta-depth*0.046));
            let across = radial - axis.cross(radial)*slope;
            let normal = if distance <= 32. {
                radial
            } else {
                (across*(c-a)-axis*(d-b)).direction_or(axis)
            };
            let paint = das_asset::Paint {
                color: [tint,tint,tint,255], stuff: [245,0,0,64],
                bones: [joint as u8,0,0,0], weights: [255,0,0,0],
            };
            // Give the glove welt its own rib knit, running along the wrist.
            let uv = if joint%21 == 3 {
                [0.5+0.15625*t,0.25+0.08*s+z*0.001]
            } else {
                // Share UV phase at the shoulder's widest ring.
                let along = if joint%21 == 20 { z+70. } else { z };
                // Unroll the cylinder at constant density. A projection
                // onto the cross section pinches the yarn twice per turn.
                [0.72+0.25*j as f32/sides as f32,0.57+along*0.00048]
            };
            das_asset::put_point(&mut mesh.points,at,normal,uv,&paint);
            if row == 0 || j==sides { continue; }
            let step = (sides+1) as u32;
            let i = first+(row-1) as u32*step+j as u32;
            let next = i+1;
            if profile[row-1].1 > 0. { mesh.order.extend([i,next,i+step]); }
            if radius > 0. { mesh.order.extend([next,next+step,i+step]); }
        }
    }
}

// The extension is a second shape so it gets the very same atlas
// allocation as the skinned sleeve. Its local +Z runs toward the chest.
// Start inside the rounded shoulder and ease into the same 75 mm fold.
fn jacket_panel(sides: usize) -> das_asset::Packed {
    let mut mesh = das_asset::Packed::default();
    let profile: Vec<_> = (0..=32).map(|row| {
        let t = row as f32 / 32.;
        let tuck = if row == 0 { 3. } else { 0. };
        let crease = das_math::sin(t*58.) * (t*4.).min(1.);
        let r = 75. - tuck + 7.*t + 1.3*crease;
        (-1000.*t, r, (212.+5.*crease) as u8)
    }).rev().collect();
    panel(&mut mesh,None,Vec3::ZERO,-Vec3::Z,&profile,sides,1.);
    tidy(&mut mesh);
    mesh
}

fn tidy(mesh: &mut das_asset::Packed) {
    // The pack delta-codes indices in first-use order.
    let (indices, kept) = das_asset::tidy(&mesh.order,mesh.points.len()/POINT_BYTES);
    let vertices = mesh.points.as_chunks::<POINT_BYTES>().0;
    mesh.points = kept.iter().flat_map(|&i| vertices[i as usize]).collect();
    mesh.order = indices;
}

fn tailor(mesh: &mut das_asset::Packed, bones: &[das_asset::Bone], level: usize) {
    let mut remap = Vec::new();
    let old = std::mem::take(&mut mesh.points);
    for v in old.as_chunks::<POINT_BYTES>().0 {
        let texture = i16::from_le_bytes([v[22],v[23]]);
        // Strip the old sleeves and the separate cosmetic nail plates.
        // The scanned finger mesh underneath is already closed.
        let discard = (v[31]!=0 && texture<=6848)
            || matches!(&v[24..27], [46,41,37]|[62,56,50]|[166,117,94]);
        if discard { remap.push(None); continue; }
        remap.push(Some((mesh.points.len()/POINT_BYTES) as u32));
        let mut v = *v;
        if v[31]==0 {
            // The watch follows the strap around the forearm, independent
            // of the flexion of the hand inside the last cuff fold.
            v[32] = v[32]/21*21+1;
        }
        mesh.points.extend(v);
    }
    for tri in std::mem::take(&mut mesh.order).as_chunks::<3>().0 {
        if let [Some(a),Some(b),Some(c)] = tri.map(|i| remap[i as usize]) {
            mesh.order.extend([a,b,c]);
        }
    }
    let n = (48 >> level).max(12);
    for i in [0,21] {
        let elbow = bones[i+1].at;
        let wrist = bones[i+4].at;
        let upper = (elbow-bones[i].at).direction_or(Vec3::Y);
        let lower = (wrist-elbow).direction_or(Vec3::Y);
        panel(mesh,Some(i+20),bones[i].at,upper,&[
            (-143.,0.,192),(-139.,28.,199),(-128.,47.,207),(-110.,63.,211),
            (-90.,72.,212),(-80.,74.3,212),(-70.,75.,212),(-50.,74.6,212),
            (-22.,72.,212),(0.,68.,212),(22.,64.,215),(34.,61.,211),
            (42.,54.,200),(48.,0.,160)],n,1.);
        panel(mesh,Some(i),elbow,upper,&[
            (-280.,0.,180),(-270.,66.,201),(-198.,65.,219),(-146.,61.,216),
            (-90.,58.,215),(-69.,55.,210),(-61.,54.,207),(-53.,55.,216),
            (-46.,55.5,219),(-35.,54.,213),(-21.,53.,211),(0.,53.,215),
            (12.,51.6,216),(24.,47.,216),(35.,39.5,213),(44.,29.,210),
            (50.,17.,206),(53.,0.,201)],n,0.65);
        panel(mesh,Some(i+1),wrist,lower,&[
            (-305.,0.,194),(-300.,24.,203),(-287.,40.,212),(-269.,49.,212),
            (-249.,52.,215),(-235.,53.,216),(-223.,51.5,210),(-218.,52.,212),
            (-210.,54.,219),
            (-198.,54.,217),(-162.,51.,214),(-123.,47.,220),(-101.,43.,210),
            (-89.,45.,217),(-81.,44.6,215),(-73.,42.,208),(-67.,39.5,205),
            (-61.,40.,215),(-56.,39.6,216),(-52.,37.,199),(-50.,35.,187),
            (-46.,35.6,203),(-43.,35.,204),(-40.,33.,191),(-31.,32.,194),
            (-10.,32.,195),(-7.,33.,188),
            (-5.,34.,200),(-3.,34.,203),(-1.,33.4,195),(1.,32.,183),
            (3.,30.2,175),(7.,28.,169),(12.,25.,158),(18.,19.,156),(24.,0.,134)],n,0.42);
        // Close the welt behind the glove, which starts 9 mm ahead of
        // the wrist. The narrow return tucks under the 21.5 mm heel.
        panel(mesh,Some(i+3),wrist,lower,&[
            (-25.,0.,150),(-21.,16.,162),(-16.,22.,178),(-8.,26.,190),
            (5.,28.,204),(12.,29.,201),(17.,30.,197),(20.,30.3,193),
            (22.,30.1,181),(23.5,30.3,178),(25.,30.8,190),(26.5,30.8,203),
            (28.,30.1,209),(29.4,29.,210),(30.,27.5,210),(30.,26.,203),
            (29.,24.,175),(28.,22.,153),(27.,20.,138),(24.,18.,113),(6.,16.,92),(6.,0.,92)],2*n,0.);
    }
}

// Mirrored hand islands, in pixels at the finest mip. The thumb wraps
// across the atlas seam. Follow the knuckles with a curved inset stitch
// and leave soft fabric between the heel pad and the finger grips.
fn glove(u: f32, v: f32, yarn: f32, detail: f32) -> ([u8;4],[u8;2]) {
    let x = u.max(1.-u)*1024.;
    let y = v*1024.;
    let back = x < 917.;
    let thumb = x > 958. && y < 917.;
    let seam = if back {
        let d = x-866.;
        (y-938.+0.006*d*d).abs().min((x-839.+0.39*(y-914.)).abs())
    } else {
        (x-971.+0.55*(y-906.)).abs()
    };
    let pad = !back && (thumb || y > 962. || ((y-934.).abs()<14. && x<982.));
    let rib = (y-904.).clamp(-1.,1.);
    let wale = das_math::sin(2.6*x+0.65*das_math::cos(2.3*y));
    let dot = (das_math::cos(1.57*x+0.78*y)+das_math::cos(1.57*y)-0.55).max(0.);
    let stitch = ((1.4-seam)*1.2).clamp(0.,1.);
    let relief = if pad { 6.*dot-1.5 } else { 3.2*wale };
    let grain = yarn + detail*relief;
    let base = if pad { 29. } else { 47.+3.*rib };
    let hem = detail*(3.*(1.-(seam-2.).abs()).max(0.)-17.*stitch);
    let c = base+grain+hem;
    let rough = if pad { 79. } else { 102. };
    let color = [c*0.85,c,c*1.13,rough+yarn*0.3].map(|v| v as u8);
    let slope = [128.+grain*2.,128.+detail*(hem+3.*das_math::sin(2.3*y))-yarn].map(|v| v as u8);
    (color, slope)
}

// The strap sits below the lugs. Recess the enamel dial under
// the applied markings. Leave the glass, indices and LED anchors alone.
fn fit_watch(mesh: &mut das_asset::Packed) {
    let normal = Vec3::new(-0.68434,0.71487,-0.14365);
    let centre = Vec3::new(-0.5673,1.0340,-0.0733);
    for v in mesh.points.as_chunks_mut::<POINT_BYTES>().0 {
        let mut p = Vec3::from_array(std::array::from_fn(|k|
            f32::from_le_bytes(v[4*k..4*k+4].try_into().unwrap())));
        if v[31] == 0 {
            let d = p-centre;
            match v[24] {
                25 => p -= normal * (0.00105 + 0.35*d.dot(normal)),
                162 if d.dot(normal) < -0.001 => p -= normal * 0.0016,
                33 => p -= normal * (0.0032 * ((d.dot(normal)+0.007)/0.005).clamp(0.,1.)),
                _ => continue,
            }
        } else {continue;}
        for (dst,x) in v[..12].chunks_exact_mut(4).zip(p.to_array()) {
            dst.copy_from_slice(&x.to_le_bytes());
        }
    }
}
// Both returns of the original lining fold back over each other inside
// the opaque welt. Trim the hidden layer only, before streaming the LOD.
fn trim_lining(mesh: &mut das_asset::Packed) {
    let points = mesh.points.as_chunks::<POINT_BYTES>().0;
    let hidden = |tri:&[u32;3]| tri.iter().all(|&j| {
        let v = points[j as usize];
        let p = Vec3::from_array(std::array::from_fn(|k|
            f32::from_le_bytes(v[4*k..4*k+4].try_into().unwrap())));
        let axis = Vec3::new(p.x.signum()*0.633,-0.680,-0.369);
        let d = p - Vec3::new(p.x.signum()*0.5553,0.9881,-0.0764);
        v[31]==64 && v[32]%21==3 && v[36]==255 && (d.dot(axis)-0.009).abs()<0.0002
            && d.along_plane(axis).length()<0.022
    });
    mesh.order = mesh.order.as_chunks::<3>().0.iter().filter(|tri| !hidden(tri))
        .flatten().copied().collect();
}
fn main() {
    let mut bytes = vec![];
    std::io::stdin().read_to_end(&mut bytes).unwrap();
    let mut parts = Arriving::default().more(&bytes).unwrap();
    let bones = parts.iter().find_map(|p| match p {
        Part::Bones { bones, .. } => Some(bones.clone()), _ => None,
    }).expect("Reimport the arms with their skeleton");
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
                        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                        let detail = 1. / (1 << *level) as f32;
                        let yarn = ((seed >> 24) as f32-128.)*0.033*detail;
                        if y >= 0.836 {
                            (color[j], slope[j]) = glove(x, y, yarn, detail);
                        } else if x < 0.70 {
                            let rib = detail*das_math::sin(x*1024.*1.57);
                            let base = 47.+yarn+5.*rib;
                            color[j] = [base*0.84,base,base*1.12,110.].map(|v|v as u8);
                            slope[j] = [(128.+rib*14.) as u8,(128.+yarn) as u8];
                        } else {
                            // Match the coat's crossed yarns and rubbed wax.
                            // Both wear frequencies wrap over the 256 px chart.
                            let phase = std::f32::consts::FRAC_PI_2*1024.;
                            let warp = detail*das_math::sin(phase*(x+y));
                            let weft = detail*das_math::cos(phase*(x-y));
                            let u = std::f32::consts::TAU*x*4.;
                            let wax = 2.*das_math::sin(5.*u+97.*y)*das_math::cos(3.*u-136.*y)
                                    +1.5*das_math::cos(13.*u-227.*y);
                            let base = 120.+wax+yarn*0.6+2.*(warp+weft);
                            color[j] = [base*0.79, base, base*1.11, 101.+yarn*0.4].map(|v| v as u8);
                            slope[j] = std::array::from_fn(|k| {
                                let grain = [warp+weft,warp-weft][k];
                                (128.+grain*4.) as u8
                            });
                        }
                    }
                    *c = pack_color(&color);
                    *n = pack_pair(&slope);
                }
            },
            Part::Take { take, .. } => ease_digits(take),
            Part::Level { mesh, level, .. } => {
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
                        // Opaque fleece. Roughness comes from the atlas.
                        if hand { v[27] = 255; v[28] = 255; }
                        if hand && t > -0.048 && t < -0.006 {
                            let blend = ((t+0.048)/0.014).clamp(0.,1.);
                            let tuck = (r-0.0215).max(0.)*blend/r;
                            for k in 0..3 {
                                let point = at[k] - radial[k]*tuck;
                                v[4*k..4*k+4].copy_from_slice(&point.to_le_bytes());
                            }
                        }
                    }
                }
                tailor(mesh,&bones,*level as usize);
                tidy(mesh);
                if *level <= 2 { round_palm(mesh, &bones); }
                soften_joints(&mut mesh.points, &bones);
                fit_watch(mesh);
                trim_lining(mesh);
                tidy(mesh);
            },
            _ => {}
        }
    }
    let Part::Contents(kit) = &mut parts[0] else { panic!("Reimport the arms with a header") };
    let shape = kit.shapes.len();
    kit.shapes.push(das_asset::Outline {
        name: "jacket".into(), low: Vec3::new(-0.09,-0.09,-0.004),
        high: Vec3::new(0.09,0.09,1.004), errors: vec![0.,0.003],
    });
    // Stream the extension before even the coarsest arms can be drawn.
    let first = parts.iter().position(|p| matches!(p, Part::Level {..})).unwrap();
    parts.insert(first, Part::Level {shape, level: 1, mesh: jacket_panel(16)});
    parts.push(Part::Level {shape, level: 0, mesh: jacket_panel(32)});
    let packed = das_asset::write(&parts);
    for part in Arriving::default().more(&packed).unwrap() {
        if let Part::Level { mesh, level, .. } = part {
            assert!(mesh.coplanar_overlaps().is_empty(),
                "Inspect watch and cuff clearances on the quantized arms level {level}.");
        }
    }
    std::io::stdout().write_all(&packed).unwrap();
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
                        '--extern', f"das_asset={libs['das_asset']}",
                        '--extern', f"das_math={libs['das_math']}"],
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
        destination = client / 'src' / keys.name
        marker = '// End of generated keys.'
        _, boundary, checks = destination.read_text().partition(marker)
        destination.write_text(keys.read_text() + '\n' + boundary + checks)
