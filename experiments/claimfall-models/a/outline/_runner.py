"""Low, forward-loaded runner. Arched sections for muscle, horn and blade."""
from _grey import *


def spline(rows, steps):
    pts = [rows[0]]+rows+[rows[-1]]
    for i in range(1,len(rows)):
        for j in range(steps):
            t = j/steps
            yield tuple(b+.5*t*(c-a+t*(2*a-5*b+4*c-d+t*(3*(b-c)+d-a)))
                        for a,b,c,d in zip(*pts[i-1:i+3]))
    yield rows[-1]


def volume(rings,mat):
    def build(form):
        rows = [[form.verts.new(v) for v in ring] for ring in rings]
        for a,b in zip(rows,rows[1:]):
            for i in range(len(a)):
                form.faces.new([a[i-1],a[i],b[i],b[i-1]])
        for cap in [rows[0],rows[-1]]:
            form.faces.new(cap)
    return art._new(art._mesh(build),mat,None,"sweep")


def sweep(rows,mat,s=1,steps=4,n=16,blade=False):
    """Draw an ellipse along the tangent. On blades concentrate the edge below."""
    ps = list(spline(rows,steps))
    path = [V((s*x,y,z)) for x,y,z,*_ in ps]
    rings = []
    for i,(p,(*_,w,d)) in enumerate(zip(path,ps)):
        tangent = (path[min(len(path)-1,i+1)]-path[max(0,i-1)]).normalized()
        up = tangent.cross(V((1,0,0))).normalized()
        side = up.cross(tangent)
        ring = []
        for k in range(n):
            a = tau*k/n
            f = 1-.67*cos(a) if blade else 1
            ring.append(p+side*(sin(a)*w*f)+up*(cos(a)*d))
        rings.append(ring)
    volume(rings,mat)


def shield(z,y,w,h,length,lean):
    """A keeled carapace with swept-back skirts and a recurved dorsal point."""
    sections = [(-.48,.162,.175),(-.24,.83,.82),(.04,1,1),(.39,.89,.95),
                (.63,.52,.89),(.76,.12,.94),(.797,.026,.976)]
    rings = []
    for along,width,high in spline(sections,4):
        ring = []
        for k in range(24):
            a = tau*k/24
            u,v = sin(a),cos(a)
            crown = v*(.754+.246*math.exp(-abs(u)*6)) if v>=0 else v*.37
            ring.append((w*u*width,y+h*high*crown+lean*along,
                         z+length*(along+.28*u*u*width)))
        rings.append(ring)
    volume(rings,joint)


def strides(s):
    # Opposite diagonal legs reach forward.
    f = .091*s
    sweep([(.132,.59,-.199,.072,.074),(.202,.49,-.239,.103,.113),
           (.237,.324,-.123+f*.38,.063,.06),(.248,.254,-.166+f*.75,.063,.072),
           (.274,.113,-.325+f,.035,.037),(.27,.061,-.332+f,.046,.047)],mid,s)
    sweep([(.123,.522,.357,.086,.103),(.181,.432,.323,.114,.14),
           (.218,.282,.171-f*.63,.081,.079),(.232,.218,.306-f,.054,.071),
           (.241,.178,.434-f,.043,.045),(.25,.068,.389-f,.042,.037)],mid,s)
    sweep([(.247,.273,-.165+f*.68,.064,.058),(.27,.19,-.234+f*.83,.074,.081),
           (.293,.112,-.328+f,.05,.065),(.277,.054,-.349+f,.038,.036)],dark,s)
    sweep([(.215,.266,.184-f*.62,.064,.06),(.25,.215,.317-f,.068,.067),
           (.261,.184,.448-f,.037,.062),(.269,.211,.501-f,.006,.005)],dark,s)
    for x,z in [(.27,-.348+f),(.25,.369-f)]:
        ball((.164,.109,.188),(s*x,.055,z),sides=20,stuff=dark)
        for toe in (-1,0,1):
            p = x+toe*.051
            sweep([(p,.065,z-.021,.022,.022),(p,.059,z-.076,.025,.032),
                   (p+.008*toe,.042,z-.118,.019,.024),
                   (p+.016*toe,.003,z-.159+.018*abs(toe),.002,.003)],pale,s,3,12)


