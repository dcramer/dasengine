"""Turntable and detail photographs of the high mesh. ROUND is for local inspection."""
import _patina
import das_art as art
from das_art import *
from math import sin, cos, pi, radians, exp, tau

V = Vector
stage = int(os.getenv("ROUND", 3))
bpy.context.scene.render.threads_mode = "FIXED"
bpy.context.scene.render.threads = 4


def inspect_model(name, parts):
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 3 if stage == 1 else 6
    scene.cycles.use_denoising = True
    scene.render.use_persistent_data = True
    scene.render.resolution_x = scene.render.resolution_y = 360 if stage == 1 else 440
    center, width, near = {
        "roughneck": ((0,.96,0),2.06, [((0,1.735,-.1),(.25,.1,-1)), ((.1,1.08,-.13),(.5,.15,-1))]),
        "nipper": ((0,.40,-.02),1.51,[((0,.366,-.6),(.46,-.12,-1)),((.16,.55,.06),(1,.5,.4))]),
        "anvil": ((0,1.5,0),9.4,[((1.55,.63,-2.9),(1,.2,-.6)), ((.8,2.32,.76),(.42,.3,-1))])
    }[name.split("-")[0]]
    center = V(center)
    scene.world.use_nodes = True
    scene.world.node_tree.nodes.get("Background").inputs[0].default_value = (.18,.22,.28,1)
    for way, power in [((-.7,1,-1),110),((.6,.6,1),175),((1,.2,-.5),60)]:
        source = bpy.data.lights.new("lamp","AREA")
        source.energy,source.size = power*width**2, width*.64
        obj = bpy.data.objects.new("lamp",source)
        obj.location = center + V(way).normalized()*width*1.34
        obj.rotation_euler = (-V(way)).to_track_quat("-Z","Y").to_euler()
        scene.collection.objects.link(obj)
    camera = bpy.data.cameras.new("eye")
    eye = bpy.data.objects.new("eye",camera)
    scene.collection.objects.link(eye)
    scene.camera = eye
    sides = [(0,.04,-1), (1,.18,-.3), (0,.05,1),(-1,.15,.16),(.2,1,-.28),(-.36,-1,-.22)]
    for i, (aim, direction) in enumerate([(center,d) for d in sides]+near):
        d = V(direction).normalized()
        right = V((0,1,0)).cross(d).normalized()
        camera.type, camera.ortho_scale, camera.lens = ("ORTHO" if i<6 else "PERSP"), width, 39
        eye.matrix_world = Matrix.Translation(V(aim)+d*(width*1.6 if i<6 else .5)) @ Matrix((right,d.cross(right),d)).transposed().to_4x4()
        scene.render.filepath = os.path.join(OUT,f"{name}-{stage}-{i}.png")
        bpy.ops.render.render(write_still=True)
    print(name,art._count(parts),"fine triangles")


if QUICK and "ROUND" in os.environ:
    art._picture = inspect_model


def cuff(at, axis, radius, wide, mat, thick=.005):
    return art._stand(band(radius,wide,thick,stuff=mat,sides=48),at,axis)


def rod(a,b,r,mat,n=24):
    delta = V(b)-V(a)
    return art._stand(tube(r,delta.length,round=min(r*.17,delta.length*.22),sides=n,stuff=mat),
                      (V(a)+V(b))*.5,delta)


def case(at,w,h,d,mat,corner=.02,bevel=.006,turn=(0,0,0)):
    x,y,c = w/2,h/2,min(w*.42,h*.42,corner)
    return plate([(-x+c,-y),(x-c,-y),(x,-y+c),(x,y-c),(x-c,y),(-x+c,y),(-x,y-c),(-x,-y+c)],
                 d,at,turn,round=bevel,steps=3,stuff=mat)


def consolidate():
    """Group fittings before simplification. Keep owners of decals separate for projection."""
    parts=art._all()
    decorated={part.get("on") for part in parts}
    groups={}
    for part in parts:
        if part.get("on") or part.name in decorated or part.get("smooth"):
            continue
        key=(part["skin"],part["bone"],part.data.materials[0],part.get("matters",1))
        groups.setdefault(key,[]).append(part)
    for group in groups.values():
        if len(group)>1:
            join(group)


def log_stage(fn):
    def timed(*args):
        label=fn.__name__+(" "+args[1] if fn.__name__=="_bake" else "")
        start=time.monotonic()
        with open(os.path.join(OUT,"stages"),"a") as log:
            print("Start",label,time.ctime(),file=log,flush=True)
            result=fn(*args)
            print(label,round(time.monotonic()-start,1),"s",file=log)
        return result
    return timed


for name in ("_hide_inside","_spend","_lay_out","_bake"):
    setattr(art,name,log_stage(getattr(art,name)))
