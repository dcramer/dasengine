// Offline companion to sky_assets.cjs. See data/CREDITS.md for sources and regeneration.
const fs = require('node:fs');
const path = require('node:path');
const {execFileSync} = require('node:child_process');
const client = path.resolve(__dirname, '..');
const root = path.resolve(process.argv[2]);
const data = path.join(root, 'public/data');
const read = name => JSON.parse(fs.readFileSync(path.join(data, name + '.json')));
const rad = Math.PI / 180;

function gaia() {
    const fields = read('fields').fields.sort((a,b) => b[4] - a[4]);
    const seen = new Set(), chunks = [];
    for (const [id, ra, dec, radius] of fields) {
        const rows = fs.readFileSync(path.join(data, 'fields', id + '.bin'));
        const block = Buffer.alloc(16 + rows.length / 8 * 6);
        block.writeFloatLE(ra, 0);
        block.writeFloatLE(dec, 4);
        block.writeFloatLE(radius, 8);
        let offset = 16, previous = 0;
        for (let i = 0; i < rows.length; i += 8) {
            const a = rows.readUInt32LE(i), b = rows.readUInt32LE(i+4);
            // Prefer the deeper survey at a shared J2000 position.
            const key = (a >>> 10) * 4194304 + (b >>> 10);
            if (seen.has(key)) continue;
            seen.add(key);
            // Orthographic east and north in microradians, including near Polaris.
            const delta = ((a >>> 10) * 360 / 4194304 - ra) * rad;
            const d = ((b >>> 10) * 180 / 4194304 - 90) * rad;
            const east = Math.cos(d) * Math.sin(delta);
            const north = Math.cos(dec*rad)*Math.sin(d) - Math.sin(dec*rad)*Math.cos(d)*Math.cos(delta);
            const mag = (a & 1023) - 500; // 0.02 mag steps from 8.0
            if (mag < previous || mag > 511) throw Error('Sort ' + id + ' by increasing magnitude');
            previous = mag;
            offset = block.writeInt16LE(Math.round(east * 1e6), offset);
            offset = block.writeInt16LE(Math.round(north * 1e6), offset);
            offset = block.writeUInt16LE((mag << 7) | ((b & 1023) >> 3), offset);
        }
        block.writeUInt32LE((offset-16)/6, 12);
        chunks.push(block.subarray(0, offset));
    }
    fs.writeFileSync(path.join(client, 'data/gaia_fields.bin'), Buffer.concat(chunks));
    console.log(fields.length, 'fields,', seen.size, 'distinct stars');
}

function objects() {
    const atlas = require(path.join(root, 'src/data/atlas.json'));
    // Use the survey cutout centres in tools/build-sky.py for registration
    // and the peaks in src/sky/catalog.ts for visual surface brightness.
    const original = {
        M31:[10.6847,41.269,16.6], M33:[23.462,30.66,20.2], M51:[202.47,47.23,18],
        M81:[148.888,69.065,17], M82:[148.968,69.68,17.6], M104:[190,-11.623,16.6],
        M57:[283.396,33.029,17.6], M27:[299.9016,22.7211,19], M8:[270.95,-24.38,18.3],
        M17:[275.2,-16.17,18], M1:[83.633,22.014,20], M42:[83.8186,-5.3897,16.2],
    };
    const list = Object.entries(read('deep/index')).map(([id, map]) => {
        const [ra, dec, sb] = original[id];
        return {id, ra, dec, sb, line:['M57','M27','M8','M17','M1','M42'].includes(id), ...map};
    });
    for (const [id, map] of Object.entries(read('deep/atlas'))) {
        const {ra, dec, kind} = atlas[id];
        const line = kind === 'planetary' || (kind === 'nebula' && id !== 'M78');
        list.push({id, ra, dec, line, ...map});
    }
    // These six targets use analytic profiles in deepsky.ts, with no survey WebP.
    const centres = new Map(read('fields').fields.map(([id,ra,dec]) => [id,[ra,dec]]));
    for (const [id, half, core, sb] of [
        ['M13',11,.10,18.2], ['M22',14,.13,18.9], ['M5',11,.08,18],
        ['M15',8,.055,17.2], ['M11',8,.4,21.3], ['NGC7662',.4,0,15.8],
    ]) {
        const [ra,dec] = centres.get(id);
        list.push({id,ra,dec,half,core,sb,line:core === 0});
    }
    return list.filter(o => o.dec > -45);
}

