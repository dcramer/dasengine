"""Give exposed plate faces more space than buried surfaces in the same skin."""

import bpy
import numpy as np
from carve import art, read, ramp


def importance(part, ao):
    mesh = part.data
    faces = read(mesh.loop_triangles, "vertices", 3, np.int32)
    n = read(mesh.loop_triangles, "normal", 3)
    open_air = ramp(ao[faces].mean(1), 0.31, 0.89)
    if bpy.context.scene.get("creature") == "old-hunger":
        key = part["skin"]
        if key.startswith(("vault", "ridge", "arch", "edge", "toes")):
            open_air *= ramp(n[:, 1], -0.79, 0.12)
        return 0.085 + 0.915 * open_air
    if bpy.context.scene.get("creature") == "needler":
        key = part["skin"]
        if key.startswith(("hood", "gate", "tail", "rim")):
            open_air *= ramp(n[:, 1] - 0.41 * n[:, 2], -0.62, 0.15)
        if key in ("breast", "belly", "websternum"):
            open_air *= ramp(n[:, 2], 0.63, -0.13)
        return 0.14 + 0.86 * open_air
    if part["skin"] in ["brow", "collar", "ridge", "rump", "saddle"]:
        open_air *= ramp(n[:, 1], -0.64, 0.26)
    return 0.31 + 0.69 * open_air


def islands(uv):
    _, group = np.unique(uv, axis=0, return_inverse=True)
    group = group.reshape(-1, 3)
    leader = np.arange(group.max() + 1)
    while True:
        last = leader
        leader = leader.copy()
        np.minimum.at(leader, group, last[group].min(1)[:, None])
        leader = leader[leader]
        if np.array_equal(last, leader):
            return leader[group[:, 0]]


def layout(parts, ao):
    art._select(parts, parts[0])
    for part in parts:
        part.data.uv_layers.new(name="UVMap")
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(
        angle_limit=np.deg2rad(62), island_margin=0.0, area_weight=0.52, correct_aspect=True, scale_to_bounds=False
    )
    bpy.ops.uv.select_all(action="SELECT")
    bpy.ops.uv.average_islands_scale()
    bpy.ops.object.mode_set(mode="OBJECT")
    for part in parts:
        mesh = part.data
        uv = read(mesh.uv_layers.active.data, "uv", 2)
        cluster = islands(uv)
        area = read(mesh.polygons, "area", 1)[:, 0]
        priority = importance(part, ao[part])
        value = np.bincount(cluster, area * priority) / np.maximum(1e-12, np.bincount(cluster, area))
        uv *= value[cluster].repeat(3)[:, None]
        mesh.uv_layers.active.data.foreach_set("uv", uv.ravel())
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.uv.select_all(action="SELECT")
    bpy.ops.uv.pack_islands(rotate=True, margin_method="ADD", margin=0.0019, shape_method="CONVEX")
    bpy.ops.object.mode_set(mode="OBJECT")


def density(parts, ao):
    real, total = 0, 0
    for part in parts:
        mesh = part.data
        uv = read(mesh.uv_layers.active.data, "uv", 2).reshape(-1, 3, 2)
        a, b = uv[:, 1] - uv[:, 0], uv[:, 2] - uv[:, 0]
        selected = importance(part, ao[part]) > 0.82
        real += read(mesh.polygons, "area", 1)[selected].sum()
        total += abs(a[:, 0] * b[:, 1] - a[:, 1] * b[:, 0])[selected].sum() * 0.5
    return round(1024 * np.sqrt(total / max(real, 0.000001)))
