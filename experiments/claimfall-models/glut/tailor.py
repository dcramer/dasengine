"""Cloth lofts, bent rolls, quilting and a grid-preserving costume exporter."""
import json
from pathlib import Path
from collections import defaultdict
import numpy as np
from numpy import sin, cos, pi
from scipy.interpolate import CubicSpline
from scipy.spatial.transform import Rotation
from glb import Model
from haberdashery import stock, tint

target=Path("target/glut/pantomime")
X,Y,Z=np.eye(3)
V=np.asarray
tau=pi*2
rng=np.random.default_rng(127)
parts=[]
bones={"stage":X*0,"anchor":-Y*2}
density=3
flip=V([-1,1,-1])
def unit(a):
    return a/np.maximum(np.linalg.norm(a,axis=-1,keepdims=True),1e-10)

def steps(n):
    return np.linspace(0,1,density*n+1)

def mix(t,a=0,b=1):
    h=np.clip((t-a)/(b-a),0,1)
    return h*h*(3-2*h)

def smooth(rows,u):
    return CubicSpline(np.linspace(0,1,len(rows)),rows,bc_type='natural')(u)

def pivot(name,at):
    bones[name]=V(at)*1.
    return name

def cloth(b,k,p,uv=None,loop=True):
    assert b in bones and np.isfinite(p).all(),(b,k)
    if uv is None:
        a=np.linalg.norm(np.diff(p,axis=0),axis=-1).sum(0).mean()/stock[k][1]
        c=np.linalg.norm(np.diff(p,axis=1),axis=-1).sum(1).max()/stock[k][1]
        uv=(max(1,round(c)) if loop else c,a)
    if b.startswith('shoe'):
        p[:,:,1]=np.maximum(0,p[:,:,1]-.009)
    parts.append((b,k,p.astype('f'),uv,loop))
    return p

def power(x,a):
    return np.sign(x)*abs(x)**a

def loft(b,k,rows,n=16,m=18,axis=X,pow=1,crush=0,pleats=0):
    t=steps(n)
    q=smooth(rows,t)
    d=unit(np.gradient(q[:,:3],axis=0))
    y=unit(np.cross(d,axis))
    x=np.cross(y,d)
    v=steps(m)[None,:]*tau
    u=t[:,None]
    wob=1+crush*(.43*cos(7*v+8*u)+.69*sin(24*u+sin(v*3+1))+.42*sin(46*u+4*v)+.7*cos(4*v-5*u))
    if pleats:wob+=.059*np.cos(pleats*v)
    p=q[:,None,:3]+(wob*power(cos(v),pow)*q[:,3:4].clip(.00015))[:,:,None]*x[:,None]+(wob*power(sin(v),pow)*q[:,4:5].clip(.00015))[:,:,None]*y[:,None]
    return cloth(b,k,p)

def cord(b,k,pts,r,n=8,m=7,axis=None,crush=.02):
    pts=V(pts)
    if axis is None:
        d=unit(np.diff(pts,axis=0))
        axis=np.eye(3)[np.argmin(abs(d).max(0))]
    return loft(b,k,[(*p,w,w) for p,w in zip(pts,np.broadcast_to(r,len(pts)))],n,m,axis,crush=crush)

def oval(b,k,c,r,n=14,m=22,pow=1,crush=0,basis=None):
    u=steps(n)[:,None]*pi
    v=steps(m)[None,:]*tau
    p=np.stack(np.broadcast_arrays(power(cos(v)*sin(u),pow),power(sin(v)*sin(u),pow),-power(cos(u),pow)),-1)*r
    p*=1+crush*(sin(15*u+v*3)+.6*cos(v*5-u*4))[:,:,None]
    return cloth(b,k,c+(p if basis is None else p@V(basis)))

def ring(b,k,c,a,h,r,n=32,m=7):
    t=steps(n)[:,None]*tau
    v=steps(m)[None,:]*tau
    d=cos(t)*a+sin(t)*h
    # rows run along the hoop
    p=c+d[:,None]+r*(cos(v)[:,:,None]*unit(d)[:,None]-sin(v)[:,:,None]*unit(np.cross(a,h)))
    return cloth(b,k,p)

def rot(x=0,y=0,z=0):
    return Rotation.from_euler("xyz",[x,y,z]).as_matrix()
def at(b,r=None,t=0,parent=None):
    r=np.eye(3) if r is None else r
    m=np.eye(4)
    m[:3,:3]=r
    m[:3,3]=bones[b]-r@bones[b]+t
    return m if parent is None else parent@m
def move(p,m):
    return m[:3,:3]@p+m[:3,3]

