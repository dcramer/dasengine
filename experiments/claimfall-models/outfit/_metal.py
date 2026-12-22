"""Foundry stock, turned inserts and harness fittings. Dimensions in metres."""
from _forge import *
from das_armour import shell, _between


def stock(name,rgb,rough,metal=0,light=0):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    node = mat.node_tree.nodes.get("Principled BSDF")
    for key,value in [("Base Color",(*rgb,1)),("Metallic",metal),
                      ("Roughness",rough),("Emission Color",(*rgb,1)),
                      ("Emission Strength",light)]:
        node.inputs[key].default_value = value
    mat["tint"] = list(rgb)
    mat["finish"] = rough
    mat["alloy"] = metal
    return mat


def enamel(name,hexcode,rough=.41,alloy=0,light=0):
    """Specified as sRGB swatches, stored in scene-linear space."""
    def linear(x):
        a = int(x,16)/255
        return a/12.92 if a<.04045 else ((a+.055)/1.055)**2.4
    return stock(name,tuple(linear(hexcode[i:i+2]) for i in (0,2,4)),rough,alloy,light)


joint = enamel("gasket","1b1c1e",.78)
weave = enamel("weave","373938",.86)
dark = enamel("blacked","34383c",.46,1)
mid = enamel("oil","6d7174",.41,1)
steel = enamel("bright","a5a6a3",.34,1)
pale = enamel("enamel","808386",.42,1)
deep = enamel("petrol","555c60",.47,1)
ochre = enamel("ochre","c98f1e")
copper = enamel("bushing","95704a",.45,1)
bright = enamel("bulb","ffd9a0",.16,0,5.6)
led = enamel("running","ffd9a0",.26,0,1.6)
glass = enamel("visor","4b4e4c",.05)
hair = enamel("hair","392b22",.72)
stencil = enamel("chalk","d8d4c6",.58)
team = enamel("livery","d5d5d5",.396)
team["side"] = True


def axis(at,normal):
    return move(Matrix.Translation(at) @ art._facing(V(normal)))


def bolt(at,n,r=.009):
    with axis(at,n):
        tube(r*1.36,r*.58,(0,-.001,0),sides=20,round=.0008,stuff=joint)
        tube(r,r*.65,(0,r*.4,0),sides=12,round=.0007,stuff=steel)
        tube(r*.44,.0006,(0,r*.727,0),sides=6,round=0,stuff=dark)


def hub(at,n,r,mat=mid,count=4):
    with axis(at,n):
        tube(r,r*.42,(0,-.09*r,0),sides=48,hole=r*.67,round=.003,stuff=mat)
        tube(r*.68,.33*r,(0,-.06*r,0),sides=40,round=.002,stuff=joint)
        tube(r*.56,.34*r,(0,-.03*r,0),sides=40,round=.002,stuff=mid)
        tube(r*.315,.36*r,(0,0,0),sides=8,round=.003,stuff=steel)
        tube(r*.144,.04*r,(0,.165*r,0),sides=6,round=0,stuff=dark)
        for i in range(count):
            a = tau*(i+.5)/count
            bolt((.831*r*cos(a),r*.12,.831*r*sin(a)),(0,1,0),r*.087)


def ribs(a,b,r,count,mat=joint):
    length = (V(b)-V(a)).length
    step = length/count
    outline = [(0,0)]
    for i in range(count):
        outline.extend([(r*w,(i+v)*step) for v,w in
                        [(0,.88),(.22,1),(.5,1.01),(.68,.98),(.92,.87)]])
    with axis(a,V(b)-V(a)):
        lathe(outline+[(0,length)],sides=40,round=0,stuff=mat)


@contextmanager
def group(name):
    """Batch fittings after construction to keep the Blender graph small."""
    previous = set(art._all())
    with skin(name):
        yield
    batch = {}
    for item in art._all():
        if item not in previous:
            batch.setdefault((item["skin"],item["bone"]),[]).append(item)
    for (material,binding),parts in batch.items():
        obj = join(parts)
        obj.name = material+" "+binding


def seam(path,r,normal):
    """Overlapping puddles along a short visible run of weld."""
    line = [V(p) for p in path]
    ridge = V(normal).normalized()
    def build(mesh):
        for a,b in zip(line,line[1:]):
            tangent = (b-a).normalized()
            side = ridge.cross(tangent).normalized()
            count = max(1,int((b-a).length/(r*1.12)))
            for j in range(count):
                c = a.lerp(b,j/count)
                width = r*(1+.09*sin(17*j))
                rings = []
                for k in range(5):
                    d = (k-2)*.65
                    section = []
                    for i in range(10):
                        angle = tau*i/10
                        spot = width*(cos(angle)*side+sin(angle)*ridge)
                        centre = c+tangent*(r*(d+.33*sin(angle)))
                        section.append(mesh.verts.new(centre+spot*(1-.32*d*d)))
                    rings.append(section)
                mesh.faces.new(rings[0])
                for u,v in zip(rings,rings[1:]):
                    for i in range(10):
                        mesh.faces.new((u[i-1],u[i],v[i],v[i-1]))
                mesh.faces.new(rings[-1])
    return art._new(art._mesh(build),mid,None,"puddle")


