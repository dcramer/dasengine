"""Fit inspection cameras to the exported costume and measure visible wool."""
from pathlib import Path
import sys
import numpy as np
from PIL import Image
from glb import Model
from haberdashery import tint

dest=Path('target/glut/pantomime')/sys.argv[1]
model=Model(dest.parent.with_suffix('.glb'))
data=model.data
faces=[]
keys=[]
for p in data['meshes'][0]['primitives']:
    pos=model.array(p['attributes']['POSITION'])*np.array([-1,1,-1],'f')
    acc=data['accessors'][p['indices']]
    ix=np.frombuffer(model.binary,'<u4',acc['count'],data['bufferViews'][acc['bufferView']]['byteOffset']).reshape(-1,3)
    faces.append(pos[ix])
    mat=data['materials'][p['material']]
    use=mat['name'] in tint
    assert use==('keeps' not in mat.get('extras',{}))
    keys.append(np.full(len(ix),use))
faces=np.concatenate(faces)
keys=np.concatenate(keys)
print('bounds',faces.min((0,1)),faces.max((0,1)))
def unit(x):return np.array(x)/np.linalg.norm(x)
def project(d):
    h=unit(np.cross([0,1,0],d))
    return faces@np.stack([h,np.cross(h,d),d],1).astype('f')
def view(d):
    p=project(unit(d))
    uv=p[:,:,:2]
    uv-=uv.min((0,1))
    n=332
    uv*=(n-2)/uv.max()
    z=np.full((2,n*n),-np.inf)
    for start in range(0,len(p),48000):
        sub=uv[start:start+48000]
        low=sub.min(1).astype(int)
        size=sub.max(1).astype(int)+1-low
        count=size.prod(1)
        index=np.repeat(np.arange(len(sub)),count)
        off=np.arange(len(index))-(np.cumsum(count)-count)[index]
        x=low[index,0]+off%size[index,0]
        y=low[index,1]+off//size[index,0]
        a,b,c=p[start+index].transpose(1,0,2)
        b=b-a
        c=c-a
        det=b[:,0]*c[:,1]-c[:,0]*b[:,1]
        r=x+.5-a[:,0]
        s=y+.5-a[:,1]
        det[det==0]=np.nan
        u=(r*c[:,1]-s*c[:,0])/det
        v=(s*b[:,0]-r*b[:,1])/det
        yes=(u>=0)&(v>=0)&(u+v<=1)
        np.maximum.at(z,(keys[start+index[yes]].astype(int),(y*n+x)[yes]),(a[:,2]+u*b[:,2]+v*c[:,2])[yes])
    mask=np.isfinite(z).any(0)
    print('tint',d,round(100*(z[1]>z[0]).sum()/mask.sum(),2))
    return np.where(mask,0,255).astype('u1').reshape(n,n)
directions=[[.71,.29,-1],[1,.062,-.07],[-.56,.28,1],[.021,1,-.31]]
Image.fromarray(np.hstack([view(d) for d in directions])).resize((784,196)).save(dest/'black.png')
def hit(t,d):
    a,b,c=project(d).transpose(1,0,2)
    h=unit(np.cross([0,1,0],d))
    a-=np.array([h@t,np.cross(h,d)@t,d@t])
    # b and c retain projected absolute positions
    b-=np.array([h@t,np.cross(h,d)@t,d@t])+a
    c-=np.array([h@t,np.cross(h,d)@t,d@t])+a
    det=b[:,0]*c[:,1]-c[:,0]*b[:,1]
    det[det==0]=np.nan
    u=(-a[:,0]*c[:,1]+a[:,1]*c[:,0])/det
    v=(-a[:,1]*b[:,0]+a[:,0]*b[:,1])/det
    return t+max((a[:,2]+u*b[:,2]+v*c[:,2])[(u>=0)&(v>=0)&(u+v<=1)])*d
with (dest/'cameras').open('w') as f:
    def shot(name,d,r,t=(0,3.29,-1.04),side=2,surface=False):
        d=unit(d)
        t=hit(t,d) if surface else np.array(t)
        print(name,*(t+r*d),*t,r,side,file=f)
    for i,d in enumerate(directions):
        shot(['front','side','back','top'][i],d,14.89)
        shot('far'+str(i),d,40)
        t=[(.885,5.78,-3.22),(1.36,3.74,-.57),(.0,3.42,2.94),(0,4.76,1.13)][i]
        for s,r in [('near',5),('detail',.5)]:shot(s+str(i),d,r,t,surface=True)
        shot('team'+str(i),[.51,1,-.45],14,side=i)
    shot('face',[.39,.12,-1],5.6,(0,5.02,-2.98))
    shot('trainers',[1,.24,-.54],2.95,(.7,.69,1.63))
    shot('weapon',[.6,.28,-1],3.12,(2.45,.75,-4.88))
