"""Fit the Blender projection to the relaxed skeleton, in glTF coordinates."""
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
from scipy.ndimage import distance_transform_edt, gaussian_filter, map_coordinates
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components


def projection(bake, name, source):
    u, v, radius = np.load(bake/(name+'.npy')).transpose(2, 0, 1)
    # Only the pole extends beyond the sculpt. Dilate across its seam.
    nearest = tuple(distance_transform_edt(radius == 0, return_distances=False, return_indices=True))
    uv = [(1-v[nearest])*len(source)-.5, u[nearest]*len(source)-.5]
    color = np.stack([map_coordinates(c, uv, order=1) for c in source.transpose(2, 0, 1)], axis=2)
    image = Image.fromarray(color).filter(ImageFilter.UnsharpMask(2, 90, 4))
    return image, gaussian_filter(radius[nearest], 1.5)


def canvas_grain():
    # Crossed yarns over short, irregular patches of rubbed wax. Wrap
    # both scales of wear across the centre back, where the chart closes.
    y, x = np.mgrid[:1024, :1024]
    thread = np.pi/2
    weave = 2*np.sin(thread*(x+y)) + 2*np.cos(thread*(x-y))
    rng = np.random.default_rng(527)
    for size, gain in [(24, 2.25), (112, 1.35)]:
        wear = rng.standard_normal((size, size))
        weave += gain*map_coordinates(wear, [y*size/1024, x*size/1024], mode='grid-wrap')
    return weave


def canvas():
    # Unrolled chore coat. Welt shadows below the turned edges, two rows
    # of saddle stitch, rubbed brass teeth alternating across the tape.
    color = np.array([78, 99, 110])+canvas_grain()[:, :, None]
    image = Image.fromarray(color.astype('u1'))
    pen = ImageDraw.Draw(image)
    for side in [-1, 1]:
        def edge(d, c, width):
            left, right = sorted([512+side*(67+d), 512+side*(268-d)])
            pen.rounded_rectangle((left, 325+d, right, 626-d), 30, outline=c, width=width)
        edge(-5, '#344851', 8)
        edge(1, '#74858a', 4)
        edge(6, '#374953', 2)
        edge(11, '#879499', 1)
        a, b = 512+side*67, 512+side*268
        for h in [326, 351]:
            pen.line((a, h, b, h), '#263943', 4)
            pen.line((a, h+3, b, h+3), '#859093', 2)
        for k in range(15):
            t = 512+side*(80+k*12)
            pen.line((t, 346, t+side*7, 346), '#9c9482', 2)
        for k in range(22):
            for t in (a+side*10, b-side*10):
                pen.line((t, 357+k*11, t, 363+k*11), '#959387', 1)
    for h in (666, 691):
        pen.line((0, h, 1024, h), '#263947', 3)
        pen.line((0, h+2, 1024, h+2), '#86959a', 2)
    pen.rectangle((494, 0, 530, 699), fill='#30404c', outline='#6e8186', width=3)
    pen.rectangle((502, 0, 522, 699), fill='#25252a')
    for h in range(0, 690, 4):
        x = 504 if h%8 else 511
        pen.rectangle((x, h, x+9, h+2), fill='#b09064')
        pen.line((x, h, x+7, h), '#e2c195')
    return image


def grid(rows, cols):
    a = np.arange(rows*cols).reshape(rows, cols)[:-1, :-1].ravel()
    return np.vstack((np.column_stack((a, a+1, a+cols)), np.column_stack((a+1, a+cols+1, a+cols))))


def normals(p, triangles):
    a, b, c = p[triangles].transpose(1, 0, 2)
    n = np.cross(b-a, c-a)
    n /= np.maximum(1e-15, np.linalg.norm(n, axis=1, keepdims=True))
    result = np.zeros_like(p)
    for corners in triangles.T:
        np.add.at(result, corners, n)
    # Weld the back seam for lighting only.
    _, indices = np.unique(p.round(6), axis=0, return_inverse=True)
    merged = np.zeros_like(p)
    np.add.at(merged, indices, result)
    result = merged[indices]
    return result / np.maximum(1e-10, np.linalg.norm(result, axis=1, keepdims=True))


