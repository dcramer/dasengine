"""Wet, flexible tissue and accreted horn. Control points and brush sizes are mm."""
from pathlib import Path
import sys
import bpy
import numpy as np
from numpy import sin, cos, exp, pi

here = Path(__file__).resolve().parent
sys.path[:0] = [str(Path.cwd()/'tools/art/blender'), str(here.parent/'a')]
import das_art as art
from _patina import noise, read, unit, dot, mix

master = Path.home()/'.local/share/claimfall-models/nipper/nipper.blend'
palette = dict(hide='82382c', velvet='aa3349', lip='873329', heart='421425', resin='732451',
               shell='482731', fin='543135', horn='ebba7b', fang='ecd49e', thorn='744134',
               iris='ff7614', socket='21141b', crown='49212c', talon='be8b57')
mats = {}


def ramp(x, a=0, b=1):
    u = np.clip((x-a)/(b-a), 0, 1)
    return u*u*(3-2*u)


def bell(u):
    return exp(-np.square(u))


def spline(keys, t):
    data = np.array([keys[0], *keys, keys[-1]], np.float32)
    u = t*(len(keys)-1)
    i = np.minimum(u.astype(int), len(keys)-2)
    k = (u-i)[:, None]
    a,b,c,d = [data[i+j] for j in range(4)]
    return b+.5*k*(c-a+k*(2*a-5*b+4*c-d+k*(3*(b-c)+d-a)))


def colour(kind):
    return (np.array(list(bytes.fromhex(palette[kind])))/255.)**2.2


def paint(part, rgb, rough, metal=0, glow=0):
    data = part.data
    for name, value in [('pigment', rgb), ('film', np.column_stack(np.broadcast_arrays(rough,metal,glow)))]:
        layer = data.attributes.new(name, 'FLOAT_VECTOR', 'POINT')
        layer.data.foreach_set('vector', np.ascontiguousarray(value, np.float32).ravel())


def swatch(kind):
    if kind not in mats:
        mat = bpy.data.materials.new(kind)
        mat.diffuse_color = (*colour(kind), 1)
        mats[kind] = mat
    return mats[kind]


def mesh(name, pts, faces, mat):
    data = bpy.data.meshes.new(name)
    data.from_pydata(pts*.001, [], faces)
    data.update()
    return art._new(data, swatch(mat), None, name)


def brush(p, path):
    """Tapered clay stroke. Only visit samples inside the bounding box of each segment."""
    result = np.zeros(len(p))
    for start,end in zip(path,path[1:]):
        a,b = np.array(start[:3]), np.array(end[:3])
        v = b-a
        lo = np.minimum(a,b)-max(start[3],end[3])*2
        hi = np.maximum(a,b)+max(start[3],end[3])*2
        x,y,z = p.T
        ix = np.flatnonzero((x>lo[0])&(x<hi[0])&(y>lo[1])&(y<hi[1])&(z>lo[2])&(z<hi[2]))
        d = p[ix]-a
        t = ((d@v)/v.dot(v)).clip(0,1)
        delta = d-v*t[:,None]
        f = bell(np.sqrt(dot(delta,delta))/(start[3]+(end[3]-start[3])*t))
        result[ix] = np.maximum(result[ix],f*(start[4]+(end[4]-start[4])*t))
    return result


