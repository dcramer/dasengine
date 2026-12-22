"""A split-mandibled burrow hunter springing from its hocks."""
from _bench import *
from das_growth import surface, strand
from _patina import install, noise, mix, recipes

wear_size(.44)
meat=hide((.57,.29,.229),under=(.39,.066,.046),wet=.91,scale=.023)
palate=hide((.31,.034,.025),wet=1.,scale=.013)
ivory=tusk((.82,.666,.394),stain=(.21,.054,.017))
sides=(-1,1)
gums=hide((.527,.108,.071),under=(.2,.02,.014),scale=.009,wet=.94)
rim=hide((.384,.184,.115),under=(.24,.039,.026),scale=.011,wet=.67)
enamel=tusk((.96,.815,.542),stain=(.27,.079,.035))
claw=tusk((.218,.121,.067),stain=(.05,.025,.012))
socket=glass((.025,.011,.008))
amber=glass((.697,.331,.04))
throat=light((1,.151,.028),.22)



# Jaw halves and legs have separate pivots. The outer hide shares the joints.
art.BONES.extend([("haunch","",(0,.545,.35)),("ribs","haunch",(0,.531,.09)),
                  ("neck","ribs",(0,.59,-.203)),("head","neck",(0,.47,-.363))])
for s in sides:
    suffix=".l" if s<0 else ".r"
    art.BONES.extend([("jaw"+suffix,"head",(s*.13,.423,-.38)),
                      ("arm"+suffix,"ribs",(s*.151,.56,-.16)),
                      ("radius"+suffix,"arm"+suffix,(s*.245,.364,-.057+.032*s)),
                      ("hand"+suffix,"radius"+suffix,(s*.278,.093,-.291+.087*s)),
                      ("thigh"+suffix,"haunch",(s*.111,.572,.368)),
                      ("calf"+suffix,"thigh"+suffix,(s*.15,.404,.245)),
                      ("hock"+suffix,"calf"+suffix,(s*.188,.226,.528-.087*s)),
                      ("foot"+suffix,"hock"+suffix,(s*.179,.06,.417-.087*s))])


def pigment(p):
    x,y,z=p.T
    broad=noise(p,.064,13)
    scale=noise(p,.012,4)
    # Broken pigment arcs spread down the flanks, narrower towards the waist.
    high=y+.04*broad+.018*scale-.12*abs(x)+.051*np.sin(z*10)
    phase=58*z+19*abs(x)+.55*np.sin(x*55)+2.9*broad+scale
    bands=np.sin(phase)+.21*np.sin(2*phase+.72)+scale*.34
    return ((high-.426)*6).clip(0,1),((bands-.32)*6).clip(0,1)*((high-.519)*13).clip(0,1)


def tissue(material,p,n,ao,edge):
    x,y,z=p.T
    fine=noise(p,.0033,9)
    skin=noise(p,.017,23)
    mottled=noise(p,.048,19)
    back,stripe=pigment(p)
    deep=1-ao
    wet=(.13+.24*mottled+.07*fine)
    bump=.00032*fine+.00065*skin
    shine=0
    glow=(0,0,0)
    base=recipes[material][1]["color"]
    value=.57+.34*skin+.28*mottled+.15*fine
    color=value[:,None]*base
    if material==meat:
        color=mix(color,(.25,.255,.229),back*.85)
        color=mix(color,(.063,.072,.052),stripe*.88)
        color=mix(color,(.37,.046,.035),(.4-mottled+deep*.45)*.73)
        color*=value[:,None]
        # Sinuous subcutaneous veins dissolve as the hide thickens.
        flow=p+np.column_stack((skin,mottled,skin))*.009
        vessel=abs(noise(flow,[.015,.039,.056],17)-.5)
        blood=((.048-vessel)*25).clip(0,1)*(1-back)*(.95-mottled)
        color=mix(color,(.205,.036,.021),blood)
        # A warped distance field for a dried, broken cap over soft tissue.
        split=abs(noise(flow,.026)-.5)
        crack=((.069-split)*19).clip(0,1)*back
        color=mix(color,(.056,.023,.02),.73*crack)
        bump+=.0014*blood-.0018*crack+.0006*back*fine
        wet+=back*.23
    elif material in (claw,enamel,ivory):
        stria=noise(p,[.003,.046,.004],3)
        color=mix(color,(.25,.088,.032),(.85*deep+.37*stria**4))
        bump+=.0004*stria
        wet=.22+.2*deep
    elif material in (socket,amber):
        wet=.065
        bump*=.05
    elif material==throat:
        glow=(.05+.23*skin*mottled)[:,None]*base
    else:
        color=mix(color,(.28,.011,.013),mottled*.54)
        wet*=.6
    return color,wet,shine,bump,glow