def rig(model,takes,pose):
    data=model.data
    P=V(list(bones.values()))*flip
    data["nodes"]+=[dict(name=k,translation=p.tolist()) for k,p in zip(bones,P)]
    ids=list(range(1,len(bones)+1))
    data["nodes"][1]["children"]=ids[1:]
    data["nodes"][0]["skin"]=0
    data["scenes"][0]["nodes"].append(1)
    inv=np.tile(np.eye(4),(len(ids),1,1))
    inv[:,3,:3]=-P
    data["skins"]=[dict(joints=ids,inverseBindMatrices=model.channel(inv,"MAT4"))]
    data["animations"]=[]
    for take,n,speed in takes:
        times=model.channel(np.arange(n+1)/30,"SCALAR")
        frames=[pose(take,i,n,speed) for i in range(n+1)]
        samplers,channels=[],[]
        def add(j,key,v):
            channels.append(dict(sampler=len(samplers),target=dict(node=j+1,path=key)))
            samplers.append(dict(input=times,output=model.channel(v,"VEC3" if key=='translation' else 'VEC4')))
        add(0,"translation",np.outer(np.arange(n+1)/30,Z*speed))
        for j,b in enumerate(bones):
            if j<2:continue
            ms=V([frame[b] for frame in frames])
            add(j,"translation",(ms[:,:3,:3]@bones[b]+ms[:,:3,3])*flip)
            q=Rotation.from_matrix(ms[:,:3,:3]*flip[None,None,:]*flip[None,:,None]).as_quat()
            for i in range(1,len(q)):
                if q[i]@q[i-1]<0:q[i]*=-1
            add(j,"rotation",q)
        data["animations"].append(dict(name=take,channels=channels,samplers=samplers))

def material(model,k):
    data=model.data
    maps=[]
    for i in range(3):
        maps.append(dict(index=len(data["textures"])))
        data["textures"].append(dict(source=len(data["images"])))
        data["images"].append(dict(bufferView=model.view((target/'cloth'/f'{k}{i}.png').read_bytes()),mimeType="image/png"))
    return dict(name=k,pbrMetallicRoughness=dict(baseColorTexture=maps[0],metallicRoughnessTexture=maps[2]),normalTexture=maps[1],extras={} if k in tint else dict(keeps=1))

def save(takes,pose,budget):
    model=Model.__new__(Model)
    model.binary=bytearray()
    prim=[]
    data=model.data=dict(asset=dict(version="2.0"),buffers=[{}],bufferViews=[],accessors=[],nodes=[dict(mesh=0,name='pantomime')],meshes=[dict(primitives=prim)],scenes=[dict(nodes=[0])],scene=0,materials=[],images=[],textures=[])
    rig(model,takes,pose)
    total=sum(2*(p.shape[0]-1)*(p.shape[1]-1) for b,k,p,uv,loop in parts)
    meta=[]
    groups=defaultdict(list)
    rate=min(1,(budget/total)**.5)
    with (target/"grids.bin").open("wb") as f:
        for b,k,p,uv,loop in parts:
            a,c=p.shape[:2]
            meta.append((b,k,a,c,uv,loop))
            p.tofile(f)
            i,j=max(2,round((a-1)*rate)),max(5,round((c-1)*rate))
            p=p[np.linspace(0,a-1,i+1).round().astype(int)][:,np.linspace(0,c-1,j+1).round().astype(int)]
            du,dv=np.gradient(p,axis=(0,1))
            n=np.cross(dv,du)
            if loop:n[:,0]=n[:,-1]=n[:,0]+n[:,-1]
            for end,near in [(0,1),(-1,-2)]:
                if np.ptp(p[end],axis=0).max()<.001:n[end]=n[near].mean(0)
            n=unit(n)
            n[np.linalg.norm(n,axis=2)<.1]=Y
            q=np.arange((i+1)*(j+1)).reshape(i+1,j+1)[:-1,:-1].ravel()[:,None]
            tri=(q+[0,1,j+2,j+2,j+1,0]).reshape(-1,3)
            if k=="label" or (k=="sock" and not loop):
                n=-n
                tri=tri[:,::-1]
            p=p.reshape(-1,3)
            v=p[tri]
            tri=tri[np.linalg.norm(np.cross(v[:,1]-v[:,0],v[:,2]-v[:,0]),axis=1)>1e-8]
            st=np.indices((i+1,j+1))[::-1].reshape(2,-1).T/[j,i]*uv
            joints=np.zeros((len(p),4),'u1')
            joints[:,0]=list(bones).index(b)
            weights=np.zeros_like(joints,'f')
            weights[:,0]=1
            groups[k].append((p*flip,n.reshape(-1,3)*flip,st,joints,weights,tri))
    (target/'grids.json').write_text(json.dumps(dict(parts=meta,bones={k:p.tolist() for k,p in bones.items()},palette={k:stock[k][0] for k in groups})))
    def put(x,t,c=5126):
        key=dict(bufferView=model.view(x.astype({5126:'<f4',5121:'u1',5125:'<u4'}[c]).tobytes()),componentType=c,count=len(x),type=t)
        if t=='VEC3':key.update(min=x.min(0).tolist(),max=x.max(0).tolist())
        data['accessors'].append(key)
        return len(data['accessors'])-1
    count=0
    for k,group in groups.items():
        p,n,st,j,w=[np.vstack(q) for q in list(zip(*group))[:5]]
        offsets=np.cumsum([0]+[len(q[0]) for q in group])
        faces=np.vstack([q[-1]+o for q,o in zip(group,offsets)])
        count+=len(faces)
        attrs=dict(POSITION=put(p,'VEC3'),NORMAL=put(n,'VEC3'),TEXCOORD_0=put(st,'VEC2'),JOINTS_0=put(j,'VEC4',5121),WEIGHTS_0=put(w,'VEC4'))
        prim.append(dict(attributes=attrs,indices=put(faces.ravel(),'SCALAR',5125),material=len(data['materials'])))
        data['materials'].append(material(model,k))
    model.save(target.with_suffix('.glb'))
    print(total,'sculpt triangles',len(parts),'pieces',count,'shipped triangles',len(groups),'materials')
