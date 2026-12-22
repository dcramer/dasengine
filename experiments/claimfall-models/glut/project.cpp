// Project texel centres onto their own displaced surface. Batch queries from
// Blender, which otherwise needs Python objects for every triangle and hit.
#include <algorithm>
#include <cmath>
#include <vector>

struct V {
    float x,y,z;
    V operator+(V b) const { return {x+b.x,y+b.y,z+b.z}; }
    V operator-(V b) const { return {x-b.x,y-b.y,z-b.z}; }
    V operator*(float k) const { return {x*k,y*k,z*k}; }
    float dot(V b) const { return x*b.x+y*b.y+z*b.z; }
    float coord(int i) const { return i==0 ? x : i==1 ? y : z; }
};
struct Face { int a,b,c; };
struct Hit { float distance = 100.f; int index = -1; V weight{}; };
static V min3(V a, V b) { return {std::min(a.x,b.x),std::min(a.y,b.y),std::min(a.z,b.z)}; }
static V max3(V a, V b) { return {std::max(a.x,b.x),std::max(a.y,b.y),std::max(a.z,b.z)}; }
struct Box {
    V lo{100,100,100}, hi{-100,-100,-100};
    int begin, end, left = -1;
    float distance(V p) const {
        V d=max3(max3(lo-p,p-hi),V{});
        return d.dot(d);
    }
};

struct Surface {
    const V *points;
    const Face *faces;
    std::vector<int> order;
    std::vector<Box> boxes;
    void build(int i, int start, int stop, const V *centres) {
        Box b;
        b.begin=start;
        b.end=stop;
        for (int j=start;j<stop;j++) {
            auto [a,c,d]=faces[order[j]];
            for (int k : {a,c,d}) {
                b.lo=min3(b.lo,points[k]);
                b.hi=max3(b.hi,points[k]);
            }
        }
        if (stop-start>9) {
            V w=b.hi-b.lo;
            int axis=w.x>w.y?0:1;
            if (w.z>w.coord(axis)) axis=2;
            int mid=(start+stop)/2;
            std::nth_element(order.begin()+start,order.begin()+mid,order.begin()+stop,
                [&](int x,int y){return centres[x].coord(axis)<centres[y].coord(axis);});
            b.left=boxes.size();
            boxes.resize(b.left+2);
            build(b.left,start,mid,centres);
            build(b.left+1,mid,stop,centres);
        }
        boxes[i]=b;
    }
    void nearest(int id, V p, Hit& hit) const {
        const auto& b=boxes[id];
        if (b.left>=0) {
            int i=b.left, j=i+1;
            float u=boxes[i].distance(p), v=boxes[j].distance(p);
            if (u>v) { std::swap(i,j); std::swap(u,v); }
            if (u<hit.distance) nearest(i,p,hit);
            if (v<hit.distance) nearest(j,p,hit);
            return;
        }
        for (int k=b.begin;k<b.end;k++) {
            int ix=order[k];
            auto [a,c,d]=faces[ix];
            V r=p-points[a], s=points[c]-points[a], t=points[d]-points[a];
            float ss=s.dot(s), tt=t.dot(t), st=s.dot(t), rs=r.dot(s), rt=r.dot(t);
            auto try_point=[&](float u,float v) {
                V e=r-s*u-t*v;
                float distance=e.dot(e);
                if (distance<hit.distance) hit={distance,ix,{1-u-v,u,v}};
            };
            float det=ss*tt-st*st;
            float u=tt*rs-st*rt,v=ss*rt-st*rs;
            if (u>=0 && v>=0 && u+v<=det && det>1.e-28f) {
                try_point(u/det,v/det);
            } else {
                auto ratio=[](float x,float y){return std::clamp(x/std::max(y,1.e-25f),0.f,1.f);};
                try_point(ratio(rs,ss),0);
                try_point(0,ratio(rt,tt));
                float m=ratio((r-s).dot(t-s),(t-s).dot(t-s));
                try_point(1-m,m);
            }
        }
    }
};

extern "C" Surface* make(const V* points, const Face* faces, int count) {
    auto *s=new Surface{points,faces,{},{}};
    std::vector<V> centres(count);
    for (int i=0;i<count;i++) {
        s->order.push_back(i);
        auto [a,b,c]=faces[i];
        centres[i]=points[a]+points[b]+points[c];
    }
    s->boxes.resize(1);
    s->build(0,0,count,centres.data());
    return s;
}
extern "C" void discard(Surface* s) { delete s; }
extern "C" void sample(const Surface* s,int n,const V* p,int* f,V* weight) {
    #pragma omp parallel for schedule(static)
    for (int i=0;i<n;i++) {
        Hit h;
        s->nearest(0,p[i],h);
        f[i]=h.index;
        weight[i]=h.weight;
    }
}
