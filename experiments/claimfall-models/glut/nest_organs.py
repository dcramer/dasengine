"""Optical depth of vascular tissue and physical organ folds."""
from nest import np, sin, cos, tau, ramp, samples, Y, X, Z, patch, stroke, spline, unit

lit = ("bladder","heart","egg","roe")

def vessels(seed):
    # Grow each tree from an attachment. UVs wrap around the sac.
    rng=np.random.default_rng(seed)
    def branch(p,d,steps,r,depth):
        for i in range(steps):
            turn=rng.uniform(-0.39,0.39)
            d=d*cos(turn)+np.array([-d[1],d[0]])*sin(turn)
            q=p+d*rng.uniform(.71,1.21)
            yield p,q,r*(1-.73*i/steps)
            if depth and i%4==2:
                k=1 if rng.random()>.5 else -1
                yield from branch(q,.49*d+k*.55*np.array([-d[1],d[0]]),steps//2,r*.44,depth-1)
            p=q
    for i in range(11):
        direction=1 if i%2 else -1
        start=[(i+.3)/11,.28 if direction==1 else .96]
        yield from branch(np.array(start),np.array([rng.uniform(-.011,.011),.022*direction]),
                          rng.integers(14,29),rng.uniform(.003,.009),2)


def tree_map(seed):
    depth=np.zeros((1024,1024),np.float32)
    for p,q,r in vessels(seed):
        p=p*1024
        d=q*1024-p
        radius=1024*r
        lo=np.floor(p+np.minimum(d,0)-4*radius-4).astype(int)
        hi=np.ceil(p+np.maximum(d,0)+4*radius+4).astype(int)
        if lo[1]>=1024 or hi[1]<=0:
            continue
        j,i=np.mgrid[max(0,lo[1]):max(0,min(1024,hi[1])),lo[0]:hi[0]]
        x,y=i-p[0],j-p[1]
        f=((x*d[0]+y*d[1])/(d@d)).clip(0,1)
        dist=(x-d[0]*f)**2+(y-d[1]*f)**2
        value=.64*np.exp(-dist/(radius**2+2))+.36*np.exp(-dist/(6*radius**2+9))
        depth[j,i%1024]=np.maximum(depth[j,i%1024],value*min(radius*.48,1))
    return depth.ravel()


def shell(key, u,v,c,g,s,d):
    # Attenuate the light through the vascular layer and the curled brood
    # deeper inside. The halo spreads farther than the vessel relief.
    egg=key in ("egg","roe")
    heart=key=="heart"
    branches=tree_map(971+lit.index(key)*113)
    warp=sin(4*u+2*c+v*2)+.5*cos(7*u-v*3+g)
    rim=sin(v*.5)**1.3
    window=ramp(rim+.064*warp+.09*c,.46,.89)
    cap=1-.81*branches
    streak=sin(12*u+1.6*sin(2*v)+.56*warp+1.6*c+.16*g)
    bumps=ramp(g+.31*s,.21,.48)
    cleft=np.exp(-9*(streak+.89)**2)*(1-window*.87)
    wet=ramp(c+.45*g,-.16,.24)
    height=.31*g+.15*s+.045*d+1.56*branches+1.1*bumps-.69*cleft
    rough=.31-.11*wet-.064*branches+.035*g
    translucency=window*(.73+.33*c+.12*g-.23*cleft)*cap
    if egg:
        x=cos(u)*(.84+.16*rim)+.053*c
        if key=="roe":
            x=-x
        y=(v/tau-.685)*4.5+.04*g
        def mass(a,b,w,h):
            return ramp(((x-a)/w)**2+((y-b)/h)**2,2.16,.34)
        shade=mass(-.16,.18,.34,.23)
        for i in range(12):
            a=1.34-i*.36
            w=.183-.008*i
            shade=np.maximum(shade,mass(.405*cos(a),.365*sin(a)-.146,w,w*.95))
        for k in range(3):
            shade=np.maximum(shade,mass(.175-k*.047,-.055-k*.096,.122,.035))
        shade=np.maximum(shade,mass(-.407,.014,.072,.146))
        translucency*=1-.915*shade
    hot,cool=(([1,.49,.115],[.40,.096,.039]) if egg else
              ([.99,.094,.026],[.19,.012,.017]) if heart else ([.91,.125,.126],[.31,.033,.054]))
    albedo=np.array(cool)*((.61+.42*rim+.3*c+.28*g+.1*s+.09*d)*cap)[:,None]
    albedo+=np.array(hot)*translucency[:,None]*.58
    albedo+=np.array([.25,.031,.078])*branches[:,None]*.22
    light=np.array(hot)*translucency[:,None]**1.53*(.98 if egg else .72 if heart else .59)
    return albedo,light,height,rough


def egg(c,h,index):
    t=samples(52)[:,None]
    v=samples(53)[None,:]*tau
    r=sin(np.pi*t)**.57*(1.04-.24*(t-.5))
    fluting=cos(9*v+4*t+1.44*sin(3*v-8*t))+.36*sin(21*v+7*t)
    r=r*(1+.023*cos(v*3+t*4)+.048*fluting*(1-sin(np.pi*t)**2)+.006*sin(7*v+31*t))
    angle=v+.28*cos(index*3)
    p=c+Y*((2*t-1)*h)[:,:,None]+X*(.42*r*cos(angle))[:,:,None]-Z*(.4*r*sin(angle))[:,:,None]
    patch("brood","egg" if index%2 else "roe",p,"base")
    # Thickened membrane at the pole unravels into surface cords.
    for j in range(6):
        rows=[]
        for k,u in enumerate(np.linspace(.995,.78+.054*sin(j*5),8)):
            point=p[int(round(u*(len(p)-1))),int((j+.13*k)*.15*(p.shape[1]-1))]
            w=.013*sin(k*np.pi/7)
            rows.append((*point,w,w*.88))
        stroke("chalaza","nerve",rows,14,8,"base",axis=X)


def pump():
    # A heavy hanging ventricle and branching arteries. Drive every attachment
    # with the same deformation as the underlying flesh.
    for side in [-1,1]:
        stroke("atrium","heart",[(side*x,y,z,w,h) for x,y,z,w,h in [
            (.17,.61,6.85,.04,.04),(.44,1.15,6.72,.73,.91),(.81,2.33,6.64,1.25,1.48),
            (.91,3.37+side*.32,6.79,1.43,1.57),(.86,4.21+side*.29,6.97,1.18,1.24),
            (.61,4.83,7.34,.51,.62),(.79,5.25,7.74,0,0)]],62,54,"pump",True,X)
        for i in range(3):
            stroke("aorta",["gut","cord","lip"][i],[(side*x,y,z+i*.29,w,w*.89) for x,y,z,w in [
                (.11,2.11,6.66,.13),(.77,3.21,6.43,.36),(1.19,4.46,6.57,.54),
                (1.49+i*.41,4.83,6.18,.41),(2.4+i*.52,5.22,6.49,.31),(4.7,5.31,6.17,.16)]],
                37,18,"pump",False,Z,"fold")
        for i in range(4):
            y=1.38+i*.68+.24*side
            stroke("coronary","gut" if i%2 else "lip",[(side*x,y+d,z,w,w*.85) for x,d,z,w in [
                (.06,-.21,6.25,.06),(.49,-.14,5.26+.15*(y-3)**2,.15),
                (.92,.19,5.14+.12*(y-3)**2,.089),(1.57,.31,5.39+.15*(y-3)**2,.117),
                (1.95,.52,5.74+.18*(y-3)**2,.088),(2.16,.89,6.56,.23),(1.44,1.23,7.33,0)]],
                27,12,"pump",False,Y)
    stroke("septum","gut",[(x,y,z,w,w*.94) for x,y,z,w in [
        (-.48,.48,6.91,.06),(-.31,.88,6.05,.34),(-.18,1.87,5.59,.31),(.02,2.65,5.48,.24),
        (-.09,3.61,5.43,.21),(.24,4.36,5.89,.42),(.01,5.07,6.18,.48),(-.63,6.28,6.35,.31)]],
        51,23,"pump",False,X,"fold")

