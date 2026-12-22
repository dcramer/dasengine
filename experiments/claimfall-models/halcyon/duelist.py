"""Halcyon duelist. Curves run up from the toes, along the ribs, over the crown."""
import sys,json
from pathlib import Path
sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
import form
from form import *
from finery import *

def trunk():
    bone('stage',None,(0,44,0))
    bone('base','stage',(0,0,0))
    bone('hips','base',(0,1090,0))
    bone('spine','hips',(0,1250,12))
    b=bone('chest','spine',(0,1450,0))
    bone('neck',b,(0,1780,-30))
    bone('head','neck',(0,1930,-95))
    sweep('corset','spine','suit',[(0,959,21,4,4),(0,1020,18,163,122),(0,1110,19,196,141),
        (0,1240,28,147,117),(0,1330,18,133,107),(0,1470,0,191,145),(0,1600,-4,278,180),
        (0,1710,-9,310,176),(0,1795,0,228,119),(0,1840,10,4,4)],axis=Y,res=(52,42))
    line('neck','neck','skin',[(0,1720,0,129),(0,1820,-30,108),(0,1940,-102,81),(0,2000,-110,64)],90)
    glass=sweep('looking glass',b,'mirror',[(0,1405,-162,1,1),(0,1460,-185,110,34),(0,1540,-196,251,56),
        (0,1640,-195,320,78),(0,1733,-170,296,59),(0,1786,-148,210,30),(0,1810,-123,1,1)],
        axis=Y,bow=.47,lip=15,res=(76,42))
    if not grey:
        gorget()
        relief(glass)
        path=[(.38,.85,.4),(.411,.76,3.2),(.46,.712,2),(.48,.65,2.7),(.53,.58,3.7),(.55,.57,2.1),(.62,.41,1.3),(.68,.365,.4)]
        chase(glass,'flute',[(t,u,w*1.8) for t,u,w in path],res=(14,48))
        chase(glass,'scar',path,offset=4.6,res=(14,48))
        jewel('pride',b,(0,1596,-267),Y,F,62,136,'side')
        jewel('keystone',b,(0,1628,237),Y,-F,68,161)
        jewel('clasp','hips',(0,1114,-198),Y,F,41,103)
    sweep('mantle',b,'brass',[(0,1370,130,1,1),(0,1510,159,215,45),(0,1670,173,301,73),
        (0,1760,147,272,57),(0,1842,101,6,3)],front=-F,axis=Y,bow=.43,lip=16,res=(56,32))
    for i in range(3):
        y=1208+i*89
        z=-110-i*16
        w=142+i*19
        sweep('lamella','spine','brass',[(0,y,z,2,2),(0,y+42,z-19,w*.58,25),
            (0,y+84,z-13,w,28),(0,y+132,z+10,w*.79,14),(0,y+148,z+29,4,2)],
            axis=Y,bow=.63,lip=9,res=(44,18))
    sweep('vow','hips','brass',[(0,971,-156,2,1),(0,1080,-175,81,27),(0,1160,-151,119,36),
        (0,1228,-113,68,22),(0,1250,-97,3,2)],axis=Y,bow=.52,lip=12)
    sash=sweep('train','sash0','cloth',[(-41,337,-267,80,6),(-2,493,-286,98,8),
        (6,680,-269,94,11),(-22,872,-220,75,12),(0,1100,-161,70,12)],axis=Y,detail=train,res=(68,48))
    if not grey: trophies(sash)

def portrait():
    b='head'
    sweep('visage',b,'face',[(0,1880,-190,1,1),(0,1900,-175,37,52),(0,1950,-147,68,89),
        (0,1995,-143,90,103),(0,2050,-124,100,109),(0,2114,-103,88,92),
        (0,2160,-82,58,59),(0,2170,-70,1,1)],axis=Y,detail=brow,res=(116,84))
    crown=sweep('diadem',b,'brass',[(0,2030,-252,1,1),(0,2080,-202,86,36),(0,2130,-126,113,53),
        (0,2145,-19,93,43),(0,2148,101,61,32),(0,2134,201,32,19),(0,2112,259,1,1)],
        front=Y,bow=.53,lip=10,res=(56,38))

    if not grey:
        chase(crown,'stone',[(.06,0,2),(.26,0,18),(.52,0,20),(.77,0,9),(.97,0,1)],offset=-8,res=(24,40))
        jewel('meridian',b,(0,2067,-247),(0,1,.5),F,17,44)
