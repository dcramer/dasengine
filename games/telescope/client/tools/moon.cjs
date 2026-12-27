// Bake the reference bodies.ts lunar shader in the tangent plane of the
// observer. A unit disc lets the game set the angular size independently.
// After night.cjs, import moon, moon_crescent, moon_gibbous, moon_full
// and moon_half together with cargo das import, each as name=path/to/name.gltf.
const {execFileSync} = require('node:child_process');
const fs = require('node:fs');

module.exports = (reference, A, time, moon, {vec, cross, dot, unit, sub, local, radians}) => {
    const dir = local(moon.dir);
    const right = unit(cross(dir, [0,1,0]));
    const up = cross(right, dir);
    const inDisc = v => {
        const w = local(vec(v));
        return unit([dot(w,right), dot(w,up), -dot(w,dir)]);
    };
    const geo = name => A.GeoVector(name, time, true);
    const epochSun = inDisc(Object.fromEntries(['x','y','z'].map(k => [k,geo('Sun')[k]-geo('Moon')[k]])));
    const axis = A.RotationAxis('Moon', time.AddDays(-moon.dist/173.1446));
    const pole = inDisc(axis.north);
    const node = unit(cross(inDisc({x:0,y:0,z:1}),pole));
    const angle = axis.spin * radians;
    const prime = node.map((x,i) => x*Math.cos(angle)+cross(pole,node)[i]*Math.sin(angle));
    const east = cross(pole,prime);

    function map(name, blur=0) {
        const path = reference+'/public/data/moon-'+name+'.webp';
        const [w,h] = execFileSync('identify',['-ping','-format','%w %h',path]).toString().split(' ').map(Number);
        const filter = blur ? ['-blur', '0x'+blur] : [];
        const data = execFileSync('convert',[path,...filter,'-depth','8','gray:-'],{maxBuffer:w*h+1024});
        return (u,v) => data[Math.max(0,Math.min(h-1,Math.floor((1-v)*h)))*w + Math.max(0,Math.min(w-1,Math.floor(u*w)))]/255;
    }
    const [color, sx, sy, shade] = ['color','slope-x','slope-y','shade'].map(name => map(name));
    // About two disc pixels at centre. Sharpen the actual LRO ejecta,
    // before illumination, so no bright halo can leak across the terminator.
    const localMean = map('color', 6);
    const slope = s => (2*s-1)*Math.abs(2*s-1)*0.8;
    const n = 1024;
    // Keep the October Sun's position angle for the other waxing phases. The
    // projected illuminated fraction is (1 + cos(phase angle)) / 2.
    const [dx,dy] = unit(epochSun.slice(0,2));
    function waxing(fraction) {
        const z = 2*fraction-1, r = Math.sqrt(1-z*z);
        return [r*dx,r*dy,z];
    }
    function phase(name, sun) {
        // As in bodies.ts, favour Lommel-Seeliger scattering near full
        // Moon. A small opposition boost brings out the bright rays.
        const f = Math.max(0,(sun[2]-0.75)/0.25);
        const full = f*f*(3-2*f);
        const detail = {moon_full:1, moon_gibbous:0.28, moon_half:0.16}[name] || 0;
        return {name, sun, detail, full, ls:0.45+0.4*full, gain:1.3*(1+0.04*full), pixels:Buffer.alloc(n*n*3)};
    }
    // October's libration tips east towards the observer. For first quarter
    // use east at disc centre, keeping the pole fixed. The Sun then lies
    // in the sky plane (sun.z = 0, exactly 50%).
    const halfEast = unit(cross(pole,[0,0,1]));
    const half = phase('moon_half', halfEast);
    const october = [
        phase('moon', epochSun),
        phase('moon_crescent', waxing(0.22)),
        phase('moon_gibbous', waxing(0.78)),
        phase('moon_full', waxing(0.99)),
    ];
    // Cool foreground scatter plus a weaker albedo-dependent earthshine.
    const scatter = [0.044, 0.057, 0.081];
    bake(prime, east, october);
    // Centre the quarter view at 3° W so the terminator crosses Ptolemaeus,
    // Alphonsus and Arzachel, whose centres lie near 2–3° W.
    bake(cross(halfEast,pole), halfEast, [half], -3*radians);

    function bake(meridian, limb, phases, longitude=0) {
        for (let j=0;j<n;j++) for (let i=0;i<n;i++) {
            // Extend the limb into the outer texels. The disc geometry clips it.
            let x = (2*i+1)/n-1, y = 1-(2*j+1)/n;
            // Leave a filtering gutter around the disc. Carrying every
            // mountain all the way to the square corners wastes pack space.
            if (x*x+y*y > 1.04**2) continue;
            const scale = Math.max(1, Math.hypot(x,y) / 0.99995);
            x /= scale;
            y /= scale;
            const z = Math.sqrt(1-x*x-y*y);
            const p = [x,y,z];
            const u = (longitude+Math.atan2(dot(p,limb), dot(p,meridian)))/(200*radians)+0.5;
            const v = Math.asin(dot(p,pole))/Math.PI+0.5;
            const e = unit(cross(pole,p)), north = cross(p,e);
            const normal = unit(sub(p,e.map((a,k) => 1.2*(slope(sx(u,v))*a+slope(sy(u,v))*north[k]))));
            const base = color(u,v), albedo = base**1.18;
            const fine = base-localMean(u,v);
            // Tycho, Copernicus and Kepler. Favour positive residuals
            // near these ray systems without drawing synthetic spokes.
            const rayField = (lon, lat, width) => Math.exp(-(
                ((200*(u-0.5)-lon)/width)**2 + ((180*(v-0.5)-lat)/width)**2));
            const rays = rayField(-11,-43,28)+rayField(-20,10,17)+rayField(-38,8,12);
            for (const {sun,ls,gain,pixels,detail,full} of phases) {
                const mu = Math.max(dot(normal,sun),0);
                const horizon = shade(u/2+(dot(sun,e)>0 ? 0 : 0.5),v)**2 * 0.5585;
                const t = Math.max(0,Math.min(1,0.5+(Math.asin(dot(p,sun))-horizon)/0.0104));
                const lit = ((1-ls)*1.15*mu+ls*2*mu/(mu+Math.max(z,0.05)))*t*t*(3-2*t);
                // Separate basalt and highlands at opposition. Restore
                // some slope contrast where the Sun is nearly overhead,
                // with the same azimuth as the real illumination.
                const relief = (normal[0]-x)*dx+(normal[1]-y)*dy;
                const contrast = 0.35*(base-0.625)+0.29*relief*z;
                const sharp = fine*0.67+rays*Math.max(0,fine)*0.55;
                const sunlight = Math.max(0,albedo+detail*sharp+full*contrast)*lit*gain;
                const shadow = 1/(1+sunlight*40);
                for (let k=0;k<3;k++) {
                    const fill = 0.012 + albedo*0.0156 + shadow*(scatter[k]+albedo*0.032);
                    // Roll off bright ejecta before clipping, preserving the original October exposure.
                    let light = sunlight+fill;
                    if (full && light > 0.68) light = 0.91-0.23*Math.exp((0.68-light)/0.23);
                    else if (sun !== epochSun && light > 0.75) light = 1-0.25*Math.exp(-4*(light-0.75));
                    pixels[(j*n+i)*3+k] = Math.round(255*Math.min(1, Math.sqrt(light)));
                }
            }
        }
    }

    const count=192, points=[[0,0,0]], indices=[];
    for (let i=0;i<count;i++) {
        const a=2*Math.PI*i/count;
        points.push([Math.cos(a),Math.sin(a),0]);
        indices.push(0,i+1,(i+1)%count+1);
    }
    const arrays = [new Float32Array(points.flat()),new Float32Array(points.flatMap(() => [0,0,1])),
        new Float32Array(points.flatMap(([x,y])=>[(x+1)/2,(1-y)/2])),new Uint16Array(indices)];
    const data = Buffer.concat(arrays.map(a => Buffer.from(a.buffer)));
    const bufferViews = [];
    let offset=0;
    for (const a of arrays) {
        bufferViews.push({buffer:0, byteOffset:offset, byteLength:a.byteLength});
        offset+=a.byteLength;
    }
    fs.writeFileSync('moon.bin',data);
    const model = {
        asset:{version:'2.0'}, scene:0, scenes:[{nodes:[0]}], nodes:[{mesh:0}],
        buffers:[{uri:'moon.bin',byteLength:data.length}],bufferViews,
        accessors:['VEC3','VEC3','VEC2','SCALAR'].map((type,i)=>({type,bufferView:i,componentType:i===3?5123:5126,
            count:i===3?indices.length:points.length,...(i===0?{min:[-1,-1,0],max:[1,1,0]}:{})})),
        textures:[{source:0}],
        materials:[{pbrMetallicRoughness:{baseColorTexture:{index:0},metallicFactor:0},emissiveFactor:[1,1,1]}],
        meshes:[{primitives:[{attributes:{POSITION:0,NORMAL:1,TEXCOORD_0:2},indices:3,material:0}]}],
    };
    for (const {name,pixels} of [...october,half]) {
        const uri = name+'.png';
        execFileSync('convert',['-size',n+'x'+n,'-depth','8','rgb:-',uri],{input:pixels});
        fs.writeFileSync(name+'.gltf',JSON.stringify({...model, images:[{uri}]}));
    }
};
