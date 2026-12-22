"""Wet, flexible tissue and accreted horn. Control points and brush sizes are mm."""
from pathlib import Path
import sys
import bpy
import numpy as np
from numpy import sin, cos, exp, pi, sqrt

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
    vein = sum(brush(at, line) for line in vessels)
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
    pos = at+normal*relief[:,None]
    data.vertices.foreach_set("co",np.ascontiguousarray(pos*.001,np.float32).ravel())
    data.update()
    rgb = colour(kind)*(.52+.62*stain+.6*grain+.16*speck+.36*wrinkle-.26*pore)[:,None]
    if kind == 'hide':
        rgb = mix(rgb,(.145,.012,.086),tone*(.54+.5*grain))
        rgb = mix(rgb,(.025,.009,.008),ramp(y,75,12)*.65)
    rgb = mix(rgb,(.28,.009,.021),ramp(vein,0,1.6)*.7)
    wet = .24+.15*grain+.11*stain+.055*wrinkle
    if kind in ('lip','velvet','heart'):
        wet *= .63
    paint(part,rgb,wet)


def enamel(part, kind, p, t, a, length, width):
    """Ring direction follows growth. Tension splits the rim along the fibre."""
    u,v = sin(a), cos(a)
    big, scuff, grain = [noise(p, size, j+7) for j,size in enumerate([44,11,2.1])]
    flutes = noise(np.column_stack([u,v,t]),[.059,.059,.19],13)
    stripe = .52*big+.26*scuff+.22*flutes
    end = ramp(t,.58,1)
    angle = a+.13*sin(t*6+u*4)+.05*scuff
    phase = length*t + 7*big + scuff + 2.6*sin(5*a+t*10)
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
    if kind in ('shell','fin','thorn','crown'):
        # Peripheral fluting with a recessed trough and old amber growth at each keel.
        rib = (.5+.5*cos(angle*8+sin(a*3)))**5
        track = bell((abs(u)-.54+.18*sin(t*4)+.054*big)*19)
        spine = bell(u*8)*ramp(v,0,1)
        relief += 2.9*rib+2.3*spine-2*track+1.85*growth**5-.82*chip-1.6*nick
        edge = (.2+.8*end)*(rib*.6+stripe*.75+growth*.25)+.5*chip+.1*spine
        rgb = mix(base,(.26,.104,.047),edge)
        rgb = mix(rgb,(.029,.006,.031),track*.93+(.78-stripe)*.76)
        rgb = mix(rgb,(.58,.332,.147),ramp(edge+.14*grain,.96,1.47))
        metal = .18+.21*(1-end)
        if kind in ('fin','crown'):
            seam = ramp(abs(u),.44,.72)*ramp(t,.03,.26)*ramp(t,.81,.56)
            seam *= ramp(stripe+growth*.19+v*.24,.34,.65)
            rgb = mix(rgb,(.37,.009,.167),seam*.91)
            relief -= seam*2.1
    elif kind in ('horn','fang','talon'):
        sharp = ramp(v,.42,.95)
        fibres = (.5+.5*sin(angle*11+3*big+t*4))**4
        relief += amount*(1.6*fibres+.5*growth**3-1.4*chip-1.05*nick)
        root = ramp(t+.21*flutes+.09*big,.58,.17)
        rgb = mix(base,(.138,.035,.016),root)
        rgb = mix(rgb,(.99,.78,.42),sharp*.42+end*.53)
        rgb = mix(rgb,(.122,.045,.018),.55*nick+.66*crack)
        rough -= .07*sharp
    elif kind in ('iris','socket'):
        relief *= 0
        rough = .115+grain*.04
        rgb = base*(.65+.55*flutes)[:,None]
        if kind == 'iris':
            pupil = bell((t-.49)/.078)
            rgb = mix(rgb,(.045,.009,.002),pupil)
            glow = .86*(1-pupil)
    else:
        relief += growth**4*.7
        rgb = base*(.57+stripe)[:,None]
        rough *= .58
    rgb *= (.49+.42*scuff+.28*grain+.36*flutes+.18*growth-.51*scratch-.42*crack)[:,None]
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
        if shape == 'fin':
            u *= .87+.13*cos(a*6+sin(5*t))
    if shape == 'scale':
        u *= .68+.32*(side*u)
    if shape == 'eye':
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