install(tissue)


def fibre(way):
    """Connective volumes from (x,y,z,r) samples."""
    return [limb(a[:3],b[:3],a[3],b[3],sides=16) for a,b in zip(way,way[1:])]


def body():
    forms=fibre([(0,.46,-.369,.13),(0,.54,-.215,.178),(0,.556,-.067,.19),
                 (0,.514,.103,.131),(0,.558,.352,.15)])
    forms+=[ball((.296,.335,.284),(0,.466,-.138)),ball((.255,.24,.23),(0,.57,.423))]
    for s in sides:
        # Forefoot takes weight through a bowed radius and a high elbow.
        z=s*.087
        ax=.278*s
        forms+=fibre([(.077*s,.67,-.067,.105),(.15*s,.567,-.19,.116),
                      (.24*s,.371,-.057+z*.38,.079),(ax,.258,-.13+z*.68,.082),
                      (ax,.106,-.291+z,.039),(ax,.075,-.348+z,.055)])
        forms+=fibre([(.083*s,.593,.362,.088),(.142*s,.421,.233,.078),
                      (.178*s,.342,.302,.054),(.188*s,.225,.528-z,.034),
                      (.184*s,.069,.426-z,.025),(.18*s,.043,.321-z,.04)])
        forms+= [ball((.182,.338,.243),(.128*s,.512,.323),turn=(-23,0,0))]
        for j in (-1,0,1):
            forms+=fibre([(ax+.03*j,.07,-.349+z,.027),
                          (ax+.052*j,.059,-.426+z+.02*abs(j),.024)])
            forms+=fibre([(.18*s,.044,.339-z,.03),(.18*s+.031*j,.028,.24-z+.02*abs(j),.021)])
    # Lay raised insertions over the muscle bellies and remesh together.
    base=merge(forms,soft=.021,voxel=.0065,stuff=meat)
    near=surface(base)
    muscles=[base]
    def pull(points,r):
        muscles.append(strand(near,[(s*x,y,z) for x,y,z in points],r,r*.24,lift=.1))
    for s in sides:
        z=.087*s
        for j in range(3):
            pull([(.062+.041*j,.74,-.047),(.132+.043*j,.67,-.147),
                  (.178+.041*j,.527,-.243),(.215+.014*j,.405,-.149)],.024-.002*j)
            pull([(.295,.393,-.063+z*.38),(.342,.266,-.115+z*.67-.035*j),
                  (.298,.13,-.294+z),(.284+.038*(j-1),.092,-.41+z)],.013)
            pull([(.089+.04*j,.686,.397),(.172+.033*j,.54,.32+.039*j),
                  (.204,.42,.21+.052*j),(.195,.35,.249)],.018)
        pull([(.229,.397,.25),(.233,.302,.386-z*.37),(.209,.24,.556-z)],.015)
        pull([(.195,.224,.554-z),(.196,.09,.48-z),(.177,.064,.268-z)],.009)
        for i in range(6):
            u=i*.042
            pull([(.095,.739,-.16+u),(.171,.637,-.11+u),(.186,.517,-.088+u),
                  (.137,.442,-.114+u)],.011+i*.0006)
        pull([(.027,.663,-.299),(.039,.76,-.113),(.036,.677,.141),
              (.044,.722,.364),(.057,.605,.531)],.022)
    body=merge(muscles,voxel=.0046,soft=.008,stuff=meat)
    press(body,[((.13,.49,.148),(-.021,.012,0),(.069,.104,.109),"both"),
                ((.081,.696,.407),(0,.018,.014),(.08,.076,.116),"both"),
                ((0,.714,-.113),(0,-.028,0),(.031,.087,.16))])
    rough_up(body,.0033,.036,seed=42)
    if QUICK:
        # Show the pigment boundaries for the previews.
        body.data.materials.append(hide((.13,.123,.093),scale=.019))
        body.data.materials.append(hide((.292,.268,.235),scale=.019))
        d,m=pigment(np.array([f.center[:] for f in body.data.polygons]))
        body.data.polygons.foreach_set("material_index",np.where(m>.42,1,np.where(d>.76,2,0)).astype(np.int32))
    return body



