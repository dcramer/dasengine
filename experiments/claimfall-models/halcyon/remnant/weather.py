"""Repeating finishes for the stranded household. Sizes in metres."""
from form import *
from hashlib import sha256

stock={"old":("e1c69a",.361,.046,.325),"rubbed":("d29962",.264,.853,.293),
       "walnut":("763d29",.421,.08,.388),"faded":("ede7de",.728,0,.42),
       "quilting":("61403d",.65,0,.291)}
palette.update({k:v[0] for k,v in stock.items()})

def finish(key):
    path=out/"finishes"/(key+"-"+sha256(Path(__file__).read_bytes()).hexdigest()[:12]+".blend")
    path.parent.mkdir(exist_ok=True)
    if path.exists():
        with bpy.data.libraries.load(str(path)) as (s,d):d.materials=s.materials
        return d.materials[0]
    mat=paint(key)
    bpy.data.libraries.write(str(path),{mat})
    return mat

def paint(key):
    n=1024
    rng=np.random.default_rng(394)
    u,v=np.meshgrid(*[(np.arange(n,dtype="f")+.5)/n]*2)
    tau=pi*2
    def noise(size):
        table=rng.uniform(-1,1,(size,size)).astype('f')
        x,y=u*size,v*size
        i,j=x.astype(int),y.astype(int)
        def row(k):
            a=table[k%size,i]
            return a+(table[k%size,(i+1)%size]-a)*ramp(x-i,0,1)
        return row(j)+(row(j+1)-row(j))*ramp(y-j,0,1)
    grain=rng.standard_normal(u.shape,dtype='f')
    haze=noise(7)+.46*noise(19)+.19*noise(62)
    pit=noise(115)+.39*noise(234)+.12*grain
    rgb,r,m,_=stock[key]
    color=np.broadcast_to(V(list(bytes.fromhex(rgb)), "f")/255,(*u.shape,3)).copy()
    h=.05*grain
    ao=1
    def mix(w,c):
        color[:]+=np.clip(w,0,1)[...,None]*(V(c)-color)
    if key=="old":
        # Crazing follows the boundaries of irregular glaze cells.
        x,y=u*8+.092*haze+.009*pit,v*8+.088*noise(21)+.008*pit
        sites=rng.uniform(.12,.88,(8,8,2)).astype('f')
        lo=hi=100
        for a in [-1,0,1]:
            for b in [-1,0,1]:
                i,j=x.astype(int)+a,y.astype(int)+b
                dx,dy=sites[j%8,i%8].transpose(2,0,1)
                d=(x-i-dx)**2+(y-j-dy)**2
                hi=np.minimum(hi,np.maximum(lo,d))
                lo=np.minimum(lo,d)
        q=sqrt(hi)-sqrt(lo)
        crack=bell(q/.021)*(.69+.22*haze)
        mix(.12*haze+.07*pit+.32*bell(q/.1),[.5,.314,.169])
        mix(crack,[.193,.108,.056])
        h=.04*pit-.56*crack
        r+=.13*haze+.22*crack
    if key=="rubbed":
        recess=ramp(-haze+.5*pit,.7,1.51)
        scoring=bell(sin(tau*(88*v+3*u+.14*haze))/.142)*ramp(noise(31),.21,.94)
        mix(recess,[.09,.265,.193])
        mix(.31*scoring+.041*grain,[1,.864,.627])
        h+=.13*pit-.66*recess-.14*scoring
        r+=.36*recess+.068*pit
        m-=.411*recess
    if key=="walnut":
        rings=sin(tau*(17*u+2*v+.22*haze+.067*pit))
        mix(.19*rings+.16*haze,[.94,.603,.287])
        mix(.37*bell((rings+.914)/.087)+.089*grain,[.12,.073,.056])
        h+=.141*rings+.061*pit
    if key in ("faded","quilting"):
        twill=sin(tau*(u*165-v*27))*cos(tau*(147*v+u*17))
        if key=="quilting":
            x=u*4+v*3
            y=u*4-v*3
            welt=np.minimum(abs(sin(pi*x)),abs(sin(pi*y)))
            groove=bell(welt/.179)
            stitch=groove*ramp(cos(tau*24*u),.11,.63)
            mix(.65*groove+.161*pit,[.093,.044,.057])
            mix(.58*stitch+.14*haze,[.81,.543,.35])
            h+=.123*twill-1.37*groove+.81*stitch
            r+=.089*haze
        else:
            sun=sin(tau*(2*u+.048*haze+.01*pit))
            shade=.795+.117*sun+.106*twill+.047*grain+.068*haze
            color*=shade[...,None]
            h+=.19*twill+.078*pit+.094*grain
            r+=.096*haze-.163*sun
    maps={}
    dy,dx=np.gradient(h)
    for name,data in [("color",color),("stuff",np.stack(np.broadcast_arrays(ao,r,m,u)[:3],-1)),
        ("slope",unit(np.stack([-dx,-dy,np.ones_like(dx)],-1))*.5+.5)]:
        im=bpy.data.images.new(key+"-"+name,n,n,alpha=False)
        im.colorspace_settings.name="sRGB" if name=="color" else "Non-Color"
        rgba=np.ones((n,n,4),"f")
        rgba[:,:,:3]=np.clip(data,0,1)
        im.pixels.foreach_set(rgba.ravel())
        im.update()
        maps[name]=im
    mat=bpy.data.materials.new("weather "+key)
    mat.use_nodes=True
    mat=art._final(mat,mat.node_tree.nodes.new("ShaderNodeTexImage"),maps)
    return mat if key=="faded" else art.keeps(mat)
