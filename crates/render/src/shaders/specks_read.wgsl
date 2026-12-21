// What is known about each speck: a spark, a drop, a grain of dust. Follows common.wgsl.

struct Speck {
    at: vec4f,          // from the eye. w: seconds since it was made
    way: vec4f,         // metres a second. w: how many seconds it lives, or 0 if there is none
    pull: vec4f,        // metres a second, each second. w: its size from 0 to 1 between the smallest and the largest
    light: vec4f,       // what falls on it. w: its kind, and 0.5 more once it lies still
}

struct SpeckKind {
    moves: vec4f,       // how much of the pull it feels, how fast the air slows it, how much of the wind, swirls in metres a second
    size: vec4f,        // smallest, largest, how many times as large at the end, seconds of its path that are drawn
    first: vec4f,       // colour at first. w: glow
    last: vec4f,        // colour at the end. w: glow
    look: vec4f,        // shape, how much it hides, how it bounces: less than 0 flies through everything
}

struct Birth {
    at: vec4f,          // w: how many
    way: vec4f,         // where most of them go. w: cosine of the widest angle to that
    moves: vec4f,       // of what throws them out. w: seconds over which they come
    pull: vec4f,        // w: kind
    speed: vec4f,       // slowest, fastest, shortest and longest life
    more: vec4f,        // radius that they start in, seed
}

struct Specks {
    numbers: vec4u,     // the first that lives, how many there may be, how many are new, how many births
    first_new: vec4u,
    shift: vec4f,       // how far the eye moved. w: seconds that passed
    kinds: array<SpeckKind, 48>,
    births: array<Birth, 64>,
}

const LINE = 0u;
const BALL = 1u;
const SOFT = 2u;
const DROP = 3u;
