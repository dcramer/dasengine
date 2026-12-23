"""Extend a private copy of the accepted sculpt, using the same deformation as its baked mesh."""

import json
import sys
from pathlib import Path

import bpy
import numpy as np


def save():
    dest = Path.home() / ".local/share/claimfall-models/nipper-2/nipper-2.blend"
    if Path(bpy.data.filepath).resolve() != dest.with_name("source.blend"):
        raise RuntimeError("Open a copy called source.blend in the trial folder.")
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from stray_body import edit, remove, wounds
    from wear import dry

    bpy.context.preferences.edit.use_global_undo = False
    for o in list(bpy.context.scene.objects):
        key = o["skin"]
        if key in remove or o["bone"] in (
            "head",
            "jaw.l",
            "jaw.r",
            "floor",
            "knife.r",
            "hook.r",
        ):
            bpy.data.objects.remove(o, do_unlink=True)
            continue
        p = np.empty(3 * len(o.data.vertices), dtype="f")
        o.data.vertices.foreach_get("co", p)
        v = p.reshape(-1, 3)[:, [0, 2, 1]] * [-1, 1, 1]
        mark = wounds(key, v)
        pigment = o.data.attributes.get("pigment")
        if mark is not None and pigment:
            raw = np.empty(3 * len(v), dtype="f")
            pigment.data.foreach_get("vector", raw)
            rgb = raw.reshape(-1, 3)
            tint = np.array([71, 65, 57] if key.startswith("web") else [193, 119, 83])
            colour = np.maximum(rgb, 0) ** (1 / 2.2)
            shade = 0.72 + colour.mean(axis=1, keepdims=True) * 255 / 335.0
            rgb[:] = (
                (1 - mark[:, None]) * colour + mark[:, None] * shade * tint / 255
            ) ** 2.2
            pigment.data.foreach_set("vector", raw)
        edit(key, v)
        o.data.vertices.foreach_set(
            "co", (v[:, [0, 2, 1]] * [-1, 1, 1]).astype("f").ravel()
        )
        film = o.data.attributes.get("film")
        if film:
            values = np.empty(3 * len(o.data.vertices), dtype="f")
            film.data.foreach_get("vector", values)
            values[::3] = dry(values[::3], 0.72 if key.startswith("web") else 1.0)
            film.data.foreach_set("vector", values)
        o.data.update()
    bpy.ops.outliner.orphans_purge(do_recursive=True)
    source = Path("target/glut/nipper-2").resolve()
    meta = json.loads((source / "grids.json").read_text())
    bpy.context.preferences.edit.use_global_undo = False
    bpy.context.scene["bind"] = meta["bones"]
    bpy.context.scene["order"] = list(meta["bones"])
    bpy.context.scene.render.threads_mode = "FIXED"
    bpy.context.scene.render.threads = 8
    for k, c in meta["palette"].items():
        material = bpy.data.materials.new("stray " + k)
        material.diffuse_color = (
            *((np.array(list(bytes.fromhex(c))) / 255.0) ** 2.2),
            1.0,
        )
        material.use_nodes = True
        nodes = material.node_tree.nodes
        shader = nodes.get("Principled BSDF")
        for i, target in enumerate(["Base Color", "Normal", "Roughness"]):
            node = nodes.new("ShaderNodeTexImage")
            node.location = (-900, 320 - 380 * i)
            node.image = bpy.data.images.load(str(source / "finish" / f"{k}{i}.png"))
            node.image.pack()
            if i:
                node.image.colorspace_settings.name = "Non-Color"
                middle = nodes.new(
                    "ShaderNodeNormalMap" if i == 1 else "ShaderNodeSeparateColor"
                )
                middle.location = (-465, 290 - 380 * i)
                material.node_tree.links.new(node.outputs[0], middle.inputs["Color"])
                if i == 2:
                    material.node_tree.links.new(
                        middle.outputs[2], shader.inputs["Metallic"]
                    )
                plug = middle.outputs[i - 1]
            else:
                plug = node.outputs[0]
            material.node_tree.links.new(plug, shader.inputs[target])
    count = sum(
        len(o.data.loops) - 2 * len(o.data.polygons) for o in bpy.context.scene.objects
    )
    with (source / "grids.bin").open("rb") as f:
        for b, k, m, n, uv, loop in meta["parts"]:
            v = np.fromfile(f, dtype="<f4", count=m * n * 3).reshape(-1, 3)
            v = v[:, [0, 2, 1]] * [-1, 1, 1]
            corners = np.arange(m * n).reshape(m, n)[:-1, :-1].ravel()[:, None] + [
                0,
                1,
                n + 1,
                n,
            ]
            mesh = bpy.data.meshes.new(k)
            mesh.vertices.add(len(v))
            mesh.vertices.foreach_set("co", v.astype("f").ravel())
            mesh.loops.add(corners.size)
            mesh.loops.foreach_set("vertex_index", corners.astype("i").ravel())
            mesh.polygons.add(len(corners))
            mesh.polygons.foreach_set(
                "loop_start", np.arange(0, corners.size, 4, dtype="i")
            )
            mesh.update()
            mesh.shade_smooth()
            tex = np.indices((m, n))[::-1].reshape(2, -1).T / [n - 1, m - 1] * uv
            tex[:, 1] = 1 - tex[:, 1]
            mesh.uv_layers.new().data.foreach_set(
                "uv", tex[corners.ravel()].astype("f").ravel()
            )
            mesh.materials.append(bpy.data.materials["stray " + k])
            ob = bpy.data.objects.new(b + " " + k, mesh)
            ob["grid"] = [m, n]
            ob["bone"] = b
            ob["skin"] = k
            ob["repeat"] = uv
            ob["loop"] = loop
            bpy.context.collection.objects.link(ob)
            count += len(corners) * 2
    bpy.ops.wm.save_as_mainfile(filepath=str(dest), compress=True)
    return {"file": str(dest), "sculpt": count, "pieces": len(meta["parts"])}


def study():
    """Export the untouched grey study in a fresh Blender session."""
    import runpy

    if bpy.data.filepath and Path(bpy.data.filepath).name != "outline.blend":
        raise RuntimeError("Open an empty outline.blend for the comparison.")
    outline = Path(__file__).resolve().parents[1] / "a" / "outline"
    sys.path[:0] = [str(Path("tools/art/blender").resolve()), str(outline)]
    import das_art as art

    art.OUT = str(Path("target/glut/nipper-2").resolve())
    runpy.run_path(str(outline / "nipper.py"))
    return {"made": str(art.MADE)}
