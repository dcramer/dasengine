"""Refit the original e32 inside gear.pack with Blender 5.2 and house_props' pack tool.

  taskset -c 8-11 python3 -B games/telescope/client/tools/eyepiece32.py ORIGINAL_GEAR_PACK OUTPUT_PACK

Use the gear.pack from 7d00f69e as the original. Work in the packed +Y
frame to keep the grip, shoulder, rubber cup and undercut at every LOD.
"""
import gzip
from math import atan2, cos, exp, hypot, sin, sqrt
from pathlib import Path
from struct import Struct
import subprocess
import sys
from tempfile import TemporaryDirectory

# das_asset::put_point for untextured static geometry.
POINT = Struct("<3f6h8B8x")


def point(pos, normal, finish):
    rgb, rough, metal = finish
    return POINT.pack(*pos, *(round(n*32767) for n in normal), 0, 0, 0,
                      *rgb, 255, rough, metal, 0, 0)


def coating(x, z):
    # Fractional lens coordinates. Keep the centre dark, with green
    # interference across the shoulder and a narrow plum reflection at
    # grazing incidence. The curved normals carry the moving highlight.
    r = hypot(x, z)
    green = exp(-((r-.72)/.29)**2)
    plum = exp(-((r-.97)/.10)**2)
    sky = exp(-((z+.42*x+.5)/.22)**2)
    return ((round(11+68*plum+19*sky), round(28+74*green-20*plum+39*sky),
             round(44+41*green+48*plum+33*sky)), 24, 92)


def cell(seat, eye, level):
    """Turn a single section from the existing seat to the optical axis."""
    from mathutils import Vector

    black = ((21, 25, 31), 92, 132)
    edge = ((64, 72, 79), 74, 185)
    flock = ((9, 11, 14), 232, 0)
    sign = 1 if eye else -1
    # Follow the actual surviving ring, including irregular decimation.
    seat = sorted(seat, key=lambda p: atan2(-p[2]*sign, p[0]))
    rays = [(x/hypot(x, z), z/hypot(x, z)) for x, _, z in seat]
    if eye:
        section = [(14.4, 47.5, None), (14.4, 51.7, black), (14.1, 52., edge),
                   (13.75, 52., black), (13.5, 51.75, black), (13.5, 51.1, flock)]
    else:
        section = [(14.34, 23.2, None), (13.5, 23.2, flock), (13.5, 20.8, flock)]

    # 27 mm clear aperture. Spherical surfaces with analytic vertex normals
    # even on the lower levels. Heights are measured outwards in mm.
    curvature = 48 if eye else 72
    rim = sqrt(curvature**2 - 13.5**2)
    height = section[-1][1]
    for fraction in [(1., .94, .86, .72, .55, .35, .17, 0.),
                     (1., .90, .70, .42, 0.), (1., .73, .36, 0.)][level][1:]:
        r = fraction*13.5
        section.append((r, height + sqrt(curvature**2 - r*r) - rim, None))

    def vertex(ray, r, y, pos=None):
        x, z = ray
        if finish:
            normal = Vector((x*dy, -sign*dr, z*dy)).normalized()
            paint = finish
        else:
            normal = (x*r/curvature, sign*sqrt(1-(r/curvature)**2), z*r/curvature)
            paint = coating(x*r/13.5, z*r/13.5)
        return point(pos or (x*r*.001, sign*y*.001, z*r*.001), normal, paint)

    for (r, y, _), (s, h, finish) in zip(section, section[1:]):
        dr, dy = s-r, h-y
        outer = [vertex(ray, r, y, seat[i] if y == section[0][1] else None)
                 for i, ray in enumerate(rays)]
        inner = [vertex(ray, s, h) for ray in rays]
        for i in range(len(rays)):
            yield outer[i-1] + outer[i] + inner[i]
            if s:
                yield outer[i-1] + inner[i] + inner[i-1]


