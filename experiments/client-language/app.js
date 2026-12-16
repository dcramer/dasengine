const B=64,K=32,C=3,CH=100,E=2000,X=500,W=[.5,.3,.2];
let s=12345;const rnd=()=>{s=(s*1103515245+12345)&0x7fffffff;return s/0x7fffffff};
const rq=()=>{const q=[rnd()-.5,rnd()-.5,rnd()-.5,rnd()+.2],l=Math.hypot(...q);return q.map(v=>v/l)};
const D={clips:new Float32Array(C*K*B*7),inv:new Float32Array(B*12),prev:new Float32Array(E*7),next:new Float32Array(E*7),boxes:new Float32Array(X*6)};
for(const n of['clips','prev','next'])for(let i=0;i<D[n].length;i+=7)D[n].set([...rq(),rnd(),rnd(),rnd()],i);
for(let b=0;b<B;b++)D.inv.set([1,0,0,-rnd(),0,1,0,-rnd(),0,0,1,-rnd()],b*12);
for(let i=0;i<X;i++){const x=rnd()*60,z=rnd()*60;D.boxes.set([x,0,z,x+1+rnd(),2,z+1+rnd()],i*6)}
// --- tuned: typed arrays, no allocation per frame
function tuned(){const{clips,inv,prev,next,boxes}=D,skin=new Float32Array(CH*B*12),inst=new Float32Array(E*12),pos=new Float32Array(4),model=new Float32Array(B*12),i0=new Int32Array(C),fr=new Float64Array(C);
 const frame=t=>{for(let c=0;c<CH;c++){for(let k=0;k<C;k++){const ph=(t*.5+c*.37+k*.11)%31;i0[k]=ph|0;fr[k]=ph-i0[k]}
  for(let b=0;b<B;b++){let qx=0,qy=0,qz=0,qw=0,px=0,py=0,pz=0;
   for(let k=0;k<C;k++){const o=((k*K+i0[k])*B+b)*7,n=o+B*7,f=fr[k],w=W[k];const ax=clips[o],ay=clips[o+1],az=clips[o+2],aw=clips[o+3],bx=clips[n],by=clips[n+1],bz=clips[n+2],bw=clips[n+3];
    const g=ax*bx+ay*by+az*bz+aw*bw<0?-f:f,h=1-f;let x=ax*h+bx*g,y=ay*h+by*g,z=az*h+bz*g,ww=aw*h+bw*g;let l=1/Math.sqrt(x*x+y*y+z*z+ww*ww);x*=l;y*=l;z*=l;ww*=l;const m=qx*x+qy*y+qz*z+qw*ww<0?-w:w;qx+=x*m;qy+=y*m;qz+=z*m;qw+=ww*m;
    px+=(clips[o+4]+(clips[n+4]-clips[o+4])*f)*w;py+=(clips[o+5]+(clips[n+5]-clips[o+5])*f)*w;pz+=(clips[o+6]+(clips[n+6]-clips[o+6])*f)*w}
   const l=1/Math.sqrt(qx*qx+qy*qy+qz*qz+qw*qw);qx*=l;qy*=l;qz*=l;qw*=l;
   const l0=1-2*(qy*qy+qz*qz),l1=2*(qx*qy-qz*qw),l2=2*(qx*qz+qy*qw),l4=2*(qx*qy+qz*qw),l5=1-2*(qx*qx+qz*qz),l6=2*(qy*qz-qx*qw),l8=2*(qx*qz-qy*qw),l9=2*(qy*qz+qx*qw),l10=1-2*(qx*qx+qy*qy);const mo=b*12;
   if(b===0){model[0]=l0;model[1]=l1;model[2]=l2;model[3]=px;model[4]=l4;model[5]=l5;model[6]=l6;model[7]=py;model[8]=l8;model[9]=l9;model[10]=l10;model[11]=pz}
   else{const pa=((b-1)>>1)*12;for(let r=0;r<12;r+=4){const a0=model[pa+r],a1=model[pa+r+1],a2=model[pa+r+2];model[mo+r]=a0*l0+a1*l4+a2*l8;model[mo+r+1]=a0*l1+a1*l5+a2*l9;model[mo+r+2]=a0*l2+a1*l6+a2*l10;model[mo+r+3]=a0*px+a1*py+a2*pz+model[pa+r+3]}}
   const so=(c*B+b)*12;for(let r=0;r<12;r+=4){const a0=model[mo+r],a1=model[mo+r+1],a2=model[mo+r+2];for(let q=0;q<4;q++)skin[so+r+q]=a0*inv[mo+q]+a1*inv[mo+4+q]+a2*inv[mo+8+q];skin[so+r+3]+=model[mo+r+3]}}}
  const al=(t*.13)%1,h=1-al;for(let e=0;e<E;e++){const o=e*7,d=e*12;const ax=prev[o],ay=prev[o+1],az=prev[o+2],aw=prev[o+3],bx=next[o],by=next[o+1],bz=next[o+2],bw=next[o+3];const g=ax*bx+ay*by+az*bz+aw*bw<0?-al:al;let x=ax*h+bx*g,y=ay*h+by*g,z=az*h+bz*g,w=aw*h+bw*g;const l=1/Math.sqrt(x*x+y*y+z*z+w*w);x*=l;y*=l;z*=l;w*=l;
   inst[d]=1-2*(y*y+z*z);inst[d+1]=2*(x*y-z*w);inst[d+2]=2*(x*z+y*w);inst[d+3]=prev[o+4]+(next[o+4]-prev[o+4])*al;inst[d+4]=2*(x*y+z*w);inst[d+5]=1-2*(x*x+z*z);inst[d+6]=2*(y*z-x*w);inst[d+7]=prev[o+5]+(next[o+5]-prev[o+5])*al;inst[d+8]=2*(x*z-y*w);inst[d+9]=2*(y*z+x*w);inst[d+10]=1-2*(x*x+y*y);inst[d+11]=prev[o+6]+(next[o+6]-prev[o+6])*al}
  let x=(t*.7)%40,y=1,z=(t*.3)%40,vy=0;for(let n=0;n<10;n++){vy-=9.8/60;x+=.1;y+=vy/60;z+=.05;if(y<.5){y=.5;vy=0}for(let i=0;i<X;i++){const o=i*6;const b0=boxes[o],b1=boxes[o+1],b2=boxes[o+2],b3=boxes[o+3],b4=boxes[o+4],b5=boxes[o+5];const dx=x-(x<b0?b0:x>b3?b3:x),dy=y-(y<b1?b1:y>b4?b4:y),dz=z-(z<b2?b2:z>b5?b5:z),d2=dx*dx+dy*dy+dz*dz;if(d2<.25&&d2>1e-9){const d=Math.sqrt(d2),q=(.5-d)/d;x+=dx*q;y+=dy*q;z+=dz*q}}}pos[0]=x;pos[1]=y;pos[2]=z};
 return{frame,skin,inst,pos}}
