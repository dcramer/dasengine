"""Occupancy, cover and hit surfaces use the same court dimensions as the art."""

from pathlib import Path
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).parent))
from sanctum import *
from march import actions

bpy.ops.wm.read_factory_settings(use_empty=True)
bone(B, None, (0, 0, 0))
skeleton(True)
parts = []


def solid(p, d, b=B):
    # Flat rectangular collision planes including the non-visual leaf overlap.
    points = V([[x, y, z] for x in (-1, 1) for y in (-1, 1) for z in (-1, 1)]) * V(d) * 0.5 + V(p)
    parts.append((points, b))


for role, p, d, b in layout():
    if role == "floor":
        p, d = (0, 47, 0), (19300, 94, 20100)
    solid(p, d, b)
for y, w, h in [(7840, 16710, 2030), (10020, 11870, 2420), (12290, 7400, 2290), (14010, 4400, 1300)]:
    solid((0, y, 0), (w, h, w))
for sx in [-1, 1]:
    for sz in [-1, 1]:
        solid((sx * 10460, 1930, sz * 10460), (5910, 3840, 5910))
        solid((sx * 10010, 7520, sz * 10010), (2380, 8240, 2380))
for i in range(4):
    for sign in [-1, 1]:
        if i == 1 and sign == 1:
            continue
        x, z = sign * 4040, -11200
        if i == 0:
            x = sign * 5030
            size = [1590, 4190, 1920]
        else:
            size = [3910, 2690, 3290]
        for _ in range(i):
            x, z = z, -x
            size.reverse()
        solid((x, size[1] / 2, z), size)
name = "sanctum-solid"
data = bpy.data.meshes.new(name)
faces = [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)]
data.from_pydata(
    (np.vstack([p for p, b in parts]) * 0.001).tolist(),
    [],
    [tuple(k + 8 * i for k in q) for i in range(len(parts)) for q in faces],
)
data.update()
obj = bpy.data.objects.new(name, data)
bpy.context.scene.collection.objects.link(obj)
for key, parent, pos in rig:
    obj.vertex_groups.new(name=key).add(
        [i * 8 + j for i, (_, b) in enumerate(parts) if b == key for j in range(8)], 1, "REPLACE"
    )
art.BONES[:] = [(k, parent, tuple(V(pos) * 0.001)) for k, parent, pos in rig]
data.transform(art.ACROSS)
arm = art._rig(name, obj)
actions(arm, name, art.BONES)
art._select([obj, arm], obj)
bpy.ops.export_scene.gltf(
    filepath=str(out / (name + ".glb")),
    export_format="GLB",
    use_selection=True,
    export_yup=True,
    export_animation_mode="NLA_TRACKS",
)
