"""Deep relief on the plates and cutting faces of the oldest animals. Millimetres."""

from numpy import sin, cos
from carve import bell, ramp, mix, noise, np


def age(part, kind, p, t, a, length, width, rgb, rough, relief):
    u, v = sin(a), cos(a)
    flake = noise(p, 39, 41)
    stain = noise(p, 143, 53)
    split = noise(p, 11, 50)
    side = np.sign(p[:, 0].mean())
    # Laminae slide under one another, in broad arcs across the blade.
    arc = t + 0.15 * v + 0.026 * sin(3 * a + 5 * t) + 0.013 * side * u
    path = arc * length + 27 * (stain - 0.5) + 8 * flake + 3 * split
    chip = ramp(flake + 0.46 * split + 0.31 * stain, 1.01, 1.29)
    if kind in ("horn", "talon"):
        # The blood channel down the cutting face darkens along the inner
        # margin. The opposite bevel is abraded back to pale ivory.
        flute = a + 0.093 * sin(7 * t) + 0.31 * t + 0.022 * stain + 0.006 * flake
        channel = bell((v - 0.41 - 0.08 * sin(9 * t) + 0.035 * stain) * 11)
        edge = ramp(v + 0.047 * flake, 0.64, 0.84)
        groove = (0.5 + 0.5 * cos(22 * flute + 1.2 * sin(3 * a))) ** 6
        fibre = (0.5 + 0.5 * cos(91 * flute + sin(11 * a) + 0.43 * flake)) ** 5
        layer = bell((sin(0.015 * path + 0.2 * sin(0.01 * path)) + 0.3) * 4.4)
        worn = ramp(t, 0.34, 0.85) * ramp(v, -0.4, 0.64)
        relief += 2.8 * groove + 0.78 * fibre - 13 * channel + 4 * layer - (3 + 11 * worn) * chip
        rgb = mix(
            rgb, (0.098, 0.044, 0.017), 0.71 * channel + 0.04 * groove + 0.09 * fibre + 0.32 * layer + 0.63 * chip
        )
        rgb = mix(rgb, (0.92, 0.723, 0.436), 0.73 * edge + 0.25 * worn)
        rough += 0.06 * layer - 0.107 * worn + 0.142 * chip
        # Splintering under impact. Each crack starts at the thin edge,
        # and divides into two as it runs back through the grain.
        for pos, reach, slant in [
            (0.392, 0.41, 0.084),
            (0.598, 0.88, -0.079),
            (0.627, 0.33, -0.047),
            (0.812, 0.62, 0.11),
        ]:
            d = (
                (t - pos - 0.039 * side + (1 - v) * slant) * length
                + 61 * (stain - 0.5)
                + 21 * (flake - 0.5)
                + 7 * (split - 0.5)
            )
            mask = ramp(v, 1 - reach, 1.23 - reach)
            seam = mask * (bell(d / 13) + 0.81 * bell((d - 103 * np.maximum(0.81 - v, 0)) / 6.2))
            cut = mask * bell(d / 31) * ramp(v, 0.57, 0.91)
            relief -= seam * 15 + cut * 37
            rgb = mix(rgb, (0.039, 0.011, 0.007), 0.89 * seam + 0.34 * cut)
        if part.name.startswith("tusk"):
            # Broken rakes from repeated blows. The outside of the low
            # bend bears a broad wound with paired ivory lips. Short,
            # dark splits open from its termini along the axis of growth.
            x, y, z = p.T
            impact = ramp(abs(x), 2910, 3540) * ramp(y, 2180, 1520)
            reach = bell((y - 1202 + (z + 5050) * 0.29) / 269)
            score = z + 5000 - (y - 1250) * (0.45 + 0.2 * side) + 47 * (stain - 0.5) + 14 * (flake - 0.5) + 4 * split
            gash = np.zeros_like(t)
            lip = np.zeros_like(t)
            for q, d, depth in [(-201, 6, 0.58), (-53, 9, 0.67), (0, 16, 1), (37, 4, 0.4), (194, 6, 0.49)]:
                line = score - q + 0.0013 * q * (y - 1160)
                gash += depth * bell(line / d)
                lip += depth * bell((line - 1.22 * d) / (0.58 * d))
            mask = impact * reach * ramp(flake + 0.59 * stain, 0.25, 0.69)
            relief += (8 * lip - 17 * gash) * mask
            rgb = mix(rgb, (0.056, 0.023, 0.014), 0.96 * mask * gash)
            rgb = mix(rgb, (0.93, 0.75, 0.48), 0.71 * mask * lip)
            rough += (0.13 * gash - 0.12 * lip) * mask
            # The amber base of the outer wall is protected by shell.
            # Colour wears away at the sharpened lip and last third.
            sheath = ramp(t + 0.091 * stain + 0.023 * flake, 0.61, 0.26) * ramp(v, 0.69, -0.36)
            rgb = mix(rgb, (0.118, 0.036, 0.014), 0.89 * sheath)
            rgb = mix(rgb, (0.71, 0.535, 0.336), 0.33 * ramp(t, 0.22, 0.56) * ramp(v, -0.57, 0.26))
            # Short transverse breaks start at different depths and fork as
            # they run away from the cutting face. Leave the tip clean.
            pigment = mix((0.51, 0.39, 0.23), (0.85, 0.716, 0.474), 0.7 * stain + 0.26 * split)
            rgb = mix(rgb, pigment, 0.49 * ramp(t, 0.21, 0.5))
            root = ramp(t + 0.18 * stain + 0.04 * flake, 0.60, 0.28)
            rgb = mix(rgb, (0.096, 0.031, 0.013), 0.74 * root)
            d = (t + 0.031 * sin(a * 2) + 0.014 * sin(5 * a + 6 * t)) * length + 61 * stain + 19 * flake + 6 * split
            sweep = sin(0.010 * d + 0.34 * sin(0.014 * d) + side)
            cracks = ramp(flake + 0.47 * stain, 0.54, 0.93) * (
                bell(sweep * 15) + 0.66 * bell((sweep - 0.15 * stain) * 28)
            )
            rgb = mix(rgb, (0.038, 0.013, 0.005), 0.81 * cracks)
            relief -= 3.2 * cracks
    else:
        ridge = (0.5 + 0.5 * sin(0.071 * path + 0.84 * sin(0.027 * path))) ** 6
        crest = (0.5 + 0.5 * sin(0.019 * path)) ** 3
        lift = ramp(stain + 0.36 * flake, 0.34, 0.88)
        rib = (0.5 + 0.5 * cos(9 * a + 1.26 * sin(6 * t + 3 * a) + 0.09 * stain)) ** 6
        # Impacts open the leading edge, leaving pale under-shell and a
        # dark step behind it. Cracks run back along growth, in small fans.
        damage = ramp(t, 0.41, 0.72) * lift
        breakage = chip * damage
        seam = bell(sin(6 * a + 0.72 * sin(7 * t) + 0.37 * stain + 0.126 * flake + 0.046 * split) * 14) * damage
        relief *= 1.68
        relief += 21 * rib + (6 * ridge + 11 * crest) * lift - 20 * breakage - 13 * seam
        rgb = mix(rgb, (0.292, 0.114, 0.039), 0.19 * ridge * lift + 0.28 * rib + 0.45 * breakage)
        rgb = mix(rgb, (0.012, 0.006, 0.009), 0.9 * seam + 0.22 * crest * lift)
        rim = ramp(t, 0.68, 0.94) * ramp(rib + 0.5 * crest, 0.26, 0.85)
        dust = ramp(stain + 0.29 * flake, 0.28, 1.01) * ramp(p[:, 1], 1530, 5041)
        rgb = mix(rgb, (0.211, 0.127, 0.074), dust * 0.19)
        rough = 0.45 + 0.076 * stain + 0.029 * flake + 0.047 * dust - 0.186 * rim - 0.169 * seam - 0.084 * breakage
    # A thick irregular apron of drying clay breaks into plates across
    # the foot. A few flakes remain high on the outside of the fetlock.
    if p[:, 1].min() < 1550 and not part.name.startswith("tusk"):
        y = p[:, 1]
        band = y - 332 * (stain - 0.35) - 114 * flake - 36 * split
        mud = ramp(band, 866, 45)
        cake = ramp(mud + 0.46 * flake + 0.34 * stain, 1.07, 1.31)
        craze = bell((noise(p, [55, 87, 52], 12) - 0.52) * 26)
        relief += cake * (7 + 4 * split - 7 * craze)
        earth = mix(
            (0.04, 0.023, 0.014), (0.28, 0.164, 0.089), 0.21 * stain + 0.55 * flake + 0.41 * split - 0.7 * craze
        )
        rgb = mix(rgb, earth, 0.67 * cake + 0.23 * mud)
        rough += 0.29 * cake
    return rgb, rough.clip(0.19, 0.84), relief * min(1, width / 282)


def receiver(part, relief, radial, m, n, length, width):
    # The simplifier needs broad loads, not every splinter and grain in
    # the clay. Separate the two along and around the growth axis. Keep
    # full resolution for projection and the full relief in the master.
    from carve import unit

    coarse = relief.reshape(m, n)
    for axis, step in [(0, length / m), (1, 4 * width / n)]:
        sigma = max(1, min(10, 23 / step))
        span = np.arange(-int(2 * sigma), int(2 * sigma) + 1)
        weight = bell(span / (sigma * 1.414))
        coarse = sum(w * np.roll(coarse, j, axis) for j, w in zip(span, weight / weight.sum()))
    field = part.data.attributes.new("grain", "FLOAT_VECTOR", "POINT")
    fine = unit(radial) * ((relief - coarse.ravel()) * 0.000962)[:, None]
    field.data.foreach_set("vector", np.ascontiguousarray(fine, np.float32).ravel())
