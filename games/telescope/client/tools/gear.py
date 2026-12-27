"""Select authored roots from the plain equipment exports before running cargo das import.

After importing the original dob, replace its static adjusters at every level:
  taskset -c 0-3 blender -b -t 4 --factory-startup --python-exit-code 1 -P games/telescope/client/tools/gear.py -- OUT
  taskset -c 0-3 python3 -B games/telescope/client/tools/gear.py --fit ORIGINAL_GEAR_PACK OUT
OUT is a scratch directory. The fitting step uses house_props.py's contact cutter.
"""
import json
from pathlib import Path
import struct
import sys


def extract(folder, library, name, omit=()):
    data = (folder / f"{library}.glb").read_bytes()
    size, kind = struct.unpack_from("<II", data, 12)
    if kind != 0x4E4F534A:
        raise ValueError(f"Expected JSON first in {library}.glb. Use the plain export.")
    scene = json.loads(data[20:20 + size])
    nodes = scene["nodes"]
    roots = {node["name"]: i for i, node in enumerate(nodes)}
    # Preserve local transforms beneath each moving joint. Empty nodes are
    # attachment frames. The Rust rig uses those frames from gear.json.
    scene["scenes"] = [{"nodes": [roots[name]]}]
    scene["scene"] = 0
    for node in nodes:
        if "children" in node:
            node["children"] = [i for i in node["children"] if nodes[i]["name"] not in omit]
    chunk = json.dumps(scene, separators=(",", ":")).encode()
    chunk += b" " * (-len(chunk) % 4)
    payload = struct.pack("<II", len(chunk), kind) + chunk + data[20+size:]
    Path(name + ".glb").write_bytes(struct.pack("<4sII", b"glTF", 2, 12+len(payload)) + payload)


def rear_cell(out):
    """Machine the 6 mm plate, in millimetres about the optical axis."""
    import bpy
    from math import cos, pi, sin, tau
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from gear_extras import Model, circle, finish, triangulate

    black = finish("Black anodized plate", (.023, .028, .036), .30, .60)
    bevel = finish("Turned edge", (.079, .091, .105), .32, .72)
    steel = finish("Threaded insert", (.28, .31, .34), .31, .84)
    bore = finish("Tap", (.018, .021, .024), .47, .58)
    centres = [(85*cos(i*tau/3), 118+85*sin(i*tau/3)) for i in range(3)]
    for name, n in (("cell", 24), ("distant", 10)):
        model = Model(name)
        outer = circle(113, 64 if n == 24 else 32, (0, 118))
        holes = [circle(6, n, c) for c in centres]
        # Both faces are pierced. The insert sits below the collar seat.
        for tri, source in triangulate([outer, *holes]):
            if source == [0]:
                model.face(black, [(*p, 568) for p in tri])
                model.face(black, [(*p, 562) for p in reversed(tri)])
        model.turn(len(outer), [(black, [(113, 562), (113, 568)])], (0, 118))
        for (x, y), hole in zip(centres, holes):
            model.turn(n, [(bevel, [(6, 568), (5.5, 567.5)]),
                           (steel, [(3.65, 567.5), (3.05, 566.9)])], (x, y))
            # M6 x 1 internal thread. Clip its ends against circular
            # runouts, with one extra pitch across the angular seam.
            def point(i, half_turn):
                z = 566.9 - i/n - .5*half_turn
                r = 2.55 if half_turn % 2 and 562.4 < z < 566.8 else 3.05
                a = tau*i/n
                return x+r*cos(a), y+r*sin(a), min(566.9, max(562.4, z))

            def thread(i):
                steps = range(-2, 10) if n == 24 else (-2, 10)
                return [point(i, k) for k in steps] + [(*hole[i % n], 562)]

            for i in range(n):
                a, b = thread(i), thread(i+1)
                for j in range(len(a)-1):
                    for tri in ((a[j], b[j], b[j+1]), (a[j], b[j+1], a[j+1])):
                        if len(set(tri)) == 3:
                            model.face(bore, tri)
        obj = model.build()
        obj.rotation_euler.x = pi/2
        bpy.ops.object.select_all(action='DESELECT')
        obj.select_set(True)
        bpy.context.view_layer.objects.active = obj
        bpy.ops.export_scene.gltf(filepath=str(out/(name+".glb")), use_selection=True,
                                  export_format='GLB', export_animations=False)


def fit(source, out):
    import gzip
    import subprocess
    from house_props import CLIENT, contact_tool, edit_levels

    tool = contact_tool(out)
    plates = out/"plates.pack"
    subprocess.run(["cargo", "das", "import", plates, out/"cell.glb", out/"distant.glb"],
                   cwd=CLIENT.parents[2], check=True)
    subprocess.run([tool, "extract", "cell", "distant"], input=gzip.decompress(plates.read_bytes()),
                   cwd=out, check=True)

    def triangles(raw):
        size = 3 * 40  # three das_asset points
        return (raw[i:i+size] for i in range(0, len(raw), size))

    def rim(face):
        x, y, z = struct.unpack_from("<3f", face)
        return z < -.553 and x*x+(y-.118)**2 > .111**2 and face[24:27] == bytes((23, 24, 26))

    def replace(name, raw):
        # Packed axes before IMPORT. Keep the three smaller lock screws
        # beside the adjusters, the mirror supports and the outer rim.
        def legacy(triangle):
            x, y, z = struct.unpack_from("<3f", triangle)
            if z > -.5619:
                return False
            if triangle[24:27] == bytes((43, 47, 54)):
                return True  # solid 226 mm disc
            return z < -.5669 and any((x-u)**2+(y-v)**2 < .012**2 for u, v in
                                     [(-.06235, .08394), (.06068, .08104), (.00168, .18903)])

        faces = list(triangles(raw))
        kept = [tri for tri in faces if not legacy(tri)]
        if len(kept) == len(faces):
            raise ValueError(f"No legacy knobs in {name}. Start from the original dob import.")
        # The old coarse simplifications bridged across the first bore.
        # Preserve the original circular rim there, including its bevels.
        if name in ("dob-2", "dob-3"):
            kept = [tri for tri in kept if not rim(tri)]
            kept.extend(filter(rim, triangles((out/"dob-0.raw").read_bytes())))
        plate = "cell" if name == "dob-0" else "distant"
        return b"".join(kept) + (out/f"{plate}-0.raw").read_bytes()

    packed = edit_levels(tool, source, "dob", edit=replace)
    (CLIENT/"assets/gear.pack").write_bytes(packed)


if __name__ == "__main__" and "bpy" in sys.modules:
    rear_cell(Path(sys.argv[sys.argv.index("--")+1]).resolve())
elif __name__ == "__main__" and sys.argv[1] == "--fit":
    fit(Path(sys.argv[2]).resolve(), Path(sys.argv[3]).resolve())
elif __name__ == "__main__":
    source = Path(sys.argv[1])
    extract(source, "mounts", "dobBase", ["dobBase_ra"])
    extract(source, "mounts", "dobBase_ra")
    extract(source, "tubes", "dob", ["dob_cap"])
    extract(source, "optics", "finder850")
    extract(source, "optics", "e32")
