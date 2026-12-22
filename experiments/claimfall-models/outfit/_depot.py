"""A sign cutter's straight strokes, in units of cap height."""
from _metal import *
from _breaker_rig import T,turn

# Consecutive pairs describe open paths. Spaces lift the cutter.
paths={
    "U":"060110506166","S":"651605041353625100","R":"00065665645303 3360",
    "K":"0600 0366 2360","L":"060060","O":"011050616556160501","F":"000666 0353",
    "B":"0006566564530363615000","C":"65160501105061","W":"0600336066","Y":"063366 3330",
    "0":"011050616556160501","9":"006165561605041363",
    "M":"0006336660", "I":"1050 3036 1656","N":"00066066",
    "D":"00064665615000", "T":"0666 3630","H":"0006 0363 6066",
    "E":"66060060 0353","G":"651605011050635333", "A":"000426466460 0262",
    "P":"00065665645303","4":"26030363 5155","7":"066620",
    "3":"065665645363615000 5333", "5":"6606035362615000", "6":"661605015061625303",
    "1":"143630","8":"011050616556160501 0363","2":"0516566564530160"
}


def sign(word,at,height,mat=stencil):
    # A small raised inlay, independent of the texel density of the deck.
    pitch=1.042*height
    x=-(len(word)-1)*pitch/2
    for char in word:
        for path in paths.get(char,"").split():
            points=[(x+(int(a)-3)*height*.128,(int(b)-3)*height/6)
                    for a,b in zip(path[::2],path[1::2])]
            for (ax,ay),(bx,by) in zip(points,points[1:]):
                dx,dy=bx-ax,by-ay
                l=max(.001,(dx*dx+dy*dy)**.5)
                nx,ny=.069*height*dy/l,-.069*height*dx/l
                corners=[(ax+nx+.37*ny,ay+ny-.37*nx),(ax-nx+.37*ny,ay-ny-.37*nx),
                         (bx-nx-.37*ny,by-ny+.37*nx),(bx+nx-.37*ny,by+ny+.37*nx)]
                plate(corners,.003,at,round=.00032,steps=1,stuff=mat)
        x+=pitch
