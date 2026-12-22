"""Eye track from the apron through the free lane, in the same metres as the model."""
from math import sin,cos,radians

# x, z, gaze azimuth, look up. Traverse with a continuous tangent.
WAYPOINTS=[(0,-10.625,0,9),(0,-8.496,0,8),(-.18,-6.396,0,6),
 (-.539,-4.039,-5,5),(-.428,-2.382,-9,-1),(.04,-1.731,7,-6),
 (1.407,-1.42,47,-8),(2.961,-1.197,28,-13),(4.329,-.247,-26,-12),
 (4.58,1.301,-41,-9),(4.503,2.952,-26,0),(3.668,4.197,-53,7),
 (2.678,4.574,-65,11),(2.24,4.551,-56,9)]


def step(t):
    u=t*(len(WAYPOINTS)-1)
    i=min(int(u),len(WAYPOINTS)-2)
    u-=i
    def sample(a,b,c,d):
        return b+.5*u*(c-a+u*(2*a-5*b+4*c-d+u*(3*(b-c)+d-a)))
    x,z,a,el=(sample(*row) for row in zip(*(WAYPOINTS[max(0,min(j,len(WAYPOINTS)-1))] for j in range(i-1,i+3))))
    height=1.7+1.1*max(0,min(1,(z+9)/3))
    return (x,height,z),(x+sin(radians(a)),height+sin(radians(el)),z+cos(radians(a)))
