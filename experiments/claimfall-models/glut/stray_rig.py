"""Kinematics in the accepted Nipper's bind frame. Keep its two travelling takes."""
import numpy as np
from scipy.spatial.transform import Rotation
from graft import bones,rot,V,at,move,mix,tau,unit
from numpy import cos,sin

flip=np.diag([-1.,1.,-1.,1.])

def frame(name,i,n):
    f=i/n
    w=f*tau
    idle=name=='idle'
    scratch=mix(f,.14,.34)*mix(f,.854,.673) if idle else 0
    rub=sin(11*w)*scratch
    fall=mix(f,.115,.78) if name=='fall' else 0
    curl=mix(f,.11,.45)*mix(f,.824,.49) if name=='fall' else 0
    hit=name=='attack'
    brace=mix(f,0,.19)*mix(f,1,.64) if hit else 0
    drop=-.015*brace-.243*fall-.014*scratch
    m={k:np.eye(4) for k in bones}
    m['pelvis']=at('pelvis',rot(.016*sin(w)+.058*scratch,0,-.146*scratch-.69*fall),V([-.051*scratch-.045*fall,drop,-.049*brace]))
    m['thorax']=at('thorax',rot(-.146*brace-.14*fall,.025*sin(w)-.309*scratch,-.35*fall),parent=m['pelvis'])
    m['neck']=at('neck',rot(-.061*brace+.145*scratch,-.217*scratch,.19*scratch),parent=m['thorax'])
    m['head']=at('head',rot(.049*cos(w*2)+.067*scratch+.086*rub,.076*sin(w)-.425*scratch,-.18*scratch+.056*rub),parent=m['neck'])
    for j in range(5):
        k='tail'+str(j)
        m[k]=at(k,rot(-.08*sin(2*w-.47*j)-.09*fall,.118*cos(w-j*.72)+.103*curl),parent=m['pelvis' if j==0 else 'tail'+str(j-1)])
    for s,end in [(-1,'.l'),(1,'.r')]:
        m['jaw'+end]=at('jaw.l',rot(-.041-.033*sin(3*w)-.206*brace-.086*fall),parent=m['head'])
        lift='lift'+end
        hook='hook'+end
        tip='knife'+end
        beat=(.49 if s<0 else .736)
        draw=mix(f,0,beat-.236)*mix(f,beat,beat-.211) if hit else 0
        bite=mix(f,beat-.23,beat)*mix(f,1,beat+.04) if hit else 0
        m[lift]=at(lift,rot(.044*cos(w+s)-.357*bite+.155*draw+.74*fall,0,s*.15*scratch),parent=m['thorax'])
        m[hook]=at(hook,rot(.051*cos(2*w+s)+.325*draw-(.165 if s<0 else .636)*bite+.21*fall,s*.12*bite),parent=m[lift])
        m[tip]=at(tip,rot(.105*draw+.112*bite),parent=m[hook])
        # Toe controls are children of the stage. Move the knee around the
        # planted point, then let one hind leg swing up to the collar.
        for front,chain in [(True,['upper','fore','wrist','palm']),(False,['femur','tibia','heel','pastern','pad'])]:
            a,b,c,*rest=[part+end for part in chain]
            hip=move(bones[a],m['thorax' if front else 'pelvis'])
            ankle=bones[c].copy()
            reach=scratch if not front and s==1 else 0
            goal=move(V([.181,.382,-.418]),m['neck'])
            # The bent hock puts the tip of the longest toe against the band.
            endrot=rot(.647*reach,.381*reach,-.15*reach)
            claw=V([.255,.041,.127])
            towards=goal-endrot@(claw-bones[c])+V([.03,.049*rub,0])
            ankle+=(towards-ankle)*reach
            ankle[0]+=.177*sin(np.pi*reach)
            ankle[1]+=.207*sin(np.pi*reach)
            if fall:
                ankle[0]+=s*.178*fall
                ankle[2]+=(-.125 if front else .121)*fall
                ankle[1]+=fall*(.052 if front else -.031)
                endrot=rot(.28*fall,0,s*.393*fall)
            ab,bc=bones[b]-bones[a],bones[c]-bones[b]
            line=ankle-hip
            norm=np.linalg.norm(line)
            direction=unit(line)
            height=(ab@ab-bc@bc+norm**2)/(2*norm)
            pole=V([s*(.33+reach*.72),.29*reach,1. if front else -1.])
            knee=hip+height*direction+unit(pole-direction*(pole@direction))*np.sqrt(max(.0001,ab@ab-height**2))
            for key,base,source,target in [(a,hip,ab,knee-hip),(b,knee,bc,ankle-knee)]:
                q=Rotation.align_vectors(target,source)[0]
                m[key]=at(key,q.as_matrix(),base-bones[key])
            m[c]=at(c,endrot,ankle-bones[c])
            for k in rest:m[k]=m[c]
    return m

def rig(model):
    data=model.data
    nodes=data['nodes']
    skin=data['skins'][0]
    ids=skin['joints']
    inv=model.array(skin['inverseBindMatrices']).reshape(-1,4,4).copy()
    bind={i:np.linalg.inv(q.T) for i,q in zip(ids,inv)}
    parents={c:i for i in ids for c in nodes[i].get('children',[])}
    for i in ids:bones[nodes[i]['name']]=(flip@bind[i])[:3,3]
    for name,n in [('idle',108),('attack',14),('fall',42)]:
        poses=[frame(name,i,n) for i in range(n+1)]
        absolute={i:flip@V([p[nodes[i]['name']] for p in poses])@flip@bind[i] for i in ids}
        samplers,channels=[],[]
        times=model.channel(np.arange(n+1)/30,'SCALAR')
        for i in ids:
            m=absolute[i]
            if i in parents:m=np.linalg.inv(absolute[parents[i]])@m
            q=Rotation.from_matrix(m[:,:3,:3]).as_quat()
            for j in range(1,len(q)):
                if q[j]@q[j-1]<0:q[j]*=-1
            for prop,val,kind in [('rotation',q,'VEC4'),('translation',m[:,:3,3],'VEC3')]:
                channels.append(dict(sampler=len(samplers),target=dict(node=i,path=prop)))
                samplers.append(dict(input=times,output=model.channel(val,kind)))
        data['animations'].append(dict(name=name,samplers=samplers,channels=channels))
    data['animations'].insert(0,data['animations'].pop(2))