def enamel(label, panel):
    """Join the raised lettering to its backing instead of stacking two faces."""
    from mathutils import Vector
    from mathutils.geometry import delaunay_2d_cdt

    # Unwrap just the front panel. Keep its boundary and all the original
    # lettering vertices. Constrain each meridian so the fill follows the barrel.
    positions = {}

    def index(p):
        return positions.setdefault(p[:3], len(positions))

    glyphs = [[index(p) for p in reversed(tri)] for tri in label]
    columns = {}
    for tri in panel:
        for p in tri:
            columns.setdefault(p[0], set()).add(index(p))
    edges = [sorted(pair) for pair in columns.values()]
    flat = [Vector((atan2(x, -z)*18.5, y*1000)) for x, y, z in positions]
    verts, _, faces, ids, _, sources = delaunay_2d_cdt(flat, edges, glyphs, 0, .00001)
    original = list(positions)
    for face, source in zip(faces, sources):
        finish = ((243, 241, 228), 102, 0) if source else ((14, 15, 17), 71, 0)
        for i in reversed(face):
            u, h = verts[i]
            x, z = sin(u/18.5), -cos(u/18.5)
            pos = original[ids[i][0]] if ids[i] else (.01865*x, h*.001, .01865*z)
            yield point(pos, (x, 0, z), finish)


def refit(path):
    level = int(path.stem.split("-")[1])
    seats = {True: set(), False: set()}
    label, panel, kept = [], [], bytearray()
    raw = path.read_bytes()
    # The material IDs below are specific to the original mesh.
    if len(raw) != (8075, 3230, 2416)[level] * 3 * POINT.size:
        raise ValueError(f"Unexpected mesh in {path}. Use gear.pack from 7d00f69e.")
    for start in range(0, len(raw), POINT.size*3):
        face = raw[start:start+POINT.size*3]
        tri = list(POINT.iter_unpack(face))
        red = tri[0][9]
        if red == 11:  # old glass, including hidden closing faces
            continue
        if red == 4:  # flocked inner wall and baffles
            eye = tri[0][1] > 0
            if not eye and min(p[1] for p in tri) < -.024:
                kept.extend(face)  # preserve the nose lip and filter thread
                continue
            for x, y, z, *_ in tri:
                if hypot(x, z) > .014:
                    seats[eye].add((x, y, z))
            continue
        if level == 0 and red == 243:
            label.append(tri)
        elif (level == 0 and red == 14 and
              all(.013 < y < .0296 and z < -.015 for x, y, z, *_ in tri)):
            panel.append(tri)
        else:
            kept.extend(face)
    if level == 0:
        kept.extend(b"".join(enamel(label, panel)))
    for eye, seat in seats.items():
        if len(seat) < 8:
            raise ValueError(f"Missing lens seat in {path}. Supply the original gear.pack.")
        kept.extend(b"".join(cell(seat, eye, level)))
    path.write_bytes(kept)


def build(source, output):
    from house_props import contact_tool

    with TemporaryDirectory() as folder:
        out = Path(folder)
        tool = contact_tool(out)
        pack = gzip.decompress(source.read_bytes())
        names = subprocess.check_output([tool, "extract", "e32"], input=pack, cwd=out)
        files = [out/name for name in names.decode().splitlines()]
        subprocess.run(["blender", "-b", "-t", "4", "--factory-startup", "--python-exit-code",
                        "1", "-P", __file__, "--", *files], check=True)
        result = subprocess.check_output([tool, "save", "e32"], input=pack, cwd=out)
        # The outline is unchanged. Avoid rounding its extrema a second time.
        header = 9 + int.from_bytes(pack[5:9], "little")
        result = pack[:header] + result[header:]
        subprocess.run([tool, "extract", "e32"], input=result, cwd=out, check=True)
        for path in files:
            data = path.read_bytes()
            xyz = b"".join(data[i:i+12] for i in range(0, len(data), POINT.size))
            hits = subprocess.check_output([tool], input=xyz).splitlines()
            if hits:
                raise ValueError(f"{len(hits)} overlaps in {path.name}. Separate faces {hits[0]}.")
        output.write_bytes(gzip.compress(result, compresslevel=9, mtime=0))


if __name__ == "__main__":
    if "bpy" in sys.modules:
        for name in sys.argv[sys.argv.index("--")+1:]:
            refit(Path(name))
    else:
        build(*map(Path, sys.argv[1:]))
