struct Look {
    eye: vec4f,       // the darkest and brightest it gets used to, seconds since the last picture, how much of it
    color: vec4f,     // a tint over everything. w: strength of colour
    edge: vec4f,      // colour of the edges of the picture, such as red when hurt. w: how much
    extra: vec4f,     // glow, darkness at the corners, grain, sharpness
    dark: vec4f,      // a tint of dark parts. w: contrast
    light: vec4f,     // a tint of bright parts. w: how much bright and dark parts are evened out
    lens: vec4f,      // metres to what is sharp, how large a point far behind it gets, shutter time, blur radius
    way: vec4f,       // 1 if left and right change places
}

// How bright something is, in steps of twice as much, as a place in the block of `levels`.
const LEVEL_LOW = -9.0;
const LEVEL_HIGH = 7.0;

fn level_of(light: f32) -> f32 {
    return clamp((log2(max(light, 1e-5)) - LEVEL_LOW) / (LEVEL_HIGH - LEVEL_LOW), 0.0, 1.0);
}
