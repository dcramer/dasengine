"""Repeating finishes for the stranded household. Sizes in metres."""

from form import *
from hashlib import sha256

stock = {
    "enamel": ("edeae4", 0.412, 0.057, 0.371),
    "old": ("e1c69a", 0.361, 0.046, 0.325),
    "rubbed": ("d29962", 0.264, 0.853, 0.293),
    "walnut": ("763d29", 0.421, 0.08, 0.388),
    "faded": ("ede7de", 0.728, 0, 0.42),
    "quilting": ("61403d", 0.65, 0, 0.291),
}
palette.update({k: v[0] for k, v in stock.items()})


def finish(key):
    path = out / "finishes" / (key + "-" + sha256(Path(__file__).read_bytes()).hexdigest()[:12] + ".blend")
    path.parent.mkdir(exist_ok=True)
    if path.exists():
        with bpy.data.libraries.load(str(path)) as (s, d):
            d.materials = s.materials
        return d.materials[0]
    mat = paint(key)
    bpy.data.libraries.write(str(path), {mat})
    return mat


def paint(key):
    n = 1024
    rng = np.random.default_rng(394)
    u, v = np.meshgrid(*[(np.arange(n, dtype="f") + 0.5) / n] * 2)
    tau = pi * 2

    def noise(size):
        table = rng.uniform(-1, 1, (size, size)).astype("f")
        x, y = u * size, v * size
        i, j = x.astype(int), y.astype(int)

        def row(k):
            a = table[k % size, i]
            return a + (table[k % size, (i + 1) % size] - a) * ramp(x - i, 0, 1)

        return row(j) + (row(j + 1) - row(j)) * ramp(y - j, 0, 1)

    grain = rng.standard_normal(u.shape, dtype="f")
    haze = noise(7) + 0.46 * noise(19) + 0.19 * noise(62)
    pit = noise(115) + 0.39 * noise(234) + 0.12 * grain
    rgb, r, m, _ = stock[key]
    color = np.broadcast_to(V(list(bytes.fromhex(rgb)), "f") / 255, (*u.shape, 3)).copy()
    h = 0.05 * grain
    ao = 1

    def mix(w, c):
        color[:] += np.clip(w, 0, 1)[..., None] * (V(c) - color)

    if key in ("old", "enamel"):
        # Crazing follows the boundaries of irregular glaze cells.
        x, y = u * 8 + 0.092 * haze + 0.009 * pit, v * 8 + 0.088 * noise(21) + 0.008 * pit
        sites = rng.uniform(0.12, 0.88, (8, 8, 2)).astype("f")
        lo = hi = 100
        for a in [-1, 0, 1]:
            for b in [-1, 0, 1]:
                i, j = x.astype(int) + a, y.astype(int) + b
                dx, dy = sites[j % 8, i % 8].transpose(2, 0, 1)
                d = (x - i - dx) ** 2 + (y - j - dy) ** 2
                hi = np.minimum(hi, np.maximum(lo, d))
                lo = np.minimum(lo, d)
        q = sqrt(hi) - sqrt(lo)
        crack = bell(q / 0.021) * (0.69 + 0.22 * haze)
        mix(0.12 * haze + 0.07 * pit + 0.32 * bell(q / 0.1), [0.5, 0.314, 0.169])
        mix(crack, [0.193, 0.108, 0.056])
        if key == "enamel":
            # The coloured pieces were fired together. Dirt pools in
            # fine cracks, with only the deeper cracks visible at distance.
            color[:] = V([0.944, 0.942, 0.924])
            mix(0.236 * crack + 0.059 * bell(q / 0.103) + 0.039 * haze + 0.031 * grain, [0.153, 0.087, 0.058])
            mix(0.54 * ramp(-haze + pit, 1.308, 1.564), [0.441, 0.378, 0.326])
        h = 0.04 * pit - 0.56 * crack
        r += 0.13 * haze + 0.22 * crack
    if key == "rubbed":
        recess = ramp(-haze + 0.5 * pit, 0.7, 1.51)
        scoring = bell(sin(tau * (88 * v + 3 * u + 0.14 * haze)) / 0.142) * ramp(noise(31), 0.21, 0.94)
        mix(recess, [0.09, 0.265, 0.193])
        mix(0.31 * scoring + 0.041 * grain, [1, 0.864, 0.627])
        h += 0.13 * pit - 0.66 * recess - 0.14 * scoring
        r += 0.36 * recess + 0.068 * pit
        m -= 0.411 * recess
    if key == "walnut":
        rings = sin(tau * (17 * u + 2 * v + 0.22 * haze + 0.067 * pit))
        mix(0.19 * rings + 0.16 * haze, [0.94, 0.603, 0.287])
        mix(0.37 * bell((rings + 0.914) / 0.087) + 0.089 * grain, [0.12, 0.073, 0.056])
        h += 0.141 * rings + 0.061 * pit
    if key in ("faded", "quilting"):
        twill = sin(tau * (u * 165 - v * 27)) * cos(tau * (147 * v + u * 17))
        if key == "quilting":
            x = u * 4 + v * 3
            y = u * 4 - v * 3
            welt = np.minimum(abs(sin(pi * x)), abs(sin(pi * y)))
            groove = bell(welt / 0.179)
            stitch = groove * ramp(cos(tau * 24 * u), 0.11, 0.63)
            mix(0.65 * groove + 0.161 * pit, [0.093, 0.044, 0.057])
            mix(0.58 * stitch + 0.14 * haze, [0.81, 0.543, 0.35])
            h += 0.123 * twill - 1.37 * groove + 0.81 * stitch
            r += 0.089 * haze
        else:
            sun = sin(tau * (2 * u + 0.032 * haze + 0.005 * pit))
            shade = 0.816 + 0.171 * sun + 0.133 * twill + 0.057 * grain + 0.089 * haze + 0.047 * pit
            color *= shade[..., None]
            h += 0.19 * twill + 0.078 * pit + 0.094 * grain
            r += 0.096 * haze - 0.163 * sun
    maps = {}
    dy, dx = np.gradient(h)
    for name, data in [
        ("color", color),
        ("stuff", np.stack(np.broadcast_arrays(ao, r, m, u)[:3], -1)),
        ("slope", unit(np.stack([-dx, -dy, np.ones_like(dx)], -1)) * 0.5 + 0.5),
    ]:
        im = bpy.data.images.new(key + "-" + name, n, n, alpha=False)
        im.colorspace_settings.name = "sRGB" if name == "color" else "Non-Color"
        rgba = np.ones((n, n, 4), "f")
        rgba[:, :, :3] = np.clip(data, 0, 1)
        im.pixels.foreach_set(rgba.ravel())
        im.update()
        maps[name] = im
    mat = bpy.data.materials.new("weather " + key)
    mat.use_nodes = True
    mat = art._final(mat, mat.node_tree.nodes.new("ShaderNodeTexImage"), maps)
    return mat if key in ("faded", "enamel") else art.keeps(mat)