def tailor(scene, array, folder, bake, posed, joints, eyes, for_rays):
    base, portrait = scene['meshes']
    portrait['primitives'] = []
    parts = portrait['primitives']
    block = bytearray()

    def attribute(values, kind, integer=False):
        a = np.asarray(values, dtype='<u2' if integer else '<f4')
        while len(block) % 4:
            block.append(0)
        view = dict(buffer=len(scene['buffers']), byteOffset=len(block), byteLength=a.nbytes)
        scene['bufferViews'].append(view)
        block.extend(a.tobytes())
        acc = dict(bufferView=len(scene['bufferViews'])-1, componentType=5123 if integer else 5126,
                   count=len(a), type=kind)
        if kind == 'VEC3':
            acc.update(min=a.min(0).tolist(), max=a.max(0).tolist())
        scene['accessors'].append(acc)
        return len(scene['accessors'])-1

    def material(name, texture=None, rough=.76, color=(255, 255, 255), metal=0):
        pbr = dict(baseColorFactor=[(v/255)**2.2 for v in color]+[1],
                   metallicFactor=metal, roughnessFactor=rough)
        if texture is not None:
            pbr.update(baseColorTexture=dict(index=texture))
        scene['materials'].append(dict(name=name, pbrMetallicRoughness=pbr))
        return len(scene['materials'])-1

    scene['materials'] = scene['materials'][:1]
    scene['materials'][0]['name'] = 'Canvas, charcoal and leather'
    scene['images'].append(dict(uri='4.png', mimeType='image/png'))
    scene['textures'].append(dict(source=4))
    head = material('Indigo wool and portrait', 2, .64)
    lash = material("Lash", color=(64, 36, 29))
    collar = material('Corduroy and terracotta', 3)
    coat = material('Waxed canvas', 4)
    brass = material('Aged brass', color=(235, 188, 108), rough=.33, metal=.74)
    leather = material('Oiled leather', color=(143, 70, 39), rough=.55)
    cuff = material('Turned denim', color=(89, 86, 83))
    rubber = material('Rubber', color=(40, 34, 30))
    source = np.asarray(Image.open(bake/'albedo.jpg'))
    face, skull = projection(bake, 'head', source)
    bib, chest = projection(bake, 'collar', source)
    # Continue the yoke across the shoulder seam and paint out the
    # reference pin. Its relief and glancing highlights are modelled below.
    rgb = np.asarray(bib).copy()
    rgb[398:, 634:741] = rgb[398:, 390:283:-1]
    # The join at h=-300 samples row 493 of the collar. Continue
    # the coat's weave and tape past that row for the filtered mips.
    coat_map = eyes(canvas())
    band = np.asarray(coat_map)
    y, x = np.mgrid[:512, :1024]
    fade = np.clip((y-342)/151, 0, 1)
    fade = np.minimum(fade, np.clip((abs(x-512)-12)/16, 0, 1) + np.clip((y-462)/31, 0, 1))
    fade = (fade*fade*(3-2*fade))[:, :, None]
    rgb = rgb*(1-fade) + band[abs(y-493), x]*fade
    # Fine ribs follow the roll of the sweater under the collar.
    rib = 5*np.sin(.73*x + .05*y + .0006*(x-512)*y)
    knit = (rgb[:, :, 0] > 1.65*rgb[:, :, 1]) & (y > 60)
    rgb[knit] += rib[knit, None]
    bib = Image.fromarray(np.clip(rgb, 0, 255).astype('u1'))
    face.save(folder/'2.png')
    bib.resize((1024, 1024)).save(folder/'3.png')
    coat_map.save(folder/'4.png')

    # Identify limb islands by the hem or outer atlas columns. The bind positions
    # at the soles, palms and every joint still come from the original take.
    original, = base['primitives']
    attr = original['attributes']
    p, uv, bones, weights = [array(attr[k]) for k in ('POSITION','TEXCOORD_0','JOINTS_0','WEIGHTS_0')]
    order = array(original['indices']).reshape(-1, 3)
    graph = coo_matrix((np.ones(order.size), (order.ravel(), np.roll(order, 1, axis=1).ravel())))
    count, islands = connected_components(graph, directed=False)
    keep = np.zeros(count, bool)
    for i in range(count):
        m = islands == i
        keep[i] = p[m, 1].min() < .2 or abs(uv[m, 0].mean()-.5) > .215
    order = order[keep[islands[order[:, 0]]]]
    centres = p[order].mean(axis=1)
    leg = uv[order, 1].mean(axis=1) < .44
    sole = (p[order, 1].max(axis=1) < .04) & (centres[:, 1] < .025)
    shaft = (centres[:, 1] < .18) & (centres[:, 1] > .06) & ~leg & (uv[order, 1].mean(axis=1)<.85)
    # Ease the waistband under the hem. Turn the denim under at the
    # raised cuff and replace the baggy lower leg with a high boot.
    pants = np.unique(order[leg])
    blend = np.clip((p[pants, 1]-.78)/.07, 0, 1)
    p[pants, 2] *= 1-.16*blend
    p[pants, 0] *= 1-.09*blend
    order_mask = ~(leg & (centres[:, 1]<.148))
    original['indices'] = attribute(order[~sole & order_mask & ~shaft].ravel(), 'SCALAR', True)
    base['primitives'].append(dict(original, material=rubber,
                                   indices=attribute(order[sole].ravel(), 'SCALAR', True)))
    scene['accessors'][attr['POSITION']].update(min=p.min(0).tolist(), max=p.max(0).tolist())
    boot = material('Nubuck', color=(91, 58, 40))
    base['primitives'].append(dict(original, material=boot,
                                   indices=attribute(order[shaft].ravel(), 'SCALAR', True)))
    joins = {}

    def add(points, tex, triangles, mat, joint=None):
        pos = np.array(points).reshape(-1, 3)
        tris = np.asarray(triangles).reshape(-1, 3)
        used, inverse = np.unique(tris, return_inverse=True)
        pos = pos[used]
        tris = inverse.reshape(-1, 3)
        if joint or for_rays:
            # A reflected triangle takes the first vertex's strongest
            # influence. Keep the whole coat on the slider and pin's
            # joint so idle clavicle motion cannot open the yoke.
            bone = joints.index(joint or 'Spine2')
            ids = np.tile([bone, 0, 0, 0], (len(pos), 1))
            w = np.tile([1, 0, 0, 0], (len(pos), 1))
        else:
            # The new coat runs from the hips up to the base of the
            # skull. Keep each horizontal loop together through bends.
            chain = ['Pelvis', 'Spine', 'Spine1', 'Spine2', 'Neck', 'Head']
            links = np.array([joints.index(name) for name in chain])
            height = [posed[name][1] for name in chain[:-1]] + [1.555]
            at = np.interp(pos[:, 1], height, np.arange(len(links)))
            lower = np.minimum(at.astype(int), len(links)-2)
            fraction = at-lower
            ids = np.zeros((len(pos), 4), int)
            w = np.zeros((len(pos), 4))
            ids[:, 0], ids[:, 1] = links[lower], links[lower+1]
            w[:, 0], w[:, 1] = 1-fraction, fraction
        n = normals(pos, tris)
        # Average seam normals across charts after projection. Keep the UV
        # breaks for sampling, but light and skin each shared edge as one.
        start = attribute(n, 'VEC3')
        if mat in (coat, head, collar):
            offset = scene['bufferViews'][scene['accessors'][start]['bufferView']]['byteOffset']
            for i in np.flatnonzero((abs(pos[:, 1]-1.555)<1e-6) | (abs(pos[:, 1]-1.36)<1e-6)):
                key = tuple(pos[i].round(6))
                joins.setdefault(key, []).append(offset+12*i)
        attrs = dict(POSITION=attribute(pos, 'VEC3'), NORMAL=start,
                     JOINTS_0=attribute(ids, 'VEC4', True), WEIGHTS_0=attribute(w, 'VEC4'))
        if tex is not None:
            attrs['TEXCOORD_0'] = attribute(np.asarray(tex).reshape(-1, 2)[used], 'VEC2')
        parts.append(dict(attributes=attrs, indices=attribute(tris.ravel(), 'SCALAR', True), material=mat))

    # Carry the cut edge of each sleeve into the new yoke. Reuse its
    # exact weights and normals at the join, then turn the seam inward.
    sleeve = order[centres[:, 1] > 1.2]
    edges = np.vstack([sleeve[:, [i, (i+1)%3]] for i in range(3)])
    weld = np.unique(p.round(5), axis=0, return_inverse=True)[1]
    _, first, counts = np.unique(np.sort(weld[edges], axis=1), axis=0, return_index=True, return_counts=True)
    rim = edges[first[counts == 1]]
    rim = rim[(p[rim, 1] > 1.25).all(axis=1)]
    assert len(rim) == 36, 'Check the sleeve islands against the recorded rig.'
    ids, ends = np.unique(rim, return_inverse=True)
    ends = ends.reshape(-1, 2)
    edge = p[ids]
    hub = np.where(edge[:, 0:1] > 0, [.125, 1.39, -.005], [-.142, 1.39, -.035])
    inset = edge+(hub-edge)*.22
    inset[:, 0] -= .015*np.sign(edge[:, 0])
    vertices = np.vstack((edge, inset, hub+(edge-hub)*.12))
    a, b = ends.T
    k = len(ids)
    patch = np.vstack((np.column_stack((b, a, a+k)), np.column_stack((b, a+k, b+k))))
    patch = np.vstack((patch, patch+k))
    n = normals(vertices, patch)
    n[:k] = array(attr['NORMAL'])[ids]
    # Advance into the sleeve atlas with each inset ring. Repeating
    # the cut edge's UVs would drag a single row across the shoulder.
    cap_uv = uv[ids].copy()
    cap_uv[:, 1] = np.clip(cap_uv[:, 1]+.048, .47, .81)
    coords = np.vstack((uv[ids], uv[ids]+.3*(cap_uv-uv[ids]), cap_uv))
    data = dict(POSITION=attribute(vertices, 'VEC3'), NORMAL=attribute(n, 'VEC3'),
                TEXCOORD_0=attribute(coords, 'VEC2'),
                JOINTS_0=attribute(np.tile(bones[ids], (3, 1)), 'VEC4', True),
                WEIGHTS_0=attribute(np.tile(weights[ids], (3, 1)), 'VEC4'))
    parts.append(dict(material=0, attributes=data, indices=attribute(patch.ravel(), 'SCALAR', True)))

    # New loops, tight around eyes, nose and lips. Each column always
    # corresponds to the same meridian from the hem to the top of the hat.
    half = np.r_[np.arange(0, 153, 8), np.arange(168, 257, 16), np.linspace(272, 512, 20)]
    columns = np.r_[-half[:0:-1], half]
    angle = np.interp(columns, [-512, -256, 256, 512], [-np.pi, -1, 1, np.pi])
    pole = posed['Head'] + [0, .0989, .1039]

    def surface(heights, radius, high, low):
        u, h = np.meshgrid(columns, heights)
        v = (high-h)/(high-low)
        r = map_coordinates(radius, [v*len(radius)-.5, u+511.5], order=1, mode='nearest')
        # Filter the silhouette separately. Stray hairs and deep creases
        # at the turtle neck would otherwise turn into spikes a loop wide.
        soft = gaussian_filter(r, (1.32, 1.1))
        blend = np.maximum(np.clip((abs(u)-144)/92, 0, 1), np.clip((30-h)/60, 0, 1))
        r += (soft-r)*blend
        r[:, -1] = r[:, 0]
        axis = np.interp(h, [390, 480, 491], [0, -52, -55])
        x = np.interp(h, [-300, -45, 180], [-.009, -.013, pole[0]])
        z = np.interp(h, [-300, -80, -36, 185], [-.008, .014, .038, pole[2]-.096])
        width = np.interp(h, [-300, -170, -45, 185], [.57, .625, .54, .54])
        depth = np.interp(h, [-300, -145, -45, 185], [.66, .62, .55, .55])
        y = np.interp(h, [-300, -140, -45, 185, 490], [1.36, 1.482, 1.555, pole[1], 1.829495])
        p = np.stack((x+width*r*np.sin(angle)*.001, y, z+depth*(axis+r*np.cos(angle))*.001), axis=2)
        return p, np.stack((.5+u/1024, v), axis=2)

    heights = np.r_[-45, -34, -30, -26, -19, -8, 6, 21, np.arange(34, 155, 6),
                    np.arange(162, 218, 8), 218, 228, 241, 258, 275, 289, 295, 300,
                    310, 323, 340, 355, 375, 393, 401, 408, 420, 436, 452, 466, 478, 486, 489]
    pos, tex = surface(heights, skull, 491, -55)
    pos[-1, :, [0, 2]] = [[pole[0]], [pole[2]-.125]]
    tris = grid(*pos.shape[:2])
    tris = tris[(tris < (len(pos)-1)*len(columns)).sum(axis=1) >= 2]
    # Cut out both painted eyes all the way to the lid folds. Ring the
    # openings with warm lids and an inset shaded lash line.
    for side in [-1, 1]:
        left, right = sorted([side*32, side*144])
        row = np.where((heights >= 154) & (heights <= 218))[0]
        col = np.where((columns >= left) & (columns <= right))[0]
        rect = np.arange(len(pos)*len(columns)).reshape(pos.shape[:2])[np.ix_(row, col)]
        boundary = np.r_[rect[0, :-1], rect[:-1, -1], rect[-1, :0:-1], rect[:0:-1, 0]]
        tris = tris[~np.isin(tris, rect).all(axis=1)]
        edge = pos.reshape(-1, 3)[boundary]
        edge_uv = tex.reshape(-1, 2)[boundary]
        t = np.arange(len(edge))*2*np.pi/len(edge) - np.pi + 4*2*np.pi/len(edge)
        x = 12.7*np.cos(t)
        y = np.sin(t)*np.where(np.sin(t)>0, 3.95, 4.3) - 1.38*(x/12.7)**2 + side*.42*x/14
        z = .85-(x*x+y*y)/36-side*.115*x
        rim = pole + [side*.0339, 0, 0] + np.column_stack((x, y, z))/885
        rim_uv = np.column_stack((512+side*90+46*np.cos(t), 571-18*np.sin(t)+4*np.cos(t)**2))/1024
        loops, coords = [], []
        for a, rise in [(0, 0), (.07, .0008), (.23, .0012), (.54, .0002), (1, 0)]:
            loops.append(rim+(edge-rim)*a+[0,0,rise])
            coords.append(rim_uv+(edge_uv-rim_uv)*a)
        faces = grid(len(loops), len(edge)+1)[:, ::-1]
        faces = faces//(len(edge)+1)*len(edge) + faces%(len(edge)+1)%len(edge)
        lid = (faces < 2*len(edge)).all(axis=1) & (np.sin(t[faces%len(edge)]).mean(1) > .05)
        add(loops, coords, faces[~lid], head, 'Head')
        add(loops, None, faces[lid], lash, 'Head')
    add(pos, tex, tris, head, 'Head')
    # The angular bake fills in the space behind flyaways. Bring a few
    # tapering silver-streaked waves clear of the silhouette again.
    for side in [-1, 1]:
        for root, phase in [(272, .2), (306, 1.3), (339, 2.1), (371, 2.6)]:
            lock, tint = [], []
            for t in np.linspace(0, 1, 14):
                h = 150-168*t + 6*np.sin(phase)
                u = root + 13*np.sin(t*6+phase)
                row = np.interp(h, heights, np.arange(len(heights)))
                col = np.interp(side*u, columns, np.arange(len(columns)))
                centre = np.array([map_coordinates(q, [[row], [col]], order=1)[0]
                                   for q in pos.transpose(2, 0, 1)])
                outward = np.array([side, 0, .24])
                width = .0075*np.sin(np.pi*t)**.65+.00025
                centre += outward*(.013*np.sin(np.pi*t)**2-.004 + .008*t**5)
                a = np.linspace(0, 2*np.pi, 8)
                lock.append(centre + np.outer(np.cos(a)*width*.6, outward)
                            + np.outer(np.sin(a)*width, [-.24, 0, side]))
                tint.append(np.column_stack((.5+side*(355+11*np.sin(a))/1024, np.full_like(a, .745+.127*t))))
            add(lock, tint, grid(len(lock), len(a)), head, 'Head')

    join = pos[0]
    pos, tex = surface(np.r_[np.arange(-300, -49, 10), -45], chest, -35, -310)
    pos[-1] = join
    pos[0, :, 0] = -.009+.205*np.sin(angle)
    pos[0, :, 2] = .146*np.cos(angle)
    for i in range(1, 7):
        t = i/7
        pos[i, :, [0, 2]] += (pos[0, :, [0, 2]]-pos[i, :, [0, 2]])*(1-t*t*(3-2*t))
    add(pos, tex, grid(*pos.shape[:2]), collar)
    jacket(add, pos[0], angle, columns, coat, brass, leather)
    boots(add, posed, cuff, boot, material('Ribbed welt', color=(36, 42, 47)))
    for offsets in joins.values():
        values = [np.frombuffer(block, '<f4', 3, k) for k in offsets]
        mean = np.mean(values, axis=0)
        for n in values:
            n[:] = mean/np.linalg.norm(mean)

    scene['buffers'].append(dict(uri='tailor.bin', byteLength=len(block)))
    (folder/'tailor.bin').write_bytes(block)
    return dict(index=4)


