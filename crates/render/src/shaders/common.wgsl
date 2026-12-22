// What every shader knows. Positions are in metres from the eye, along the axes of the eye's place.

struct View {
    to_screen: mat4x4f,          // moved by a part of a pixel in every picture, which smooths edges over time
    to_screen_steady: mat4x4f,
    to_screen_before: mat4x4f,   // for positions from where the eye was in the last picture
    to_before: mat4x4f,          // from where the eye is to where it was
    right: vec4f,                // scaled to the edge of the screen. w: width in pixels
    up: vec4f,                   // w: height in pixels
    forward: vec4f,              // w: the nearest depth
    sun: vec4f,                  // direction, strength
    sun_color: vec4f,            // w: how strong the sky's own light is
    sky_up: vec4f,               // direction. w: how thick the air is
    above: vec4f,
    horizon: vec4f,              // w: how far from the eye blades of grass stand
    ground: vec4f,               // w: what is shown of the light, as in `Shows`
    air: vec4f,                  // colour of dust in the air. w: how much it hangs low
    numbers: vec4f,              // lamps, seconds, picture number, how far the sun's shadows reach
    volume: vec4f,               // the low corner of the bounced light. w: 1 if there is any
    volume_start: vec4i,         // the same corner in cells, for finding a cell's place in memory
    sun_maps: array<mat4x4f, 5>, // the last one looks down from above, for rain
    wind: vec4f,                 // metres a second. w: seconds at the last picture
    world: vec4f,                // the middle of the world with air around it. w: its radius, or 0 if there is none
    air_blue: vec4f,             // how much a metre of air scatters at the ground. w: how fast it gets thinner
    air_dust: vec4f,             // the colour of the dust in it. w: how much a metre of that hides
    air_eye: vec4f,              // how high the eye is, how high the air goes, how far its map goes, and w as above for dust
    sea: vec4f,                  // how high the eye is above it, the world's radius there. z: 1 if there is any. w: 1 if the eye is in it
    sea_up: vec4f,               // up at the eye. w: the highest crest
    sea_absorbs: vec4f,          // how much of each colour a metre of water takes
    anchor: vec4f,               // where the eye is in its place, less many times 1024 metres
    cloud: vec4f,                // metres above the ground to the lowest and the highest, how much a metre takes, metres between them
    cloud_look: vec4f,           // how much of the sky they cover, how much it rains, 1 if there are any
    cloud_at: vec4f,             // where the eye is in the noise that they are made of
    cloud_turn: vec4f,           // from the eye's axes to those of the clouds
    cloud_map: vec4f,            // the middle of the map of their shadows. w: how far it reaches
    rain: vec4f,                 // how hard it rains, how wet everything is that stands in the open
    rain_falls: vec4f,           // metres a second
    rain_moved: vec4f,           // how far it has fallen so far, less many times 1024 metres
    sky_turn: vec4f,             // how the stars are turned
    globe: vec4f,                // towards a world in the sky. w: the sine of half its angle, or 0 if there is none
    globe_color: vec4f,          // w: from land and seas to bands
    globe_air: vec4f,            // w: how much less haze there is outside of walls and glass
    sky_moved: vec4f,            // turns what is in the sky now to where it was in the last picture
    globe_rings: vec4f,          // the axis of the world in the sky. w: how dense its rings are, or 0
}

// Where something in the sky was in the last picture. Stars and worlds move when the sky turns, and clouds do not.
fn sky_before(far: vec3f) -> vec3f {
    return select(turned(view.sky_moved, far), far, view.cloud_look.z > 0.0);
}

struct Item {
    at: vec4f,                   // w: radius of the edges
    turn: vec4f,
    size: vec4f,                 // w: roughness
    color: vec4f,                // w: metal
    extra: vec4f,                // glow, lines, material, first bone
    before: vec4f,               // where it was. w: first bone then
    turn_before: vec4f,
}

struct Lamp {
    at: vec4f,                   // w: reach
    color: vec4f,                // w: its shadow maps, or -1
    way: vec4f,                  // where it points. w: cosine of its edge, or -2 for all around
    more: vec4f,                 // how much it lights the air, how much of a lens it has, half its width, how even its beam is
    aim: vec4f,                  // where its only map looks, and how wide. w: 0 if it has six
}

