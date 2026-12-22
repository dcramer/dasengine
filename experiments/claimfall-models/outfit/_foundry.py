"""The working file is a skinned, keyed assembly with live surface relief.
The only second model is its other end stop, with the same parts and pivots."""
from _quarry import *


MASTER=MILL/"anvil.blend"
SAMPLES=120


def armature(rest,name):
    rig=bpy.data.objects.new(name,bpy.data.armatures.new(name))
    bpy.context.scene.collection.objects.link(rig)
    art._select([rig],rig)
    bpy.ops.object.mode_set(mode="EDIT")
    for key,(parent,frame) in rest.items():
        b=rig.data.edit_bones.new(key)
        b.head=art.ACROSS @ frame.translation
        b.tail=b.head+V((0,.1,0))
        if parent:
            b.parent=rig.data.edit_bones[parent]
    bpy.ops.object.mode_set(mode="OBJECT")
    return rig


def animate(rig,planted=False):
    rest=frames(int(planted))
    previous={}
    for i in range(SAMPLES+1):
        f=i/SAMPLES
        deltas=changes(1-f if planted else f,rest)
        for key,(parent,bind) in rest.items():
            if key.startswith(('link.','drive.','idler.','bogey','pod.')):
                continue
            m=deltas[key]
            if parent:
                m=deltas[parent].inverted() @ m
            c=bind.translation
            m=art.ACROSS @ T(-c) @ m @ T(c) @ art.ACROSS
            bone=rig.pose.bones[key]
            bone.location=m.translation
            turn=m.to_quaternion()
            if key in previous and turn.dot(previous[key])<0:
                turn.negate()
            previous[key]=turn
            bone.rotation_quaternion=turn
            bone.keyframe_insert('location',frame=i+1)
            bone.keyframe_insert('rotation_quaternion',frame=i+1)
    rig.animation_data.action.name="stow" if planted else "deploy"
    bpy.context.scene.frame_set(1)


def clips(rig):
    """Isolate the slides in a separate action so firing never deploys the feet."""
    def track():
        data=rig.animation_data
        action=data.action
        data.action=None
        row=data.nla_tracks.new()
        row.name=action.name
        take=row.strips.new(action.name,1,action)
        take.action_slot=action.slots[0]
        return row
    track()
    for side in "lr":
        bone=rig.pose.bones["short."+side]
        for frame,amount in [(1,0),(3,1),(5,.84),(11,.08),(15,0)]:
            bone.location=art.ACROSS @ V((0,0,.156*amount))
            bone.keyframe_insert("location",frame=frame)
    rig.animation_data.action.name="recoil"
    track().mute=True
    bpy.context.scene.frame_set(1)


def bind(obj,rig):
    obj.parent=rig
    obj.modifiers.new("Mechanism","ARMATURE").object=rig


def save(name,parts,*unused):
    MILL.mkdir(parents=True,exist_ok=True)
    for source in sorted(Path(__file__).parent.glob("*.py")):
        text=bpy.data.texts.new(source.name)
        text.write(source.read_text())
        text.use_fake_user=True
    scene=bpy.context.scene
    scene.frame_start,scene.frame_end=1,SAMPLES+1
    scene.render.fps=30
    scene.render.threads_mode="FIXED"
    scene.render.threads=8
    rig=armature(REST,'links')
    animate(rig)
    clips(rig)
    count=art._count(parts)
    scene["shop"]=count
    grit=bpy.data.textures.new("Mill scale","CLOUDS")
    grit.noise_scale=.011
    grit.noise_depth=2
    for obj in parts:
        obj.matrix_world=art.ACROSS
        obj.vertex_groups.new(name=obj["bone"]).add(range(len(obj.data.vertices)),1.,"REPLACE")
        m=obj.modifiers.new("Casting","SUBSURF")
        m.subdivision_type="SIMPLE"
        m.levels=m.render_levels=2 if not obj["skin"].startswith("link") else 1
        m=obj.modifiers.new("Relief","DISPLACE")
        m.texture=grit
        m.strength=.00055 if obj["skin"] in ("yoke","drive","ground") else .00013
        bind(obj,rig)
    graph=bpy.context.evaluated_depsgraph_get()
    full=0
    for part in parts:
        mesh=part.evaluated_get(graph).data
        full+=len(mesh.loops)-len(mesh.polygons)*2
    scene["evaluated"]=full
    for obj in parts:
        for mod in obj.modifiers:
            if mod.type=="SUBSURF":
                mod.levels=0
    print("ART source",count,full,flush=True)
    bpy.context.preferences.filepaths.save_version=0
    bpy.ops.wm.save_as_mainfile(filepath=str(MASTER),compress=True,copy=True)
    art.MADE.append((name,count))
    if os.getenv("MASTER_ONLY"):
        return
    derive(int(os.getenv("TARGET","985000")))


def write(name,objects,rig):
    model=join(objects)
    model.name=name
    model.data.transform(art.ACROSS)
    if model.data.validate():
        print("ART cleaned duplicate faces",name)
        assert not model.data.validate()
    bind(model,rig)
    art._select([model,rig],model)
    Path(art.OUT).mkdir(parents=True,exist_ok=True)
    bpy.ops.export_scene.gltf(filepath=str((Path(art.OUT)/(name+".glb")).resolve()),
          export_format='GLB',use_selection=True,export_apply=False,
          export_yup=True,export_image_format='AUTO',export_extras=True,
          export_nla_strips_merged_animation_name="stow",
          export_animation_mode='NLA_TRACKS' if name=="anvil" else 'ACTIVE_ACTIONS',
          export_force_sampling=True,
          export_frame_range=True,export_optimize_animation_size=True)
    print("ART field",name,art._count([model]),flush=True)


def derive(limit):
    bpy.ops.wm.open_mainfile(filepath=str(MASTER),load_ui=False)
    scene=bpy.context.scene
    rig=next(o for o in scene.objects if o.type=="ARMATURE")
    parts=[o for o in scene.objects if o.type=="MESH"]
    # First remove the render stack. The shop parts themselves have the
    # radii and openings. Do this before making the graph evaluate again.
    for obj in parts:
        obj.modifiers.clear()
        obj.parent=None
        obj.matrix_world=Matrix.Identity(4)
    weights=[1.26 if o["skin"].startswith(("drive","rail","yoke","mantlet")) else 1 for o in parts]
    sizes=[art._count([o]) for o in parts]
    lo,hi=0,1
    for _ in range(26):
        m=.5*(lo+hi)
        if sum(n*min(m*w,1) for n,w in zip(sizes,weights))>limit:
            hi=m
        else:
            lo=m
    for obj,w in zip(parts,weights):
        if w*lo<.9999:
            dec=obj.modifiers.new("Field weight","DECIMATE")
            dec.ratio=w*lo
            dec.use_collapse_triangulate=True
            art._settle(obj)
            obj.data.validate()
    print("ART reduced",art._count(parts),flush=True)
    from _quarry_paint import coat
    coat(parts)
    # Duplicate only after painting so the two states cannot drift apart.
    other=[]
    moves=changes(1,REST)
    for obj in parts:
        child=obj.copy()
        child.data=obj.data.copy()
        bpy.context.scene.collection.objects.link(child)
        child.data.transform(moves[child["bone"]])
        other.append(child)
    write("anvil",parts,rig)
    end=armature(frames(1),"locks")
    animate(end,True)
    write("anvil-planted",other,end)
    art.MADE.extend([("anvil",limit),("anvil-planted",limit)])