def register(panel,cols,key,limits=(0,1)):
    """Lay out the two pressings and four returns before beveling.

    Preserve one continuous face for a stencil or a stripe even over a
    shoulder turn. Reserve less area for the underside against the lining.
    The small pitch at the edges of das_armour grids is intentional.
    """
    mesh = panel.data
    half = len(mesh.vertices)//2
    rows = half//cols
    assert half==rows*cols
    panel["skin"] = "press-"+key
    coords = np.array([v.co[:] for v in mesh.vertices[:half]]).reshape(rows,cols,3)
    def along(axis):
        lengths = np.linalg.norm(np.diff(coords,axis=axis),axis=2).mean(axis=1-axis)
        cumulative = np.cumsum(np.r_[0,lengths])
        return cumulative/cumulative[-1]
    u,v = along(1),along(0)
    uv = mesh.uv_layers.new()
    lo,hi = limits
    for poly in mesh.polygons:
        ids = list(poly.vertices)
        top,lining = max(ids)<half,min(ids)>=half
        for vertex,k in zip(ids,poly.loop_indices):
            row,col = divmod(vertex%half,cols)
            a,b = u[col],v[row]
            back = vertex>=half
            if top:
                x,y = .011+a*.978,.011+b*.799
            elif lining:
                x,y = .011+a*.978,.824+b*.077
            elif all(i%cols==col for i in ids):
                x,y = .011+b*.978,.911+.022*int(col>0)+.013*back
            else:
                x,y = .011+a*.978,.955+.022*int(row>0)+.013*back
            uv.data[k].uv = x,lo+(hi-lo)*y
    return panel


def service_lid(at,normal,w,h,finish=mid,turn=0,eye=False):
    """Bolted service port. The collar and cap roll back to a recessed
    rubber bed. Local X runs along the hinge, local Y points outwards."""
    with axis(at,normal),move(Matrix.Rotation(radians(turn),4,"Y")):
        def draw(profile,mat):
            def make(mesh):
                rings=[]
                for y,k in profile:
                    # Five samples around each corner, crowned in section.
                    a,b=w*k*.5,h*k*.5
                    radius=min(a,b)*.28
                    loop=[]
                    for i in range(4):
                        for j in range(5):
                            t=(i+j*.25)*pi/2
                            x=(a-radius)*(1 if i in (0,3) else -1)+radius*cos(t)
                            z=(b-radius)*(1 if i<2 else -1)+radius*sin(t)
                            loop.append(mesh.verts.new((x,y-.004*(x*x/w**2+z*z/h**2),z)))
                    rings.append(loop)
                for left,right in zip(rings,rings[1:]+rings[:1]):
                    for i in range(20):
                        mesh.faces.new((left[i-1],left[i],right[i],right[i-1]))
            part=art._new(art._mesh(make),mat,None,"hatch")
            art._round(part,.0014,3,42)
        # The throat of the forging goes through the parent sheet.
        draw([(-.028,1),(.002,1),(.01,.93),(.013,.844),(.011,.798),(-.027,.798)],dark)
        plate([(-w*.42,-h*.36),(-w*.37,-h*.44),(w*.37,-h*.44),
               (w*.42,-h*.36),(w*.42,h*.36),(w*.37,h*.44),
               (-w*.37,h*.44),(-w*.42,h*.36)],.022,(0,-.01,0),along="Y",stuff=joint)
        draw([(-.004,.758),(.007,.749),(.009,.691),(.009,.18),(.002,.15),(-.004,.15)],finish)
        # Split hinge and captive quarter-turn catch.
        for s in SIDES:
            pin((s*w*.064,.011,h*.401),(s*w*.292,.011,h*.401),.006,dark,20)
            bolt((s*w*.326,.009,-h*.222),(0,1,0),.005)
        pin((-w*.326,.011,h*.401),(w*.326,.011,h*.401),.0036,steel,20)
        tube(.016,.015,(0,.007,0),sides=32,stuff=mid)
        pin((-.01,.014,0),(.01,.014,0),.003,joint,12)
        if eye:
            hose([(-w*.214,.008,0),(-w*.193,.034,0),(-w*.1,.043,0),
                  (w*.1,.043,0),(w*.193,.034,0),(w*.214,.008,0)],
                 .008,16,stuff=steel)


def trim(points,cover=.004):
    """A dark channel with a narrower rolled lip bedded into it."""
    hose([p for p,n in points],cover*1.47,16,stuff=joint,smooth=3)
    hose([p+n*cover for p,n in points],cover,16,stuff=steel,smooth=3)
