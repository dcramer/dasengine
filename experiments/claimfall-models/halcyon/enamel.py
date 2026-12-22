"""Section-relative brushwork. Reuse the same dies on matched hardware.
All heights, colours and finish maps are generated here without external images."""

from form import *


def paint(key, continuous=False):
    width = 1024
    a = (np.arange(width, dtype="f") + 0.5) / width
    u, v = np.meshgrid(a, a)
    x = abs(2 * u - 1)
    rng = np.random.default_rng(207)
    grain = rng.normal(size=u.shape).astype("f")

    def cloud(n):
        q = rng.random((n, n), dtype="f") - 0.5
        y, z = (v * n).astype(int), (u * n).astype(int)
        i, j = v * n - y, u * n - z
        i, j = ramp(i, 0, 1), ramp(j, 0, 1)

        def row(y):
            return q[y % n, z] * (1 - j) + q[y % n, (z + 1) % n] * j

        return row(y) * (1 - i) + row(y + 1) * i

    wash = cloud(14) + cloud(57) * 0.45
    speck = cloud(152)
    base = V(list(bytes.fromhex(palette[key])), "f") / 255
    color = np.broadcast_to(base, (width, width, 3)).copy()

    def mix(t, c):
        color[:] += np.clip(t, 0, 1)[..., None] * (c - color)

    h = grain * 0.026
    rough = 0.42
    steel = 0
    glow = None
    ao = 1
    if key == "moon":
        from mineral import veins

        color, glow, rough, h = veins(u, v, cloud, grain)
    elif key == "aether":
        # Darker refractive-looking centre with a luminous girdle.
        depth = cloud(7) + 0.43 * cloud(28)
        surf = bell((v - 0.52 - 0.113 * depth + 0.136 * cos(6 * pi * u)) / 0.189)
        fog = ramp(depth, 0.0, 0.56)
        edge = abs(cos(2 * pi * (6 * u + 3 * v + depth * 0.36))) ** 20
        mix(0.43 * surf + 0.71 * fog + 0.18 * edge, [0.52, 0.97, 1])
        color *= (0.85 + 0.16 * depth + 0.14 * surf)[..., None]
        h += 0.11 * speck + 0.64 * fog + 0.48 * edge
        rough = 0.084 + 0.1 * fog
        glow = color**2 * (0.42 + 0.82 * surf)[..., None]
    elif key in ("halo", "lens"):
        # Internally lit crystal and fire at the focus.
        cross = cos(2 * pi * (3 * u + v + 0.16 * wash))
        frost = bell((cross - 0.68) / 0.064)
        mix(0.19 + 0.22 * wash + 0.37 * frost, [0.86, 1, 1])
        h += 0.056 * speck + 0.09 * frost
        glow = color**2 * (0.91 if key == "halo" else 0.37)
        rough = 0.125
    elif key in ("travertine", "basalt"):
        pits = ramp(-speck - 0.3 * wash, 0.32, 0.54)
        bed = cloud(5) + 0.5 * cloud(23) + 0.13 * sin(2 * pi * (u * 2 + v * 8 + 0.45 * wash))
        color *= (1 + 0.11 * grain + 0.14 * wash + 0.22 * bed - 0.28 * pits)[..., None]
        rough = 0.69 + 0.18 * pits + 0.07 * wash
        h += 0.07 * grain + 0.18 * speck - 0.84 * pits
    elif key == "runner":
        # Figured weft. Alternating lozenges and paired curls at the hem.
        cord = cos(pi * 2 * (u * 289 + v * 5))
        warp = sin(pi * 2 * (v * 166 - u * 4))
        scallop = 0.63 + 0.15 * cos(2 * pi * v)
        gold = bell((x - 0.944) / 0.012) + bell((x - 0.87) / 0.021) + bell((x - 0.438) / 0.009)
        gold += bell((x - scallop) / 0.017) + bell((x - (1.26 - scallop)) / 0.012)
        petal = abs(sin(pi * (2 * u + 1.8 * v)) * sin(pi * (2 * u - 1.8 * v)))
        gold += 0.4 * bell((petal - 0.44) / 0.04) * ramp(x, 0.45, 0.21)
        mix(ramp(x, 0.54, 0.43), [0.32, 0.088, 0.16])
        mix(gold, [0.992, 0.79, 0.42])
        color *= (1 + 0.13 * cord + 0.11 * warp + 0.13 * wash + 0.086 * grain)[..., None]
        rough = 0.78 - 0.32 * gold + 0.06 * grain
        steel = 0.27 * np.minimum(1, gold)
        h += 0.24 * cord + 0.29 * warp + 0.54 * gold
    elif continuous == "abbey":
        steel = 0.82 if key == "brass" else 0.92
        rough = {"brass": 0.424, "frame": 0.319, "flute": 0.463}[key] + 0.045 * wash + 0.023 * grain
        scratch = ramp(cos(2 * pi * (181 * u + 43 * v + 0.09 * wash)), 0.956, 1) * ramp(speck + wash, 0.13, 0.57)
        color *= (1 + 0.046 * wash + 0.017 * speck + 0.013 * grain + 0.067 * scratch)[..., None]
        h = 0.017 * grain + 0.02 * speck - 0.31 * scratch
    elif continuous == "satin" and key in ("steel", "pewter", "silver"):
        steel = 1
        color *= (1 + 0.074 * wash + 0.027 * speck + 0.019 * grain)[..., None]
        rough = 0.34 + 0.071 * wash + 0.027 * grain
        h = 0.012 * grain + 0.023 * speck
    elif continuous == "satin" and key == "beacon":
        # Milk behind the face, with light collecting round the rim.
        edge = abs(sin(u * pi * 2))
        color *= (0.82 + 0.12 * wash + 0.033 * speck)[..., None]
        mix(0.38 * bell((edge - 0.74) / 0.18), [0.78, 0.98, 1])
        glow = color**2 * 0.88
        rough = 0.24
    elif continuous == "satin" and key in ("brass", "flute", "frame", "stone", "side"):
        if key == "stone":
            pits = ramp(-speck - 0.28 * wash, 0.31, 0.55)
            mix(0.49 + wash * 0.29, [0.57, 0.49, 0.39])
            color *= (1 + 0.21 * wash + 0.064 * speck - 0.21 * pits + 0.029 * grain)[..., None]
            rough = 0.63 + 0.11 * wash + 0.14 * pits
            h += 0.13 * speck - 1.17 * pits
        elif key == "side":
            # Soft fired body. The rim chips are cut into the mesh at reduction.
            scratch = ramp(cos(2 * pi * (185 * u + 34 * v + 0.12 * wash)), 0.992, 1) * ramp(
                speck + wash, 0.19, 0.53
            )
            color *= (0.92 + 0.051 * wash + 0.014 * grain + 0.125 * scratch)[..., None]
            rough = np.clip(0.442 + 0.071 * wash + 0.023 * grain - 0.097 * scratch, 0.35, 0.5)
            h += 0.018 * speck - 0.46 * scratch
            steel = 0.13
        else:
            steel = 1
            color *= (1 + 0.014 * wash + 0.004 * grain)[..., None]
            h = 0.003 * grain + 0.004 * speck
            rough = {"brass": 0.349, "flute": 0.383, "frame": 0.241}[key] + 0.031 * wash + 0.013 * speck
    elif key in ("brass", "mirror", "frame", "flute"):
        steel = 1
        rough = 0.086 if key == "mirror" else 0.269 if key == "frame" else 0.37
        # Flutes sweep from a pair of split leaves into a single pointed drop.
        reach = 0.296 + 0.036 * sin(8 * v + 0.4) - 0.054 * cos(2 * pi * v)
        edge = x - reach
        stripe = bell(edge / 0.043)
        groove = bell((edge + 0.018) / 0.006) + bell((edge - 0.061) / 0.008)
        thread = bell((edge + 0.043 + 0.013 * sin(27 * v)) / 0.0029)
        thread += bell((edge + 0.044 - 0.013 * sin(27 * v)) / 0.0026)
        thread += bell((edge - 0.032) / 0.003)
        wave = sin(2 * pi * (39 * v + 3 * edge))
        beads = bell((edge + 0.084) / 0.005) * ramp(wave, -0.63, 0.55)
        accent = bell((edge + 0.080) / 0.0019) + bell((edge + 0.089) / 0.0018)
        tip = 0.17 * np.maximum(0, sin(pi * (v - 0.08) / 0.84)) ** 1.65 * (1.33 - v)
        petal = bell((x - tip) / 0.0037) * ramp(v, 0.12, 0.23) * ramp(v, 0.93, 0.73)
        if key == "mirror":
            petal *= 0
        cuts = 0.76 * groove + 0.5 * thread + 0.43 * beads + 0.48 * accent + 0.35 * petal
        # Paired hairlines divide the two faces of a raised petal. Leave
        # the centre of the looking glass free for the reflected horizon.
        arc = 0.108 + 0.061 * sin(2 * pi * v - 0.72)
        field = ramp(v, 0.12, 0.32) * ramp(v, 0.89, 0.74)
        ribbon = bell((x - arc) / 0.018) * field
        if key != "mirror":
            cuts += field * (0.79 * bell((x - arc) / 0.0036) + 0.51 * bell((x - arc + 0.014) / 0.0024))
            cuts += 0.47 * bell((x - 0.007) / 0.002) * bell((v - 0.42) / 0.19)
            stripe += 0.72 * ribbon
        if key != "mirror":
            # Broad scooped channel with a narrower bright burnished bank.
            flute = x - (0.161 + 0.08 * sin(2 * pi * v - 1.35))
            cuts += field * (1.33 * bell(flute / 0.011) + 0.93 * bell((flute - 0.031) / 0.005))
            bank = field * bell((flute - 0.016) / 0.008)
            stripe += bank
            h += 3.5 * bank
        dark = ramp(x, 0.43, 0.67) * 0.55
        brushed = sin(1291 * u + 16 * wash + 4 * sin(v * 17)) * 0.013
        color *= (1 - dark + 0.105 * wash + 0.047 * speck + 0.026 * grain + brushed)[..., None]
        mix(stripe * 0.86, [0.91, 0.758, 0.439])
        mix(1.48 * cuts, [0.098, 0.064, 0.033])
        mix(0.73 * bell((edge - 0.011) / 0.006), [1, 0.891, 0.59])
        if key != "mirror":
            mix(bank, [1, 0.911, 0.63])
        rough += 0.07 * wash + 0.053 * speck + 0.025 * grain + cuts * 0.34 - stripe * 0.091
        h += stripe * 1.4 - cuts * 1.7 + 0.12 * speck + 0.02 * grain + 0.16 * petal
        sheltered = ramp(cuts + 0.23 * speck, 0.08, 0.75)
        mix(sheltered * 0.68, [0.18, 0.13, 0.057])
        rough += 0.14 * sheltered - 0.12 * stripe
        h += 0.27 * stripe - 1.08 * cuts
        ao = 1 - np.minimum(0.8, cuts * 0.61)
        if key == "brass":
            # Shallow concentric peening below the upturned rolled edge.
            for a, b, w in [(0.369, 0.281, 0.011), (0.38, 0.29, 0.009), (0.394, 0.303, 0.007)]:
                radius = np.hypot((u - a) / w, (v - b) * 0.58 / w)
                h += 1.12 * bell((radius - 0.86) / 0.28) - 1.53 * bell(radius / 0.62)
                rough += 0.16 * bell(radius / 0.84)
                color *= (1 - 0.14 * bell(radius / 0.81))[..., None]
        if key != "mirror":
            mix(sheltered * 0.82, [0.083, 0.058, 0.04])
            rough = np.clip(rough + 0.089, 0.18, 0.71)
        else:
            rough = np.clip(rough, 0.076, 0.74)
    elif key in ("pewter", "steel", "silver", "temper"):
        # Two hand-burnished borders over brushed blue-black, with tiny
        # punch marks caught between the double line of the inner return.
        steel = 1
        stroke = sin(2 * pi * (u * 237 + 0.21 * speck + 0.38 * wash + v * 2))
        anneal = 0.54 + 0.32 * sin(v * 9 + u * 7 + wash) + 0.1 * wash
        edge = x - (0.273 + 0.07 * sin(v * 2 * pi - 0.87) - 0.023 * cos(v * 11))
        shoulder = bell((edge - 0.037) / 0.043)
        arc = x - 0.155 * (sin(pi * v) ** 1.1) * (1.0 + 0.22 * sin(9 * v))
        channel = bell(edge / 0.011) + 0.73 * bell((edge + 0.032) / 0.006)
        channel += 0.86 * bell(arc / 0.006) * ramp(v, 0.07, 0.21) * ramp(v, 0.86, 0.71)
        dent = bell((edge + 0.017) / 0.008) * ramp(cos(v * 2 * pi * 61), -0.14, 0.47)
        comb = bell((arc + 0.012) / 0.0027) * ramp(v, 0.12, 0.37) * ramp(v, 0.86, 0.44)
        flank = ramp(x, 0.5, 0.8)
        color *= (1.07 + 0.13 * wash + 0.041 * speck + 0.02 * grain + 0.019 * stroke - 0.53 * flank)[..., None]
        if key == "steel":
            mix(0.32 * anneal, [0.225, 0.259, 0.39])
        mix(shoulder * 0.55, [0.741, 0.818, 0.902])
        mix(0.93 * channel + 0.63 * dent + 0.68 * comb, [0.048, 0.069, 0.104])
        mix(0.9 * bell((edge - 0.017) / 0.006) + 0.66 * bell((arc - 0.009) / 0.004), [0.905, 0.932, 0.985])
        h += 1.17 * shoulder - 3.1 * channel - 0.52 * dent - 0.92 * comb + 0.061 * speck + 0.038 * stroke
        ao = np.clip(1 - 0.45 * channel - 0.52 * dent - 0.3 * flank, 0.18, 1)
        rough = np.clip(
            0.333 + 0.062 * wash + 0.039 * speck + 0.022 * grain + 0.31 * channel - 0.142 * shoulder, 0.137, 0.79
        )
        if key == "temper":
            # The lower blade burnishes from contact at the point.
            touch = ramp(v, 0.47, 0.01) * (1 - 0.24 * wash)
            mix(0.73 * touch, [0.794, 0.82, 0.84])
            rough *= 1 - 0.49 * touch
            nicks = ramp(sin(53 * u + 130 * v + 0.61 * wash), 0.962, 1) * touch * ramp(speck, -0.01, 0.16)
            h -= 1.42 * nicks
            mix(nicks, [0.253, 0.28, 0.286])
    elif key in ("skin", "face"):
        # Staggered overlapping scales, close-set in the sockets, pale at the dry edge.
        y = v * (86 if key == "face" else 55) + 0.72 * wash + sin(36 * u)
        z = u * (122 if key == "face" else 75) + 0.5 * (np.floor(y) % 2) + 0.39 * wash
        t = np.hypot((z % 1 - 0.5) * 1.94, (y % 1 - 0.3) * 1.42)
        scale = ramp(t, 0.59, 1.06)
        color *= (
            1.09 + 0.27 * wash + 0.10 * speck - 0.315 * scale + 0.133 * bell((t - 0.59) / 0.19) + 0.041 * grain
        )[..., None]
        h += 0.58 * bell(t / 0.79) - 0.46 * scale + 0.093 * grain
        rough = 0.52 + 0.118 * wash + 0.067 * grain
        if key == "face":
            mix(0.62 * bell((x - 0.16) / 0.091) * bell((v - 0.46) / 0.057), [0.087, 0.075, 0.13])
    elif key == "cloth" and continuous == "satin":
        # Repeating two-sided silk with a shallow gold selvage.
        edge = abs(cos(2 * pi * u))
        warp = cos(2 * pi * (u * 123 + v * 2 + 0.24 * wash))
        weft = sin(2 * pi * (185 * v - 48 * u + 0.17 * speck))
        trim = bell((edge - 0.46) / 0.074) + bell((edge - 0.68 - 0.084 * sin(v * 2 * pi)) / 0.034)
        color[:] = [0.654, 0.691, 0.776]
        mix(ramp(edge, 0.82, 0.68), [0.197, 0.216, 0.344])
        mix(trim, [0.979, 0.793, 0.473])
        color *= (1 + 0.096 * weft + 0.11 * warp + 0.08 * wash + 0.031 * grain)[..., None]
        rough = 0.48 - 0.18 * trim + 0.043 * speck
        h += 0.177 * warp + 0.118 * weft + 0.54 * trim
        steel = 0.17 + 0.33 * trim
    elif key == "cloth":
        band = v + 0.02 * sin(17 * u)
        jacquard = abs(sin(19 * pi * u))
        gold = bell((x - 0.361) / 0.021) + bell((x - 0.31) / 0.005)
        for start in (0.056, 0.182, 0.88):
            gold += bell((band - start) / 0.008) + bell((band - start - 0.017) / 0.003)
        gold += bell((band - 0.102 - 0.05 * jacquard) / 0.009) + bell((band - 0.156 + 0.039 * jacquard) / 0.003)
        # A broad broken twill with a separate, finer warp.
        weave = sin(2 * pi * (u * 79 + v * 42)) * sin(2 * pi * v * 93)
        weave += 0.6 * sin(2 * pi * (u * 137 - v * 24)) + 0.23 * cos(2 * pi * (v * 231 + u * 9))
        weave += 0.44 * sin(2 * pi * (u * 57 + v * 58))
        scroll = 0.241 + 0.046 * sin(54 * v)
        gold += bell((x - scroll) / 0.010) + bell((x - 0.482 + scroll) / 0.010)
        gold += 0.62 * bell((x - 0.24) / 0.023) * bell(cos(54 * v) / 0.42)
        loose = ramp(0.055 - v + 0.012 * wash + 0.011 * grain, 0, 0.049)
        gold *= 1 - 0.77 * loose
        color *= (1.18 + 0.32 * wash + 0.31 * weave + 0.15 * grain)[..., None]
        mix(gold, [0.94, 0.762, 0.44])
        mix(loose * 0.42, [0.65, 0.553, 0.44])
        h += weave * 0.21 + gold * 0.6 + grain * 0.095
        rough = 0.82 - 0.24 * gold
    elif key in ("seal", "suit"):
        pleat = (0.5 + 0.5 * cos((v + 0.034 * cos(u * 22)) * pi * 49)) ** 3
        cord = sin(2 * pi * (u * 88 + v * 47)) * sin(2 * pi * (u * 88 - v * 47))
        color *= (1.16 + 0.09 * grain + 0.23 * cord - 0.39 * pleat + 0.11 * wash)[..., None]
        h += cord * 0.18 - pleat * 1.17
        rough = 0.61 + 0.24 * pleat
    elif key in ("eye", "rim", "blade"):
        edge = abs(sin(u * pi * 2))
        line = sin(102 * u + 7 * sin(v * 20) + wash * 4)
        if key == "blade":
            mix(ramp(edge, 0.73, 0.99), [0.055, 0.52, 1])
            mix(ramp(edge, 0.88, 0.41), [0.94, 1, 1])
        if key == "eye":
            mix(bell((x - 0.06) / 0.24), [0.87, 1, 1])
        glow = color**1.8 * (0.94 + 0.11 * line + 0.15 * wash)[..., None]
        rough = 0.09
    elif key == "beacon":
        meridian = sin((u - 0.5) * 2 * pi)
        radius = np.hypot(meridian, 2 * v - 1)
        filament = sin(47 * np.arctan2(2 * v - 1, meridian) + 7 * radius + wash * 2)
        color *= (0.52 + 0.34 * bell(radius / 0.56) + 0.08 * filament + 0.07 * speck)[..., None]
        mix(0.68 * bell((radius - 0.48) / 0.048), [0.59, 0.94, 1])
        mix(0.8 * bell(radius / 0.254), [0.84, 1, 1])
        glow = color**2 * 0.92
        rough = 0.115
    elif key == "opal":
        # The girdle unwraps around u. A milky table above the inclusions
        # scatters the light to a different depth in each of eight facets.
        facet = np.floor(8 * u)
        flash = bell((v - 0.72 - 0.16 * sin(2 * pi * u) - 0.082 * wash) / 0.038)
        vein = bell((v - 0.471 - 0.051 * wash - 0.062 * sin(7 * pi * u) - 0.023 * speck) / 0.009)
        color *= (0.82 + 0.24 * cos(facet * 2.3) + 0.32 * wash + 0.16 * speck)[..., None]
        mix(0.74 * flash + 0.59 * vein + 0.3 * ramp(v, 0.61, 0.92), [0.79, 0.94, 0.98])
        rough = 0.069 + 0.04 * speck
        h += 0.21 * vein + 0.067 * speck
    elif key == "crystal":
        # Eight planes turned against a milky inclusion.
        angle = np.arctan2(v - 0.42, (u - 0.5) * 2.3)
        table = np.hypot(v - 0.42, (u - 0.5) * 2.3)
        facet = np.floor(angle * 4 / pi + 0.31)
        crack = bell((x - 0.15 - 0.075 * sin(v * 8 + 0.29 * wash) - 0.008 * speck) / 0.006)
        sparks = ramp(wash + speck * 0.33, 0.15, 0.53) * 0.51 + crack * 0.4
        color *= (0.96 + 0.24 * cos(facet * 2.75) + 0.33 * bell((table - 0.245) / 0.044))[..., None]
        mix(sparks, [0.83, 0.97, 1])
        mix(ramp(x, 0.1, 0.64), [0.08, 0.13, 0.17])
        rough = 0.058
        h += 0.11 * speck - 0.21 * crack
    else:
        rough = {"pearl": 0.31, "stone": 0.34, "side": 0.32, "nail": 0.49, "scar": 0.19}.get(key, 0.47)
        steel = int(key in ("pearl", "scar"))
        color *= (1 + 0.097 * wash + 0.035 * grain + 0.025 * speck)[..., None]
        if key in ("side", "stone"):
            line = bell((x - 0.309 - 0.044 * sin(v * 7)) / 0.004)
            if key == "side":
                # The cut and the shine run along the folded metal below the enamel.
                lip = bell((x - 0.268) / 0.024) + 0.83 * bell((x - 0.014) / 0.012)
                rim = ramp(x, 0.31, 0.46)
                shade = 0.42 * rim + 0.46 * ramp(v, 0.83, 1)
                if continuous:
                    shade = 0.52 * rim
                dust = ramp(v, 0.18, 0.025) * ramp(wash + 0.39 * speck, -0.27, 0.55)
                score = sin(2 * pi * (84 * u + 7 * v + 0.37 * wash))
                scratches = ramp(score, 0.92, 1) * ramp(speck + wash, 0.19, 0.54)
                line = bell((x - 0.289) / 0.004) + 0.38 * bell((x - 0.321) / 0.003)
                # Fine folded channels follow the shoulder of the ridge.
                divide = x - 0.164 + 0.01 * cos(v * 2 * pi)
                line += 0.93 * bell(divide / 0.005) + 0.62 * bell((divide - 0.021) / 0.0029)
                line += 0.61 * bell((x - 0.052 - 0.005 * sin(v * 2 * pi)) / 0.0038)
                h += 1.6 * bell((divide - 0.009) / 0.008) - 1.96 * line
                ao = np.clip(1 - shade - 0.38 * line, 0.22, 1)
                color *= (0.94 - shade + 0.115 * lip - 0.19 * dust + 0.055 * speck + 0.12 * scratches)[..., None]
                rough = np.clip(
                    0.432 + 0.068 * wash + 0.03 * speck + 0.029 * grain - 0.097 * lip + 0.064 * scratches,
                    0.35,
                    0.5,
                )
                rough += 0.15 * shade + 0.13 * dust
                h += 0.64 * lip - 0.52 * scratches + 0.13 * dust + 0.24 * speck
                steel = 0.15
            h += 0.74 * line
            color *= (1 - 0.27 * line)[..., None]
    dy, dx = np.gradient(h)
    normal = unit(np.stack([-dx, -dy, np.ones_like(dx)], axis=-1)) * 0.5 + 0.5
    orm = np.stack(np.broadcast_arrays(ao, rough, steel, u)[:3], axis=-1)
    maps = {}
    for name, data in [("color", color), ("stuff", orm), ("slope", normal), ("glow", glow)]:
        if data is None:
            continue
        image = bpy.data.images.new(key + "-" + name, width, width, alpha=False)
        image.colorspace_settings.name = "sRGB" if name in ("color", "glow") else "Non-Color"
        rgba = np.ones((width, width, 4), "f")
        rgba[:, :, :3] = np.clip(data, 0, 1)
        image.pixels.foreach_set(rgba.ravel())
        image.update()
        maps[name] = image
    mat = bpy.data.materials.new("woven " + key)
    mat.use_nodes = True
    mat = art._final(mat, mat.node_tree.nodes.new("ShaderNodeTexImage"), maps)
    return mat if key == "side" else art.keeps(mat)


def finish(key, continuous=False):
    """Cache packed images between geometric revisions."""
    from hashlib import sha256

    source = Path(__file__).read_bytes() + str((palette[key], continuous)).encode()
    if key == "moon":
        source += Path(__file__).with_name("mineral.py").read_bytes()
    folder = out / "finishes"
    folder.mkdir(exist_ok=True)
    path = folder / (key + "-" + sha256(source).hexdigest()[:16] + ".blend")
    if not path.exists():
        mat = paint(key, continuous)
        bpy.data.libraries.write(str(path), {mat})
        return mat
    with bpy.data.libraries.load(str(path)) as (src, dst):
        dst.materials = src.materials
    return dst.materials[0]
