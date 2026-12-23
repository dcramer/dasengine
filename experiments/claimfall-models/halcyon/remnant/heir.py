"""Duelist 3. Salvage section lattices in the old masters' own coordinates."""

from motifs import *
import json
from mathutils import Matrix
from math import radians


def keep(model, name, b):
    part = name.split(".")[0]
    if model == "duelist":
        if b == "head":
            return False
        if b == "chest":
            return part not in {
                "vault",
                "pauldron",
                "standard",
                "collet",
                "table",
                "eave",
                "bud",
            } and name not in {f"wire.{i:03}" for i in [17, 18, 19, 30, 31, 32]}
        return True
    if model == "duelist-2":
        return b == "head" and (
            name in ("mask", "lining", "wire", "ear", "bead", "ear.001", "bead.001")
            or name in {f"wire.{i:03}" for i in [1, 2, 3, 5, 6, 7, 8, 10, 14, 18]}
        )
    return b == "knee.fore.r" and (
        part
        in {
            "knee shield",
            "shield",
            "collet",
            "table",
            "ferrule",
            "fillet",
            "race",
            "gimbal",
            "axle",
            "oil",
            "pivot",
        }
        or name in ("wire.055", "wire.059")
    )


def extract(model):
    path = master.parents[1] / model / (model + ".blend")
    file = out / "duelist-3" / (model + "-lattice-v2.npz")
    file.parent.mkdir(exist_ok=True, parents=True)
    if not file.exists() or file.stat().st_mtime < max(path.stat().st_mtime, Path(__file__).stat().st_mtime):
        with bpy.data.libraries.load(str(path)) as (src, dst):
            dst.scenes = list(src.scenes)
        sc = dst.scenes[0]
        arrays = {}
        info = []
        for o in sc.objects:
            if o.type != "MESH" or not keep(model, o.name, o["bone"]):
                continue
            r, c, *griddata = o["grid"]
            a = np.empty((r, c, 3), "f")
            o.data.vertices.foreach_get("co", a.ravel())
            arrays[o.name] = a @ V(art.ACROSS.inverted())[:3, :3].T.astype("f") * 1000
            info.append(
                [
                    o.name,
                    o["bone"],
                    o["fabric"],
                    o["sign"],
                    griddata,
                    {k: int(o[k]) for k in ("fixed", "arrises") if k in o},
                ]
            )
        np.savez(file, meta=json.dumps((info, json.loads(sc["skeleton"]))), **arrays)
        bpy.data.scenes.remove(sc)
        bpy.ops.outliner.orphans_purge(do_recursive=True)
    return np.load(file)
