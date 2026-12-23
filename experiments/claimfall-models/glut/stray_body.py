"""Shared edit to the master and its existing baked reduction."""
import numpy as np
remove={'eyes','cheek','chin','bite','brow','blade.r','sickle.r','armour.r','saddle'}
def ease(x,a,b):
    f=np.clip((x-a)/(b-a),0,1)
    return f*f*(3-2*f)
def edit(k,p):
    x,y,z=p.T
    if k in ('body','muzzle','trunk','front.l','front.r','lift','rear'):
        # Pull the old fused muzzle under the new cranium. Leave the wrists alone.
        h=ease(z,-.323,-.534)*ease(.235-abs(x),.018,.096)*ease(y,.207,.286)
        x*=1-.59*h
        y+=(.428-y)*h*.72
        z+=(-.394-z)*h*.932
        belly=ease(.148-abs(x),0,.058)*ease(z,-.192,.017)*ease(z,.315,.131)
        y+=.038*belly*ease(y,.48,.295)
    if k in ('blade.l','sickle.l','armour.l'):
        # Remove two bites from the cutting edge.
        y-=.093*ease(-z,.152,.62)
        if k=='blade.l':
            z+=ease(-z,.586,.632)*(.034*np.exp(-abs((y-.621)/.024))+.019*np.exp(-abs((y-.686)/.013)))
    if k in ('vanes0.r','vanes1.r','web.r','webinner'):
        cut=ease(y,.76,.858)*ease(x,.13,.19)*ease(z,.041,.144)
        y-=cut*np.maximum(0,y-(.838+.011*np.sin(104*z)+.008*np.cos(227*z)+.051*ease(z,.24,.306)))*.91
    if k.startswith('shoulder') or k=='body' or k in ('trunk','front.l','front.r'):
        pin=ease(abs(x),.195,.26)*ease(y,.35,.468)*ease(y,.62,.51)*ease(z,.048,-.126)*ease(z,-.35,-.27)
        x*=1-.113*pin
