"""Local das_art primitives used throughout the Outfit."""
from math import sin, cos, tau, pi, radians, degrees, sqrt, atan2
import das_art as art
from das_art import *

V = Vector
SIDES = (-1, 1)
ROOT = "base"


@contextmanager
def shape(name, warden=False):
    art.BONES.clear()
    art.ENDS.clear()
    if warden:
        skeleton("../../../games/lowlight/client/models/warden.model")
    else:
        art.BONES.append((ROOT, "", (0, 0, 0)))
    with asset(name), bone("hips" if warden else ROOT):
        yield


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