def jacket(add, top, angle, columns, coat, brass, leather):
    # Give the hem a thick return and break the waist with soft folds.
    heights = [.866, .867, .872, .887, .894, .899, .913, .935, .97, 1.03, 1.09,
               1.14, 1.18, 1.23, 1.28, 1.315, 1.34, 1.36]
    rows, uv = [], []
    for h in heights:
        tuck = np.interp(h, [.866, .867, .872, .887, .894, .899, .913], [-.038, -.004, 0, 0, -.003, 0, 0])
        width = np.interp(h, [.866, 1.15, 1.36], [.208, .19, .206])
        ripple = .003*np.sin(9*angle-h*15)+.002*np.sin(15*angle+h*29)
        seam = np.exp(-(columns/14)**2)
        x = -.009+(width+tuck+ripple)*np.sin(angle)
        z = (.152+tuck+ripple+.004*seam)*np.cos(angle)
        p = np.column_stack((x, np.full_like(x, h), z))
        # Blend the profile only. Pulling the heights up to the yoke
        # crushed the last rows and stretched their texels into a band.
        t = np.clip((h-1.24)/.12, 0, 1)
        p[:, [0, 2]] += (top[:, [0, 2]]-p[:, [0, 2]])*t*t*(3-2*t)
        rows.append(p)
        uv.append(np.column_stack((.5+columns/1024, np.full_like(x, (1.36-h)*1.38))))
    add(rows, uv, grid(len(rows), len(top)), coat)

    # The crescent follows the chest curvature. The cutout is open,
    # with a narrow bevel on the outer rim to catch the yard lights.
    centre = np.array([.078, 1.365, .130])
    a = np.linspace(1.10, 5.85, 24)
    outside = np.column_stack((np.cos(a), np.sin(a)))
    inner = outside.copy()
    inner[:, 0] += .53*np.sin(np.linspace(0, np.pi, len(a)))
    inner[:, 1] *= 1-.25*np.sin(np.linspace(0, np.pi, len(a)))
    strips = []
    for t, h in [(0, -.005), (0, .010), (.14, .012), (.84, .012), (1, .01), (1, -.005)]:
        x, y = ((outside+(inner-outside)*t)*.016).T
        strips.append(centre+np.column_stack((x, y, h-.45*x-.20*y)))
    tris = grid(len(strips), len(a))
    tris = tris[(tris%len(a) == 0).sum(axis=1)<2]
    tris = tris[(tris%len(a) == len(a)-1).sum(axis=1)<2]
    add(strips, None, tris, brass, 'Spine2')

    # Leather loop hangs from the slider down the zip.
    a = np.linspace(0, 2*np.pi, 21)
    loop = []
    for r in [.003, .005, .007]:
        y = 1.322+(r+.019)*np.cos(a)
        x = -.009+r*np.sin(a)*(1-.38*np.cos(a))
        loop.append(np.column_stack((x, y, .164-.18*(y-1.30)+(r==.005)*.002)))
    add(loop, None, grid(3, len(a)), leather, 'Spine2')


