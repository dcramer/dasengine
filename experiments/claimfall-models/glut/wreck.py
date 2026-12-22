"""A car door, a sheared signpost and a crushed shoulder from the gate."""

import bmesh
from mathutils import Matrix
from carve import art, np, read, ramp, noise, paint, bell, mix, sin

oxide = (0.136, 0.041, 0.014)
black = (0.021, 0.021, 0.019)
steel = (0.174, 0.168, 0.146)
cream = (0.52, 0.451, 0.327)
warning = (0.574, 0.247, 0.018)
primer = (0.16, 0.026, 0.017)


def wreck(name, at, turn, bone, grade):
    frame = Matrix.Translation(at) @ art._turned(turn)

    def panel(outline, depth, offset, colour, rounding=0.008):
        part = art.plate(outline, depth, round=rounding, steps=4)
        art._settle(part)
        part.name = name
        part["bone"], part["skin"] = bone, "salvage." + name
        data = part.data
        bm = bmesh.new()
        bm.from_mesh(data)
        bmesh.ops.triangulate(bm, faces=list(bm.faces))
        long = [e for e in bm.edges if e.calc_length() > 0.026]
        if long:
            cuts = max(2, int(46 * max(e.calc_length() for e in long) * grade))
            bmesh.ops.subdivide_edges(bm, edges=long, cuts=cuts, use_grid_fill=True)
            bmesh.ops.triangulate(bm, faces=list(bm.faces))
        bm.to_mesh(data)
        bm.free()
        data.update()
        p = read(data.vertices, "co", 3)
        p[:, 2] += offset
        x, y, z = p.T
        chip, age, pit = [noise(p, w, i + 1) for i, w in enumerate([0.027, 0.151, 0.0047])]
        edge = ramp(abs(read(data.vertices, "normal", 3)[:, 2]), 0.93, 0.32)
        wear = ramp((0.55 * chip + 0.23 * pit + 0.35 * age) + 0.43 * edge, 0.558, 0.81)
        if name == "door":
            z += 0.085 * (0.28 - x * x) - 0.164 * bell((x + 0.288 + 0.22 * y) / 0.111) * ramp(y, 0.54, -0.14)
            x += 0.16 * ramp(y, 0.3, 0.88)
            y -= 0.123 * bell((x + 0.182) / 0.16) * ramp(y, 0.47, 0.76)
        elif name == "sign":
            z += 0.58 * ramp(y, -1.49, -0.99) - 0.29 + 0.49 * np.maximum(x + y - 0.39, 0)
        else:
            z -= 1.52 * x * x + 0.44 * y * y
        z += 0.0027 * chip + 0.0012 * pit
        data.vertices.foreach_set("co", p.ravel())
        data.transform(frame)
        data.update()
        bare = ramp(age + 0.43 * chip, 0.45, 0.99)
        pigment = mix(colour, mix(oxide, steel, bare), wear)
        pigment *= (0.49 + 0.46 * age + 0.24 * pit + 0.16 * chip)[:, None]
        paint(part, pigment, 0.36 + 0.21 * age - 0.18 * wear * bare, wear * bare if colour != steel else 0.91)

    def bar(x, y, w, h, d, z, c):
        panel([(x - w, y - h), (x + w, y - h), (x + w, y + h), (x - w, y + h)], d, z, c)

    def bolt(x, y, r, z):
        panel([(x + r * np.cos(a), y + r * sin(a)) for a in np.arange(8) * np.pi / 4], 0.018, z, steel, 0.003)

    if name == "door":
        panel(
            [(-0.63, -0.365), (-0.53, -0.437), (0.463, -0.441), (0.61, -0.347), (0.63, 0.265), (-0.638, 0.244)],
            0.097,
            0,
            cream,
        )
        panel(
            [
                (-0.67, 0.22),
                (-0.62, 0.79),
                (-0.549, 0.866),
                (0.275, 0.85),
                (0.636, 0.229),
                (0.551, 0.23),
                (0.225, 0.781),
                (-0.548, 0.787),
                (-0.575, 0.222),
            ],
            0.066,
            0,
            cream,
        )
        bar(0, 0.24, 0.641, 0.033, 0.064, 0.04, black)
        bar(-0.02, -0.215, 0.579, 0.025, 0.046, 0.047, black)
        bar(-0.37, 0.126, 0.127, 0.041, 0.036, 0.053, black)
        bar(-0.37, 0.147, 0.118, 0.022, 0.042, 0.077, steel)
        for y in (-0.22, 0.135):
            bar(0.613, y, 0.044, 0.06, 0.084, 0.033, oxide)
            bolt(0.61, y, 0.021, 0.076)
    elif name == "sign":
        bar(0, -0.756, 0.047, 0.881, 0.071, -0.042, steel)
        for r, z, c in [(0.417, 0, warning), (0.39, 0.014, black), (0.359, 0.025, warning)]:
            panel([(r * np.cos(a), r * np.sin(a)) for a in (np.arange(8) + 0.5) * np.pi / 4], 0.019, z, c)
        for y in [-0.296, 0.296]:
            bolt(0, y, 0.021, 0.041)
    else:
        panel(
            [
                (-0.227, -0.087),
                (-0.196, 0.139),
                (-0.101, 0.213),
                (0.153, 0.201),
                (0.238, 0.116),
                (0.227, -0.157),
                (0.128, -0.206),
                (-0.119, -0.207),
            ],
            0.112,
            0,
            steel,
            0.024,
        )
        bar(0, -0.098, 0.207, 0.034, 0.033, 0.061, warning)
        for j in (-1, 0, 1):
            bar(0.004, j * 0.047 + 0.067, 0.087, 0.012, 0.034, 0.048, black)
        for x in (-0.163, 0.163):
            bolt(x, 0.108, 0.026, 0.064)


def souvenirs(grade):
    wreck("door", (2.512, 4.218, 0.47), (-18, 83, -26), "trunk", grade)
    wreck("sign", (-2.935, 5.571, -1.33), (-15, -115, 13), "shoulders", grade)
    wreck("pauldron", (2.89, 1.99, -1.32), (-32, 112, -24), "thigh.fore.r", grade)
