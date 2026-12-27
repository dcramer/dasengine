# /// script
# dependencies = ["pillow==11.3.0"]
# ///
"""Rebuild from the repository root (append --check for a byte comparison):

    taskset -c 0-3 uv run games/telescope/client/tools/fasteners_models.py

All dimensions in mm. Z=0 is the washer contact plane, +Z points out
towards the head, +X marks the index or long arm at zero roll. Model.export
pre-inverts X and Z exactly as in eq_gear.pack. Do NOT apply IMPORT.
Spin about local Z and back out along +Z. For captive travel use 10 mm
on the bolts, 6 mm on the 8 mm focuser screw and just 90° on the clutch.
For the recessed seats see eq_models.py. On the retained castings use
cw5 (0,0,-72.5) along -Z, larkspur80 (-23,39,414) along -X and Big Tub
(0,-7,30) along +Z in the fixed eyepiece socket frame. These are tangent
mounts, with the shank entering the solid surface.
"""
from math import cos, sin, tau
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

sys.dont_write_bytecode = True
from eq_models import Model, O, X, Y, Z, finishes

finishes.update({
    "silver": ("eef1f2", .39, .55),
    "brass": ("dfaa52", .27, .87),
    "oxide": ("171c24", .37, .65),
    "red": ("f03924", .28, .43),
})


def ray(i, count):
    a = tau*(i % count)/count
    return X*cos(a) + Y*sin(a)


def thread(m, length, radius, turns, washer, count, mat="steel"):
    """One continuous right handed helix with runout at each end."""
    sides = 24
    pitch = 1.25 if radius == 4 else (length-1)/(turns+1)
    margin = (length-pitch*(turns+1))/2
    root = radius-.45*pitch
    m.turn(O, Z, [(0, -length), (root-.4, -length, mat),
                  (root, margin-length, mat)], sides)

    def section(i):
        # At the seam the next turn starts exactly one pitch higher.
        d = ray(i, sides)
        yield d*root - Z*(length-margin)
        for turn in range(turns):
            base = margin-length + pitch*(turn+i/sides)
            for t, r in [(0, root), (.41, radius), (.59, radius), (1, root)]:
                if t == 0 and turn:
                    continue
                yield d*r + Z*(base+pitch*t)
        yield d*root - Z*margin
        yield d*root

    for i in range(sides):
        a, b = list(section(i)), list(section(i+1))
        for j in range(1, len(a)):
            face = [a[j-1], b[j-1], b[j], a[j]]
            if (face[1]-face[2]).length() < 1e-6:
                del face[2]
            if (face[-1]-face[0]).length() < 1e-6:
                face.pop()
            m.face(mat, face)
    # Join the two facet counts on the flat contact plane, sharing
    # every edge with both the shank and the washer.
    i = j = 0
    while i < sides or j < count:
        a, b = ray(i, sides)*root, ray(j, count)*radius
        if (i+1)*count <= (j+1)*sides:
            i += 1
            m.face(washer, [a, ray(i, sides)*root, b])
        else:
            j += 1
            m.face(washer, [a, ray(j, count)*radius, b])
    return radius


def fluted(m, base, top, radius, grip, edge, index):
    # Round shoulders flowing into 20 scallops. Carry the index down one
    # rib and around the bevel so it reads both head-on and in silhouette.
    count = 80
    def profile(j):
        r = radius - [0, .25, 1.65, .25][j % 4]
        d = ray(j, count)
        return [d*rad + Z*z for rad, z in [
            (radius-2, base), (r, base+1.6), (r, top-1.6),
            (radius-2, top), (6, top)]]

    for i in range(count):
        a, b = profile(i), profile(i+1)
        for k, mat in enumerate((edge, grip, edge, edge)):
            if k == 1 and i % 4 in (1, 2):
                mat = "oxide"
            if i in (0, count-1):
                mat = index
            m.face(mat, [a[k], b[k], b[k+1], a[k+1]])
    m.turn(O, Z, [(6, top), (5.5, top-.5, "oxide"), (4.6, top-.5, "black"),
                  (4.2, top-.1, edge), (0, top-.1, edge)], count)


def altitude_jack(m, at, axis):
    """Captive T-bolt on each altitude housing, integral to eq_head."""
    m.turn(at, axis, [(8, 12), (8, 14, "nickel"), (7, 15, "steel"),
                      (5, 15, "nickel"), (5, 31, "steel"), (8, 31, "black"),
                      (9, 32, "black"), (9, 46, "black"), (8, 47, "nickel"),
                      (0, 47, "black")], 24)
    bar = at + axis*39
    m.drum(bar, X, -28, 28, 3.5, "steel", 16, .5)
    for side in (-X, X):
        m.drum(bar, side, 25, 32, 5, "black", 16)


def pier_bolt(m):
    r = thread(m, 12, 4, 8, "brass", 80)
    m.turn(O, Z, [(r, 0), (9.2, 0, "brass"), (9.5, .3, "brass"),
                  (9.5, 1.2, "brass"), (9.2, 1.5, "brass"), (7.5, 1.5, "brass"),
                  (7.5, 3.4, "steel"), (8.1, 4, "nickel"), (10.5, 4, "black")], 80)
    fluted(m, 4, 18, 12.5, "oxide", "black", "silver")


