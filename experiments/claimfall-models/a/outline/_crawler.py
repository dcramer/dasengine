"""Four independent closed pin chains and folding quarry stabilisers."""
from _grey import *

R = .51
N = 14
PITCH = 2*R*sin(pi/N)
SPAN = PITCH*5
AXLE = R+.085
Z = 4-SPAN-R*cos(pi/N)-.085
X = 1.37


def chain():
    """Pin positions (z,y). Chord length equals the pitch on both tangents."""
    for sense in SIDES:
        for i in range(10):
            yield sense*(-SPAN+i*PITCH),sense*R
        for i in range(N//2):
            a = tau*i/N
            yield sense*(SPAN+R*sin(a)),sense*R*cos(a)


def tracks(s,end):
    x,z = s*X,end*Z
    nodes = list(chain())
    matrices = []
    for (u,v),(w,h) in zip(nodes,nodes[1:]+nodes[:1]):
        assert abs((w-u)**2+(h-v)**2-PITCH**2)<1e-7
        matrices.append(Matrix.Translation((x,AXLE+(h+v)/2,z+(w+u)/2))
                        @ Matrix.Rotation(atan2(v-h,w-u),4,"X"))
    # Leave a slot under the tread for a continuous toothed ring. The pivot
    # passes through both side straps and joins the preceding shoe at the chord end.
    parts = [
        box((.81,.05,PITCH-.044),(0,.06,0),round=.009,steps=2,stuff=dark),
        box((.64,.092,PITCH-.052),(-s*.074,0,0),round=.012,steps=2,stuff=joint),
        box((.065,.092,PITCH-.052),(s*.36,0,0),round=.012,steps=2,stuff=joint),
        tube(.052,.86,(0,0,PITCH/2),along="X",sides=18,round=.006,steps=1,stuff=mid)]
    # Duplicate the complete shoe without adding hundreds of live modifiers.
    master = join(parts)
    source = master.data
    points,faces,materials = [],[],[]
    for frame in matrices:
        offset = len(points)
        points.extend(frame@v.co for v in source.vertices)
        faces.extend(tuple(offset+i for i in p.vertices) for p in source.polygons)
        materials.extend(p.material_index for p in source.polygons)
    mesh = bpy.data.meshes.new("chain")
    mesh.from_pydata(points, [], faces)
    mesh.update()
    for mat in source.materials:
        mesh.materials.append(mat)
    mesh.polygons.foreach_set("material_index",materials)
    master.data = mesh
    # Solid bogie and journal across all wheel centres.
    solid((s*1.046,AXLE,z),(.46,.45,2*SPAN+.155),joint,.087)
    for i in SIDES:
        at = (x,AXLE,z+i*SPAN)
        tube(R-.05,.622,at,along="X",sides=56,round=.021,stuff=dark)
        if i==end:
            # The roots follow the pin circle. Each tooth rises in the slot
            # between successive hinge pins, integral with the drive wheel.
            profile = []
            for k in range(N):
                for phase,r in [(0,R-.051),(.24,R-.051),(.365,R+.009),
                                (.635,R+.009),(.76,R-.051)]:
                    a = tau*(k+phase)/N
                    profile.append((r*sin(a),r*cos(a)))
            plate(profile,.072,(x+s*.287,AXLE,z+i*SPAN),along="X",round=.006,stuff=mid)
        tube(.328,.132,(x+s*.304,AXLE,z+i*SPAN),along="X",sides=48,round=.025,stuff=mid)
        tube(.171,.094,(x+s*.365,AXLE,z+i*SPAN),along="X",sides=36,round=.024,stuff=dark)
    for i in SIDES:
        at = (x,.425,z+i*.316)
        tube(.296,.66,at,along="X",sides=40,round=.019,stuff=joint)
        tube(.214,.105,(x+s*.334,at[1],at[2]),along="X",sides=36,round=.024,stuff=mid)


def braces(s,planted,drop):
    """A folding knee on each side. Flat shoe nests upright in the waist."""
    pivot = V((s*1.16,1.17-drop,0))
    # The pad hinges on a rigid rocker and the boom telescopes.
    foot = V((s*3.19,.222,0) if planted else (s*1.55,.479,0))
    # Fold back against the hull in the centre gap. The short stage slides
    # into the boom before the knee and sole fold up.
    knee = V((s*2.35,.854,0) if planted else (s*1.53,.479+sqrt(.84**2+.632**2-.02**2),0))
    solid((s*.978,1.065-drop,0),(.516,.509,.77),dark,.063)
    for p,r,width in ((pivot,.198,.746),(knee,.176,.672),(foot,.151,.64)):
        pin(p-V((0,0,width*.5)),p+V((0,0,width*.5)),r,dark)
    axis = (knee-pivot).normalized()
    pin(pivot,pivot+axis*.502,.171,mid)
    middle = (knee+pivot)*.5
    pin(middle-axis*.24,middle+axis*.24,.145,dark)
    pin(knee-axis*.478,knee,.12,pale)
    # Outer excavator link (fixed length) and its hydraulic ram.
    vec = foot-knee
    with move(Matrix.Translation(knee) @ Matrix.Rotation(atan2(-vec.x,vec.y),4,"Z")):
        plate([(-.119,0),(-.137,.31),(-.072,vec.length),(.078,vec.length),
               (.192,.245),(.148,0)],.39,round=.046,steps=3,stuff=mid)
    for i in SIDES:
        offset = V((0,0,i*.25))
        a,b = pivot+offset,foot+offset
        unit = (b-a).normalized()
        for j in range(4):
            start = a+(b-a-unit*.695)*(j/3)
            pin(start,start+unit*.695,.087-.012*j,dark if j<3 else pale)
    with move(Matrix.Translation(foot) @ Matrix.Rotation(0 if planted else radians(90*s),4,"Z")):
        solid((0,-.115,0),(.869,.214,.956),mid,.057,taper=(.68,.83))
