"""See the working side of each grip, sight lines, release and recovery."""
from shaft_views import *
os.environ["SETTLE"]="8"
shots=[]
for clip,t,a,e,distance,at in [
    ("idle",0,-68,12,1.07,(-.192,1.096,-.65)),
    ("idle",0,18,-4,.857,(.392,1.211,-.499)),
    ("idle",0,111,14,.755,(.354,1.032,.16)),
    ("idle",0,-55,13,.764,(-.243,.293,-.221)),
    ("aim",.8,0,11,2.36,(0,1.338,-.19)),
    ("fire",.034,-45,22,1.794,(0,1.297,-.466)),
    ("run",.394,24,2,2.893,(0,1.069,-.248)),
    ("sprint",.17,-19,9,2.887,(0,1.028,-.246)),
    ("reload",.61,-6,2,1.622,(.117,1.123,-.673)),
    ("fall",.642,-17,14,3.37,(0,1,-.069)),
    ("fall",1.56,-72,4,3.78,(0,.742,0)),
    ("idle",0,12,30,1.07,(.422,1.704,.064)),
    ("idle",0,-84,11,.548,(-.416,1.306,-.038)),
    ("idle",0,34,3,.549,(.254,.729,-.14)),
    ("idle",0,-135,10,.543,(-.26,1.197,.489))]:
    shots.append(camera(out/f"p{len(shots)}.png",NAME,clip,t,a,e,distance,at))
render(shots,[pack],626,626)
sheet([s.split()[0] for s in shots],313,313,3,"inspect")
