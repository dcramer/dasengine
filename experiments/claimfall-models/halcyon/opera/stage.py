"""Form and sample theatrical trials. Run with the repository as cwd."""

from pathlib import Path
import sys, os, importlib, json

sys.dont_write_bytecode = True
here = Path(__file__).resolve().parent
sys.path[:0] = [str(here), str(here.parent)]
import form, kiln
from form import *
import ship
from march import actions

models = {"duelist-3": "fittings", "tubes": "star", "duelist-2": "fencer", "spindle-2": "harp"}


def build(name, edition):
    assert name in models
    scene = bpy.context.scene
    if scene.get("performer") not in models and any(o.type == "MESH" for o in scene.objects):
        raise ValueError("Use an empty scratch scene for the theatre trials.")
    scene["performer"] = name
    objects.clear()
    mats.clear()
    rig.clear()
    for o in list(scene.objects):
        bpy.data.objects.remove(o, do_unlink=True)
    bpy.ops.outliner.orphans_purge(do_recursive=True)
    scene.render.threads_mode = "FIXED"
    scene.render.threads = 6
    bpy.context.preferences.edit.use_global_undo = False
    bpy.context.preferences.filepaths.save_version = 0
    form.density = 1 if not edition else 4 if edition < 4 else 5
    if name == "tubes":
        form.density = 1 if not edition else 3 if edition < 4 else 4
    importlib.import_module(models[name]).make(edition)
    scene["skeleton"] = json.dumps(rig)
    scene["edition"] = edition
    scene["performer"] = name
    for o in objects:
        o.data.transform(art.ACROSS)
    count = sum(len(o.data.loop_triangles) for o in objects)
    filename = master.parents[1] / name / (name + f"-r{edition}.blend")
    if edition:
        filename.parent.mkdir(exist_ok=True, parents=True)
        # Save into a new inode so a restart cannot damage the previous master.
        saving = filename.with_suffix(".writing.blend")
        bpy.ops.wm.save_as_mainfile(filepath=str(saving), copy=True, compress=True)
        saving.replace(filename)
        latest = filename.with_name(name + ".blend")
        temp = latest.with_suffix(".next")
        temp.unlink(missing_ok=True)
        os.link(filename, temp)
        temp.replace(latest)
    return dict(master=count, parts=len(objects), bones=len(rig), file=str(filename))