def sickle(s):
    sweep([(.161,.544,-.221,.066,.07),(.243,.674,-.23,.078,.094),
           (.311,.822,-.124,.041,.055),(.348,.97,-.039,.036,.047),
           (.367,1.027,-.045,.047,.051)],dark,s)
    sweep([(.36,1.004,-.007,.032,.042),(.376,1.034,-.108,.057,.067),
           (.419,1.023,-.311,.042,.057),(.464,.997,-.486,.067,.088),
           (.482,.932,-.601,.071,.092),(.479,.887,-.63,.046,.056)],
          joint,s,5,16,True)
    sweep([(.48,.943,-.602,.039,.045),(.487,.832,-.662,.046,.064),
           (.464,.712,-.678,.033,.046),(.427,.638,-.649,.019,.027),
           (.396,.591,-.596,.002,.002)],pale,s,5,16,True)
    sweep([(.443,.983,-.426,.026,.054),(.446,.869,-.462,.022,.03),
           (.423,.771,-.433,.002,.002)],pale,s,5,14,True)


def fins(s):
    for z,y,h,lean in [(-.224,.506,.389,.274),(-.068,.546,.482,.455),(.226,.404,.467,.302)]:
        sweep([(.154,y,z,.046,.066),(.209,y+.25*h,z+.075*lean,.065,.114),
               (.246,y+.6*h,z+.329*lean,.044,.081),
               (.277,y+.814*h,z+.598*lean,.023,.044),
               (.326,y+h,z+lean,.002,.002)],dark,s,5,16,True)
    sweep([(.182,.474,.297,.082,.072),(.229,.453,.358,.092,.127),
           (.276,.529,.448,.058,.09),(.307,.732,.598,.003,.003)],joint,s,5)
    sweep([(.192,.445,-.21,.089,.117),(.256,.37,-.159,.075,.105),
           (.281,.289,-.147,.058,.075),(.28,.245,-.143,.029,.042)],dark,s)


def mouth(s):
    # A split jaw hanging open, with an inner bank of teeth facing the palate.
    sweep([(.07,.378,-.459,.045,.057),(.097,.313,-.517,.048,.054),
           (.124,.271,-.604,.041,.04),(.143,.284,-.679,.022,.029)],mid,s)
    sweep([(.066,.326,-.523,.02,.032),(.096,.289,-.602,.022,.026),
           (.119,.298,-.666,.012,.016)],dark,s,3,12)
    for j in range(4):
        x,y,z = .073+.013*j,.306-.009*sin(j),-.551-.032*j
        sweep([(x,y-.012,z,.011,.013),(x-.008,y+.013,z,.01,.011),
               (x-.031,y+.035,z+.009,.001,.001)],pale,s,3,10)
    sweep([(.12,.355,-.486,.041,.045),(.162,.292,-.556,.046,.043),
           (.223,.272,-.646,.032,.038),(.234,.342,-.753,.002,.003)],pale,s)


def runner():
    sweep([(0,.364,-.689,.045,.027),(0,.394,-.573,.119,.064),
           (0,.454,-.429,.149,.113),(0,.508,-.232,.196,.206),
           (0,.52,-.038,.174,.166),(0,.501,.18,.118,.128),
           (0,.476,.332,.163,.148),(0,.482,.488,.107,.104),
           (0,.491,.547,.039,.051)],mid,steps=5,n=28)
    shield(-.517,.449,.173,.145,.468,.163)
    shield(-.318,.542,.225,.208,.382,.06962)
    shield(-.093,.589,.227,.211,.341,-.013)
    shield(.111,.56,.186,.169,.309,-.05)
    shield(.322,.52,.197,.161,.292,-.032)
    for s in SIDES:
        strides(s)
        with move(Matrix.Translation((s*.161,.544,-.221))
                  @ Matrix.Rotation(radians(-2 if s>0 else -11),4,"X")
                  @ Matrix.Rotation(radians(-4 if s>0 else 18),4,"Y")
                  @ Matrix.Translation((-s*.161,-.544,.221))):
            sickle(s)
        fins(s)
        mouth(s)
    # Fit muzzle-to-rump before adding the tail.
    transform = fit(length=1.3)
    with move(transform):
        sweep([(0,.499,.466,.071,.069),(.021,.459,.594,.051,.054),
           (.071,.344,.742,.033,.031),(.153,.259,.927,.021,.024),
           (.273,.303,1.123,.013,.016),(.345,.468,1.193,.002,.002)],dark,steps=6)
