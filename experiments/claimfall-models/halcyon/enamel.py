"""Section-relative brushwork. Reuse the same dies on matched hardware.
All heights, colours and finish maps are generated here without external images."""
from form import *

def paint(key):
    width=1024
    a=(np.arange(width,dtype='f')+.5)/width
    u,v=np.meshgrid(a,a)
    x=abs(2*u-1)
    rng=np.random.default_rng(207)
    grain=rng.normal(size=u.shape).astype('f')
    def cloud(n):
        q=rng.random((n,n),dtype='f')-.5
        y,z=(v*n).astype(int),(u*n).astype(int)
        i,j=v*n-y,u*n-z
        i,j=ramp(i,0,1),ramp(j,0,1)
        def row(y):
            return q[y%n,z]*(1-j)+q[y%n,(z+1)%n]*j
        return row(y)*(1-i)+row(y+1)*i
    wash=cloud(14)+cloud(57)*.45
    speck=cloud(152)
    base=V(list(bytes.fromhex(palette[key])),'f')/255
    color=np.broadcast_to(base,(width,width,3)).copy()
    def mix(t,c):
        color[:]+=np.clip(t,0,1)[...,None]*(c-color)
    h=grain*.026
    rough=.42
    steel=0
    glow=None
    ao=1
    if key in ('brass','mirror','frame','flute'):
        steel=1
        rough=.086 if key=='mirror' else .269 if key=='frame' else .37
        # Flutes sweep from a pair of split leaves into a single pointed drop.
        reach=.296+.036*sin(8*v+.4)-.054*cos(2*pi*v)
        edge=x-reach
        stripe=bell(edge/.043)
        groove=bell((edge+.018)/.006)+bell((edge-.061)/.008)
        thread=bell((edge+.043+.013*sin(27*v))/.0029)
        thread+=bell((edge+.044-.013*sin(27*v))/.0026)
        thread+=bell((edge-.032)/.003)
        wave=sin(2*pi*(39*v+3*edge))
        beads=bell((edge+.084)/.005)*ramp(wave,-.63,.55)
        accent=bell((edge+.080)/.0019)+bell((edge+.089)/.0018)
        tip=.17*np.maximum(0,sin(pi*(v-.08)/.84))**1.65*(1.33-v)
        petal=bell((x-tip)/.0037)*ramp(v,.12,.23)*ramp(v,.93,.73)
        if key=='mirror':
            petal*=0
        cuts=.76*groove+.5*thread+.43*beads+.48*accent+.35*petal
        dark=ramp(x,.43,.67)*.47
        brushed=sin(1291*u+16*wash+4*sin(v*17))*.013
        color*= (1-dark+.105*wash+.047*speck+.026*grain+brushed)[...,None]
        mix(stripe*.86,[.91,.758,.439])
        mix(cuts,[.19,.105,.047])
        mix(.73*bell((edge-.011)/.006),[1,.891,.59])
        rough+=.07*wash+.053*speck+.025*grain+cuts*.34-stripe*.091
        h+=stripe*1.4-cuts*1.7+.12*speck+.02*grain+.16*petal
        ao=1-cuts*.46
    elif key in ('skin','face'):
        # Staggered overlapping scales, close-set in the sockets, pale at the dry edge.
        y=v*(86 if key=='face' else 55)+.72*wash+sin(36*u)
        z=u*(122 if key=='face' else 75)+.5*(np.floor(y)%2)+.39*wash
        t=np.hypot((z%1-.5)*1.94,(y%1-.3)*1.42)
        scale=ramp(t,.59,1.06)
        color*= (1.09+.27*wash+.10*speck-.315*scale+.133*bell((t-.59)/.19)+.041*grain)[...,None]
        h+=.58*bell(t/.79)-.46*scale+.093*grain
        rough=.52+.118*wash+.067*grain
        if key=='face':
            mix(.62*bell((x-.16)/.091)*bell((v-.46)/.057),[.087,.075,.13])
    elif key=='cloth':
        band=v+.02*sin(17*u)
        jacquard=abs(sin(19*pi*u))
        gold=bell((x-.361)/.021)+bell((x-.31)/.005)
        for start in (.056,.182,.88):
            gold+=bell((band-start)/.008)+bell((band-start-.017)/.003)
        gold+=bell((band-.102-.05*jacquard)/.009)+bell((band-.156+.039*jacquard)/.003)
        # A broad broken twill with a separate, finer warp.
        weave=sin(2*pi*(u*79+v*42))*sin(2*pi*v*93)
        weave+=.6*sin(2*pi*(u*137-v*24))+.23*cos(2*pi*(v*231+u*9))
        weave+=.44*sin(2*pi*(u*57+v*58))
        dot=bell((x-.236)/.013)*ramp(sin(v*187),-.17,.43)
        gold+=dot
        color*=(1.18+.32*wash+.31*weave+.15*grain)[...,None]
        mix(gold,[.94,.762,.44])
        h+=weave*.21+gold*.6+grain*.095
        rough=.82-.24*gold
    elif key in ('seal','suit'):
        pleat=(.5+.5*cos((v+.034*cos(u*22))*pi*49))**3
        cord=sin(2*pi*(u*88+v*47))*sin(2*pi*(u*88-v*47))
        color*=(1.16+.09*grain+.23*cord-.39*pleat+.11*wash)[...,None]
        h+=cord*.18-pleat*1.17
        rough=.61+.24*pleat
    elif key in ('eye','rim','blade'):
        edge=abs(sin(u*pi*2))
        line=sin(102*u+7*sin(v*20)+wash*4)
        if key=='blade':
            mix(ramp(edge,.73,.99),[.055,.52,1])
            mix(ramp(edge,.88,.41),[.94,1,1])
        if key=='eye':
            mix(bell((x-.06)/.24),[.87,1,1])
        glow=color**1.8*(.94+.11*line+.15*wash)[...,None]
        rough=.09
    elif key=='crystal':
        # Eight planes turned against a milky inclusion.
        angle=np.arctan2(v-.42,(u-.5)*2.3)
        table=np.hypot(v-.42,(u-.5)*2.3)
        facet=np.floor(angle*4/pi+.31)
        crack=bell((x-.15-.075*sin(v*8+.29*wash)-.008*speck)/.006)
        sparks=ramp(wash+speck*.33,.15,.53)*.51+crack*.4
        color*=(.96+.24*cos(facet*2.75)+.33*bell((table-.245)/.044))[...,None]
        mix(sparks,[.83,.97,1])
        mix(ramp(x,.1,.64),[.08,.13,.17])
        rough=.058
        h+=.11*speck-.21*crack
    else:
        rough={'pearl':.31,'stone':.34,'side':.32,'nail':.49,'scar':.19}.get(key,.47)
        steel=int(key in ('pearl','scar'))
        color*=(1+.097*wash+.035*grain+.025*speck)[...,None]
        if key in ('side','stone'):
            line=bell((x-.309-.044*sin(v*7))/.004)
            if key=='side':
                # Emboss a fine pair of leaves in the inlay itself.
                stem=.183+.066*sin(5*v+.2)
                line+=bell((x-stem)/.004)
                line+=bell((x-stem-.026*sin(v*21))/.0025)*ramp(v,.14,.33)
                line+=bell((x-.42)/.006)
                h+=.53*bell((x-stem+.029)/.018)
                color*= (1-.085*bell((x-stem)/.04))[...,None]
            h+=.74*line
            color*=(1-.27*line)[...,None]
    dy,dx=np.gradient(h)
    normal=unit(np.stack([-dx,-dy,np.ones_like(dx)],axis=-1))*.5+.5
    orm=np.stack(np.broadcast_arrays(ao,rough,steel,u)[:3],axis=-1)
    maps={}
    for name,data in [('color',color),('stuff',orm),('slope',normal),('glow',glow)]:
        if data is None: continue
        image=bpy.data.images.new(key+'-'+name,width,width,alpha=False)
        image.colorspace_settings.name='sRGB' if name in ('color','glow') else 'Non-Color'
        rgba=np.ones((width,width,4),'f')
        rgba[:,:,:3]=np.clip(data,0,1)
        image.pixels.foreach_set(rgba.ravel())
        image.update()
        maps[name]=image
    mat=bpy.data.materials.new('woven '+key)
    mat.use_nodes=True
    mat=art._final(mat,mat.node_tree.nodes.new('ShaderNodeTexImage'),maps)
    return mat if key=='side' else art.keeps(mat)

def finish(key):
    """Cache packed images between geometric revisions."""
    from hashlib import sha256
    source=Path(__file__).read_bytes()+str(palette[key]).encode()
    folder=out/'finishes'
    folder.mkdir(exist_ok=True)
    path=folder/(key+'-'+sha256(source).hexdigest()[:16]+'.blend')
    if not path.exists():
        mat=paint(key)
        bpy.data.libraries.write(str(path),{mat})
        return mat
    with bpy.data.libraries.load(str(path)) as (src,dst):
        dst.materials=src.materials
    return dst.materials[0]