def boots(add, posed, cuff, leather, rubber):
    a = np.linspace(-np.pi, np.pi, 29)
    for side in 'LR':
        foot = posed[side+'Foot']
        toe = posed[side+'Toe0']
        axis = (toe-foot)*[1, 0, 1]
        axis /= np.linalg.norm(axis)
        across = np.cross([0, 1, 0], axis)

        def roll(profile, mat, name):
            rows = []
            for h, w, d, bias in profile:
                y = h+.002*np.sin(3*a)
                rows.append(foot + np.outer(w*np.sin(a), across) + np.outer(d*np.cos(a)+bias, axis)
                            + np.outer(y, [0, 1, 0]))
            add(rows, None, grid(len(rows), len(a)), mat, side+name)

        roll([(-.056, .041, .052, .019), (-.035, .050, .065, .012), (-.014, .053, .069, .009),
              (.017, .056, .071, .006), (.052, .059, .071, 0), (.060, .05, .065, 0)], leather, 'Foot')
        roll([(.035, .057, .075, 0), (.038, .064, .085, 0), (.044, .065, .086, 0),
              (.076, .064, .085, 0), (.081, .063, .082, 0), (.082, .055, .068, 0)], cuff, 'Calf')

        wrist = posed[side+'Hand']
        up = posed[side+'Forearm']-wrist
        up /= np.linalg.norm(up)
        u = np.cross(up, [0, 0, 1])
        u /= np.linalg.norm(u)
        v = np.cross(up, u)
        rows = [wrist+up*h+np.outer(r*np.cos(a), u)+np.outer(r*np.sin(a), v)
                for h, r in [(-.032, .019), (-.021, .035), (-.016, .037), (.006, .036),
                             (.012, .035), (.015, .036), (.018, .031), (.018, .019)]]
        add(rows, None, grid(len(rows), len(a)), rubber, side+'ForeTwist1')
