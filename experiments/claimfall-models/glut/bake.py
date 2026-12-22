"""From the saved sculpt to a weighted GLB. Argument is the finest triangle target."""

import ctypes as ct
import json
from pathlib import Path
import sys
import time

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from carve import art, bpy, dot, mesh, noise, np, ramp, read, unit
from layout import layout, density
import needler_rig
import flight
import hunger_rig
import hunger_uv
import os
from _patina import triangles, blend, sky_tree, openness

sys.stdout.reconfigure(line_buffering=True)
start = time.monotonic()
output = Path("target/glut")
lib = ct.CDLL(str(output / "project.so"))
ptr = ct.c_void_p
lib.make.restype = ptr
lib.make.argtypes = [ptr, ptr, ct.c_int]
lib.discard.argtypes = [ptr]
lib.sample.argtypes = [ptr, ct.c_int, ptr, ptr, ptr]
reduce_mesh = lib.meshopt_simplify
reduce_mesh.argtypes = [ptr, ptr, ct.c_size_t, ptr, ct.c_size_t, ct.c_size_t, ct.c_size_t, ct.c_float, ct.c_uint, ptr]
reduce_mesh.restype = ct.c_size_t
width = int(os.getenv("GLUT_WIDTH", 1024))
creature = bpy.context.scene.get("creature", "nipper")


def log(*args):
    print(round(time.monotonic() - start, 1), *args)


def buffers(part):
    data = part.data
    return read(data.vertices, "co", 3), read(data.loop_triangles, "vertices", 3, np.int32)


