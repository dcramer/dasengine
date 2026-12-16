// Fixed layout: JS fills the inputs through these pointers.
pub const B:usize=64; pub const K:usize=32; pub const C:usize=3; pub const CH:usize=100; pub const E:usize=2000; pub const X:usize=500;
#[repr(align(16))] pub struct A<const N:usize>([f32;N]);
static mut CLIPS:A<{C*K*B*7}>=A([0.0;C*K*B*7]); static mut INV:A<{B*12}>=A([0.0;B*12]); static mut SKIN:A<{CH*B*12}>=A([0.0;CH*B*12]);
static mut PREV:A<{E*7}>=A([0.0;E*7]); static mut NEXT:A<{E*7}>=A([0.0;E*7]); static mut INST:A<{E*12}>=A([0.0;E*12]); static mut BOX:A<{X*6}>=A([0.0;X*6]); static mut POS:A<4>=A([0.0;4]);
macro_rules! p{($n:ident,$s:ident)=>{#[no_mangle] pub extern "C" fn $n()->*mut f32{ (&raw mut $s) as *mut f32 }}}
p!(clips,CLIPS);p!(inv,INV);p!(skin,SKIN);p!(prev,PREV);p!(next,NEXT);p!(inst,INST);p!(boxes,BOX);p!(pos,POS);
type M=[f32;12];
#[inline(always)] fn mk(q:[f32;4],p:[f32;3])->M{let[x,y,z,w]=q;[1.0-2.0*(y*y+z*z),2.0*(x*y-z*w),2.0*(x*z+y*w),p[0],2.0*(x*y+z*w),1.0-2.0*(x*x+z*z),2.0*(y*z-x*w),p[1],2.0*(x*z-y*w),2.0*(y*z+x*w),1.0-2.0*(x*x+y*y),p[2]]}
#[inline(always)] fn mul(a:&M,b:&M)->M{let mut o=[0.0;12];for r in 0..3{let(a0,a1,a2,a3)=(a[r*4],a[r*4+1],a[r*4+2],a[r*4+3]);for c in 0..4{o[r*4+c]=a0*b[c]+a1*b[4+c]+a2*b[8+c];}o[r*4+3]+=a3;}o}
#[inline(always)] fn norm(q:[f32;4])->[f32;4]{let l=1.0/(q[0]*q[0]+q[1]*q[1]+q[2]*q[2]+q[3]*q[3]).sqrt();[q[0]*l,q[1]*l,q[2]*l,q[3]*l]}
#[no_mangle] pub extern "C" fn frame(t:f32){unsafe{
 let clips=&*(&raw const CLIPS.0);let inv=&*(&raw const INV.0);let skin=&mut *(&raw mut SKIN.0);let w=[0.5f32,0.3,0.2];let mut model=[[0.0f32;12];B];
 for c in 0..CH{let mut i0=[0usize;C];let mut fr=[0.0f32;C];for k in 0..C{let ph=(t*0.5+c as f32*0.37+k as f32*0.11)%31.0;i0[k]=ph as usize;fr[k]=ph-i0[k] as f32;}
  for b in 0..B{let mut q=[0.0f32;4];let mut ps=[0.0f32;3];
   for k in 0..C{let o=(k*K+i0[k])*B*7+b*7;let s0:&[f32;7]=clips[o..o+7].try_into().unwrap();let s1:&[f32;7]=clips[o+B*7..o+B*7+7].try_into().unwrap();let f=fr[k];
    let d=s0[0]*s1[0]+s0[1]*s1[1]+s0[2]*s1[2]+s0[3]*s1[3];let g=if d<0.0{-f}else{f};let mut a=[0.0f32;4];for i in 0..4{a[i]=s0[i]*(1.0-f)+s1[i]*g;}
    let a=norm(a);let dd=q[0]*a[0]+q[1]*a[1]+q[2]*a[2]+q[3]*a[3];let ww=if dd<0.0{-w[k]}else{w[k]};for i in 0..4{q[i]+=a[i]*ww;}for i in 0..3{ps[i]+=(s0[4+i]+(s1[4+i]-s0[4+i])*f)*w[k];}}
   let l=mk(norm(q),ps);model[b]=if b==0{l}else{mul(&model[(b-1)>>1],&l)};
   let ib:&M=inv[b*12..b*12+12].try_into().unwrap();let o=(c*B+b)*12;skin[o..o+12].copy_from_slice(&mul(&model[b],ib));}}
 let(pv,nx,ins)=(&*(&raw const PREV.0),&*(&raw const NEXT.0),&mut *(&raw mut INST.0));let al=(t*0.13)%1.0;
 for e in 0..E{let a:&[f32;7]=pv[e*7..e*7+7].try_into().unwrap();let b:&[f32;7]=nx[e*7..e*7+7].try_into().unwrap();let d=a[0]*b[0]+a[1]*b[1]+a[2]*b[2]+a[3]*b[3];let g=if d<0.0{-al}else{al};
  let mut q=[0.0f32;4];for i in 0..4{q[i]=a[i]*(1.0-al)+b[i]*g;}let ps=[a[4]+(b[4]-a[4])*al,a[5]+(b[5]-a[5])*al,a[6]+(b[6]-a[6])*al];ins[e*12..e*12+12].copy_from_slice(&mk(norm(q),ps));}
 let bx=&*(&raw const BOX.0);let po=&mut *(&raw mut POS.0);let(mut x,mut y,mut z)=((t*0.7)%40.0,1.0f32,(t*0.3)%40.0);let mut vy=0.0f32;
 for _ in 0..10{vy-=9.8/60.0;x+=0.1;y+=vy/60.0;z+=0.05;if y<0.5{y=0.5;vy=0.0;}
  for i in 0..X{let b:&[f32;6]=bx[i*6..i*6+6].try_into().unwrap();let cx=if x<b[0]{b[0]}else if x>b[3]{b[3]}else{x};let cy=if y<b[1]{b[1]}else if y>b[4]{b[4]}else{y};let cz=if z<b[2]{b[2]}else if z>b[5]{b[5]}else{z};
   let(dx,dy,dz)=(x-cx,y-cy,z-cz);let d2=dx*dx+dy*dy+dz*dz;if d2<0.25&&d2>1e-9{let d=d2.sqrt();let s=(0.5-d)/d;x+=dx*s;y+=dy*s;z+=dz*s;}}}
 po[0]=x;po[1]=y;po[2]=z;}}
