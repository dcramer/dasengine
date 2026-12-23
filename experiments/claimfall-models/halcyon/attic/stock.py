"""The costume cupboard. Metric repeats in the last column."""
from form import *
from hashlib import sha256

stock={
 "spray":("b58342",.39,.65,.321),
 "pulp":("9c6433",.55,.32,.22),
 "kraft":("bd8853",.71,0,.29),
 "paper":("f4e2ba",.61,0,.32),
 "trim":("e4ac5d",.28,.81,.21),
 "zinc":("b4b7b1",.32,.83,.36),
 "rubber":("26232a",.63,.03,.21),
 "petrol":("0c565c",.142,.38,.22),
 "gown":("7e2638",.674,0,.34),
 "longjohn":("dfc99f",.68,0,.26),
 "scarlet":("dd4134",.288,.074,.21),
 "cord":("f5cf88",.58,.12,.211),
 "silk":("f9ede3",.568,0,.371),
 "vinyl":("fbf8ee",.318,.021,.607),
 "ink":("341f1b",.663,0,.168),
 "paint":("25c5af",.214,.079,.254),
 "glass":("acc2c6",.28,.096,.23),
 "live":("effff9",.197,0,.54),
 "tape":("ddba7b",.313,.125,.201),
}
tint={"silk","vinyl"}
palette.update({k:v[0] for k,v in stock.items()})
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

    if key in ("spray","pulp","kraft","paper","tape"):
        fibre=grain*.32+noise(311)+fog*.74
        speck=bell((fibre-.4)/.036)
        crease=sin(tau*(u*28+fog*.14))
        h+=.27*fibre+.108*speck+.16*crease
        shade(1+fibre*.137+crease*.035-.11*speck)
        if key in ("spray","pulp"):
            # Patchy metallic pigment catches on the peaks of the paper.
            mask=ramp(.64*fog+.27*grain+.13*fleck,-.52,.13)
            shade(.81+.193*mask+.094*grain+.079*fleck)
            r+=.158*(1-mask)+.084*fleck
            m*=.56+.58*mask
            # Oil left by the fitter, incomplete whorl on the gold.
            a,b=(u-.417+.49*(v-.524))*14,(v-.52)*9
            whorl=np.hypot(a+.13*sin(b*3),b)
            ring=sin(whorl*84+np.arctan2(a,b)*2)
            print_=ramp(ring,.0,.7)*ramp(1-whorl,0,.28)*ramp(fleck+fog,-.63,.18)
            r+=.32*print_
            shade(1-.23*print_)
            h-=.16*print_
        if key=="paper":
            seam=bell((sin(tau*(u*4+v+.058*fog))-.93)/.03)
            h+=.38*seam
            shade(1-.084*seam)
        if key=="tape":
            h+=.33*sin(132*tau*u)+.21*cos(74*tau*v)
    if key in ("silk","cord","longjohn","gown"):
        weft=sin(tau*(u*124+.41*noise(14)))
        warp=cos(tau*(v*125+.51*noise(12)))
        stitch=cos(tau*(u*61+v*5))*.5+.5
        h+=.19*weft+.14*warp+.148*stitch
        shade(.937+weft*.047+warp*.046+.095*fog+.065*grain)
        if key=="longjohn":
            waffle=(.5+.5*sin(46*tau*u))*(.5+.5*sin(43*tau*v))
            h+=.61*waffle
            shade(.906+.15*waffle)
        if key=="gown":
            plaid=abs(sin(3*pi*2*u))+.17*fog
            cross=abs(cos(3*pi*2*v))+.15*fog
            mix(.22*(plaid<.56)+.29*(cross<.49),[.12,.035,.13])
            mix(.52*((abs(plaid-.22)<.037)|(abs(cross-.17)<.027)),[.97,.66,.31])
            dust=fog+noise(12)*.51+grain*.21
            spatter=ramp(dust,.48,.74)
            mix(spatter,[.77,.51,.226])
            m+=.42*spatter
        if key=="silk":
            vine=cos(tau*(7*u+.25*sin(tau*3*v)))
            hole=bell((vine-.61*cos(4*v*tau))/.13)
            shade(1-.17*hole)
            h+=.27*hole
    if key=="vinyl":
        # Embossed soap bubbles on an opaque bath curtain.
        for a,b,d_ in [(.24,.38,.172),(.67,.64,.196),(.49,.198,.055),(.77,.286,.061),(.146,.823,.117)]:
            radial=np.hypot(u-a,v-b)/d_
            ring=bell((radial-1)/.039)+.47*bell((radial-.91)/.026)
            glint=bell((radial-.74)/.093)*bell((u-a+.5*d_)/(.29*d_))*(v>b)
            shade(1-.296*ring-.133*glint-.044*(radial<.95))
            h+=.16*ring+.22*glint
            r+=.137*ring
        shade(.955+.041*fog+.013*grain)
        r+=.081*fog
    if key in ("zinc","trim","paint","scarlet","rubber","ink","petrol","glass","live"):
        brushed=sin(tau*(v*181+.124*fog+.09*grain))
        k=.078 if key in ("trim","zinc") else .016
        scratch=bell((noise(81)+.37*noise(265)-.363)/.029)
        shade(.98+k*brushed+.068*fog+.046*grain-.087*scratch)
        h+=k*brushed-.107*scratch
        r+=.08*fleck+.05*fog+.091*scratch
        if key=="live":
            glow=color**2*(.948+.08*fog)[...,None]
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
    mat = bpy.data.materials.new("attic " + key)
    mat.use_nodes = True
    mat = art._final(mat, mat.node_tree.nodes.new("ShaderNodeTexImage"), maps)
    return mat if key in tint else art.keeps(mat)


def finish(key):
    file = (
        out / "tubes" / ("finish-" + key + "-" + sha256(Path(__file__).read_bytes()).hexdigest()[:12] + ".blend")
    )
    if file.exists():
        with bpy.data.libraries.load(str(file)) as (src, dst):
            dst.materials = src.materials
        return dst.materials[0]
    mat = paint(key)
    bpy.data.libraries.write(str(file), {mat})
    return mat
