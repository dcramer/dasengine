"""Shared steel surfaces and oil draining from fittings in die space."""
import numpy as np
from _paint import read

def steelcoat(color,rough,metal,h,kind,a,b,c,grain,u,v):
    cast=kind in ("casting","tempered","cast")
    milled=kind in ("oil","forging","machined")
    # A broad, cool sky reflection over dark oxide. The specular lobe
    # tightens on burnished streaks and opens over casting scale.
    roll=np.sin((v+.018*a)*np.pi*24)*.5+.5
    bright=(.66*a+.32*b+.13*roll).clip(0,1)
    sheen=.69+.55*a+.14*b+.12*c
    color[:]=color*sheen[:,:,None]*(2.68 if cast else 2.23 if milled else 2.54)
    if cast:
        h+=.087*c+.059*grain
    else:
        cut=np.sin((v*159+u+.27*c)*np.pi)**6
        h+=.057*cut if milled else .021*cut
    rough[:]=((.439 if milled else .557 if cast else .522)-.178*bright+
              .056*(grain-.5)+.084*(c-.5)).clip(.245,.61)
    metal[:]=1


def weep(color,rough,x,y,r,cloud,grain):
    """Local coordinates in metres, positive y up. Rust is carried by
    the low edge of the oil film and the centre stays wet."""
    d=np.hypot(x,y)
    wick=x+.17*r*(cloud-.5)+.04*r*(grain-.5)
    drip=(np.exp(-abs(wick)/(.25*r))*np.exp(-abs(y+r)*.37/r)*(y<0))
    wet=(np.exp(-abs(d-.81*r)*2.7/r)+drip)*(.37+.66*cloud+.23*grain)
    stain=(drip*(1.38+grain)*np.exp(-abs(y+2*r)*.16/r)).clip(0,1)
    color[:]=color*(1-.89*stain[:,:,None])+stain[:,:,None]*[.147,.054,.017]
    color[:]*=(1-.73*wet.clip(0,1))[:,:,None]
    rough[:]=np.maximum(.19,rough-.19*wet)


def polish(obj,keys):
    """Split out thin, elongated bevel faces for polished edge stock."""
    m=obj.data
    if not len(m.materials):
        return
    slots=[i for i,mat in enumerate(m.materials) if mat.name.split(".")[0] in keys]
    if not slots:
        return
    ids=read(m.polygons,"material_index",1,np.int32).ravel()
    start=read(m.polygons,"loop_start",1,np.int32).ravel()
    e=read(m.loops,"edge_index",1,np.int32).ravel()
    pairs=read(m.edges,"vertices",2,np.int32)
    p=read(m.vertices,"co",3)
    lengths=np.linalg.norm(p[pairs[:,0]]-p[pairs[:,1]],axis=1)[e]
    long=np.maximum.reduceat(lengths,start)
    short=read(m.polygons,"area",1).ravel()/np.maximum(long,.00001)
    take=np.isin(ids,slots)&(long>.016)&(short<.006)&(long>short*5)
    if take.any():
        import bpy
        mat=bpy.data.materials.get("burnish")
        if mat is None:
            from _metal import enamel
            mat=enamel("burnish","b9bab8",.31,1)
        ids[take]=len(m.materials)
        m.materials.append(mat)
        m.polygons.foreach_set("material_index",ids)
