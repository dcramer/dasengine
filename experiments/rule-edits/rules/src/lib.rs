#[macro_use]
mod columns;
mod filler;

const EDIT: u32 = 0;
const SPEED: f32 = 4.0;
const TURN: f32 = 0.6;

components! {
    Body {
        x: f64 = 0.0,
        z: f64 = 0.0,
        heading: f32 = 0.0,
    }
    Vitals {
        health: f32 = 100.0,
        // more fields
    }
}

fn walk(b: &mut Body, v: &mut Vitals, tick: u32) {
    for i in 0..b.x.len() {
        // Each bot's wishes depend only on its number and the tick, so both sides agree on them.
        let wish = das_math::sin((tick as f32 + i as f32 * 37.0) * 0.02);
        b.heading[i] += wish * TURN / 60.0;
        let (sin, cos) = das_math::sin_cos(b.heading[i]);
        let speed = SPEED;
        b.x[i] += f64::from(sin * speed / 60.0);
        b.z[i] -= f64::from(cos * speed / 60.0);
        v.health[i] = v.health[i].max(0.0);
        // extra steps
    }
}

// more rules

fn all(e: &mut Everything, tick: u32) {
    let (b, v) = (&mut e.Body, &mut e.Vitals);
    walk(b, v, tick);
    // call more rules
    filler::run(b, v, tick);
}

#[unsafe(no_mangle)]
pub extern "C" fn marker() -> u32 {
    EDIT
}
#[unsafe(no_mangle)]
pub extern "C" fn describe() -> *const u8 {
    DESCRIPTION.as_ptr()
}
#[unsafe(no_mangle)]
pub extern "C" fn describe_length() -> usize {
    DESCRIPTION.len()
}
#[unsafe(no_mangle)]
pub extern "C" fn reserve(bytes: usize) -> *mut u8 {
    Box::leak(vec![0_u64; bytes.div_ceil(8)].into_boxed_slice()).as_mut_ptr().cast()
}
/// # Safety
/// See `everything`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tick(lists: *const *mut u8, count: usize, tick: u32) {
    all(&mut unsafe { everything(lists, count) }, tick);
}
/// # Safety
/// See `everything`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn print(lists: *const *mut u8, count: usize) -> u64 {
    fingerprint(&unsafe { everything(lists, count) })
}
