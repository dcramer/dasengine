"""Halcyon repairs on an existing swept surface. Dimensions in millimetres.

Use the original object's sign for the duration of the operation. Coordinates
are station along the section lattice and azimuth in radians, as in form.trace.
"""
from motifs import *


class Surface:
    def __init__(self, o):
        self.bone=o["bone"]
        r,c,*_=o["grid"]
        self.points=np.empty((r,c,3),"f")
        o.data.vertices.foreach_get("co",self.points.ravel())
        self.points*=[1000*o["sign"],1000,1000]
        self.sign=o["sign"]
        self.host=o

    def at(self,t,a,h=0):
        rows,cols=self.points.shape[:2]
        i=np.clip(V(t)*(rows-1),0,rows-1.00001)
        j=(.5+V(a)/(2*pi))*cols
        x,y=np.floor(i).astype(int),np.floor(j).astype(int)
        mix=lambda p,q,k:p+(q-p)*k[...,None]
        def row(k):
            return mix(self.points[k,y%cols],self.points[k,(y+1)%cols],j-y)
        p=mix(row(x),row(x+1),i-x)
        if np.isscalar(h) and h==0:return p
        dt=self.at(V(t)+.005,a)-self.at(V(t)-.005,a)
        da=self.at(t,V(a)+.021)-self.at(t,V(a)-.021)
        return p+V(h)[...,None]*unit(np.cross(dt,da))

    def path(self,key,t,a,h,r,n=10,guide=None):
        p=self.at(t,a,h)
        return rod(self.bone,key,p,r,n=n,m=len(p)-1,front=guide)

    def pin(self,t,a,h,r):
        stud(self.bone,"oxide",self.at(t,a,h-2),r*1.36)
        stud(self.bone,"reed",self.at(t,a,h+1),r)
        stud(self.bone,"wire",self.at(t,a,h+r*.69),r*.44)

    def sheet(self,name,key,map_uv,height,depth,res=(52,28)):
        """Curved patch with bevels and a closed back. Map [0,1]² to t,a."""
        n,m=res
        v=np.linspace(0,1,m*form.density+1)[:,None]
        angle=np.linspace(-pi,pi,n*form.density,endpoint=False)[None,:]
        u=.5+.5*sin(angle)
        # The return lies around the tangent, keeping the long face smooth.
        front=ramp(cos(angle),-.21,.21)
        t,a=map_uv(v,u)
        top=height(t,a) if callable(height) else height
        bevel=.118*depth*(1-ramp(np.minimum(v,1-v),0,.056))
        relief=top-depth*(1-front)-bevel*(2*front-1)
        return grid(name,self.bone,key,self.at(t,a,relief),n,m)

    def mend(self,key,t0,t1,span,offset=6,thickness=10,gold=5):
        """Four keyed shards separated by two irregular soldered breaks."""
        fault=lambda a:.477+.14*a+.028*sin(9*a)+.011*sin(23*a+1)
        split=lambda t:-.136+.39*(t-.5)+.104*sin(10*t)+.028*sin(37*t)
        def bounds(y,x):
            # Apply both shears to the entire sheet, including its solder.
            a=x*span+split(y)*(1-abs(x))
            t=y+(fault(a)-.5)*(1-abs(2*y-1))
            return t0+(t1-t0)*t,a
        for j in range(2):
            for k in range(2):
                def patch(v,u):
                    return bounds(.5*j+.008+.484*v,k-1+.017+.966*u)
                self.sheet("shard",key,patch,offset+1.42*(j-k),thickness,(48,30))
        for along in (False,True):
            q=np.linspace(0,1,76)
            t,a=bounds(q,0*q) if along else bounds(.5+0*q,q*2-1)
            self.path("cast",t,a,offset-2,gold*1.36)
            self.path("wire",t,a,offset+1,gold)
        for start,side in [(.24,1),(.654,-1)]:
            q=np.linspace(0,1,23)
            t,a=bounds(start-.109*q+.024*sin(6*q),side*.524*q)
            self.path("wire",t,a,offset+.86,1.92)

    def plug(self,t,a,dt,da):
        """Flanged patch seated in an excavated socket, with a ring of peened pins."""
        p=self.points.copy()
        r,c=p.shape[:2]
        u=(np.linspace(0,1,r)[:,None]-t)/dt
        v=(np.linspace(-pi,pi,c,endpoint=False)[None,:]-a)/da
        radius=np.hypot(u,v)+.076*sin(7*np.arctan2(u,v))
        normal=unit(np.cross(np.gradient(p,axis=0),np.gradient(p,axis=1)))
        p-=normal*(18*ramp(radius,1,.73))[...,None]
        self.host.data.vertices.foreach_set("co",np.ascontiguousarray(p*[self.sign,1,1]*.001,"f").ravel())
        for mat,k,d in [("stocking",1.33,4),("cast",1.25,10),("reed",.945,11),("oxide",.85,13)]:
            def patch(y,x):
                b=2*y-1
                return t+dt*k*b,a+da*k*(2*x-1)*sqrt(1.001-b*b)
            self.sheet("plug",mat,patch,d,7,(40,25))
        for q in np.arange(8)*pi/4:
            self.pin(t+dt*1.097*sin(q),a+da*1.097*cos(q),10,5)
