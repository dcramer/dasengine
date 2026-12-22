"""A deliberately separate low mesh. Coarse shots and footsteps, no ornamental surfaces."""

from pathlib import Path
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import chapel
from form import *
from march import actions

bpy.ops.wm.read_factory_settings(use_empty=True)
name = "threshold-solid"
points = []
quads = []
owners = {}


# Each prism has its own eight corners, even where a moving leaf rests against a post.
def box(part, key, p, d, b="base", *args, **kwargs):
    if part not in {
        "podium",
        "paving",
        "rise",
        "postern steps",
        "shoe plinth",
        "shoe upper",
        "wall",
        "postern lintel",
        "portal jamb",
        "leaf pocket",
        "apse",
        "roof core",
        "crown lintel",
        "leaf",
        "reredos",
        "baffle",
        "altar",
        "rail",
        "pew",
        "outer",
        "spire",
        "cover",
        "ceiling",
        "works",
    }:
        return
    if part == "paving":
        p, d = (0, 863, 1110), (13300, 194, 12520)
    # Give each leaf a distinct meeting edge at every reduction level.
    # Coincident corners on the centreline weld in the simplified mesh.
    if part == "leaf":
        d = (d[0] + 24, d[1], d[2])
    first = len(points)
    for x in (-1, 1):
        for y in (-1, 1):
            for z in (-1, 1):
                points.append((V(p) + V(d) * [x * 0.5, y * 0.5, z * 0.5]) * 0.001)
                owners.setdefault(b, []).append(len(points) - 1)
    for ids in [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)]:
        quads.append([first + i for i in ids])


chapel.block = box
chapel.sweep = chapel.lens = chapel.band = chapel.line = chapel.gem = lambda *args, **kwargs: None
chapel.foundations()
chapel.gate()
chapel.sanctuary()
for pt in points:
    pt[1] += np.clip(pt[1] / 16, 0, 0.06)
for s, tag in chapel.sides:
    for z, d in [(-3530, 4230), (680, 3400), (6280, 2870)]:
        box("outer", "", (s * 7890, 2760, z), (2970, 5270, d))
    for x, y, z, w, d, h in [
        (4520, 7890, -270, 2730, 2820, 2580),
        (4670, 10570, 345, 2180, 2310, 2790),
        (4150, 12780, 1190, 1770, 1920, 1860),
        (3040, 14270, 1890, 1710, 1430, 1350),
        (1790, 15260, 2390, 1510, 770, 810),
    ]:
        box("spire", "", (480 + s * x, y, z), (w, h, d), "mantle" + tag)
    box("cover", "", (s * 5390, 2630, -5580), (2910, 4610, 1720))
box("spire", "", (8220, 7710, -2430), (2010, 3660, 2010))
box("spire", "", (8220, 10520, -2420), (1120, 1920, 1210))
box("cover", "", (0, 5670, -5420), (8060, 420, 2100))
box("apse", "", (0, 4620, 7080), (13010, 2160, 750))
box("works", "", chapel.works + 60 * Y, (1180, 2330, 1180), "heart")
box("ceiling", "", (0, 5980, 840), (12400, 1510, 12600))
data = bpy.data.meshes.new(name)
data.from_pydata(points, [], quads)
data.update()
obj = bpy.data.objects.new(name, data)
bpy.context.scene.collection.objects.link(obj)
for key, ids in owners.items():
    obj.vertex_groups.new(name=key).add(ids, 1, "REPLACE")
obj.data.transform(art.ACROSS)
art.BONES[:] = (
    [("base", None, (0, 0, 0)), ("heart", "base", tuple((chapel.works + 60 * Y) * 0.001))]
    + [("door" + tag, "base", (s * 1.78, 1.02, -4.65)) for s, tag in chapel.sides]
    + [("mantle" + tag, "base", (0.48 + s * 4.61, 6.7, 0.84)) for s, tag in chapel.sides]
)
rig = art._rig(name, obj)
actions(rig, name, art.BONES)
art._select([obj, rig], obj)
bpy.ops.export_scene.gltf(
    filepath=str(out / (name + ".glb")),
    export_format="GLB",
    use_selection=True,
    export_yup=True,
    export_animation_mode="NLA_TRACKS",
)