def skin(part, kind, strokes=(), vessels=()):
    data = part.data
    at = read(data.vertices,'co',3)*1000
    normal = read(data.vertices,'normal',3)
    x,y,z = at.T
    X = abs(x)
    mirrored = np.column_stack([X,y,z])
    muscle = sum(brush(mirrored, line) for line in strokes)
    vein = sum((brush(at, line) for line in vessels),np.zeros_like(x))
    stain, grain, speck = [noise(at, size, i) for i,size in enumerate([38,8.2,1.95])]
    warp = 2.6*grain+stain*6
    if kind == 'hide':
        # The inside of a flexure bunches up, the stretched side flattens.
        f = np.sign(x)*85
        front = ramp(z,-90,120)
        high = ramp(y,300,460)
        knees = bell((y-290)/56)*ramp(X,120,205)
        hock = bell((y-116)/55)
        knee_line = y + (z-f+122)*.38*(1-front) - (z+f-219)*front*.41
        across = (1-high)*knee_line + high*(z-.32*y+X*.48)
        joint = knees+.8*hock+high*bell((z+330)/88)
        # Compression over ribs follows their changing rake.
        belly = ramp(y,501,343)*bell((z-34)/155)*ramp(X,178,123)
        ribs = sin(.153*(z+.26*y+.09*X)+.41*stain)
        muscle += belly*(ribs*3 - 3*bell((X-19)/9))
        joint += belly*.36
        tone = ramp(y+.15*X+stain*36,375,596)
    else:
        joint = .6+.75*bell((z+489)/40)
        across = z + X*.42 - y*.26
        tone = .35
    crease = sin(.49*across+warp+1.3*sin(y*.083))*.5+.5
    wrinkle = joint*(.35+grain)*(.5-crease**3)
    pore = ramp(speck,.66,.92)
    relief = muscle+vein+wrinkle*1.85+(grain-.5)*1.38+(speck-.5)*.43-pore*.31
    # Nasal pits bulge around the wet edge. Each is a depression in the same skin.
    nose = (((X-43)+.49*(y-394))/9)**2+((y-394)/14)**2
    nostril = np.exp(-nose)*ramp(z,-635,-669) if kind=='hide' else np.zeros_like(X)
    relief += -14*nostril + 3.7*bell((nostril-.18)/.105)
    if kind in ('lip','velvet'):
        along = X-.68*z+.28*y+stain*8+grain*2
        grooves = ramp(sin(along*.86+sin(y*.4)+sin(z*.3)),.23,.96)*(.26+grain)
        relief += .42*speck-.86*grooves+1.4*(stain-.4)
    pos = at+normal*relief[:,None]
    data.vertices.foreach_set("co",np.ascontiguousarray(pos*.001,np.float32).ravel())
    data.update()
    rgb = colour(kind)*(.52+.62*stain+.6*grain+.16*speck+.36*wrinkle-.26*pore)[:,None]
    if kind == 'hide':
        rgb = mix(rgb,(.103,.008,.061),tone*(.31+.39*grain))
        rgb = mix(rgb,(.025,.009,.008),ramp(y,75,12)*.65)
    # Dark follicles and secondary capillaries bunch under thinner skin.
    cluster = ramp(noise(at,15,21)+.42*grain,.61,1.13)
    pores = ramp(speck,.66,.87)*cluster
    branch = noise(at+grain[:,None]*2,[6,24,11],8)
    capillary = ramp(branch,.69,.85)*cluster
    if kind=='hide':
        # Branching vessels and pigment along the flanks of the spine.
        channel = z+.22*y+3*grain+9*stain
        cross = sin(.078*channel+1.3*sin(X*.078))
        flank = ramp(y,478,680)*ramp(X,28,96)*ramp(X,322,215)
        pulse = flank*ramp(cross,.31,.96)
        rgb = mix(rgb,(.334,.011,.137),pulse*ramp(branch,.15,.66))
    rgb = mix(rgb,(.017,.002,.007),.71*pores+.42*capillary)
    rgb = mix(rgb,(.28,.009,.021),ramp(vein,0,1.6)*.7)
    wet = .22+.21*grain+.14*stain+.13*wrinkle+.084*capillary
    if kind in ('lip','velvet','heart'):
        wet *= .63
    if kind in ('lip','velvet'):
        rgb = mix(rgb,(.041,.002,.007),grooves*.65+grain*.42)
        rgb = mix(rgb,(.51,.129,.095),ramp(speck,.51,.98)*.28)
        wet += .13*grain+.05*stain
    rgb = mix(rgb,(.005,.001,.003),ramp(nostril,.08,.48))
    paint(part,rgb,wet)