def bite(s):
    # The fork opens laterally as the hinge rotates. Each cheek fans between
    # the upper jaw and the lower fork and carries a short pleated margin.
    for i in range(9):
        t=i/8
        a=(s*(.122+t*.012),.441,-.386-t*.164)
        b=(s*(.126+t*.071),.317-.048*t,-.405-t*.156)
        mid=(s*(.135+.028*t),.364-.024*t,-.374-t*.126)
        horn([a,mid,b],.024,tip=.018,sides=14,flat=.72,stuff=gums if i==8 else palate)
    bow=[(.01,.433,-.683),(.07,.434,-.657),(.113,.428,-.593),(.13,.432,-.498),(.124,.437,-.423)]
    fork=[(.119,.238,-.703),(.168,.247,-.665),(.194,.267,-.584),(.181,.31,-.503),(.136,.36,-.409)]
    for up,path in [(1,fork),(-1,bow)]:
        NOW["bone"]=("jaw.r" if s>0 else "jaw.l") if up>0 else "head"
        path=[V((s*x,y,z)) for x,y,z in path]
        gum=[hose(path,.021,sides=14)]
        for i in range(13):
            j=i//4
            u=(i%4)*.25
            root=path[j].lerp(path[j+1],u)
            factor=.5+.5*sin(i*10.66+up*4+s*.94)
            long=.029+.037*factor+.037*(i in (1,5,9))
            width=.007+.07*long
            broken=(i==4 and s==up) or (i==8 and s<0)
            if broken:
                long*=.52
            gum.append(ball((width*2.7,.041,width*2.7),root,sides=16))
            line=V((-s*.38 if up==1 else s*.17,up,.11))
            tooth=horn([root,root+line*long*.53+V((s*.006,0,-.01)),
                       root+line*long+V((-s*.008,0,.007))],width,tip=.007 if broken else .0006,
                       sides=12,flat=.82,rings=.19,stuff=enamel if i%4 else ivory)
            matters(tooth,5)
        merge(gum,soft=.0028,voxel=.003,stuff=gums)
    NOW["bone"]="jaw.r" if s>0 else "jaw.l"
    horn([(s*.176,.238,-.619),(s*.166,.27,-.68),(s*.13,.326,-.703),
          (s*.083,.377,-.681)],.024,flat=.73,rings=.24,stuff=ivory)


def jaw(s):
    return merge(fibre([(.102*s,.425,-.37,.082),(.163*s,.323,-.446,.058),
                        (.207*s,.254,-.551,.052),(.173*s,.223,-.659,.037),
                        (.123*s,.228,-.703,.03)]),soft=.014,voxel=.005,stuff=palate)


def head():
    skull=fibre([(0,.487,-.348,.139),(0,.506,-.471,.114),(0,.489,-.586,.073)])
    for s in sides:
        skull+=fibre([(.129*s,.448,-.392,.058),(.129*s,.475,-.534,.045),
                     (.081*s,.464,-.639,.042),(.026*s,.46,-.673,.036)])
        skull+=fibre([(.049*s,.519,-.641,.042),(.083*s,.577,-.541,.048),
                      (.132*s,.556,-.428,.04),(.102*s,.55,-.343,.051)])
        skull+=fibre([(.132*s,.452,-.54,.031),(.168*s,.491,-.446,.028),
                      (.14*s,.514,-.371,.034)])
        for j in range(3):
            skull+=fibre([((.026*j+.021)*s,.513,-.638+.016*j,.01),
                          ((.027*j+.024)*s,.59,-.555+.024*j,.014),
                          ((.033*j+.02)*s,.612,-.411,.02)])
    skull=merge(skull,soft=.009,voxel=.0035,stuff=meat)
    press(skull,[((.138,.52,-.52),(-.029,-.005,.008),(.06,.035,.059),"both"),
                 ((.028,.517,-.658),(0,-.009,.013),(.019,.029,.04),"both"),
                 ((0,.60,-.49),(0,-.018,0),(.026,.052,.106))])
    return matters(rough_up(skull,.002,.014,seed=8),4)


def eye(s):
    at=V((s*.115,.521,-.53))
    out=V((s*.851,.14,-.506)).normalized()
    for r,depth,m in [(.033,0,palate),(.026,.014,socket),(.014,.036,amber),(.009,.041,socket)]:
        eye=ball((2*r,r*.84,2*r),stuff=m)
        art._stand(eye,at+out*depth,out)
        matters(eye,10)
    hose([(s*.107,.539,-.565),(s*.14,.547,-.543),(s*.16,.536,-.49)],.012,stuff=rim)
    horn([(s*.101,.553,-.574),(s*.131,.573,-.524),(s*.149,.569,-.471),
          (s*.172,.581,-.394)],.018,tip=.006,rings=.25,stuff=ivory)
    ball((.02,.033,.027),(s*.049,.499,-.67),turn=(22,-s*12,-s*25),stuff=socket)


