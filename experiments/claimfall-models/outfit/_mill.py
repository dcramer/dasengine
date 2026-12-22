"""Editable master, numeric reduction and glTF export for das_art.

The master keeps the displacement stack live. Export bakes the suit's cast
surface onto the control mesh, or onto a reduction of it for smaller budgets.
"""
from _forge import *
from pathlib import Path
import json

HOME = Path.home()/".local/share/claimfall-models/roughneck"
SUIT = "roughneck"
GUN = "roughneck-rifle"


def scene(name,parts,details,triangles,margin):
    # Save in Blender's Z up frame, with local mesh coordinates in engine space.
    HOME.mkdir(parents=True,exist_ok=True)
    scene = bpy.context.scene
    scene["joints"] = json.dumps(art.BONES)
    scene["ends"] = json.dumps(art.ENDS)
    scene["unit"] = name
    # Keep the paint recipe alongside the castings in the archive. Each
    # material carries its original linear tint, alloy fraction and finish.
    for source in sorted(Path(__file__).parent.glob("*.py")):
        text = bpy.data.texts.get(source.name) or bpy.data.texts.new(source.name)
        text.clear()
        text.write(source.read_text())
        text.use_fake_user = True
    scene.render.threads_mode = "FIXED"
    scene.render.threads = 8
    grit = bpy.data.textures.new("Sand casting","CLOUDS")
    grit.noise_scale,grit.noise_depth = .009,2
    count = art._count(parts)
    for obj in parts:
        obj.matrix_world = art.ACROSS
        if obj["skin"] in ("features","liner"):
            continue
        more = obj.modifiers.new("Metal skin","SUBSURF")
        more.subdivision_type = "SIMPLE"
        more.levels = more.render_levels = 2
        m = obj.modifiers.new("Pore relief","DISPLACE")
        m.texture = grit
        # Fine pores on flesh and mill scale on metal. Sprayed panels
        # and the optical shield are smooth right across the field.
        m.strength = .00018 if obj["skin"]=="face" else .00031
        if obj["skin"].startswith("press-"):
            m.strength = .000035
    graph = bpy.context.evaluated_depsgraph_get()
    full = 0
    for obj in parts:
        mesh = obj.evaluated_get(graph).data
        full += len(mesh.loops)-len(mesh.polygons)*2
    print("ART",name,"base",count,"sculpt",full,flush=True)
    scene["triangles"] = full
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=str(HOME/(name+".blend")),compress=True,copy=True)
    art.MADE.append((name,count))


def write(name,model,stage=False):
    if stage:
        root,parent,at = art.BONES[0]
        art.BONES[:1] = [("stage","",(0,at[1]+.038,0)),(root,"stage",at)]
    model.name = name
    model.data.transform(art.ACROSS)
    if stage:
        rig=art._rig(name,model)
    else:
        from _drill import REST,WEAPON,key
        from _foundry import armature,bind
        rest=WEAPON if name==GUN else REST
        rig=armature(rest,name+" rig")
        bind(model,rig)
        key(rig,rest)
        for track in rig.animation_data.nla_tracks:
            track.name=track.name.split(".")[0]
    art._select([model,rig],model)
    # Collapsing thin closed shapes such as individual whiskers can put
    # two faces on the same three vertices. Run Blender's glTF validation
    # here so the count reports the cleaned mesh for each export.
    before = len(model.data.polygons)
    if model.data.validate():
        print("ART",name,"removed",before-len(model.data.polygons),"faces after reduction")
        if model.data.validate():
            raise art.ArtError(f"{name} still needs repair. Increase the triangle target.")
    folder = Path("target/outfit") if stage else Path(art.OUT)
    folder.mkdir(parents=True,exist_ok=True)
    bpy.ops.export_scene.gltf(filepath=str((folder/(name+".glb")).resolve()),
                              export_format="GLB",use_selection=True,export_apply=False,
                              export_animation_mode="NLA_TRACKS",export_force_sampling=True,
                              export_frame_range=True,export_optimize_animation_size=True,
                              export_yup=True,export_image_format="AUTO",export_extras=True)
    art.MADE.append((name,art._count([model])))


def load(name,goal,rifle=None):
    with bpy.data.libraries.load(str(HOME/(name+".blend"))) as (data,into):
        into.scenes = [data.scenes[0]]
    scene = into.scenes[0]
    art.BONES[:] = json.loads(scene["joints"])
    art.ENDS.clear()
    art.ENDS.update(json.loads(scene["ends"]))
    parts = list(scene.objects)
    for obj in parts:
        obj.matrix_world = Matrix.Identity(4)
        bpy.context.scene.collection.objects.link(obj)
    bpy.data.scenes.remove(scene)
    sizes = {obj:art._count([obj]) for obj in parts}
    total = sum(sizes.values())
    print("ART master",name,total,"goal",goal,flush=True)
    # Prefer to keep edge loops around the stamped work and the knuckles.
    # The face comes out of a very dense voxel merge. Its broad planes have
    # the largest reserve. The eye and brow meshes are a separate group.
    weights = {}
    for obj in parts:
        key = obj["skin"]
        weights[obj] = (.46 if key=="face" else 1.4 if key.startswith("press-")
                        or obj["bone"].startswith("hand") or key=="features" else 1)
    lo,hi = 0.,3.
    for i in range(25):
        scale = (lo+hi)/2
        if sum(sizes[o]*min(1,scale*weights[o]) for o in parts)>goal:
            hi = scale
        else:
            lo = scale
    high = {}
    for obj in parts:
        if obj["skin"].startswith("press-") and os.getenv("COAT","1")=="1":
            fine = obj.copy()
            fine.data = obj.data.copy()
            bpy.context.scene.collection.objects.link(fine)
            art._settle(fine)
            high[obj["skin"]] = fine
        obj.modifiers.clear()
        if lo*weights[obj]<.99999:
            dec = obj.modifiers.new("Field weight","DECIMATE")
            dec.ratio = lo*weights[obj]
            dec.use_collapse_triangulate = True
            art._settle(obj)
        obj.vertex_groups.new(name=obj["bone"]).add(range(len(obj.data.vertices)),1.0,"REPLACE")
    if rifle:
        from _fit import check
        check(rifle,parts)
    if high:
        from _paint import coat
        coat(name,parts,high)
        for fine in high.values():
            bpy.data.objects.remove(fine)
    return join(parts)


def export(suit,gun,review=True):
    from _miner import CARRY
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o)
    gun_model = load(GUN,gun)
    mounted = copy(gun_model)
    mounted.vertex_groups.clear()
    mounted.vertex_groups.new(name="hips").add(range(len(mounted.data.vertices)),1,"REPLACE")
    mounted.data.transform(CARRY)
    model = load(SUIT,suit,gun_model)
    bones,ends = list(art.BONES),dict(art.ENDS)
    art.BONES[:] = [(ROOT,"",(0,0,0))]
    write(GUN,gun_model)
    art.BONES[:] = bones
    art.ENDS.update(ends)
    if review:
        dressed = join([copy(model),mounted])
    write(SUIT,model)
    if review:
        dressed.hide_viewport=dressed.hide_render=True
        bpy.ops.wm.save_as_mainfile(filepath=str(HOME/"drill.blend"),compress=True,copy=True)
        dressed.hide_viewport=dressed.hide_render=False
        write("carry",dressed,True)