// --- ordinary: small objects and helper functions, as most TypeScript is written
function ordinary(){const obj=(a,o)=>({q:{x:a[o],y:a[o+1],z:a[o+2],w:a[o+3]},p:{x:a[o+4],y:a[o+5],z:a[o+6]}});
 const clips=[];for(let k=0;k<C;k++){const f=[];for(let i=0;i<K;i++){const b=[];for(let j=0;j<B;j++)b.push(obj(D.clips,((k*K+i)*B+j)*7));f.push(b)}clips.push(f)}
 const inv=[];for(let b=0;b<B;b++)inv.push(Array.from(D.inv.subarray(b*12,b*12+12)));const ents=[];for(let e=0;e<E;e++)ents.push({prev:obj(D.prev,e*7),next:obj(D.next,e*7)});
 const boxes=[];for(let i=0;i<X;i++){const o=i*6,b=D.boxes;boxes.push({min:{x:b[o],y:b[o+1],z:b[o+2]},max:{x:b[o+3],y:b[o+4],z:b[o+5]}})}
 const dot=(a,b)=>a.x*b.x+a.y*b.y+a.z*b.z+a.w*b.w,norm=q=>{const l=1/Math.sqrt(dot(q,q));return{x:q.x*l,y:q.y*l,z:q.z*l,w:q.w*l}};
 const nlerp=(a,b,t)=>{const g=dot(a,b)<0?-t:t,h=1-t;return norm({x:a.x*h+b.x*g,y:a.y*h+b.y*g,z:a.z*h+b.z*g,w:a.w*h+b.w*g})},lerp=(a,b,t)=>({x:a.x+(b.x-a.x)*t,y:a.y+(b.y-a.y)*t,z:a.z+(b.z-a.z)*t});
 const mk=({x,y,z,w},p)=>[1-2*(y*y+z*z),2*(x*y-z*w),2*(x*z+y*w),p.x,2*(x*y+z*w),1-2*(x*x+z*z),2*(y*z-x*w),p.y,2*(x*z-y*w),2*(y*z+x*w),1-2*(x*x+y*y),p.z];
 const mul=(a,b)=>{const o=new Array(12);for(let r=0;r<12;r+=4){for(let c=0;c<4;c++)o[r+c]=a[r]*b[c]+a[r+1]*b[4+c]+a[r+2]*b[8+c];o[r+3]+=a[r+3]}return o};const clamp=(v,a,b)=>v<a?a:v>b?b:v;
 const skin=new Float32Array(CH*B*12),inst=new Float32Array(E*12),pos=new Float32Array(4);
 const frame=t=>{for(let c=0;c<CH;c++){const lay=clips.map((clip,k)=>{const ph=(t*.5+c*.37+k*.11)%31,i=Math.floor(ph);return{a:clip[i],b:clip[i+1],f:ph-i,w:W[k]}});const model=[];
   for(let b=0;b<B;b++){let q={x:0,y:0,z:0,w:0},p={x:0,y:0,z:0};for(const l of lay){const r=nlerp(l.a[b].q,l.b[b].q,l.f),m=dot(q,r)<0?-l.w:l.w,v=lerp(l.a[b].p,l.b[b].p,l.f);q={x:q.x+r.x*m,y:q.y+r.y*m,z:q.z+r.z*m,w:q.w+r.w*m};p={x:p.x+v.x*l.w,y:p.y+v.y*l.w,z:p.z+v.z*l.w}}
    const l=mk(norm(q),p);model.push(b===0?l:mul(model[(b-1)>>1],l));skin.set(mul(model[b],inv[b]),(c*B+b)*12)}}
  const al=(t*.13)%1;ents.forEach((e,i)=>inst.set(mk(nlerp(e.prev.q,e.next.q,al),lerp(e.prev.p,e.next.p,al)),i*12));
  let P={x:(t*.7)%40,y:1,z:(t*.3)%40},vy=0;for(let n=0;n<10;n++){vy-=9.8/60;P={x:P.x+.1,y:P.y+vy/60,z:P.z+.05};if(P.y<.5){P.y=.5;vy=0}for(const b of boxes){const d={x:P.x-clamp(P.x,b.min.x,b.max.x),y:P.y-clamp(P.y,b.min.y,b.max.y),z:P.z-clamp(P.z,b.min.z,b.max.z)},d2=d.x*d.x+d.y*d.y+d.z*d.z;if(d2<.25&&d2>1e-9){const l=Math.sqrt(d2),q=(.5-l)/l;P={x:P.x+d.x*q,y:P.y+d.y*q,z:P.z+d.z*q}}}}pos.set([P.x,P.y,P.z])};
 return{frame,skin,inst,pos}}
