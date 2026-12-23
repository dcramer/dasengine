"""Porcelain, patinated casting, cut veneer and velvet. Repeats are in metres."""

from form import *
from hashlib import sha256

# Pigment, roughness, metallic, width of one repeat.
stock = {
    "bisque": ("f4e3c6", 0.235, 0.035, 0.28),
    "satin": ("fff2dc", 0.317, 0.11, 0.49),
    "cast": ("956341", 0.376, 0.83, 0.32),
    "reed": ("bd8859", 0.285, 0.89, 0.24),
    "oxide": ("26534c", 0.583, 0.44, 0.19),
    "wire": ("f8c464", 0.217, 0.94, 0.27),
    "stocking": ("322331", 0.74, 0, 0.251),
    "cord": ("634047", 0.49, 0.096, 0.21),
    "pile": ("eee9e6", 0.638, 0.02, 0.39),
    "inlay": ("efece6", 0.318, 0.08, 0.44),
    "nacre": ("fff4d8", 0.185, 0.27, 0.576),
    "shell": ("ffdabc", 0.168, 0.236, 0.64),
    "ember": ("ff986c", 0.18, 0.11, 0.42),
    "flame": ("ffefcd", 0.108, 0.02, 0.32),
}
palette.update({k: v[0] for k, v in stock.items()})
tint = {"pile", "inlay"}


