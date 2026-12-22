"""Lightweight form check on a temporary copy only. Use Blender -b target/glut/needler/look.blend."""

from pathlib import Path
import sys

import bpy

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from bake import buffers, indices, np

path = Path(bpy.data.filepath)
if path.resolve() not in [
    Path(f"target/glut/{name}/look.blend").resolve() for name in ("needler", "old-hunger", "skimmer", "nest")
]:
    raise RuntimeError("Make a copy at target/glut/<model>/look.blend before reducing it for inspection.")
bpy.context.preferences.edit.use_global_undo = False
hunger = bpy.context.scene.get("creature") == "old-hunger"
if hunger:
    import hunger_uv
    from carve import art

    sheets = set()
for part in bpy.context.scene.objects:
    if part.type != "MESH":
        continue
    p, tri = buffers(part)
    faces = indices(p, tri, max(24, int(len(tri) * 0.0027)))
    if hunger:
        centres = p[faces].mean(1) @ np.array(art.ACROSS.inverted())[:3, :3].T
        sheets.update(hunger_uv.atlas(part, part["skin"], centres, faces))
    ids, compact = np.unique(faces.ravel(), return_inverse=True)
    data = bpy.data.meshes.new(part.name)
    data.from_pydata(p[ids], [], compact.reshape(-1, 3))
    data.materials.append(part.data.materials[0])
    data.shade_smooth()
    old = part.data
    part.data = data
    bpy.data.meshes.remove(old)
if hunger:
    print(len(sheets), "materials", " ".join(sorted(sheets)))
bpy.context.scene.render.threads_mode = "FIXED"
bpy.context.scene.render.threads = 8
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(path), compress=True)
