"""Keep the articulated, displaced master. Cut the field model from its cages."""
import os
from pathlib import Path
from _airframe import *
from _foundry import bind,armature

MASTER=Path.home()/".local/share/claimfall-models/medlift/medlift.blend"


def save(name,parts,*unused,master=MASTER,rest=REST,animate=actions,proxy=False):
    scene=bpy.context.scene
    scene.render.threads_mode="FIXED"
    scene.render.threads=8
    rig=armature(rest,name+" rig")
    animate(rig)
    scene["shop"]=art._count(parts)
    print("ART controls",scene["shop"],flush=True)
    for obj in parts:
        obj.matrix_world=art.ACROSS
        if obj["skin"]=="lightshaft":
            for tag,high in (("base",True),("projector",False)):
                indices=[v.index for v in obj.data.vertices if (v.co.y>.92)==high]
                obj.vertex_groups.new(name=tag).add(indices,1.,"REPLACE")
        else:
            obj.vertex_groups.new(name=obj["bone"]).add(range(len(obj.data.vertices)),1.,"REPLACE")
    limit=int(os.getenv("TARGET","915000" if name=="muster-hall" else "945000"))
    if proxy or os.getenv("DRAFT"):
        derive(limit,False,master,proxy,name)
        return
    master.parent.mkdir(parents=True,exist_ok=True)
    for file in sorted(Path(__file__).parent.glob("*.py")):
        source=bpy.data.texts.new(file.name)
        source.write(file.read_text())
        source.use_fake_user=True
    grit=bpy.data.textures.new("Foundry pits","CLOUDS")
    grit.noise_scale=.006
    grit.noise_depth=2
    for obj in parts:
        sub=obj.modifiers.new("Tooling","SUBSURF")
        sub.subdivision_type="SIMPLE"
        sub.levels=sub.render_levels=2
        relief=obj.modifiers.new("Surface","DISPLACE")
        relief.texture=grit
        relief.strength=.00011 if obj["skin"].startswith("press-") else .00038
        bind(obj,rig)
    graph=bpy.context.evaluated_depsgraph_get()
    total=0
    for obj in parts:
        m=obj.evaluated_get(graph).data
        total+=len(m.loops)-2*len(m.polygons)
        obj.modifiers[0].levels=0
    print("ART full",total,flush=True)
    scene["evaluated"]=total
    bpy.context.preferences.filepaths.save_version=0
    bpy.ops.wm.save_as_mainfile(filepath=str(master),compress=True,copy=True)
    derive(limit,master=master,name=name)


def derive(limit,reload=True,master=MASTER,proxy=False,name="medlift"):
    if reload:
        bpy.ops.wm.open_mainfile(filepath=str(master),load_ui=False)
    scene=bpy.context.scene
    rig=next(o for o in scene.objects if o.type=="ARMATURE")
    parts=[o for o in scene.objects if o.type=="MESH"]
    for obj in parts:
        obj.modifiers.clear()
        obj.parent=None
        obj.matrix_world=Matrix.Identity(4)
    weights=[1.38 if o["skin"].startswith(("foil","rotor","cockpit","lens","ramp","counter","works","turnstile","gate")) else 1 for o in parts]
    sizes=[art._count([o]) for o in parts]
    lo,hi=0,1
    for _ in range(26):
        ratio=(lo+hi)/2
        if sum(n*min(1,ratio*w) for n,w in zip(sizes,weights))>limit:
            hi=ratio
        else:
            lo=ratio
    for obj,w in zip(parts,weights):
        if w*lo<.9999 and obj["skin"]!="lightshaft":
            dec=obj.modifiers.new("Field","DECIMATE")
            dec.ratio=w*lo
            dec.use_collapse_triangulate=True
            art._settle(obj)
            obj.data.validate()
    from _buspaint import coat
    if not proxy:
        coat(parts)
    model=join(parts)
    model.name=name
    model.data.transform(art.ACROSS)
    model.data.validate()
    bind(model,rig)
    art._select([model,rig],model)
    Path(art.OUT).mkdir(parents=True,exist_ok=True)
    bpy.ops.export_scene.gltf(filepath=str((Path(art.OUT)/(name+".glb")).resolve()),
          export_format='GLB',use_selection=True,export_apply=False,
          export_yup=True,export_image_format='AUTO',export_extras=True,
          export_animation_mode='NLA_TRACKS',export_force_sampling=True,
          export_frame_range=True,export_optimize_animation_size=True)
    art.MADE.append((name,art._count([model])))