def paint(key):
    d = 1024
    rng = np.random.default_rng(3625)
    u, v = np.meshgrid(*[(np.arange(d, dtype="f") + 0.5) / d] * 2)
    tau = 2 * pi

    def noise(n):
        q = rng.random((n, n), dtype="f") - 0.5
        x, y = (u * n).astype(int), (v * n).astype(int)
        a, b = ramp(n * u - x, 0, 1), ramp(n * v - y, 0, 1)

        def sample(i):
            return q[i % n, x] * (1 - a) + q[i % n, (x + 1) % n] * a

        return sample(y) * (1 - b) + sample(y + 1) * b

    grain = rng.standard_normal(u.shape, dtype="f")
    fog = noise(6) + 0.54 * noise(17) + 0.28 * noise(47) + 0.143 * noise(134)
    fleck = noise(116) + 0.32 * noise(289)
    h = 0.025 * grain
    rgb, r, m, width = stock[key]
    color = np.broadcast_to(V(list(bytes.fromhex(rgb)), "f") / 255, (*u.shape, 3)).copy()

    def shade(y):
        color[:] *= y[..., None]

    def mix(w, c):
        color[:] += np.clip(w, 0, 1)[..., None] * (V(c) - color)

    glow = None
    ao = 1

    # Narrow incisions lie next to a shoulder of polished material.
    def score(s):
        return bell(s / 0.065) - 0.63 * bell((s - 0.086) / 0.059)

    if key in ("bisque", "satin"):
        # Two nearest centres in a toroidal set, deflected by the firing.
        x, y = 9 * u + 0.093 * fog, 9 * v + 0.142 * noise(14) + 0.023 * fleck
        p, q = np.floor(x).astype(int), np.floor(y).astype(int)
        table = rng.uniform(0.09, 0.91, (9, 9, 2)).astype("f")
        low = high = 100
        for a in (-1, 0, 1):
            for b in (-1, 0, 1):
                j, k = p + a, q + b
                pos = table[k % 9, j % 9]
                r2 = (j + pos[..., 0] - x) ** 2 + (k + pos[..., 1] - y) ** 2
                high = np.minimum(high, np.maximum(low, r2))
                low = np.minimum(low, r2)
        craze = bell((sqrt(high) - sqrt(low)) / 0.009) * ramp(fog, -0.4, 0.23)
        spots = bell((fleck + 0.08 * grain - 0.59) / 0.029)
        shade(1 + 0.041 * fog + 0.008 * grain - 0.15 * spots)
        mix(craze * (0.56 if key == "bisque" else 0.29), [0.39, 0.194, 0.103])
        h = 0.047 * fog - 0.34 * craze - 0.22 * spots + 0.008 * grain
        r += 0.074 * fog + 0.13 * craze
    if key in ("cast", "reed", "oxide", "wire"):
        pit = ramp(fleck + 0.65 * noise(37) + 0.24 * fog, 0.364, 0.8)
        gouge = sin(tau * (u * 27 + v * 8 + 0.48 * sin(v * tau * 3) + 0.026 * fleck))
        chase = score(gouge - 0.81) * ramp(noise(7) + 0.4 * fog, 0.05, 0.36)
        wash = ramp(fog + 0.42 * fleck + 0.22 * pit, -0.078, 0.491)
        k = {"cast": 0.91, "reed": 0.29, "oxide": 0.78, "wire": 0.012}[key]
        wash = wash * k
        shade(1 + 0.144 * fog + 0.064 * grain - 0.21 * pit)
        mix(wash, [0.109, 0.387, 0.331])
        mix(wash * pit, [0.071, 0.163, 0.139])
        h += 0.163 * fleck - 0.79 * pit - 0.44 * chase
        ao = 1 - 0.24 * pit - 0.13 * chase
        r += 0.09 * fleck + 0.24 * wash - 0.065 * chase
        m -= 0.54 * wash
    if key in ("stocking", "cord", "pile"):
        weft = sin(tau * (u * 183 + v * 14))
        warp = cos(tau * (v * 152 - u * 15))
        # Cut damask figured with opposing ogees.
        a = cos(tau * (4 * u + 0.147 * sin(tau * 3 * v)))
        b = sin(tau * (6 * v - 0.133 * cos(tau * 4 * u)))
        curl = bell((a + 0.48 * b - 0.26) / 0.093) + bell((a + 0.48 * b - 0.49) / 0.05)
        shade(0.853 + 0.096 * fog + 0.079 * grain + 0.06 * weft + 0.046 * warp + 0.109 * curl + 0.094 * a * b)
        h += 0.108 * weft + 0.144 * warp + 0.063 * grain + 0.25 * curl
        r += 0.12 * fog - 0.14 * curl
    if key == "inlay":
        # Diamond veneer laid end to end, with cross grain at every join.
        a, b = u * 4 + v * 3, v * 3 - u * 4
        face = (np.floor(a) + np.floor(b)) % 2
        cut = np.minimum(abs(sin(pi * a)), abs(sin(pi * b)))
        seam = bell(cut / 0.041) + 0.64 * bell((cut - 0.179) / 0.031)
        wood = sin(tau * (23 * np.where(face > 0, a, b) + 0.597 * fog + 0.042 * fleck))
        shade(0.96 - 0.23 * face - 0.476 * seam + 0.06 * wood + 0.079 * fog + 0.023 * grain)
        h += 0.052 * wood - 0.69 * seam
        r += 0.072 * face + 0.066 * fog
    if key in ("shell", "ember", "flame"):
        wave = sin(tau * (v * 3 - u * 2 + 0.76 * fog))
        mix(0.24 + 0.22 * wave, [1, 0.442, 0.407])
        mix(0.31 - 0.31 * wave, [1, 0.967, 0.781])
        if key == "shell":
            mix(0.18 + 0.166 * sin(tau * (u + v * 3 + 0.366 * fog)), [0.689, 0.713, 0.847])
            h += 0.022 * sin(wave * 34)
        glow = (color**2) * ({"shell": 0.207, "ember": 0.568, "flame": 0.98}[key] + 0.046 * fog)[..., None]
    if key == "nacre":
        # Large cloudy orient and tiny contour lines from successive depositions.
        depth = noise(3) + 0.31 * noise(8) + 0.068 * noise(23) + 0.018 * noise(69)
        edge = sin(tau * (14 * depth + 0.17 * fleck))
        mix(0.39 * ramp(depth, -0.26, 0.33), [1.0, 0.674, 0.624])
        mix(0.52 * ramp(-depth, 0.01, 0.38), [0.627, 0.83, 1.0])
        mix(0.22 * bell((depth - 0.161) / 0.061), [0.75, 0.907, 0.863])
        h = 0.015 * edge + 0.04 * fleck + 0.13 * fog
        r += 0.041 * edge + 0.09 * fog
        glow = color**2 * (0.56 + 0.124 * depth)[..., None]
    dy, dx = np.gradient(h)
    maps = {}
    for name, data in [
        ("color", color),
        ("stuff", np.stack(np.broadcast_arrays(ao, r, m, u)[:3], axis=-1)),
        ("slope", unit(np.stack([-dx, -dy, np.ones_like(dx)], -1)) * 0.5 + 0.5),
        ("glow", glow),
    ]:
        if data is None:
            continue
        im = bpy.data.images.new(key + "-" + name, d, d, alpha=False)
        im.colorspace_settings.name = "sRGB" if name in ("color", "glow") else "Non-Color"
        rgba = np.ones((d, d, 4), "f")
        rgba[:, :, :3] = np.clip(data, 0, 1)
        im.pixels.foreach_set(rgba.ravel())
        im.update()
        maps[name] = im
    mat = bpy.data.materials.new("kiln " + key)
    mat.use_nodes = True
    mat = art._final(mat, mat.node_tree.nodes.new("ShaderNodeTexImage"), maps)
    return mat if key in tint else art.keeps(mat)


def finish(key):
    file = (
        out / "opera" / ("finish-" + key + "-" + sha256(Path(__file__).read_bytes()).hexdigest()[:12] + ".blend")
    )
    if file.exists():
        with bpy.data.libraries.load(str(file)) as (src, dst):
            dst.materials = src.materials
        return dst.materials[0]
    mat = paint(key)
    bpy.data.libraries.write(str(file), {mat})
    return mat