// Circular tangent plane. Undo the importer's half turn around Y so +X
// is west, +Y north and +Z faces the observer when the model is loaded.
function disc(dir) {
    const points = [[0,0,0]], order = [];
    for (let i=0; i<64; i++) {
        const t = i*Math.PI/32;
        points.push([-Math.cos(t),Math.sin(t),0]);
        order.push(0,i+1,(i+1)%64+1);
    }
    const arrays = [new Float32Array(points.flat()), new Float32Array(points.flatMap(()=>[0,0,-1])),
        new Float32Array(points.flatMap(([x,y])=>[(1-x)/2,(1-y)/2])), new Uint16Array(order)];
    let size = 0;
    const bufferViews = arrays.map(a => {
        const view = {buffer:0,byteOffset:size,byteLength:a.byteLength};
        size += a.byteLength;
        return view;
    });
    fs.writeFileSync(path.join(dir,'disc.bin'), Buffer.concat(arrays.map(a=>Buffer.from(a.buffer))));
    return {
        asset:{version:'2.0'}, scene:0, scenes:[{nodes:[0]}], nodes:[{mesh:0}],
        buffers:[{uri:'disc.bin',byteLength:size}], bufferViews,
        accessors:['VEC3','VEC3','VEC2','SCALAR'].map((type,i)=>({type,bufferView:i,componentType:i===3?5123:5126,
            count:i===3?order.length:points.length,...(i===0?{min:[-1,-1,0],max:[1,1,0]}:{})})),
        textures:[{source:0}],
        materials:[{pbrMetallicRoughness:{baseColorTexture:{index:0},metallicFactor:0},emissiveFactor:[1,1,1]}],
        meshes:[{primitives:[{attributes:{POSITION:0,NORMAL:1,TEXCOORD_0:2},indices:3,material:0}]}],
    };
}

function bake(dir, list) {
    const model = disc(dir), models = [];
    // Reserve whole skins for four extended targets with high-resolution
    // source imagery. Group the rest by resolution, four per shared skin.
    const large = new Set(['M31','M33','M42','M8']);
    const fine = new Set(['M17','M27','M51','M57','M82','M104','M1','M16',
        'NGC7000','NGC6960','NGC6992','NGC2237','IC434','M20','M101','M81',
        'NGC2024','NGC253','M4','M3']);
    const size = id => large.has(id) ? 1024 : fine.has(id) ? 512 : 256;
    list.sort((a,b) => size(b.id) - size(a.id));
    for (const {id,core} of list) {
        const n = size(id);
        const source = core === undefined ? execFileSync('python3', ['-c', `
from PIL import Image, ImageChops
import sys
r,g,b = Image.open(sys.argv[1]).convert('RGB').split()
sys.stdout.buffer.write(ImageChops.lighter(r, ImageChops.lighter(g,b)).resize((${n},${n})).tobytes())
`, path.join(data,'deep',id+'.webp')], {maxBuffer:n*n*2}) : null;
        const pixels = Buffer.alloc(n*n);
        const fade = x => {
            x = Math.max(0,Math.min(1,x));
            return 1-x*x*(3-2*x);
        };
        for (let i=0; i<pixels.length; i++) {
            const r = Math.hypot(2*(i%n)+1-n,2*Math.floor(i/n)+1-n)/n;
            let light;
            if (source) light = (source[i]/255)**2.4 * fade((r-.9)/.1);
            else if (core) light = .85/(1+(r/core)**2)**1.05 * fade((r-.5)/.5);
            else light = fade((r-.42)/.18) * (1-.25*fade(r/.3));
            // The importer expects sRGB and builds mipmaps in linear light.
            pixels[i] = Math.round(255*(light <= .0031308 ? 12.92*light : 1.055*light**(1/2.4)-.055));
        }
        const png = id+'.png';
        execFileSync('python3', ['-c', `
from PIL import Image
import sys
Image.frombytes('L', (${n},${n}), sys.stdin.buffer.read()).convert('RGB').save(sys.argv[1])
`, path.join(dir,png)], {input:pixels});
        const gltf = path.join(dir,id+'.gltf');
        fs.writeFileSync(gltf,JSON.stringify({...model,images:[{uri:png}]}));
        models.push('pixels='+n/2, id+'='+gltf);
    }
    execFileSync('cargo',['das','import',path.join(client,'assets/deep.pack'),...models],{stdio:'inherit'});
    const f = v => Number.isInteger(v) ? v+'.0' : String(Number(v.toPrecision(7)));
    const rows = list.map(({id,ra,dec,half,sb,line,resolved=[]}) =>
        `    Deep::new("${id}", ${[ra,dec,half,sb].map(f).join(', ')}, ${line}, &[${resolved.map(f).join(', ')}]),`);
    fs.writeFileSync(path.join(client,'data/deep_atlas.rs'),
        '// Generated by deep_sky.cjs. J2000 degrees, half width in arcmin, peak mag/arcsec², line emission, resolved fractions.\n[\n'+rows.join('\n')+'\n]\n');
    console.log(rows.length,'deep-sky objects');
}

gaia();
const dir = fs.mkdtempSync(path.join(require('node:os').tmpdir(),'deep-'));
try { bake(dir, objects()); } finally { fs.rmSync(dir,{recursive:true}); }