async function rust(file){const{instance:{exports:x}}=await WebAssembly.instantiate(await(await fetch(file)).arrayBuffer());const v=(n,l)=>new Float32Array(x.memory.buffer,x[n](),l);
 for(const n of Object.keys(D))v(n,D[n].length).set(D[n]);return{frame:x.frame,skin:v('skin',CH*B*12),inst:v('inst',E*12),pos:v('pos',4)}}
const ch=new MessageChannel();let go;ch.port1.onmessage=()=>go();const yield_=()=>new Promise(r=>{go=r;ch.port2.postMessage(0)});
async function run(im,n){const t=[];const first=[];for(let i=0;i<n+300;i++){const a=performance.now();im.frame(i*.37);const d=performance.now()-a;(i<300?first:t).push(d);await yield_()}t.sort((a,b)=>a-b);first.sort((a,b)=>b-a);const q=p=>+t[Math.min(t.length-1,Math.floor(t.length*p))].toFixed(3);return{median:q(.5),p99:q(.99),p999:q(.999),max:q(1),worstWarmup:+first[0].toFixed(2)}}
const diff=(a,b)=>{let m=0;for(let i=0;i<a.length;i++)m=Math.max(m,Math.abs(a[i]-b[i]));return m};
globalThis.main=async()=>{const im={ordinaryTS:ordinary(),tunedTS:tuned(),rustScalar:await rust('/scalar.wasm'),rustSimd:await rust('/simd.wasm')};
 const ref=im.tunedTS;for(const n in im)im[n].frame(77.7);const check={};for(const n in im)check[n]=['skin','inst','pos'].map(k=>+diff(im[n][k],ref[k]).toExponential(1));
 const names=Object.keys(im),out={ua:navigator.userAgent.match(/Chrome\/\S+/)?.[0],cores:navigator.hardwareConcurrency,check,rounds:[]};
 for(let r=0;r<3;r++){const o={};for(let i=0;i<names.length;i++){const n=names[(i+r)%names.length];o[n]=await run(im[n],3000)}out.rounds.push(o)}return out};
