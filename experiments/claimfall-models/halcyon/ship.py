"""Retain samples of the master, with its original surface normals. Run inside Blender."""

import sys, json, time
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from form import *
from enamel import finish
import check

portion = ("votive", "sanctum", "spindle", "still")


def mount(obj, src, t, points):
    b = src["bone"]
    if src.name.startswith("ribbon"):

        def weights(x, y, z):
            # Partition of unity even at the two ends of the silk.
            a = np.minimum(5, t * 6)
            return {"silk" + str(i) + b[-2:]: np.maximum(0, 1 - np.abs(a - i)) for i in range(6)}
    elif src.name.startswith(("train", "selvedge")):

        def weights(x, y, z):
            a = ramp(y, 0.746, 0.936)
            c = ramp(y, 0.705, 0.515)
            return {"sash0": a, "sash1": 1 - a - c, "sash2": c}
    elif src.name.startswith(("plume", "barb", "rachis")):

        def weights(x, y, z):
            # Settle onto the pennon before the tiny bevels at the tip.
            a = ramp(z, 0.557, 0.8)
            return {"plume": 1 - a, "pennon": a}
    elif src.name.startswith("finger"):

        def weights(x, y, z):
            a = ramp(t, 0.33, 0.58)
            return {b: 1 - a, b.replace("finger", "curl"): a}
    elif src.name.startswith("corset"):

        def weights(x, y, z):
            a = ramp(y, 1.35, 1.12)
            c = ramp(y, 1.35, 1.58)
            return {"hips": a, "spine": 1 - a - c, "chest": c}
    else:
        obj.vertex_groups.new(name=b).add(range(len(points)), 1, "REPLACE")
        return
    art.hang(obj, weights)