def indices(p, tris, want):
    dest = np.empty_like(tris)
    left = reduce_mesh(
        dest.ctypes.data, tris.ctypes.data, tris.size, p.ctypes.data, len(p), 12, want * 3, 1.0, 0, None
    )
    # At the end of a pointed form the remaining two sides of a
    # collapsed sliver can coincide. Blender would repair this after baking.
    faces = dest[: left // 3]
    _, first = np.unique(np.sort(faces, axis=1), axis=0, return_index=True)
    return faces[np.sort(first)]


def weights(x, y, z):
    """Follow the creases from the armpits to the wrists and across the folding hock."""
    side = abs(x)
    spread = 0.009 + 0.115 * ramp(y, 0.343, 0.488)
    rear = ramp(z, 0.013 - spread, 0.013 + spread)
    arm = ramp(y, 0.594, 0.755) * ramp(side, 0.139, 0.247)
    leg_base = ramp(y - 0.47 * side, 0.50, 0.158) * ramp(side, 0.025, 0.205)
    leg_base = np.maximum(leg_base, ramp(y, 0.45, 0.255) * ramp(side, 0.015, 0.15))
    legs = leg_base * (1 - arm) * ramp(z - 0.94 * (y - 0.34), -0.52, -0.219)
    trunk = 1 - legs - arm
    head = ramp(z, -0.305, -0.432)
    swing = ramp(z, -0.108, -0.302)
    values = dict(
        head=head * trunk,
        neck=(1 - head) * trunk * swing,
        thorax=(1 - swing) * (1 - rear) * trunk,
        pelvis=rear * trunk,
    )
    for s in [-1, 1]:
        suffix = ".r" if s > 0 else ".l"
        take = s * x > 0
        values["lift" + suffix] = arm * take

        def chain(weight, names, changes):
            for name, bend in zip(names, changes + [0]):
                values[name + suffix] = weight * (1 - bend) * take
                weight = weight * bend

        chain(
            legs * (1 - rear),
            ["upper", "fore", "wrist", "palm"],
            [ramp(y, 0.395, 0.276), ramp(y, 0.171, 0.106), ramp(y, 0.108, 0.064)],
        )
        chain(
            legs * rear,
            ["femur", "tibia", "heel", "pastern", "pad"],
            [
                ramp(y - 0.38 * (z + 0.085 * s - 0.175), 0.419, 0.229),
                ramp(y, 0.274, 0.067),
                ramp(y, 0.129, 0.080),
                ramp(y, 0.080, 0.057),
            ],
        )
    # Limit the blend explicitly before glTF so all atlas seams share the same weights.
    chosen = np.stack(list(values.values()))
    strongest = np.argpartition(chosen, -4, axis=0)[-4:]
    kept = np.zeros_like(chosen)
    np.put_along_axis(kept, strongest, np.take_along_axis(chosen, strongest, axis=0), axis=0)
    kept[kept <= 0.004] = 0
    return dict(zip(values, kept / kept.sum(0)))


def floor(x, y, z):
    attach = ramp(z, -0.575, -0.458)
    right = ramp(x, -0.067, 0.067)
    return {"head": attach, "jaw.l": (1 - right) * (1 - attach), "jaw.r": right * (1 - attach)}


def tail(x, y, z):
    bends = np.array([ramp(z, i - 0.075, i + 0.075) for i in [0.605, 0.774, 0.945, 1.144]])
    return {f"tail{i}": w for i, w in enumerate(-np.diff(bends, axis=0, prepend=1, append=0))}


def atlas(key, p):
    if creature == "needler":
        if key == "body":
            return needler_rig.atlas(p)
        # Shared layouts on lower/exposed edges, independent wear on each
        # visible face. The primary cutting edges and hood stay at full scale.
        key = {
            "pads": "underside",
            "ribs.l": "ribs",
            "ribs.r": "ribs",
            "spine0": "spine1",
            "grip": "spine1",
        }.get(key, key)
        return np.full(len(p), key)
    if key == "body":
        x, y, z = p.T
        return np.select(
            [y > 0.65, (y < 0.395) & (z < 0.032) & (x < 0), (y < 0.395) & (z < 0.032), z < -0.32, z > 0.135],
            ["lift", "front.l", "front.r", "muzzle", "rear"],
            "trunk",
        )
    return np.full(len(p), key)


def sail_faces(shape, budget):
    # Decimating a closed 6 mm sheet can collapse the two layers into
    # each other. Sample the master at matching stations on both faces.
    m, n, s = shape
    u = max(8, int(np.sqrt(budget * 2.3 / 4)) - 1)
    v = max(8, int((budget / 4 + 1) / (u + 1)) - 1)
    grid = np.arange(m * n).reshape(m, n)
    a = grid[np.linspace(0, m - 1, u + 1).round().astype(int)][:, np.linspace(0, n - 1, v + 1).round().astype(int)]
    upper = np.stack([a[:-1, :-1], a[:-1, 1:], a[1:, 1:], a[1:, :-1]], 2).reshape(-1, 4)
    edge = np.r_[a[0, :-1], a[:-1, -1], a[-1, :0:-1], a[:0:-1, 0]]
    b = np.roll(edge, -1)
    rim = np.stack([b, edge, edge + m * n, b + m * n], 1)
    quads = np.vstack((upper, upper[:, ::-1] + m * n, rim))[:, ::s]
    return quads[:, [0, 1, 2, 0, 2, 3]].reshape(-1, 3)


def simplify(high, budget):
    p, tris = buffers(high)
    if creature == "old-hunger" and "grain" in high.data.attributes:
        p -= read(high.data.attributes["grain"].data, "vector", 3)
    kept = sail_faces(high["samples"], budget) if "samples" in high else indices(p, tris, budget)
    ids, compact = np.unique(kept.ravel(), return_inverse=True)
    positions = p[ids]
    faces = compact.reshape(-1, 3)
    key = high["skin"]
    if high.name.startswith(("socket keel", "spine", "spur")) and key.startswith("sickle"):
        key = "armour" + key[-2:]
    if creature != "skimmer" and high.name.startswith("barb"):
        key = "skirt" + (".l" if positions[:, 0].mean() < 0 else ".r")
    if creature == "needler":
        if high.name.startswith("catch"):
            key = "catches"
        if high.name.startswith("wing of palate"):
            key = "wing"
    centres = positions[faces].mean(1)
    if creature == "skimmer" and key.startswith("sail"):
        m, n, _ = high["samples"]
        u = ((kept // n) % m).reshape(-1, 6).mean(1).repeat(2) / (m - 1) * 0.997
        v = (kept % n).reshape(-1, 6).mean(1).repeat(2) / (n - 1) * 0.995 + 0.005
        keys = np.where((v >= 0.196) & (v <= 0.654) & (u >= 0.125) & (u <= 0.896), "web" + key[-2:], key)
    elif creature == "old-hunger":
        keys = hunger_uv.atlas(high, key, centres, kept)
    else:
        keys = atlas(key, centres)
    if creature == "needler" and key == "blade.r":
        # The inside claws are small enough to share with the long tip.
        keys = np.where(positions[faces, 1].mean(1) < 0.86, "catches", keys)
    data = bpy.data.meshes.new("retopo")
    data.from_pydata(positions, [], faces)
    data.update()
    normals = read(data.vertices, "normal", 3)
    bpy.data.meshes.remove(data)
    for key in np.unique(keys):
        ids, corners = np.unique(faces[keys == key].ravel(), return_inverse=True)
        low = mesh(key, positions[ids] * 1000, corners.reshape(-1, 3), "hide")
        if low.data.validate():
            log("Repaired receiver before UV projection", high.name)
        low["skin"], low["high"] = str(key), high.name
        low.data.shade_smooth()
        low.data.normals_split_custom_set_from_vertices(normals[ids].tolist())
        bone = high["bone"]
        deform = {"flex": weights, "whip": tail, "floor": floor, "axial": needler_rig.weights}
        if creature == "old-hunger" and bone.startswith(("barrel", "limb.", "skull")):
            art.hang(low, lambda x, y, z: hunger_rig.deform(bone, x, y, z))
        elif creature == "skimmer" and bone.startswith(("body", "spine", "wingline")):
            art.hang(low, lambda x, y, z: flight.deform(bone, x, y, z))
        elif bone in deform:
            art.hang(low, deform[bone])
        else:
            low.vertex_groups.new(name=bone).add(range(len(ids)), 1.0, "REPLACE")
        yield low


sources = {}


def transfer(low, high, ao, pixels):
    verts, faces = buffers(low)
    loop = read(low.data.loop_triangles, "loops", 3, np.int32)
    uv = read(low.data.uv_layers.active.data, "uv", 2)[loop] * width
    normals = read(low.data.corner_normals, "vector", 3)[loop]
    xyz = verts[faces]
    du, dv = (uv[:, 1] - uv[:, 0]), (uv[:, 2] - uv[:, 0])
    sign = np.sign(du[:, 0] * dv[:, 1] - du[:, 1] * dv[:, 0])[:, None]
    along = unit(sign * ((xyz[:, 1] - xyz[:, 0]) * dv[:, 1:] - (xyz[:, 2] - xyz[:, 0]) * du[:, 1:]))
    if high not in sources:
        pos, tri = buffers(high)
        data = high.data
        source = np.column_stack(
            [read(data.vertices, "normal", 3)]
            + [read(data.attributes[name].data, "vector", 3) for name in ["pigment", "film"]]
        )
        tree = lib.make(pos.ctypes.data, tri.ctypes.data, len(tri))
        sources[high] = (pos, tri, source, tree)
    pos, tri, source, tree = sources[high]
    for pixel, i, w in triangles(uv, width):
        p = np.ascontiguousarray(blend(xyz[i], w))
        face = np.empty(len(p), np.int32)
        coeff = np.empty_like(p)
        lib.sample(tree, len(p), p.ctypes.data, face.ctypes.data, coeff.ctypes.data)
        hit = blend(source[tri[face]], coeff)
        high_n = unit(hit[:, :3])
        normal = unit(blend(normals[i], w))
        t = along[i]
        t = unit(t - normal * dot(t, normal)[:, None])
        b = np.cross(normal, t) * sign[i]
        slope = unit(np.column_stack([dot(high_n, t), dot(high_n, b), dot(normal, high_n).clip(0.25, 1)]))
        shade = dot(ao[faces[i]], w)
        # At the scale of a millimetre: dust lodges in hollows, oil sits
        # proud. Keep the pattern attached to the skin across UV cuts.
        if creature == "skimmer" and high["skin"].startswith("sail"):
            if low["skin"].startswith("web"):
                hit[:, 3:6] = hit[:, 3:4]
            else:
                hit[:, 4:6] = hit[:, 3:4] * [0.218, 0.168]
        fine = noise(p, 0.0016, 36)
        dust = ramp(noise(p, 0.009, 27) + 0.38 * fine, 0.76, 1.11)
        polish = ramp(high_n[:, 1], -0.4, 0.8) * ramp(shade, 0.58, 0.93)
        patina = 0.77 + 0.42 * fine + dust * (0.27 * polish - 0.16)
        if high["skin"].startswith("salvage"):
            # Old oxide under chipped paint, slanted scores bright on steel.
            scab = ramp(noise(p, 0.044, 91) + 0.51 * dust + 0.26 * fine, 0.94, 1.25)
            score = ramp(np.sin(140 * p[:, 1] - 69 * p[:, 2] + 1.7 * noise(p, 0.14, 61)), 0.912, 0.999) * dust
            hit[:, 3:6] *= 1 - 0.61 * scab[:, None]
            hit[:, 3:6] += np.column_stack((0.107 * scab, 0.032 * scab, 0.009 * scab)) + 0.12 * score[:, None]
            hit[:, 6] += 0.21 * scab - 0.18 * score
            hit[:, 7] += 0.58 * score
        pixels[pixel, :3] = hit[:, 3:6] * ((0.32 + 0.68 * shade) * patina)[:, None]
        hit[:, 6] += 0.08 * (fine - 0.5) + 0.12 * dust - 0.04 * polish
        pixels[pixel, 3] = 0.12 + 0.88 * shade
        pixels[pixel, 4:6] = hit[:, 6:8]
        pixels[pixel, 6:9] = slope * 0.5 + 0.5
        pixels[pixel, 9:12] = hit[:, 8:9] * [1, 0.155, 0.009]
    if high["skin"] != "body" and creature != "old-hunger":
        lib.discard(tree)
        del sources[high]


def maps(name, pixels):
    covered = pixels[:, 3] > 0
    # Extend island edges by nearest samples, keeping blank areas compressible.
    pad = np.where(covered, np.arange(len(pixels)), -1).reshape(width, width)
    for _ in range(5):
        before = pad.copy()
        for axis in (0, 1):
            for d in (-1, 1):
                shifted = np.roll(before, d, axis)
                np.copyto(pad, shifted, where=pad < 0)
    output = pixels[pad.ravel()].clip(0, 1)
    output[pad.ravel() < 0] = [0.04, 0.01, 0.01, 0.4, 0.5, 0.1, 0.5, 0.5, 1, 0, 0, 0]
    images = {}
    kinds = ["color", "stuff", "slope"] + (["glow"] if pixels[:, 9].max() > 0 else [])
    for i, kind in enumerate(kinds):
        img = bpy.data.images.new(name + "-" + kind, width, width, alpha=False)
        rgb = output[:, 3 * i : 3 * i + 3]
        img.colorspace_settings.name = "Non-Color"
        if kind in ["color", "glow"]:
            img.colorspace_settings.name = "sRGB"
            rgb = np.where(rgb <= 0.0031308, 12.92 * rgb, 1.055 * rgb ** (1 / 2.4) - 0.055)
        rgba = np.ones((len(pixels), 4), np.float32)
        rgba[:, :3] = rgb
        img.pixels.foreach_set(rgba.ravel())
        img.update()
        images[kind] = img
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    return art._final(mat, mat.node_tree.nodes.new("ShaderNodeTexImage"), images)


def export(budget):
    bpy.context.preferences.edit.use_global_undo = False
    art.BONES[:] = [
        (name, parent, tuple(np.array(at) * 0.001)) for name, parent, at in json.loads(bpy.context.scene["skeleton"])
    ]
    source = sorted(art._all(), key=lambda o: o.name)
    importance = dict(fang=4, iris=4, socket=3, talon=1.65, horn=1.25, lip=1.45, membrane=1.42)
    costs = []
    for part in source:
        part.data.transform(art.ACROSS.inverted())
        part.data.update()
        part.hide_set(True)
        size = read(part.data.polygons, "area", 1).sum()
        weight = importance.get(part.data.materials[0].name, 1)
        if creature == "needler":
            key = part["skin"]
            if key.startswith(("tail", "spine", "pads", "ribs", "grip")):
                weight *= 0.79 if key != "pads" else 0.42
            if key.startswith(("hood", "rim", "blade", "socket", "webhood")):
                weight *= 1.38
        if creature == "old-hunger":
            weight *= hunger_uv.cost(part["skin"])
        if creature == "skimmer":
            key = part["skin"]
            if key.startswith("sail"):
                weight *= 1.07
            if key.startswith(("mask", "eyes", "teeth", "gum", "feathers", "launcher", "talons", "fingers", "dart")):
                weight *= 1.64
        costs.append(size ** (0.72 if creature == "old-hunger" else 0.84) * weight)
    # Even a very low importer ceiling still needs closed bake receivers.
    budget = max(budget, 80 * len(source))
    fixed = 80
    allocation = fixed + (budget - fixed * len(source)) * np.array(costs) / sum(costs)
    low = [o for part, count in zip(source, allocation) for o in simplify(part, int(count))]
    log(len(low), "receivers", art._count(low), "triangles")
    import check

    art.OUT = str(output)
    check.loose(creature, low, [], budget, 0)
    if creature in ("old-hunger", "needler", "skimmer"):
        body = np.vstack([buffers(o)[0] for o in low])
        print("Bounds", body.min(0), body.max(0), "m")
    else:
        body = np.vstack([buffers(o)[0] for o in low if o["skin"] != "tail"])
        print(
            "Without tail",
            np.ptp(body[:, 2]),
            "m, ridge",
            max(buffers(o)[0][:, 1].max() for o in low if o["skin"] == "ridge"),
            "m, heights",
            body[:, 1].min(),
            body[:, 1].max(),
        )
    uses = {o: 0 for o in source}
    for o in low:
        uses[bpy.data.objects[o["high"]]] += 1
    tree = sky_tree(low)
    occlusion = {o: openness(o.data, tree, 0.28 if creature == "old-hunger" else 0.076) for o in low}
    log("Occlusion")
    groups = sorted({o["skin"] for o in low})
    if creature == "old-hunger":
        # 64..222 inclusive, with two slots for the glowing eyes.
        slots = len(groups) + 1
        log(slots, "importer slots")
        if slots > 159:
            raise RuntimeError(
                f"{slots} slots needed for this bake. Combine covered areas in hunger_uv.py to stay at or below 159."
            )
    for key in groups:
        subset = [o for o in low if o["skin"] == key]
        layout(subset, occlusion)
        log(key, "layout", round(density(subset, occlusion) * width / 1024), "on exposed faces")
        pixels = np.zeros((width * width, 12), np.float32)
        for o in subset:
            high = bpy.data.objects[o["high"]]
            transfer(o, high, occlusion[o], pixels)
            uses[high] -= 1
            if not uses[high] and high in sources:
                lib.discard(sources.pop(high)[-1])
        log(key, "projected")
        mat = maps(key, pixels)
        if not key.startswith("web"):
            art.keeps(mat)
        for o in subset:
            art._dress(o, mat)
        log(key, round((pixels[:, 3] > 0).mean(), 3), "covered")
    for _, _, _, tree in sources.values():
        lib.discard(tree)
    sources.clear()
    for part in source:
        bpy.data.objects.remove(part, do_unlink=True)
    model = art.join(low)
    model.name = creature
    if model.data.validate(verbose=True):
        raise RuntimeError("The reduced geometry is invalid. Inspect the Blender validation report before exporting.")
    model.data.transform(art.ACROSS)
    armature = art._rig(creature, model)
    if creature == "skimmer":
        flight.bake(armature)
    art._select([model, armature], model)
    log("Writing", art._count([model]), "triangles,", len(art.BONES), "bones")
    bpy.ops.export_scene.gltf(
        filepath=str(output.resolve() / f"{creature}.glb"),
        export_format="GLB",
        use_selection=True,
        export_apply=False,
        export_yup=True,
        export_image_format="AUTO",
        export_tangents=False,
        export_extras=True,
        **({"export_animation_mode": "NLA_TRACKS", "export_force_sampling": True} if creature == "skimmer" else {}),
    )
    if creature in ("nipper", "needler", "old-hunger"):
        from locomotion import add

        add(output / f"{creature}.glb", creature)
    log("Ready for import")


if __name__ == "__main__":
    export(int(sys.argv[-1]))