// How bright a lamp is in a direction. `along` is the cosine between that and where it points.
fn beam(lamp: Lamp, along: f32) -> f32 {
    let even = smoothstep(lamp.way.w, lamp.way.w + 0.12, along);
    if (lamp.more.y <= 0.0 || lamp.way.w < -1.5) { return even; }
    // About the square of how far out it is, 1 at the edge.
    let out = max(1.0 - along, 0.0) / max(1.0 - lamp.way.w, 1e-4);
    let ring = (sqrt(out) - 0.70) / 0.055;
    // Around the hot middle it fades all the way out. A plateau with an edge looks like a disc that is stuck on the wall.
    let spill = 0.32 * pow(max(1.0 - out, 0.0), 1.7);
    let lens = exp(-out * 9.5) + spill + 0.03 * exp(-ring * ring) * (1.0 - smoothstep(0.9, 1.0, out));
    return mix(even, lens, lamp.more.y);
}

const PI = 3.14159265;

fn turned(q: vec4f, v: vec3f) -> vec3f {
    let t = 2.0 * cross(q.xyz, v);
    return v + q.w * t + cross(q.xyz, t);
}

fn bright(color: vec3f) -> f32 {
    return dot(color, vec3f(0.2126, 0.7152, 0.0722));
}

// A number from 0 to 1 for each pixel that looks random but is spread evenly.
fn grain(pixel: vec2f, picture: f32) -> f32 {
    let moved = pixel + 5.588238 * (picture % 64.0);
    return fract(52.9829189 * fract(dot(moved, vec2f(0.06711056, 0.00583715))));
}

fn mixed(n: u32) -> u32 {
    var x = n * 747796405u + 2891336453u;
    x = ((x >> ((x >> 28u) + 4u)) ^ x) * 277803737u;
    return (x >> 22u) ^ x;
}

fn chance(seed: ptr<function, u32>) -> f32 {
    *seed = mixed(*seed);
    return f32(*seed) / 4294967296.0;
}

// The view is cut into cells: 16 across, 9 up and 24 deep. Each knows which lamps reach it.
const CELLS = vec3u(16u, 9u, 24u);
const CELL_NEAR = 0.4;
const CELL_FAR = 120.0;
const LAMP_WORDS = 8u;
// The world around the eye is cut into blocks too, for what a ray meets outside of the view. They follow the cells.
const BLOCKS = vec3u(24u, 12u, 24u);
const BLOCK = 4.0;             // metres
const FIRST_BLOCK = 3456u;     // 16 * 9 * 24

// Which block a point is in, or a very large number if it is further away than all of them.
fn block_of(at: vec3f) -> u32 {
    let block = floor(at / BLOCK) + vec3f(BLOCKS) * 0.5;
    if (any(block < vec3f(0.0)) || any(block >= vec3f(BLOCKS))) { return 0xFFFFFFFFu; }
    let b = vec3u(block);
    return FIRST_BLOCK + (b.z * BLOCKS.y + b.y) * BLOCKS.x + b.x;
}

fn cell_depth(slice: f32) -> f32 {
    return select(CELL_NEAR * pow(CELL_FAR / CELL_NEAR, (slice - 1.0) / f32(CELLS.z - 1u)), 0.0, slice < 0.5);
}

fn cell_of(uv: vec2f, depth: f32) -> u32 {
    let slice = 1.0 + log(max(depth, CELL_NEAR) / CELL_NEAR) / log(CELL_FAR / CELL_NEAR) * f32(CELLS.z - 1u);
    let z = select(u32(clamp(slice, 1.0, f32(CELLS.z) - 1.0)), 0u, depth < CELL_NEAR);
    let xy = vec2u(clamp(uv, vec2f(0.0), vec2f(0.9999)) * vec2f(CELLS.xy));
    return (z * CELLS.y + xy.y) * CELLS.x + xy.x;
}

// Which of the four points under one of a half-size picture is asked this time.
fn asked_of(half: vec2i, picture: f32) -> vec2i {
    let turn = i32(picture);
    return half * 2 + vec2i(turn & 1, (turn >> 1u) & 1);
}