def spurs(mesh):
    near=surface(mesh)
    for s in sides:
        for i in range(4):
            u=-.15+.079*i
            branch=[(s*.127,.48,u),(.11*s,.406,u-.038),(.077*s,.379,u-.059)]
            parts=[strand(near,branch,.0034,.0007,lift=.26,stuff=gums),
                   strand(near,[branch[1],(.105*s,.39,u-.084)],.0018,.0003,lift=.33,stuff=gums)]
            for part in parts:
                part["on"]=mesh.name
        for i in range(9):
            z=-.186+.074*i
            origin,out=near((s*(.079+.025*cos(i)),.822,z))
            size=.028+.024*(cos(.78*i)+1)*.5
            way=(out+V((s*.316,.25,1.1))).normalized()
            art._stand(ball((size*.92,size*.49,size),sides=24,stuff=rim),origin,out)
            horn([origin,origin+out*size*.38+way*size*.18,origin+way*size*1.2],
                 size*.36,tip=.005 if (s==1 and i==3) else .001,rings=.32,stuff=ivory)
        for j in (-1,0,1):
            x,z=.18*s+.031*j,.244-.087*s+.02*abs(j)
            horn([(x,.029,z),(x,.028,z-.03),(x+.006*j,.002,z-.047)],
                 .013,flat=.7,rings=.21,stuff=claw)



with asset("nipper",triangles=70000):
    with skin("hide"), bone("soft"):
        hide_mesh=body()
        spurs(hide_mesh)
        for s in sides:
            for j in (-1,0,1):
                x,z=.278*s+j*.052,-.426+.087*s+.02*abs(j)
                horn([(x,.062,z),(x,.069,z-.046),(x-.014*s,.041,z-.083),
                      (x-.025*s,.002,z-.074)],.019,flat=.7,stuff=ivory)
    with skin("split"), bone("head"):
        crown=head()
        for s in sides:
            with bone("jaw.l" if s<0 else "jaw.r"):
                jaw(s)
                bite(s)
                for i in range(4):
                    u=i/3
                    horn([(s*(.195-.018*u),.252+.053*u,-.62+.16*u),
                          (s*(.234-.011*u),.198+.065*u,-.56+.154*u),
                          (s*(.22-.013*u),.212+.073*u,-.503+.143*u)],.014,rings=.2,stuff=ivory)
            eye(s)
            for i in range(3):
                x=.104+.011*i
                z=-.604+.031*i
                hose([(s*x,.425,z),(s*(x+.019),.364,z+.008),
                      (s*(x+.068),.275+i*.012,z-.004)],.0015,stuff=glass((.39,.232,.163)))
            for i in range(6):
                t=i/5
                hose([(s*(.019+.039*t),.426,-.518+.03*t),(s*(.039+.025*t),.38,-.512+.01*t),
                      (s*(.015+.041*t),.319,-.508+.028*t)],.008,stuff=gums)

        ball((.157,.147,.11),(0,.376,-.444),stuff=palate)
        rough_up(ball((.089,.091,.049),(0,.378,-.485),stuff=throat),.004,.03)
        for i in range(3):
            hose([(-.041,.354+i*.021,-.504),(0,.348+i*.024,-.508),
                  (.041,.354+i*.021,-.504)],.003,stuff=palate)
        for i in range(7):
            z=-.48-.021*i
            hose([(-.105,.425,z),(0,.411-.01*cos(i),z-.014),(.105,.425,z)],.008,stuff=gums)
        horn([(0,.41,-.334),(0,.295,-.442),(0,.229,-.567),
              (.021,.244,-.651)],.081,tip=.012,flat=.48,stuff=palate)

        for s in sides:
            horn([(.012*s,.239,-.586),(.027*s,.233,-.64),(.056*s,.262,-.693),
                  (.061*s,.29,-.705)],.016,tip=.002,stuff=gums)
    consolidate()
    # Match the reach of the extended pose, including tooth and heel tips.
    for part in art._all():
        art._settle(part)
    low=min(v.co.y for part in art._all() for v in part.data.vertices)
    high=max(v.co.y for part in art._all() for v in part.data.vertices)
    zs=[v.co.z for part in art._all() for v in part.data.vertices]
    scale=Matrix.Diagonal((1,.8/(high-low),1.3/(max(zs)-min(zs)),1)) @ Matrix.Translation((0,-low,0))
    for part in art._all():
        part.data.transform(scale)
    art.BONES[:]=[(name,parent,tuple(scale@V(at))) for name,parent,at in art.BONES]