def enamel(part, kind, p, t, a, length, width):
    """Ring direction follows growth. Tension splits the rim along the fibre."""
    u,v = sin(a), cos(a)
    big, scuff, grain = [noise(p, size, j+7) for j,size in enumerate([44,11,2.1])]
    flutes = noise(np.column_stack([u,v,t]),[.059,.059,.19],13)
    stripe = .52*big+.26*scuff+.22*flutes
    end = ramp(t,.58,1)
    angle = a+.18*sin(t*6+u*4)+.065*scuff+.14*(big-.5)
    phase = length*(t+.07*u*u*sin(4*t)+.12*v+.035*sin(a*3+3*t)) + 11*big + 2*scuff + 2.6*sin(5*a+t*10)
    growth = sin(phase*.39)*.5+.5
    fine = sin(phase*1.8+grain)
    chip = ramp(scuff+.22*grain,.79,1.04)
    nick = ramp(flutes,.69,.93)*ramp(grain+.4*big,.52,.94)
    scratch = bell((sin(u*11+v*4+t*47+big*3)+.08*scuff)*13)*ramp(scuff,.55,.78)
    crack = bell((sin(angle*7+sin(t*27)*.28+scuff*.19)+.15)*21)*ramp(big+scuff*.34,.65,.88)
    amount = min(1,width/31)
    relief = (.28*grain+.13*fine+.39*scuff+.38*flutes-.32*nick-.47*scratch-.52*crack-.54)
    rough = .32+.15*scuff-.13*stripe+.07*grain
    metal, glow = 0,0
    base = colour(kind)
    # Localised abrasion and older healed cuts interrupt the growth rather
    # than continuing around the opposite side of the same plate.
    scar = 0.
    for k in (.38,.44,.53):
        slash = t-k-.23*u+.02*big+.008*scuff
        taper = bell((v-.57+3*(k-.43))/.39)*ramp(u,.05,.46)
        scar += (bell(slash/.006)-.46*bell((slash-.009)/.004))*taper
    if kind in ('shell','fin','thorn','crown'):
        # Peripheral fluting with a recessed trough and old amber growth at each keel.
        # Eroded longitudinal buttresses wrap a recessed wine-coloured field.
        # Coupled bends turn each line as it feeds into the hard leading rib.
        wave = angle+.18*sin(3*angle+6*t)+.026*sin(a*6+t*29)
        keel = bell(u*8)*ramp(v,0,1)
        rib = (.5+.5*cos(wave*6+sin(a*3)))**5
        track = bell((abs(u)-.55+.19*sin(t*4)+.065*big)*24)
        layer = t+.128*abs(u)+.082*v+.113*cos(2*angle)+.03*big
        margin = sum(bell((layer-x)/r) for x,r in [(.383,.023),(.669,.033),(.837,.02)])
        fault = sum(bell((layer-x)/.009) for x in [.408,.706,.861])
        margin *= ramp(stripe,.16,.68)
        growth *= ramp(stripe,.38,.73)
        relief += 4.9*rib+3.6*keel-2.5*track+.64*growth**4-2*chip-1.6*nick
        relief += margin*(5-4*chip)-2*fault
        edge = .28*stripe+(.27+.73*end)*(.63*rib+.54*stripe)+.35*margin+.15*keel+.37*chip
        rgb = mix((.018,.004,.016),(.228,.074,.033),edge)
        rgb = mix(rgb,(.024,.003,.021),track*.89+(.82-stripe)*.81+.64*fault)
        rgb = mix(rgb,(.53,.254,.101),ramp(edge+.2*grain,.75,1.29))
        rim = ramp(layer+.038*scuff,.805,.87)*bell((layer-.89)/.067)
        pits = ramp(scuff+.29*grain+.24*flutes,.946,1.12)
        # A few isolated, golden mineral deposits under a translucent lip.
        spots = ramp(flutes+.26*grain,.79,1.12)*ramp(layer,.41,.56)*ramp(layer,.96,.69)
        rgb = mix(rgb,(.51,.255,.078),spots*ramp(scuff,.32,.73))
        relief += .52*spots
        relief += .53*(grain-.5)-1.42*pits-2.55*scar+.72*rim
        rgb = mix(rgb,(.32,.12,.046),.46*rim+.64*abs(scar))
        rgb = mix(rgb,(.009,.003,.009),.86*pits+.32*scar)
        rough = .27+.12*scuff-.084*rib+.05*grain+.09*track-.07*margin
        if kind in ('fin','crown'):
            field = abs(u)-.76+.1*sin(t*10+u*4)+.22*(stripe-.5)
            seam = ramp(field,-.032,.068)*ramp(t,.05,.32)*ramp(t,.79,.49)
            seam *= 1-ramp(rib+.22*margin,.12,.56)
            membrane = mix((.081,.003,.053),(.344,.012,.149),ramp(stripe,.31,.74))
            rgb = mix(rgb,membrane,seam)
            relief -= seam*3.2
    elif kind in ('horn','fang','talon'):
        sharp = ramp(v,.46,.94)
        splits = bell((sin(12*a+big*1.2+.42*scuff)+.17)*17)*ramp(t,.28,.54)*ramp(t,.86,.67)
        relief -= splits*.82
        fibres = (.5+.5*sin(angle*11+3*big+t*4))**4
        relief += amount*(1.7*fibres+.37*growth**3-1.2*chip-.67*nick)
        root = ramp(t+.22*flutes+.11*big,.83,.23)
        if kind == 'fang':
            root += .35*(.5+.5*sin(5*p[:,0]+3.4*p[:,2]))*ramp(t,.41,.16)
        rgb = mix(base,(.138,.035,.016),root)
        rgb = mix(rgb,(.99,.78,.42),sharp*.53+end*.56)
        line = bell((v-.78+.06*sin(11*t)+.056*big)*28)
        relief -= line*1.25
        rgb = mix(rgb,(.113,.049,.021),.55*line)
        rgb = mix(rgb,(.251,.092,.025),ramp(fibres+.34*flutes+.25*root,.84,1.26)*.52)
        rgb = mix(rgb,(.122,.045,.018),.55*nick+.66*crack)
        rgb = mix(rgb,(.081,.017,.006),.81*splits+.39*scar)
        rgb = mix(rgb,(.96,.72,.39),ramp(v+.08*scuff,.88,.98)*.82)
        growth_ring = bell((t+.039*u+.022*big-.57)*52)
        relief -= growth_ring*.63
        rgb = mix(rgb,(.202,.085,.027),growth_ring*.37+.24*nick)
        rough -= .09*sharp
    elif kind in ('iris','socket'):
        relief *= 0
        rough = .115+grain*.04
        rgb = base*(.65+.55*flutes)[:,None]
        if kind == 'iris':
            pupil = bell((t-.46+.09*v)/.055)
            rgb = mix(rgb,(.045,.009,.002),pupil)
            glow = (.38+.52*flutes)*(1-pupil)
    else:
        relief += growth**4*.7
        rgb = base*(.57+stripe)[:,None]
        rough *= .58
    rgb *= (.49+.43*scuff+.29*grain+.36*flutes+.07*growth+.09*big-.52*scratch-.45*crack)[:,None]
    paint(part,rgb,rough,metal,glow)
    return relief*amount*ramp(t,0,.12)*ramp(t,1,.77)


