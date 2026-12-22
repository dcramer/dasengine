"""Eye track in metres from the apron through the claims room."""
from math import sin,cos,radians
points=[(0,-16,0,12),(.22,-13,6,8),(.558,-10.88,27,3),
        (.88,-8.744,15,1),(.29,-6.851,-5,2),(-.21,-4.95,-9,1),
        (.187,-3.151,-22,-7),(1.216,-2.66,-19,-6),(2.82,-2.125,20,0),
        (4.72,-.144,24,0),(5.276,1.778,-17,3),(4.632,3.402,-46,3),
        (3.421,4.676,-62,6),(2.42,5.181,-69,9)]


def eye(t):
    u=t*(len(points)-1)
    i=min(int(u),len(points)-2)
    u-=i
    def spline(a,b,c,d):
        return b+.5*u*(c-a+u*(2*a-5*b+4*c-d+u*(3*(b-c)+d-a)))
    x,z,az,el=(spline(*row) for row in zip(*(points[max(0,min(j,len(points)-1))] for j in range(i-1,i+3))))
    y=1.7+1.25*max(0,min(1,(z+13)/4))
    return (x,y,z),(x+sin(radians(az)),y+sin(radians(el)),z+cos(radians(az)))