def lay(obj, src, n, m, kit=kiln):
    # Integrate arc length along the cut, reset only by whole tile widths.
    key = src["fabric"]
    data = obj.data
    a = np.empty(len(data.vertices) * 3, "f")
    data.vertices.foreach_get("co", a)
    p = a.reshape(-1, n, 3)
    edge = lambda v: np.linalg.norm(v, axis=-1)
    scale = kit.stock[key][3]
    length = np.r_[0, np.cumsum(edge(np.diff(p, axis=0)).mean(1))] / scale
    widths = edge(np.roll(p, -1, axis=1) - p).mean(0)
    u = np.r_[0, np.cumsum(widths)] / scale
    # Leave the seam at the back. Avoid subpixel UV islands on threads.
    u *= max(1, round(u[-1])) / max(u[-1], 0.0001)
    j, i = np.indices((m, n))
    corners = V([[0, 0], [0, 1], [1, 1], [1, 0]])
    if src["sign"] == -1:
        corners = corners[::-1]
    if src["grid"][-1]:
        length = np.append(length, length[-1] + edge(p[-1] - p[0]).mean() / scale)
    uv = np.stack([u[i.ravel()[:, None] + corners[:, 0]], length[j.ravel()[:, None] + corners[:, 1]]], -1)
    uv -= np.round(uv.mean(1, keepdims=True) - 0.5)
    layer = data.uv_layers.active.data
    buf = np.empty(len(layer) * 2, "f")
    layer.foreach_get("uv", buf)
    buf[: uv.size] = uv.ravel()
    if (kit is not kiln or src["bone"] in ("still", "concert")) and not src["grid"][-1]:
        # Project each cut end in its own plane, with the same scale as the shank.
        ends = np.empty(len(layer), "i")
        data.loops.foreach_get("vertex_index", ends)
        ids = ends[uv.size // 2 :]
        target = buf[uv.size :].reshape(-1, 2)
        for end, pick in [(p[0], ids < n), (p[-1], ids >= n)]:
            local = end - end.mean(0)
            xx = unit(local[n // 4] - local[3 * n // 4])
            yy = unit(np.cross(np.cross(xx, local[0] - local[n // 2]), xx))
            mapped = local @ V([xx, yy]).T / scale
            target[pick] = mapped[ids[pick] % n] * min(1, 1.93 / max(0.0001, abs(mapped).max()))
    assert np.max(abs(buf)) <= 4, (obj.name, np.max(abs(buf)))
    layer.foreach_set("uv", buf)
    if src["bone"] == "cape":
        obj.vertex_groups.clear()

        def weights(x, y, z):
            t = np.clip((1.812 - y) * 2.66, 0, 3)
            return {b: np.maximum(0, 1 - abs(t - i)) for i, b in enumerate(["cape", "train1", "train2", "train3"])}

        art.hang(obj, weights)
    if src["bone"].startswith(("note", "hot")):
        obj.vertex_groups.clear()
        key = src["bone"]

        def swing(x, y, z):
            t = (y - y.min()) / (y.max() - y.min())
            amount = sin(t * pi) ** 2
            return {key: amount, "beam" if key.startswith("hot") else "concert": 1 - amount}

        art.hang(obj, swing)


def ship_trial(budget):
    scene = bpy.context.scene
    name = scene["performer"]
    assert name in models
    workshop = name == "tubes"
    kit = importlib.import_module("stock") if workshop else kiln
    if name == "duelist-3":
        import defence as kit
    (out / ("tubes" if workshop else "opera")).mkdir(parents=True, exist_ok=True)
    src = [o for o in scene.objects if o.type == "MESH"]
    art.BONES[:] = [(b, p, tuple(V(v) * 0.001)) for b, p, v in json.loads(scene["skeleton"])]

    def sizes(k):
        return [(max(8, 4 * round(o["grid"][2] * k / 4)), max(5, round(o["grid"][3] * k))) for o in src]

    a, b = 0.01, 1.7
    for _ in range(18):
        mid = (a + b) * 0.5
        if sum(2 * n * (m + 1) for n, m in sizes(mid)) <= budget:
            a = mid
        else:
            b = mid
    parts = []
    if name == "duelist-3":
        import regent as program
    elif workshop:
        import stunts as program
    else:
        import movement as program
    support = program.support

    pieces = {}
    for o, (n, m) in zip(src, sizes(a)):
        o.data.transform(art.ACROSS.inverted())
        o.data.update()
        if "inverted" in o:
            o["sign"] = -1
        if name == "duelist-3":
            rows, cols, _, _, loop = o["grid"]
            n, m = min(cols, n), min(rows - 1 + loop, m)
        obj = ship.sample(o, n, m)
        lay(obj, o, n, m, kit)
        if name == "duelist-3":
            program.hang(obj, o)
        if workshop:
            program.hang(obj, o, n, m)
        if name in ("duelist-2", "duelist-3") or workshop:
            x = np.empty(len(obj.data.vertices) * 3, "f")
            obj.data.vertices.foreach_get("co", x)
            pieces.setdefault(o["bone"], []).append(x.reshape(-1, 3))
        parts.append(obj)
        bpy.data.objects.remove(o, do_unlink=True)
    bpy.ops.outliner.orphans_purge(do_recursive=True)
    finishes = {k: kit.finish(k) for k in sorted({o["fabric"] for o in parts})}
    for o in parts:
        o.data.materials[0] = finishes[o["fabric"]]
    with bpy.context.temp_override(
        active_object=parts[0], object=parts[0], selected_editable_objects=parts, selected_objects=parts
    ):
        bpy.ops.object.join()
    body = parts[0]
    body.name = name
    assert not body.data.validate()
    body.data.transform(art.ACROSS)
    skeleton = art._rig(name, body)
    score = program.score

    support.clear()
    support.update({b: np.vstack(arrays) for b, arrays in pieces.items()})
    actions(skeleton, name, list(art.BONES), score[name])
    art._select([body, skeleton], body)
    bpy.ops.export_scene.gltf(
        filepath=str(out / (name + ".glb")),
        export_format="GLB",
        use_selection=True,
        export_apply=False,
        export_yup=True,
        export_image_format="AUTO",
        export_extras=True,
        export_animation_mode="NLA_TRACKS",
    )
    skeleton.hide_set(True)
    return dict(shipped=len(body.data.loop_triangles), cloths=list(finishes), file=name)


if __name__ == "__main__":
    name, edition, cost = sys.argv[-3:]
    print(build(name, int(edition)))
    print(ship_trial(int(cost)))