def sweep(name, rows, kind='hide', side=1, bone='', group='', shape='', resolution=None, turn=None):
    """Sections follow the spine. Positive cosine points up for a spine running aft."""
    xyz = np.array(rows)[:,:3]
    length = np.linalg.norm(np.diff(xyz,axis=0),axis=1).sum()
    width = np.max(np.abs(np.array(rows)[:,3:5]))
    if resolution:
        m,n = resolution
    elif group:
        m = max(23,int(length/1.12))
        n = max(24,int(width*4.35))
    else:
        m,n = 6*len(rows),36
    line = np.linspace(0,1,m)
    data = spline(rows,line)
    path = data[:,:3]
    path[:,0] *= side
    tangent = unit(np.gradient(path,axis=0))
    pole = (1.,0,0) if shape != 'cross' else (0,1.,0)
    up = unit(np.cross(tangent,pole))
    right = np.cross(up,tangent)
    t = np.repeat(line,n)
    a = np.tile(np.arange(n)*2*pi/n,m)
    u,v = sin(a), cos(a)
    w,h = np.repeat(data[:,3:5].clip(.12),n,axis=0).T
    origin = path
    if shape == 'mantle':
        # Broad, swept cheeks, a sharp median ridge, and a cupped underside.
        up[:] = (0,1,0)
        right[:] = (1,0,0)
        origin = np.repeat(path,n,axis=0)
        origin[:,2] += (.29*length*u*u+.12*length*abs(u))*w/width
        v = np.where(v>0,v*(.70+.30*bell(u*5.5)),v*.34)
    if shape in ('blade','fin'):
        u = u*(1-.62*v)
        if kind in ('talon','horn'):
            u *= .82+.18*cos(a*4+.33*sin(t*6))
        if shape == 'fin':
            u *= .81+.19*cos(a*5+sin(5*t))
    if shape == 'scale':
        u *= .68+.32*(side*u)
    if shape == "eye":
        v *= .82+.18*(1-abs(u))
    if origin.shape == path.shape:
        origin = np.repeat(path,n,axis=0)
    radial = np.repeat(right,n,axis=0)*(w*u)[:,None]+np.repeat(up,n,axis=0)*(h*v)[:,None]
    p = origin+radial
    if turn is not None:
        p,radial = turn(p,radial)
    idx = np.arange((m-1)*n)
    nxt = idx+1-(idx%n==n-1)*n
    # d/da cross d/dt points inward.
    quads = np.stack([idx,idx+n,nxt+n,nxt],1)
    faces = quads.tolist()+[list(range(n)),list(range(m*n-1,(m-1)*n-1,-1))]
    part = mesh(name,p,faces,kind)
    if group:
        relief = enamel(part,kind,p,t,a,length,width)
        p += unit(radial)*relief[:,None]
        part.data.vertices.foreach_set('co',np.ascontiguousarray(p*.001,np.float32).ravel())
        part.data.update()
        part["skin"],part["bone"] = group,bone
    return part
