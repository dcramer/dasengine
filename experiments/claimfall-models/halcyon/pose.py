"""Preview the lunge with the engine’s global-axis bend command."""

# Two opposite rotations translate the pelvis 501 mm ahead and 122 mm down.
# Absolute thigh/shin/pastern pitches are 23/12/10 and -33/-20/-21 degrees.
stride = (
    "base:-27.37,0,0;hips:27.37,0,0;spine:14,0,0;chest:7,17,0;head:-9,-14,0;"
    "arm.r:29,-9,-8;fore.r:1,15,0;arm.l:-49,0,13;fore.l:15,0,0;"
    "thigh.r:23,0,0;shin.r:-11,0,0;heel.r:-2,0,0;foot.r:-10,0,0;"
    "thigh.l:-33,0,0;shin.l:13,0,0;heel.l:-1,0,0;foot.l:21,0,0;"
    "sash0:-22,0,-13;sash1:-17,0,3;sash2:8,0,5;"
)


# Swing the right front point forward and the left rear one back.
step = (
    "hip.fore.r:10,0,9;elbow.fore.r:-6,0,7;knee.fore.r:12,0,-14;"
    "hip.aft.l:-9,0,-11;elbow.aft.l:7,0,-3;knee.aft.l:-11,0,9;"
    "hood:4,-8,0;eye:-4,8,0;plume:-17,0,0;pennon:-23,0,0;"
)


def after_blink(rig):
    """Fold the eye into the socket. The root flicks first, the tip catches up."""
    import bpy
    from mathutils import Quaternion, Vector
    from math import radians
    from form import art

    scene = bpy.context.scene
    scene.render.fps = 30
    scene.frame_start, scene.frame_end = 1, 31
    for name, deltas in {
        "plume": [(1, 0), (4, 8), (7, 12), (11, -13), (16, -5), (22, 2), (31, 0)],
        "pennon": [(1, 0), (5, 15), (9, 28), (13, -13), (18, -6), (24, 5), (31, 0)],
    }.items():
        bone = rig.pose.bones[name]
        axis = bone.bone.matrix_local.to_3x3().inverted() @ (art.ACROSS.to_3x3() @ Vector((1, 0, 0)))
        bone.rotation_mode = "QUATERNION"
        for frame, angle in deltas:
            bone.rotation_quaternion = Quaternion(axis, radians(angle))
            bone.keyframe_insert("rotation_quaternion", frame=frame)
    eye = rig.pose.bones["eye"]
    back = eye.bone.matrix_local.to_3x3().inverted() @ (art.ACROSS.to_3x3() @ Vector((0, 0, 1)))
    for frame, depth in [(1, 0), (3, 0.115), (5, 0.115), (8, 0), (31, 0)]:
        eye.location = back * depth
        eye.keyframe_insert("location", frame=frame)
    rig.animation_data.action.name = "straighten"
    scene.frame_set(1)