def shoulder(s):
    b='chest'
    vault=sweep('vault',b,'brass',[(137,1640,-213,17,23),(202,1776,-219,66,48),
        (209,1935,-151,54,40),(258,2050,-58,49,38),(329,2079,63,43,37),
        (352,2011,163,36,31),(296,1820,206,52,48),(232,1653,144,24,24)],
        front=X,bow=.18,lip=9,res=(44,48))
    if not grey: bridle(vault)
    dome=sweep('pauldron',b,'brass',[(337,1540,-12,2,2),(405,1592,0,161,91),
        (420,1680,2,219,150),(388,1798,14,213,160),(356,1880,33,163,131),
        (332,1925,76,4,4)],front=X,axis=Y,bow=.19,lip=17,res=(60,34))
    field(dome,.10,.99,1.73,'standard')
    if not grey:
        sweep('eave',b,'brass',[(350,1544,17,3,2),(473,1577,12,190,41),
              (537,1613,4,205,44),(586,1657,6,116,32),(615,1727,50,2,1)],
              front=X,axis=Y,bow=.45,lip=11,res=(42,25))

def field(o,start,end,span,name):
    # The panel and its seating follow the same turns, even over a double curvature.
    for mat,scale,h in [('frame',1,11),('onyx',.963,14),('side',.92,19)]:
        if grey and mat!='side': continue
        n,m=48,32
        count=24 if grey else n*4
        t=np.linspace(0,1,17 if grey else m*4+1)[:,None]
        a=np.arange(-count//2,count//2)[None,:]*(2*pi/count)
        w=np.maximum(.012,sin(pi*t))**.54
        u=span*w*sin(a)*scale
        v=(start+end)/2+(t-.5)*(end-start)*scale
        # Bilinear interpolation of the host, raised along the local normal.
        data=o.data
        rows,cols,*_=o['grid']
        def read(key):
            p=np.empty(len(data.vertices)*3,'f')
            data.vertices.foreach_get(key,p)
            p=p.reshape(rows,cols,3)*[o['sign'],1,1]
            i,j=v*(rows-1),cols*(.5+u/(2*pi))
            r,c=i.astype(int),j.astype(int)
            def at(k):
                return p[k,c]*(1-j%1)[...,None]+p[k,c+1]*(j%1)[...,None]
            return at(r)*(1-i%1)[...,None]+at(r+1)*(i%1)[...,None]
        d=h-7+cos(a)*w*(12 if mat=='side' else 8)
        pts=read('co')*1000+read('normal')*d[...,None]
        piece=grid(name,o['bone'],mat,pts,n,m)
        if mat=='side' and not grey: panel_border(piece)

def arm(s):
    suffix='.r' if s>0 else '.l'
    shoulder=V([353,1720,0])
    elbow=V([510,1404,48])
    wrist=V([628,1160,-213])
    b=bone('arm'+suffix,'chest',shoulder)
    line('deltoid',b,'suit',[shoulder,(410,1580,41,118),(467,1500,40,113),(*elbow,84)],95)
    f=bone('fore'+suffix,b,elbow)
    line('cubit',f,'suit',[(*elbow,81),(561,1320,-52,103),(*wrist,64)],81)
    sweep('cannon',f,'brass',[(521,1516,72,3,2),(558,1430,28,131,110),
        (612,1340,-62,154,136),(658,1230,-187,117,107),(681,1151,-240,71,60),(671,1124,-249,2,2)],
        front=(1,0,0),lip=15,res=(52,28))
    hand=bone('hand'+suffix,f,wrist)
    if not grey:
        sleeves(b,f,elbow,wrist)
        fingers(hand,wrist,suffix)
    lens('mitt',hand,'skin',(637,1092,-274),(81,117,62),(.08,-1,-1),X)
    pos=V([773,1172,-252])
    d=unit(V([.52,-.64,-.68]))
    line('torch',f,'frame',[pos-d*190,pos-d*60,pos],64,front=X)
    blade=bone('blade'+suffix,f,pos)
    if not grey:
        emitter(f,pos,d)
        flame(blade,pos,d)
    sweep('flame',blade,'blade',[(*(pos+d*i),r,r*.45) for i,r in [(0,31),(92,53),(427,38),(823,17),(991,.2)]],
          front=(1,0,.6),res=(24,25))

def leg(s):
    suffix='.r' if s>0 else '.l'
    hip=V([125,1090,22])
    knee=V([238,685,-152-s*100])
    hock=V([291,379,128-s*123])
    ankle=V([319,117,-5-s*137])
    b=bone('thigh'+suffix,'hips',hip)
    c=bone('shin'+suffix,b,knee)
    e=bone('heel'+suffix,c,hock)
    foot=bone('foot'+suffix,e,ankle)
    line('haunch',b,'suit',[(*hip,119),(*(hip*.66+knee*.34),146),(*(hip*.35+knee*.65),118),(*knee,82)],115)
    thigh=sweep('cuisse',b,'brass',[(210,748,knee[2]+31,3,3),(235,844,-128-s*75,133,108),
        (209,994,-81-s*35,166,133),(184,1098,-40,142,113),(242,1199,0,79,68),(293,1272,35,1,1)],
        axis=Y,front=(.8,0,-1),lip=14,res=(48,34))
    field(thigh,.08,.945,1.29,'pennant')
    if not grey: footwear(c,e,foot,knee,hock,ankle,s)
    if not grey: greave_detail(c,ankle,hock,knee)
    line('calf',c,'suit',[(*hock,82),(*(knee*.54+hock*.46),109),(*knee,91)],90)
    sweep('poleyn',c,'brass',[(x+238,y,knee[2]+z,w,h) for x,y,z,w,h in [
        (17,527,0,2,1),(9,617,-69,103,64),(0,698,-89,139,86),(0,782,-81,96,59),
        (0,862,-68,1,1)]],axis=Y,lip=12,res=(44,28))
    line('pastern',e,'suit',[(*ankle,55),(*hock,49)],79)
    sweep('greave',e,'brass',[(*ankle,109,99),(*(ankle*.79+hock*.21),124,109),
        (*(ankle*.36+hock*.64),86,99),(*hock,98,90),(*(hock+[0,101,76]),1,1)],axis=Y,lip=12,res=(44,24))
    lens('instep',foot,'flute',ankle+[0,-23,-33],(134,92,145))
    for i in (-1,1):
        toe=bone(('inner' if i<0 else 'outer')+suffix,foot,ankle+[57*i,-56,-91])
        talon=sweep('toe',toe,'brass',[(319+i*x,y,ankle[2]+z,w,h) for x,y,z,w,h in [
            (104,17,-326,1,1),(90,41,-266,46,38),(79,60,-205,70,60),(63,66,-137,69,63),
            (48,62,-71,46,49),(44,58,-48,1,1)]],axis=-F,front=Y,lip=8,res=(36,24))
        if not grey:
            for k in (-1,1):
                chase(talon,'flute',[(.18,.26*k,.2),(.34,.64*k,3),(.43,1.08*k,5),
                     (.47,1.51*k,6),(.55,1.89*k,4),(.63,2.26*k,1)],res=(12,22))
                chase(talon,'frame',[(.19,.21*k,.2),(.36,.55*k,2),(.45,.99*k,4),
                     (.5,1.39*k,4),(.58,1.88*k,4),(.66,2.22*k,1)],offset=2,res=(12,22))

def make():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.scene.render.threads_mode='FIXED'
    bpy.context.scene.render.threads=6
    trunk()
    portrait()
    for s in (1,-1):
        form.side=s
        if not grey:
            mask()
            orbit()
            fauld(s)
        shoulder(s)
        arm(s)
        leg(s)
    for o in objects:
        o.data.transform(art.ACROSS)
    bpy.context.scene['skeleton']=json.dumps(rig)
    print('Master',len(objects),'pieces',len(rig),'bones',sum(len(o.data.loop_triangles) for o in objects),'triangles')
    bpy.context.preferences.filepaths.save_version=0
    bpy.ops.wm.save_as_mainfile(filepath=str(out/'grey.blend' if grey else master),compress=True)

make()
