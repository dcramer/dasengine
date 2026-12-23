"""Cut stock and turned stock. Measurements in mm, forward is negative Z."""
import stock
from motifs import *
import form

def hoop(b,k,p,r,w,axis=Y,front=F,n=52):
    # Pick any spindle including horizontal bails.
    x=unit(np.cross(front,axis)); f=np.cross(axis,x)
    t=np.linspace(0,2*pi,n*form.density,endpoint=False)[:,None]
    a=np.linspace(-pi,pi,12*form.density,endpoint=False)[None,:]
    v=sin(t)[...,None]*x+cos(t)[...,None]*f
    return grid("hoop",b,k,p+v*(r+w*sin(a))[...,None]+(w*cos(a))[...,None]*axis,12,n,True)

def wire(b,k,pts,w=3,n=10,m=16,front=None):
    return rod(b,k,pts,w,n,m,front)

def turned(b,k,p,rows,axis=Y,front=F,n=48):
    return coil(b,V(p),axis,1,rows,k,front,n)

def block(b,k,p,r,axis=Y,front=F,n=28):
    x,y,z=r
    return sweep("socket",b,k,[(*(p+axis*(y*t)),x*w,z*w) for t,w in [(-1,.92),(-.96,.987),(-.87,1),(.87,1),(.96,.987),(1,.92)]],front,axis,res=(n,13))

def cut(b,k,fn,thick,n=52,m=28):
    # Two skins with a rounded return at each cut edge, uniform sampling on both faces.
    a=np.linspace(-pi,pi,n*form.density,endpoint=False)[None,:]
    t=np.linspace(0,1,m*form.density+1)[:,None]
    u=np.arcsin(sin(a))*2/pi
    xyz=fn(t,u)
    xyz=xyz+thick*np.tanh(23*cos(a))[...,None]*F*.5
    return grid("cut",b,k,xyz,n,m)

def flat(x,y,z):
    return np.stack(np.broadcast_arrays(x,y,z),axis=-1)

def fix(b,k,p,r=7):
    stud(b,k,p,r,r,r*.55)
    wire(b,"ink",[p+F*r*.54-X*r*.59,p+F*r*.54+X*r*.59],.115*r,m=5)

def lace(b,k,path,r=6):
    a=V(path,float)
    t=np.linspace(0,1,65)
    line=curve(a,t)
    v=unit(np.gradient(line,axis=0))
    s=unit(np.cross(v,np.eye(3)[np.argmin(np.max(abs(v),axis=0))]))
    for i in range(2):
        w=2*pi*(t*9+i*.5)
        pts=line+.43*r*(s*sin(w)[:,None]+np.cross(v,s)*cos(w)[:,None])
        wire(b,k,pts,.66*r,m=72,n=9)
