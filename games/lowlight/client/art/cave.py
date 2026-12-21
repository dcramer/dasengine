"""The two caves in the ice: broken walls of it, blocks to hide behind, icicles, and crystals that shine.

Wall parts are 2 m wide and reach a little further, so that they grow into each other. Their back is at Z 0."""

import random

from das_art import *

ICE = ice(color=(0.13, 0.31, 0.40), snow=0.55)
DEEP = ice(color=(0.10, 0.30, 0.42), rough=0.10, snow=0.45, seed=3)
CRYSTAL = light((0.05, 0.42, 0.85), 1.6)
SIDES = (-1, 1)

wear_size(2.5)


def slab(rng, x, low, high, wide, out):
    """One broken piece that stands against the wall, with a slanted top."""
    middle = (low + high) / 2
    return box((wide, high - low, out * 2), at=(x, middle, 0.02), turn=(rng.uniform(-9, 9), rng.uniform(-34, 34), rng.uniform(-14, 14)),
               round=0.0, steps=1, taper=None)


def wall(name, seed, high, foot, triangles=2600):
    rng = random.Random(seed)
    with asset(name, triangles=triangles, bend=42):
        parts = [box((2.5, high, 0.16), at=(0, high / 2, -0.02), round=0.0, steps=1)]
        x = -1.15
        while x < 1.15:
            wide = rng.uniform(0.35, 0.75)
            low = 0.0
            while low < high:
                tall = rng.uniform(0.8, 2.2)
                # Thickest at the foot, where it has come down, and under the ceiling.
                out = rng.uniform(0.03, 0.27) + foot * max(0.0, 0.16 - low * 0.12)
                parts.append(slab(rng, x + wide / 2, low - 0.1, min(low + tall, high) + 0.1, wide * 1.25, out))
                low += tall
            x += wide
        for i in range(int(6 * foot)):
            size = rng.uniform(0.18, 0.46)
            parts.append(box((size, size * 0.8, size), at=(rng.uniform(-1.1, 1.1), size * 0.2, -rng.uniform(0.16, 0.34)),
                             turn=(rng.uniform(0, 90), rng.uniform(0, 90), rng.uniform(0, 90)), round=0.0, steps=1))
        rough_up(merge(parts, soft=0.012, voxel=0.030, stuff=ICE), 0.016, 0.45, seed=seed, kind="ridges")


for number in range(1, 5):
    wall(f"ice-{number}", number * 11, 4.5, 1.0)
wall("ice-top", 71, 1.9, 0.0, triangles=1200)


def block(name, seed, wide, high, triangles=3600):
    """Stands for a solid box of this size: ice that has broken off, with faces where it split, and rubble at its foot."""
    rng = random.Random(seed)
    with asset(name, triangles=triangles, bend=42):
        parts = []
        for i in range(5):
            own = wide * rng.uniform(0.50, 0.66)
            angle, far = i * 1.26 + rng.uniform(-0.3, 0.3), wide * rng.uniform(0.06, 0.20)
            tall = high * rng.uniform(0.62, 1.0)
            core = ball((own, tall * 0.62, own * rng.uniform(0.8, 1.1)), at=(math.cos(angle) * far, tall * 0.40, math.sin(angle) * far), turn=(rng.uniform(-16, 16), rng.uniform(0, 180), rng.uniform(-16, 16)), sides=24)
            # It splits along flat faces, never two of them alike.
            for k in range(7):
                way = Vector((rng.uniform(-1, 1), rng.uniform(-0.2, 0.9), rng.uniform(-1, 1))).normalized()
                near = own * rng.uniform(0.74, 0.92)
                tool = box((own * 4, own * 2, own * 4), round=0.0, steps=1)
                tool.rotation_mode = "QUATERNION"
                tool.rotation_quaternion = way.to_track_quat("Y", "Z")
                tool.location = core.location + Vector((way.x, way.y * tall / own * 0.62, way.z)) * near + way * own
                bpy.context.view_layer.update()
                cut(core, tool, round=0.0, steps=1)
            parts.append(core)
        # It has settled into the floor.
        parts.append(ball((wide * 0.60, high * 0.30, wide * 0.58), at=(0, high * 0.04, 0), turn=(0, rng.uniform(0, 90), 0), sides=11))
        parts.append(ball((wide * 0.44, high * 0.42, wide * 0.62), at=(wide * 0.05, high * 0.12, 0), turn=(0, rng.uniform(0, 90), 6), sides=9))
        for i in range(9):
            size = wide * rng.uniform(0.07, 0.15)
            angle = rng.uniform(0, math.tau)
            parts.append(ball((size, size * 0.8, size * 1.2), at=(math.cos(angle) * wide * 0.42, size * 0.35, math.sin(angle) * wide * 0.42), turn=(rng.uniform(0, 90), rng.uniform(0, 90), 0), sides=6))
        rock = merge(parts, soft=0.014, voxel=0.026, stuff=DEEP)
        # Whoever hides behind it, or walks into it, meets a box of this size.
        low = [min(v.co[i] for v in rock.data.vertices) for i in range(3)]
        top = [max(v.co[i] for v in rock.data.vertices) for i in range(3)]
        for v in rock.data.vertices:
            v.co.x = ((v.co.x - low[0]) / (top[0] - low[0]) - 0.5) * wide * 1.10
            v.co.y = (v.co.y - low[1]) / (top[1] - low[1]) * high * 1.04 - 0.03
            v.co.z = ((v.co.z - low[2]) / (top[2] - low[2]) - 0.5) * wide * 1.10
        rough_up(rock, 0.030, 0.40, seed=seed, kind="ridges")


block("berg", 5, 1.8, 1.8)
block("berg-2", 23, 1.8, 1.8)
block("lump", 8, 1.2, 1.2, triangles=2400)
block("column", 13, 1.25, 6.0, triangles=3200)

with asset("icicles", triangles=1500, bend=50):
    rng = random.Random(4)
    parts = [box((2.3, 0.14, 0.40), at=(0, 0.0, -0.18), round=0.0, steps=1)]
    for i in range(17):
        long = rng.uniform(0.18, 0.55) * (1.7 if i % 5 == 0 else 1.0)
        x, z = rng.uniform(-1.05, 1.05), -rng.uniform(0.05, 0.34)
        parts.append(limb((x, 0.02, z), (x + rng.uniform(-0.02, 0.02), -long, z), 0.050 + long * 0.05, 0.004, sides=10))
    rough_up(merge(parts, soft=0.006, voxel=0.014, stuff=DEEP), 0.010, 0.10, seed=4)

with asset("crystals", triangles=1800, bend=20):
    rng = random.Random(9)
    foot = [box((1.3, 0.34, 0.60), at=(0, 0.10, -0.12), turn=(8, 0, 3), round=0.0, steps=1), box((0.8, 0.5, 0.4), at=(-0.2, 0.18, -0.10), turn=(4, 20, -6), round=0.0, steps=1)]
    with skin("foot"):
        rough_up(merge(foot, soft=0.02, voxel=0.030, stuff=ICE), 0.030, 0.25, seed=2, kind="ridges")
    for i in range(11):
        long, thick = rng.uniform(0.35, 1.15), rng.uniform(0.035, 0.085)
        lean, side = rng.uniform(5, 38), rng.uniform(-34, 34)
        lathe([(thick, 0), (thick * 1.12, long * 0.72), (0.002, long)], at=(rng.uniform(-0.42, 0.42), 0.14, -0.10 - rng.uniform(0, 0.14)), turn=(-lean, 0, side),
              sides=6, round=0.004, steps=1, stuff=CRYSTAL)
