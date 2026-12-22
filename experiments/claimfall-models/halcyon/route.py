"""Stations along two paths to the works, measured from floor level."""
from math import dist

nave=[(0,0,-8.32)]+[(0,.16*(i+1),-7.78+.475*i) for i in range(6)]+[(0,.96,-4.23),(-.82,.96,-2.82),(-3.06,.96,-.91),(-3.06,.96,1.99),(-2.75,.96,2.92),(-.37,.96,2.92),(.33,.96,3.81)]
side=[(-10.25,0,3.76)]+[(-9.77+i*.555,.16*(i+1),3.76) for i in range(6)]+[(-5.9,.96,3.76),(-3.3,.96,3.76),(-2.68,.96,2.92),*nave[-2:]]

def follow(path,t):
    lengths=[dist(a,b) for a,b in zip(path,path[1:])]
    u=min(1,max(0,t))*sum(lengths)
    for a,b,length in zip(path,path[1:],lengths):
        if u<=length:
            return tuple(x+(y-x)*u/length for x,y in zip(a,b))
        u-=length
    return path[-1]
