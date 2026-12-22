"""Porcelain, patinated casting, cut veneer and velvet. Repeats are in metres."""
from form import *
from hashlib import sha256

# Pigment, roughness, metallic, width of one repeat.
stock = {
 "bisque":("f4e3c6",.235,.035,.28),
 "satin":("fff2dc",.317,.11,.49),
 "cast":("956341",.376,.83,.32),
 "reed":("bd8859",.285,.89,.24),
 "oxide":("26534c",.583,.44,.19),
 "wire":("f8c464",.217,.94,.27),
 "stocking":("322331",.74,0,.251),
 "cord":("634047",.49,.096,.21),
 "pile":("eee9e6",.638,.02,.39),
 "inlay":("efece6",.318,.08,.44),
 "shell":("ffdabc",.168,.236,.64),
 "ember":("ff986c",.18,.11,.42),
 "flame":("ffefcd",.108,.02,.32),
}
palette.update({k:v[0] for k,v in stock.items()})
tint={"pile","inlay"}

def paint(key):
    d=1024
    rng=np.random.default_rng(3625)
    u,v=np.meshgrid(*[(np.arange(d,dtype='f')+.5)/d]*2)
    tau=2*pi
    def noise(n):
        q=rng.random((n,n),dtype='f')-.5
        x,y=(u*n).astype(int),(v*n).astype(int)
        a,b=ramp(n*u-x,0,1),ramp(n*v-y,0,1)
        def sample(i):return q[i%n,x]*(1-a)+q[i%n,(x+1)%n]*a
        return sample(y)*(1-b)+sample(y+1)*b
    grain=rng.standard_normal(u.shape,dtype='f')
    fog=noise(6)+.54*noise(17)+.28*noise(47)+.143*noise(134)
    fleck=noise(116)+.32*noise(289)
    h=.025*grain
    rgb,r,m,width=stock[key]
    color=np.broadcast_to(V(list(bytes.fromhex(rgb)),'f')/255,(*u.shape,3)).copy()
    def shade(y):color[:]*=y[...,None]
    def mix(w,c):color[:]+=np.clip(w,0,1)[...,None]*(V(c)-color)
    glow=None
    ao=1
    # Narrow incisions lie next to a shoulder of polished material.
    def score(s):return bell(s/.065)-.63*bell((s-.086)/.059)
    if key in ("bisque","satin"):
        # Two nearest centres in a toroidal set, deflected by the firing.
        x,y=9*u+.093*fog,9*v+.142*noise(14)+.023*fleck
        p,q=np.floor(x).astype(int),np.floor(y).astype(int)
        table=rng.uniform(.09,.91,(9,9,2)).astype('f')
        low=high=100
        for a in (-1,0,1):
            for b in (-1,0,1):
                j,k=p+a,q+b
                pos=table[k%9,j%9]
                r2=(j+pos[...,0]-x)**2+(k+pos[...,1]-y)**2
                high=np.minimum(high,np.maximum(low,r2))
                low=np.minimum(low,r2)
        craze=bell((sqrt(high)-sqrt(low))/.009)*ramp(fog,-.4,.23)
        spots=bell((fleck+.08*grain-.59)/.029)
        shade(1+.041*fog+.008*grain-.15*spots)
        mix(craze*(.56 if key=="bisque" else .29),[.39,.194,.103])
        h=.047*fog-.34*craze-.22*spots+.008*grain
        r+=.074*fog+.13*craze
    if key in ("cast","reed","oxide","wire"):
        pit=ramp(fleck+.65*noise(37)+.24*fog,.364,.8)
        gouge=sin(tau*(u*27+v*8+.48*sin(v*tau*3)+.026*fleck))
        chase=score(gouge-.81)*ramp(noise(7)+.4*fog,.05,.36)
        wash=ramp(fog+.42*fleck+.22*pit,-.078,.491)
        k={"cast":.91,"reed":.29,"oxide":.78,"wire":.012}[key]
        wash=wash*k
        shade(1+.144*fog+.064*grain-.21*pit)
        mix(wash,[.109,.387,.331])
        mix(wash*pit,[.071,.163,.139])
        h+=.163*fleck-.79*pit-.44*chase
        ao=1-.24*pit-.13*chase
        r+=.09*fleck+.24*wash-.065*chase
        m-=.54*wash
    if key in ("stocking","cord","pile"):
        weft=sin(tau*(u*183+v*14))
        warp=cos(tau*(v*152-u*15))
        # Cut damask figured with opposing ogees.
        a=cos(tau*(4*u+.147*sin(tau*3*v)))
        b=sin(tau*(6*v-.133*cos(tau*4*u)))
        curl=bell((a+.48*b-.26)/.093)+bell((a+.48*b-.49)/.05)
        shade(.853+.096*fog+.079*grain+.06*weft+.046*warp+.109*curl+.094*a*b)
        h+=.108*weft+.144*warp+.063*grain+.25*curl
        r+=.12*fog-.14*curl
    if key=="inlay":
        # Diamond veneer laid end to end, with cross grain at every join.
        a,b=u*4+v*3,v*3-u*4
        face=(np.floor(a)+np.floor(b))%2
        cut=np.minimum(abs(sin(pi*a)),abs(sin(pi*b)))
        seam=bell(cut/.041)+.64*bell((cut-.179)/.031)
        wood=sin(tau*(23*np.where(face>0,a,b)+.597*fog+.042*fleck))
        shade(.96-.23*face-.476*seam+.06*wood+.079*fog+.023*grain)
        h+=.052*wood-.69*seam
        r+=.072*face+.066*fog
    if key in ("shell","ember","flame"):
        wave=sin(tau*(v*3-u*2+.76*fog))
        mix(.24+.22*wave,[1,.442,.407])
        mix(.31-.31*wave,[1,.967,.781])
        if key=="shell":
            mix(.18+.166*sin(tau*(u+v*3+.366*fog)),[.689,.713,.847])
            h+=.022*sin(wave*34)
        glow=(color**2)*({"shell":.207,"ember":.568,"flame":.98}[key]+.046*fog)[...,None]
    dy,dx=np.gradient(h)
    maps={}
    for name,data in [('color',color),('stuff',np.stack(np.broadcast_arrays(ao,r,m,u)[:3],axis=-1)),('slope',unit(np.stack([-dx,-dy,np.ones_like(dx)],-1))*.5+.5),('glow',glow)]:
        if data is None:continue
        im=bpy.data.images.new(key+'-'+name,d,d,alpha=False)
        im.colorspace_settings.name='sRGB' if name in ('color','glow') else 'Non-Color'
        rgba=np.ones((d,d,4),'f')
        rgba[:,:,:3]=np.clip(data,0,1)
        im.pixels.foreach_set(rgba.ravel())
        im.update()
        maps[name]=im
    mat=bpy.data.materials.new("kiln "+key)
    mat.use_nodes=True
    mat=art._final(mat,mat.node_tree.nodes.new("ShaderNodeTexImage"),maps)
    return mat if key in tint else art.keeps(mat)

def finish(key):
    file=out/'opera'/('finish-'+key+'-'+sha256(Path(__file__).read_bytes()).hexdigest()[:12]+'.blend')
    if file.exists():
        with bpy.data.libraries.load(str(file)) as (src,dst):dst.materials=src.materials
        return dst.materials[0]
    mat=paint(key)
    bpy.data.libraries.write(str(file),{mat})
    return mat
