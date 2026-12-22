"""Reopen the saved masters without changing them. Run in background Blender."""

import json
from pathlib import Path
import bpy
import numpy as np

home = Path.home() / ".local/share/claimfall-models"
for name in ("votive", "sanctum", "spindle", "still"):
    path = home / name / (name + ".blend")
    bpy.ops.wm.open_mainfile(filepath=str(path), load_ui=False, use_scripts=False)
    scene = bpy.context.scene
    bones = {b for b, parent, at in json.loads(scene["skeleton"])}
    assert not bpy.data.libraries, f"Pack linked pieces before using {path} elsewhere."
    count = 0
    for o in scene.objects:
        data = o.data
        assert o["bone"] in bones, f"Restore the attachment of {o.name}."
        rows, cols, *_ = o["grid"]
        assert len(data.vertices) == rows * cols, f"Restore the sweep of {o.name}."
        coords = np.empty(3 * rows * cols, "f")
        data.vertices.foreach_get("co", coords)
        assert np.isfinite(coords).all(), f"Rebuild the invalid positions on {o.name}."
        assert not data.validate(), f"Rebuild damaged topology on {o.name}."
        count += len(data.loop_triangles)
    print(path, path.stat().st_size, "bytes", count, "triangles", len(bones), "bones")
