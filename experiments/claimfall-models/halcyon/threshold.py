"""Threshold chapel. All dimensions in millimetres. Face towards negative Z."""
import json,sys
from pathlib import Path
sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
import form
from form import *
from chapel import *
from mathutils import Matrix

def make():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene=bpy.context.scene
    scene.render.threads_mode="FIXED"
    scene.render.threads=6
    form.density=5
    bone("base",None,(0,0,0))
    bone("axis","base",centre)
    bone("wheel","axis",centre)
    bone("lamp","axis",centre)
    bone("glory","base",(480,361,840))
    bone("pulse","axis",centre)
    bone("heart","base",works)
    bone("runner","base",(0,980,-4910))
    bone("roll","base",(0,1280,-4420))
    for s,tag in sides:
        bone("door"+tag,"base",(s*1780,960,-4650))
        bone("mantle"+tag,"base",(s*5610,5100,1080))
    foundations()
    gate()
    sanctuary()
    vault()
    spires()
    wheel()
    if not grey:
        from tracery import dress
        dress()
    lo,hi=np.array([o.bound_box for o in objects]).reshape(-1,3).min(0),np.array([o.bound_box for o in objects]).reshape(-1,3).max(0)
    print("Design bounds",lo,hi,flush=True)
    for o in objects:
        o.data.transform(art.ACROSS)
    scene["skeleton"]=json.dumps(rig)
    print("Master",len(objects),"pieces",len(rig),"bones",sum(len(o.data.loop_triangles) for o in objects),"triangles")
    bpy.context.preferences.filepaths.save_version=0
    path=out/"threshold-grey.blend" if grey else master.parents[1]/"threshold/threshold.blend"
    path.parent.mkdir(exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=str(path),compress=True)
make()
