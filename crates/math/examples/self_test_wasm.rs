//! Built for the browser by the `server_and_browser_agree` test.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn self_test(count: u32) -> u64 {
    das_math::self_test(count)
}

fn main() {}