def saddle_knob(m):
    r = thread(m, 18, 4, 12, "gold", 80)
    m.turn(O, Z, [(r, 0), (9.5, 0, "gold"), (10, .5, "gold"),
                  (10, 2, "gold"), (9.5, 2.5, "brass"), (11, 2.5, "black")], 80)
    fluted(m, 2.5, 24, 13, "gold", "gold", "oxide")


def clutch_knob(m):
    m.turn(O, Z, [(0, -10), (4.4, -10, "steel"), (5, -9.4, "steel"),
                  (5, 0, "steel"), (9, 0, "brass"), (9.5, .5, "gold"),
                  (9.5, 3.5, "brass"), (9, 4, "gold"), (8, 4, "brass"),
                  (8, 6, "black")], 40)
    # The arm projects along local +X. Broad thumb pad, clipped heel,
    # bright enamel pip and a turned retainer with a recessed hex keyway.
    m.prism(Z*10, X, Y, [(-11, -5), (-7, -9), (1, -10), (30, -7),
                         (34, -4), (34, 4), (30, 7), (1, 10), (-7, 9), (-11, 5)],
            9, "black", 1.6)
    m.turn(O, Z, [(7, 14), (7, 15, "oxide"), (6.3, 15.8, "nickel"),
                  (5.5, 15.8, "steel"), (5.1, 16.2, "black"), (0, 16.2, "black")])
    m.turn(O, Z, [(4, 16), (4, 16.8, "steel"), (3.5, 17.3, "nickel"),
                  (2.4, 17.3, "steel"), (2.4, 16, "oxide")], 6)
    m.turn(X*26, Z, [(4.4, 14), (4.4, 15.1, "oxide"), (3.9, 15.7, "pearl"),
                     (3.2, 15.7, "pearl"), (2.9, 16, "red"), (0, 16, "red")], 24)


def diamond(m, radius, bottom, top, count, rows, mat):
    """Stagger alternate rows by half a tooth. A raised apex between
    four valley vertices gives each diamond four distinct specular facets.
    """
    def point(i, j, lift=0):
        return ray(i, count)*(radius-.45+lift) + Z*(bottom+(top-bottom)*j/rows)

    for j in range(rows+1):
        for n in range(count):
            i = n + .5*(j % 2)
            a, b = point(i, j), point(i+1, j)
            mid = point(i+.5, j, .45 if 0 < j < rows else 0)
            if j < rows:
                c = point(i+.5, j+1)
                m.face(mat, [a, mid, c])
                m.face(mat, [mid, b, c])
            if j:
                c = point(i+.5, j-1)
                m.face(mat, [a, c, mid])
                m.face(mat, [mid, c, b])


def thumbscrew(m, radius, height, length, shaft, turns, count, rows, metal, trim):
    r = thread(m, length, shaft, turns, trim, 2*count, metal)
    neck = radius*.65
    m.turn(O, Z, [(r, 0), (neck, 0, trim), (neck+.5, .5, trim),
                  (neck+.5, 1.7, trim), (neck, 2.2, trim), (radius-1.5, 2.2, metal),
                  (radius-.45, 3.25, metal)], 2*count)
    diamond(m, radius, 3.25, height-2, count, rows, metal)
    m.turn(O, Z, [(radius-.45, height-2), (radius-1.25, height-1.2, metal),
                  (neck, height-1.2, metal), (neck, height-.5, trim),
                  (neck-.5, height, trim)], 2*count)
    # Inlaid sector on the crown. Shared edges, no decal above the plane.
    for i in range(2*count):
        mat = "oxide" if i in (0, 1, 2*count-1, 2*count-2) else trim
        m.face(mat, [Z*height, Z*height + ray(i, 2*count)*(neck-.5),
                     Z*height + ray(i+1, 2*count)*(neck-.5)])


def cw_knob(m):
    thumbscrew(m, 13.5, 22, 12, 5, 7, 36, 12, "steel", "brass")


def focuser_screw(m):
    thumbscrew(m, 7.5, 13, 8, 2.5, 5, 24, 6, "brass", "gold")


if __name__ == "__main__":
    pack = Path(__file__).resolve().parents[1] / "assets/fasteners.pack"
    with TemporaryDirectory() as folder:
        files = []
        for build in (pier_bolt, saddle_knob, clutch_knob, cw_knob, focuser_screw):
            model = Model()
            build(model)
            model.export(Path(folder), build.__name__)
            files.append(str(Path(folder) / f"{build.__name__}.gltf"))
        output = Path(folder) / pack.name if "--check" in sys.argv else pack
        subprocess.run(["cargo", "das", "import", str(output), "pixels=38000", *files], check=True)
        if output != pack and output.read_bytes() != pack.read_bytes():
            sys.exit(f"{pack} differs. Run {__file__} without --check to regenerate it.")