def sample(src, n, m):
    rows, cols, _, _, loop = src["grid"]
    key = src["fabric"]

    def read(attr):
        a = np.empty(len(src.data.vertices) * 3, "f")
        src.data.vertices.foreach_get(attr, a)
        return a.reshape(rows, cols, 3)

    rr = np.linspace(0, rows - int(not loop), m + int(not loop), endpoint=not loop).round().astype(int)
    cc = np.linspace(0, cols, n, endpoint=False).round().astype(int)
    ids = np.ix_(rr, cc)
    points = read("co")[ids].reshape(-1, 3)
    normal = read("normal")[ids].reshape(-1, 3)
    j, i = np.indices((m, n))
    a = (j * n + i).ravel()
    d = (j * n + (i + 1) % n).ravel()
    faces = np.column_stack([a, a + n, d + n, d]) % len(points)
    u = np.append(cc, cols) / cols
    v = np.append(rr, rows) / rows if loop else rr / (rows - 1)
    corners = np.array([[0, 0], [0, 1], [1, 1], [1, 0]])
    if src["sign"] == -1:
        faces = faces[:, ::-1]
        corners = corners[::-1]
    uv = np.stack([u[i.ravel()[:, None] + corners[:, 0]], v[j.ravel()[:, None] + corners[:, 1]]], -1)
    obj = mesh("low " + src.name, points * 1000, faces, key, 0 if loop else n)
    data = obj.data
    if src.name.startswith(("table", "prism")) or "fixed" in src:
        data.shade_flat()
        if "arrises" in src:
            # Smooth longitudinally over the bend, never across a chased
            # arris. The ends retain the normal of the actual cut.
            flat = np.empty(len(data.polygons) * 3, "f")
            data.polygons.foreach_get("normal", flat)
            faces_normal = flat.reshape(-1, 3)[: m * n].reshape(m, n, 3)
            shared = unit(faces_normal[1:] + faces_normal[:-1])
            banks = np.concatenate([faces_normal[:1], shared, faces_normal[-1:]])
            banks[1], banks[-2] = faces_normal[1], faces_normal[-2]
            surface = np.stack([banks[:-1], banks[1:], banks[1:], banks[:-1]], axis=2)
            surface[0] = faces_normal[0, :, None]
            surface[-1] = faces_normal[-1, :, None]
            loops = np.zeros((len(data.loops), 3), "f")
            loops[: m * n * 4] = surface.reshape(-1, 3)
            data.shade_smooth()
            data.normals_split_custom_set(loops.tolist())
    else:
        data.normals_split_custom_set_from_vertices(normal.tolist())
    if not loop:
        ends = np.array([l.vertex_index for l in list(data.loops)[faces.size :]])
        angle = 2 * pi * (ends % n) / n
        end_uv = np.stack(
            [0.5 - 0.42 * sin(angle), np.where(ends < n, 0.031, 0.969) + 0.026 * cos(angle)], axis=-1
        )
        uv = np.vstack([uv.reshape(-1, 2), end_uv])
    # Repeat the woven stock around the broadest cylinder. Leave the
    # longitudinal seam inside the cuirass and the cut ends under armour.
    if src.name.startswith("corset"):
        uv *= (2, 1.25)
    if src.name.startswith(("capsule", "keel")) and src["bone"] in ("hood", "body"):
        uv *= (2, 2)
    if src.name.startswith(("valve", "carapace")):
        uv *= (1, 2)
    if (
        src.name.startswith(
            (
                "basin",
                "citadel",
                "pedestal",
                "cornice",
                "mantlet",
                "pauldron",
                "shank",
                "prow",
                "barrel",
                "breech",
                "apron",
                "greave",
                "window",
                "drum",
                "muzzle",
                "arm",
                "hatch",
            )
        )
        and src["bone"].split(".")[0] in ("gun", "slide", "turret", "hull", "shin")
        and "bulwark" in bpy.data.filepath
    ):
        # DAS1 encodes both UV axes in [-4,4]. Account for the glTF V flip.
        if key == "side":
            uv = uv * (7, 3) - (3, 1)
        elif key in ("flute", "brass", "stone"):
            uv = uv * (5, 4) - (2, 2)
        else:
            uv *= (3, 3)
    if "kite" in bpy.data.filepath and src.name.startswith(
        (
            "spindle",
            "runner",
            "flight",
            "nose",
            "pinion",
            "underwing",
            "nacelle",
            "scabbard",
            "spar",
            "vane",
            "fin",
            "spine",
            "quill",
            "rail",
            "band",
        )
    ):
        uv = uv * (7, 6) - (3, 3)
    if src.name.startswith("ribbon"):
        uv = uv * (1, 5) - (0, 2)
    if Path(bpy.data.filepath).stem in ("threshold", *portion):
        if src.name.startswith("quartz"):
            # Each face sees a different slice through the same stone.
            idx = np.empty(len(data.loops), "i")
            data.loops.foreach_get("vertex_index", idx)
            count = m * n * 4
            x, y, z = points[idx[:count]].T
            band = np.arange(count) // 4 % n
            a = (band + 0.5) * np.pi / 6
            uv = uv.reshape(-1, 2)
            # Oblique cuts keep successive veins from repeating up the spire.
            across = x * np.cos(a) + z * np.sin(a)
            angle = 0.38 + 0.31 * np.sin(2.4 * band)
            angle *= np.where(band % 2 == 0, -1, 1)
            c, s = np.cos(angle), np.sin(angle)
            uv[:count, 0] = across * c + y * s * 0.82 + band * 0.177
            uv[:count, 1] = y * c * 0.82 - across * s + band * 0.052
            uv[:count] -= np.repeat(np.round(uv[:count].reshape(-1, 4, 2).mean(1) - 0.5), 4, axis=0)
        elif src.name.startswith("table collet") and key == "aether":
            idx = np.empty(len(data.loops), "i")
            data.loops.foreach_get("vertex_index", idx)
            local = points[idx, :2]
            uv = (local - local.min(0)) / np.ptp(local, axis=0) * [0.88, 0.96]
            uv += 0.034 * (np.arange(len(idx)) // 4 % 12)[:, None] * [0.89, 0.41]
        elif ("fixed" in src or "block" in src) and key not in ("runner", "aether"):
            # Project along each facet's dominant axis. Re-centre per face
            # by whole repeats to retain uniform grain through the bevel.
            idx = np.empty(len(data.loops), "i")
            data.loops.foreach_get("vertex_index", idx)
            normal = np.empty(len(data.polygons) * 3, "f")
            data.polygons.foreach_get("normal", normal)
            length = np.empty(len(data.polygons), "i")
            data.polygons.foreach_get("loop_total", length)
            start = np.cumsum(length) - length
            axes = (np.argmax(abs(normal.reshape(-1, 3)), axis=1)[:, None] + [1, 2]) % 3
            uv = np.take_along_axis(points[idx], np.repeat(axes, length, axis=0), axis=1)
            top = np.maximum.reduceat(uv, start, axis=0)
            bot = np.minimum.reduceat(uv, start, axis=0)
            scale = np.minimum(1.85, 3.93 / np.maximum(0.001, top - bot))
            uv *= np.repeat(scale, length, axis=0)
            uv -= np.repeat(np.round((top + bot) * scale / 2 - 0.5), length, axis=0)
        elif "block" in src:
            # Physical space mapping of each course. Keep floor and riser true.
            indices = np.empty(len(data.loops), "i")
            data.loops.foreach_get("vertex_index", indices)
            pos = points[indices]
            uv = np.empty((len(pos), 2), "f")
            uv[:, 0] = pos[:, 0] / np.ptp(points[:, 0]) + 0.5
            # Continue the weave over the noses of the steps.
            uv[:, 1] = (0.5 + pos[:, 2] + pos[:, 1] + 3.2) * 0.77
            uv[:, 1] -= np.round(uv[:, 1].mean() - 0.5)
        elif src.name.startswith("retort"):
            uv = uv * (4, 3) - (2, 1)
        elif (
            src.name.startswith(("cowl", "apron", "sleeve", "neck", "bowl"))
            and Path(bpy.data.filepath).stem == "still"
        ):
            # Repeat the stock along the broad courses, respecting the short vertical return.
            uv = uv.reshape(-1, 2) * [26, 5]
            uv[: n * m * 4] -= np.repeat(np.round(uv[: n * m * 4].reshape(-1, 4, 2).mean(1) - 0.5), 4, axis=0)
            uv[n * m * 4 :] = end_uv
        elif src.name.startswith("prism"):
            uv = uv * (2, 1)
        elif src.name.startswith("table"):
            pass
        elif Path(bpy.data.filepath).stem == "votive":
            if key in ("brass", "steel", "frame", "side"):
                uv *= (2, 1.5)
        else:
            uv = uv * (7, 6) - (3, 3)
    data.uv_layers.new().data.foreach_set("uv", np.ascontiguousarray(uv, "f").ravel())
    if Path(bpy.data.filepath).stem == "votive" and not grey:
        from services import support

        b = src["bone"]
        support[b] = np.vstack((support.get(b, np.empty((0, 3))), points))
    mount(obj, src, np.repeat(v[: len(rr)], n), points)
    if "rim" in src and not grey:
        # The bimetallic return and the central blade share their vertices
        # with the folded plate. No projection, separate wires or z fighting.
        rim = src["rim"]
        for name in ("flute" if src.name.startswith(("pinion", "underwing", "nacelle")) else "onyx", rim):
            data.materials.append(bpy.data.materials[name])
        row, col = np.indices((m, n))
        x = abs(col + 0.5 - n / 2) / (n / 4)
        shadow = (x > 0.766) | (row == 0) | (row == m - 1)
        rolled = ((x > 0.682) & (x < 0.766)) | (row == 1)
        keel = abs(col + 0.5 - n / 2) < 1
        if src.name.startswith(("pauldron", "apron", "greave", "pinion", "nacelle")):
            shadow |= row == 1
            rolled |= (row == 2) | ((x > 0.64) & (x < 0.682))
        if "bulwark" in bpy.data.filepath or "kite" in bpy.data.filepath:
            chips = ((row * 73 + col * 19) % 101 < 9) & (x > 0.591) & (x < 0.65)
            rolled |= chips
        if src.name.startswith(("pinion", "underwing", "nacelle")):
            shadow = (x > 0.82) | (row == m - 1)
            rolled = ((x > 0.696) & (x <= 0.82)) | (row == 0)
        ids = np.zeros(len(data.polygons), dtype="i")
        ids[: n * m] = np.where(shadow, 1, np.where(rolled | keel, 2, 0)).ravel()
        ids[n * m :] = 1
        data.polygons.foreach_set("material_index", ids)
    obj["fabric"] = key
    obj["skin"] = key
    return obj


def convert(budget):
    name = Path(bpy.data.filepath).stem
    start = time.monotonic()
    bpy.context.preferences.edit.use_global_undo = False
    art.BONES[:] = [(b, p, tuple(V(q) * 0.001)) for b, p, q in json.loads(bpy.context.scene["skeleton"])]
    if name in ("threshold", *portion):
        import chapel
    src = list(bpy.context.scene.objects)

    def sizes(factor):
        return [
            tuple(o["grid"][2:4])
            if "fixed" in o
            else (8, 4)
            if o.name.startswith("table")
            else (12, 5)
            if o.name.startswith("prism")
            else (max(8, round(o["grid"][2] * factor / 4) * 4), max(5, round(o["grid"][3] * factor)))
            for o in src
        ]

    lo, hi = 0, 0.52 if grey else 2
    for _ in range(20):
        mid = (lo + hi) * 0.5
        if sum(n * m * 2 + (0 if obj["grid"][4] else 2 * n - 4) for (n, m), obj in zip(sizes(mid), src)) > budget:
            hi = mid
        else:
            lo = mid
    low = []
    for o, (n, m) in zip(src, sizes(lo)):
        o.data.transform(art.ACROSS.inverted())
        o.data.update()
        low.append(sample(o, n, m))
        bpy.data.objects.remove(o, do_unlink=True)
    print("Sampled", art._count(low), "triangles", round(time.monotonic() - start, 2))
    points = np.array([v.co[:] for o in low for v in o.data.vertices])
    print("Bounds", points.min(0), points.max(0))
    art.OUT = str(out)
    check.loose(name, low, [], budget, 0)
    finishes = {}
    for key in sorted(mats):
        if grey:
            finishes[key] = mats[key]
            continue
        mat = finish(
            key,
            continuous="abbey"
            if name in ("threshold", *portion) and key in ("brass", "flute", "frame")
            else "satin"
            if name in ("bulwark", "kite", "threshold", *portion)
            else name == "strider" and key == "side",
        )
        if (
            name == "strider"
            and key in ("pewter", "steel", "frame", "temper", "silver")
            or name in ("bulwark", "kite", "threshold", *portion)
            and key in ("pewter", "steel")
        ):
            art.up_close(mat, "worn")
        if name in ("threshold", *portion):
            if key == "side":
                art.up_close(mat, "brushed")
            if key in ("runner", "stone", "travertine", "basalt", "frame", "brass", "flute"):
                art.up_close(
                    mat,
                    "cloth"
                    if key == "runner"
                    else "concrete"
                    if key in ("stone", "travertine", "basalt")
                    else "worn",
                )
        finishes[key] = mat
        if key == "side" and name == "kite":
            # A small emission factor, without a separate glow map, uses the team tint.
            lit = mat.copy()
            lit.name = "backlit side"
            surface = next(n for n in lit.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
            surface.inputs["Emission Color"].default_value = (0.34, 0.34, 0.34, 1)
            surface.inputs["Emission Strength"].default_value = 1.0
            finishes["underwing"] = lit
    for obj in low:
        for i, slot in enumerate(list(obj.data.materials)):
            key = obj["fabric"] if i == 0 else slot.name
            # Give the broad dorsal surfaces the same pale gold as the walker rims.
            if (
                name == "kite"
                and key == "brass"
                and obj.name.startswith(("low nose", "low spine", "low runner", "low spar", "low fin"))
            ):
                key = "frame"
            if key == "side" and obj.name.startswith("low underwing"):
                key = "underwing"
            obj.data.materials[i] = finishes[key]
    with bpy.context.temp_override(
        active_object=low[0], object=low[0], selected_editable_objects=low, selected_objects=low
    ):
        bpy.ops.object.join()
    model = low[0]
    model.name = name
    if model.data.validate(verbose=True):
        raise ValueError("Invalid faces. Check the sampled grid before exporting.")
    model.data.transform(art.ACROSS)
    # The engine interpolates local turns at 30 Hz. A contact driven by
    # three turning links describes an arc between samples. Give each
    # end effector a linear track relative to the moving base instead.
    skeleton = art.BONES.copy()
    for i, (joint, parent, p) in enumerate(skeleton):
        if joint.startswith(("foot.", "sole.")):
            art.BONES[i] = (joint, "base", p)
        if name == "strider" and joint.startswith("knee."):
            radial = unit(V(p) * [1, 0, 1])
            toe = radial * (1.65 if "fore" in joint else 1.81)
            art.BONES[i] = (joint, "base", tuple(toe))
    rig = art._rig(name, model)
    if name == "strider":
        from pose import after_blink

        after_blink(rig)
        data = rig.animation_data
        action = data.action
        data.action = None
        track = data.nla_tracks.new()
        track.name = "straighten"
        strip = track.strips.new("straighten", 1, action)
        strip.action_slot = action.slots[0]
        track.mute = True
        for bone in rig.pose.bones:
            bone.matrix_basis.identity()
    if not grey and name in ("duelist", "strider", "bulwark", "kite", "threshold", *portion):
        from march import actions

        actions(rig, name, skeleton)
    art._select([model, rig], model)
    print("Writing", art._count([model]), "triangles", len(art.BONES), "bones", round(time.monotonic() - start, 2))
    bpy.ops.export_scene.gltf(
        filepath=str(out / f"{name}.glb"),
        export_format="GLB",
        use_selection=True,
        export_apply=False,
        export_yup=True,
        export_image_format="AUTO",
        export_extras=True,
        export_animation_mode="NLA_TRACKS",
    )
    print("Exported", round(time.monotonic() - start, 2))


if __name__ == "__main__":
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(line_buffering=True)
    convert(int(sys.argv[-1]))
