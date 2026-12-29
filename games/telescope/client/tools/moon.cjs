// Bake the reference bodies.ts lunar shader in the tangent plane of the
// observer. A unit disc lets the game set the angular size independently.
// After night.cjs, import moon, moon_crescent, moon_gibbous, moon_full
// and moon_half together with cargo das import, each as name=path/to/name.gltf.
// Import into a staging file, then run node moon.cjs STAGED.pack CERTIFIED.pack
// to bound BC7 overshoot and keep the certified first-quarter texture intact.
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
        const detail = {moon_full:1, moon_crescent:0.42, moon_gibbous:0.48, moon_half:0.16}[name] || 0;
        const grazing = name==='moon_crescent' || name==='moon_gibbous';
        return {name, sun, detail, full, grazing, ls:0.45+0.4*full, gain:1.3*(1+0.04*full), pixels:Buffer.alloc(n*n*3)};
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

    // Detect bright, narrow ridges in the survey radiating from each
    // crater. Require the ridge to continue on both sides along the ray.
    // This leaves isolated bright pixels and smooth plains alone.
    function filaments(u,v) {
        const c = Math.cos((v-0.5)*Math.PI);
        let light = 0;
        for (const [lon,lat,width] of [[-11.36,-43.31,36],[-20.08,9.62,21],[-38.01,8.12,14]]) {
            const x = (200*(u-0.5)-lon)*c, y = 180*(v-0.5)-lat;
            const d = Math.hypot(x,y);
            if (d < 1 || d > 2*width) continue;
            const sample = (along,across) => color(u+(along*x-across*y)/(d*c*200),
                                                   v+(along*y+across*x)/(d*180));
            // Narrow strands near the rim spread into broad fans. Take
            // the weaker flank to reject the edge of a dark mare.
            function ridge(span) {
                const crest = a => sample(a,0)-Math.max(sample(a,span),sample(a,-span));
                return Math.min(crest(0),crest(-0.5*span),crest(0.5*span));
            }
            const line = Math.max(0,ridge(0.26),0.8*ridge(0.58+0.018*d));
            // Longer runs of bright ejecta persist where individual
            // strands disappear under filtering. Average along the ray
            // before comparing the two banks, especially around Tycho.
            const run = b => (sample(-0.42,b)+2*sample(0,b)+sample(0.42,b))/4;
            const span = 0.9+0.025*d;
            const fan = Math.max(0,run(0)-Math.max(run(-span),run(span)));
            light += Math.exp(-(d*d)/(width*width))*(1.7*line+1.3*fan);
        }
        return light;
    }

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
            for (const {name,sun,ls,gain,pixels,detail,full,grazing} of phases) {
                const incidence = dot(p,sun);
                // Low Sun exaggerates the slope across each crater. Restore
                // relief lost to sampling only near the terminator, before
                // shadowing, so a ridge cannot light the floor behind it.
                const low = grazing ? Math.max(0,1-Math.max(0,incidence)/0.56) : 0;
                const facing = dot(normal,sun);
                const mu = Math.max(0,facing+0.52*low*(facing-incidence));
                const horizon = shade(u/2+(dot(sun,e)>0 ? 0 : 0.5),v)**2 * 0.5585;
                const penumbra = grazing ? 0.0088 : 0.0104;
                const t = Math.max(0,Math.min(1,0.5+(Math.asin(incidence)-horizon)/penumbra));
                const lit = ((1-ls)*1.15*mu+ls*2*mu/(mu+Math.max(z,0.05)))*t*t*(3-2*t);
                // Separate basalt and highlands at opposition. Restore
                // some slope contrast where the Sun is nearly overhead,
                // with the same azimuth as the real illumination.
                const relief = (normal[0]-x)*dx+(normal[1]-y)*dy;
                const contrast = 0.35*(base-0.625)+0.29*relief*z;
                const sharp = fine*0.67+rays*Math.max(0,fine)*0.55;
                // Only at opposition, restore the shadows on steep inner
                // walls. Gate the fine residual by slope to avoid raising
                // the noise floor in bright, level terrain.
                let rims = 0;
                if (name === 'moon_full') {
                    const highland = Math.max(0,Math.min(1,(base-0.49)*6));
                    const steep = Math.min(1,Math.hypot(...sub(normal,p))*8);
                    rims = highland*z*(0.88*Math.min(0,relief)+(0.42+0.8*steep)*fine)
                        +filaments(u,v)*(1+0.55*highland);
                }
                const terrain = grazing ? 0.15*(base-0.63) : 0;
                const sunlight = Math.max(0,albedo+terrain+detail*sharp+full*contrast)*lit*gain;
                const shadow = 1/(1+sunlight*40);
                for (let k=0;k<3;k++) {
                    const fill = grazing
                        ? 0.009+albedo*0.013+(0.42*scatter[k]+albedo*0.017)/(1+sunlight*16)
                        : 0.012+albedo*0.0156+shadow*(scatter[k]+albedo*0.032);
                    // Roll off bright ejecta before clipping, preserving the original October exposure.
                    let light = sunlight+fill;
                    if (name === 'moon_full') {
                        // Keep room for slope detail above the shoulder.
                        // Apply it after compression so bright terrain
                        // retains the contrast of the darker maria.
                        if (light > 0.68) light = 0.91-0.23*Math.exp((0.68-light)/0.23);
                        light = Math.max(0,0.77*light+rims*lit);
                        if (light > 0.68) light = 0.778-0.098*Math.exp((0.68-light)/0.098);
                    } else if (grazing) {
                        if (light > 0.65) light = 0.93-0.28*Math.exp((0.65-light)/0.28);
                    } else if (sun !== epochSun && light > 0.75) light = 1-0.25*Math.exp(-4*(light-0.75));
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

// The DAS encoder can reuse a nearby BC7 block or extrapolate endpoints.
// Finish only the requested colour planes, leaving all other records intact.
function finishSkins(file, names, edit, frozen) {
    const {gunzipSync,gzipSync} = require('node:zlib');
    const data = gunzipSync(fs.readFileSync(file));
    if (data.toString('ascii',0,4)!=='DAS1') throw Error('Reimport the models with the DAS1 importer');
    const skins = [];
    let pos = 13;
    for (let i=0;i<data.readUInt32LE(9);i++) {
        const len = data.readUInt32LE(pos);
        skins.push(data.toString('utf8',pos+4,pos+4+len).split(' ')[0]);
        pos += 4+len;
    }
    // ImageMagick revisions can round a filtered pixel differently and
    // change many subsequent BC7 choices. Preserve the original records
    // for locked maps when updating other skins in an existing pack.
    const original = frozen && gunzipSync(frozen.pack);
    const directory = 9+data.readUInt32LE(5);
    if (original && (!skins.includes(frozen.name) || !data.subarray(0,directory).equals(original.subarray(0,directory))))
        throw Error('Different pack layout. Import the same models in the certified order.');
    for (let at=directory;at<data.length;at+=5+data.readUInt32LE(at+1)) {
        if (data[at]!==1) continue;
        const name = skins[data.readUInt32LE(at+5)];
        if (name===frozen?.name) {
            if (!data.subarray(at,at+17).equals(original.subarray(at,at+17)))
                throw Error('Mismatched skin record. Use a certified pack with the same LODs.');
            original.copy(data,at,at,at+5+data.readUInt32LE(at+1));
            continue;
        }
        if (!names.includes(name)) continue;
        let p = at+13;
        for (let i=0;i<data.readUInt32LE(at+9);i++) {
            const w = 1024>>data.readUInt32LE(p);
            edit(data.subarray(p+4,p+4+w*w),w,name);
            p += 4+2*w*w; // colour and normal blocks
        }
    }
    fs.writeFileSync(file,gzipSync(data,{level:9}));
}
module.exports.finishSkins = finishSkins;

if (require.main === module) {
    const quarter = process.argv[3] && {name:'moon_half',pack:fs.readFileSync(process.argv[3])};
    finishSkins(process.argv[2],['moon_full'],bytes => {
        // DAS writes mode 5 or 6. Each has six 7-bit RGB endpoints.
        // With either expansion rule 113 becomes at most 227. Leave
        // alpha, shared low bits and the fitted interpolation weights.
        for (let block=0;block<bytes.length;block+=16) {
            const start = bytes[block]&32 ? 8 : 7;
            for (let bit=start;bit<start+42;bit+=7) {
                const at = block+(bit>>3), shift = bit&7;
                const word = bytes.readUInt16LE(at);
                if (((word>>shift)&127)>113)
                    bytes.writeUInt16LE((word&~(127<<shift))|(113<<shift),at);
            }
        }
    },quarter);
}
