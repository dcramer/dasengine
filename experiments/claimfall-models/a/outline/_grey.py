"""Grey studies. Retain das_art modelling, checks and rigging, skip UVs and baking."""
from math import sin, cos, tau, pi, radians, degrees, sqrt, atan2
import das_art as art
from das_art import *

V = Vector
SIDES = (-1, 1)
ROOT = "base"


def grey(name, value, light=0):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    shader = m.node_tree.nodes.get("Principled BSDF")
    shader.inputs["Base Color"].default_value = (value, value, value, 1)
    shader.inputs["Roughness"].default_value = .62
    shader.inputs["Emission Color"].default_value = (light, light, light, 1)
    shader.inputs["Emission Strength"].default_value = 1
    return m


joint = grey("flex", .092)
dark = grey("base", .208)
mid = grey("plate", .37)
pale = grey("cap", .565)
bright = grey("visor", .94, .44)


def export(name, parts, details, triangles, margin):
    if details:
        raise art.ArtError("Outline contains decals. Remove on= from the study.")
    for part in parts:
        group = part.vertex_groups.new(name=part["bone"])
        group.add(range(len(part.data.vertices)), 1.0, "REPLACE")
    model = join(parts)
    model.name = name
    model.data.transform(art.ACROSS)
    rig = art._rig(name, model)
    art._select([model, rig], model)
    bpy.ops.export_scene.gltf(filepath=os.path.join(art.OUT, name+".glb"),
                              export_format="GLB", use_selection=True, export_apply=False,
                              export_yup=True, export_image_format="NONE", export_texcoords=False)
    art.MADE.append((name, art._count([model])))


# Leave check.py's independent inspection pass alone.
if art._export.__name__ == "_export":
    art._export = export


@contextmanager
def shape(name, warden=False):
    art.BONES.clear()
    art.ENDS.clear()
    if warden:
        skeleton("../../../../games/lowlight/client/models/warden.model")
    else:
        art.BONES.append((ROOT, "", (0, 0, 0)))
    with asset(name), bone("hips" if warden else ROOT):
        yield


def solid(at, size, mat=mid, radius=.025, turn=(0,0,0), taper=None):
    return box(size, at, turn=turn, round=radius, steps=4, stuff=mat, taper=taper)


def pin(a, b, r, mat, sides=36):
    delta = V(b)-V(a)
    part = tube(r, delta.length, round=min(.16*r,.17*delta.length), sides=sides, stuff=mat)
    return art._stand(part, (V(a)+V(b))*.5, delta)


def loft(rows, mat, power=2.4, sides=48, bevel=.007):
    """Sections are height, half-width, half-depth and optional fore/aft offset.
    Signed superellipse sections preserve arcs while making a broad crown."""
    def section(form, y, w, d, z=0):
        def curve(v):
            return math.copysign(abs(v)**(2/power),v)
        return [form.verts.new((w*curve(sin(i*tau/sides)), y, z-d*curve(cos(i*tau/sides))))
                for i in range(sides)]

    def build(form):
        rings = [section(form,*row) for row in rows]
        form.faces.new(rings[0])
        for a,b in zip(rings,rings[1:]):
            for i in range(sides):
                form.faces.new([a[i-1],a[i],b[i],b[i-1]])
        form.faces.new(rings[-1])
    part = art._new(art._mesh(build),mat,None,"loft")
    art._round(part,bevel,3,angle=32)
    return part


@contextmanager
def move(matrix):
    previous = set(art._all())
    yield
    for item in art._all():
        if item not in previous:
            item.matrix_world = matrix @ item.matrix_world
    bpy.context.view_layer.update()


def fit(width=None, height=None, length=None, floor=True):
    parts = art._all()
    for part in parts:
        art._settle(part)
    coords = [v.co.copy() for p in parts for v in p.data.vertices]
    lo, hi = [V(tuple(op(v[i] for v in coords) for i in range(3))) for op in (min,max)]
    ratio = [target/d if target else 1 for d,target in zip(hi-lo,(width,height,length))]
    mat = Matrix.Diagonal((*ratio,1)) @ Matrix.Translation((0,-lo.y if floor else 0,0))
    for p in parts:
        p.data.transform(mat)
    return mat


def scale_figure(at, yaw):
    """Unarmoured 1.90 m person, on the same floor."""
    with move(Matrix.Translation(at) @ Matrix.Rotation(radians(yaw),4,"Y")):
        ball((.175,.246,.21), (0,1.777,-.015), stuff=pale)
        limb((0,1.53,0),(0,1.675,0),.077,stuff=pale)
        loft([(.87,.14,.09),(.97,.183,.121),(1.15,.145,.108),
              (1.43,.206,.134),(1.53,.202,.11),(1.59,.09,.072)],pale)
        for s in SIDES:
            limb((s*.095,.94,0),(s*.117,.53,-.016),.095,.068,stuff=pale)
            limb((s*.117,.53,-.016),(s*.142,.099,.012),.071,.043,stuff=pale)
            solid((s*.142,.052,-.046),(.121,.104,.245),pale,.047)
            limb((s*.185,1.488,0),(s*.249,1.205,.035),.077,.051,stuff=pale)
            limb((s*.249,1.205,.035),(s*.24,.91,-.047),.059,.04,stuff=pale)
            ball((.085,.165,.09),(s*.24,.881,-.052),stuff=pale)


@contextmanager
def stage(name,height,warden=False):
    """shot puts its ground plane 4% up the bounding box. Add a review-only
    parent pivot. Opposite half turns 2% apart put the soles back on the plane."""
    with shape(name,warden):
        root,parent,at = art.BONES[0]
        art.BONES[:1] = [("stage","",(0,at[1]+.02*height,0)),(root,"stage",at)]
        yield
