"""Make one master in mm. All cuts are generated here, before sampling."""

from pathlib import Path
import sys, json, importlib

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).parent))
import form
from chapel import *

args = sys.argv[sys.argv.index("--") + 1 :]
model, version = args[:2]
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.threads_mode = "FIXED"
scene.render.threads = 6
form.density = 1 if grey else 10 if model == "spindle" else 8 if model != "votive" else 5
bone(B, None, (0, 0, 0))
importlib.import_module(model).make()
lo, hi = (
    np.array([o.bound_box for o in objects]).reshape(-1, 3).min(0),
    np.array([o.bound_box for o in objects]).reshape(-1, 3).max(0),
)
print("Design", lo, hi)
for o in objects:
    o.data.transform(art.ACROSS)
scene["skeleton"] = json.dumps(rig)
print(
    "Master",
    len(objects),
    "pieces",
    len(rig),
    "bones",
    sum(len(o.data.loop_triangles) for o in objects),
    "triangles",
)
bpy.context.preferences.filepaths.save_version = 0
folder = out / model / version if grey else master.parents[1] / model
folder.mkdir(exist_ok=True, parents=True)
bpy.ops.wm.save_as_mainfile(filepath=str(folder / (model + ".blend")), compress=True)
