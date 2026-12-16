//! Tests behind the promises in trust.toml.
#![allow(clippy::disallowed_methods)] // The platform's own maths is the reference here.

use std::{hint::black_box, path::Path, process::Command, time::Instant};

const INPUTS: u32 = 1_000_000;

#[test]
fn server_and_browser_agree() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let target = root.join("target/browser-tests");
    // RUSTFLAGS is inherited, so a planted fault is planted on both sides.
    let built = Command::new(env!("CARGO"))
        .args(["build", "--quiet", "--release", "--target", "wasm32-unknown-unknown"])
        .args(["--package", "das_math", "--example", "self_test_wasm", "--target-dir"])
        .arg(&target)
        .current_dir(&root)
        .status()
        .expect("cargo runs");
    assert!(built.success(), "the browser build failed; see the errors above");
    let wasm = target.join("wasm32-unknown-unknown/release/examples/self_test_wasm.wasm");
    // Node uses V8, the same engine as Chrome and Edge.
    let script = "const m=await WebAssembly.instantiate(require('fs').readFileSync(process.argv[1]));\
        console.log(BigInt.asUintN(64,m.instance.exports.self_test(+process.argv[2])).toString())";
    let out = Command::new("node")
        .args(["-e", &format!("(async()=>{{{script}}})()")])
        .arg(&wasm)
        .arg(INPUTS.to_string())
        .output()
        .expect("node runs; install Node 22 or later");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let browser: u64 = String::from_utf8_lossy(&out.stdout).trim().parse().expect("a number");
    assert_eq!(das_math::self_test(INPUTS), browser, "server and browser results differ");
}

#[test]
fn close_to_double_precision() {
    // How many representable numbers apart are the two results?
    fn steps(ours: f32, exact: f64) -> i64 {
        let key = |v: f32| {
            let bits = i64::from(v.to_bits());
            if bits >= 1 << 31 { (1 << 31) - bits } else { bits }
        };
        (key(ours) - key(exact as f32)).abs()
    }
    // Powers over the whole useful range, not only one exponent.
    let mut worst_power = 0;
    for i in 0..1_000_000_u32 {
        let x = 1.02_f32.powi((i % 2_000) as i32 - 1_000);
        let y = ((i / 2_000) as f32 - 250.0) * 0.037;
        let exact = f64::from(x).powf(f64::from(y));
        if exact > 1e-37 && exact < 3e38 {
            worst_power = worst_power.max(steps(das_math::powf(x, y), exact));
        }
    }
    assert!(worst_power <= 1, "powf is {worst_power} steps from the exact value");
    assert_eq!(das_math::powf(2.0, 10.0), 1024.0);
    assert_eq!(das_math::powf(-2.0, 3.0), -8.0);
    let mut worst = [("sin", 0), ("cos", 0), ("exp", 0), ("ln", 0), ("powf", 0), ("atan2", 0)];
    for i in 0..400_000_u32 {
        let x = (i as f32 - 200_000.0) * 0.000_731;
        let wide = f64::from(x);
        let positive = x.abs() + 0.001;
        let found = [
            steps(das_math::sin(x), wide.sin()),
            steps(das_math::cos(x), wide.cos()),
            steps(das_math::exp(x * 0.1), f64::from(x * 0.1).exp()),
            steps(das_math::ln(positive), f64::from(positive).ln()),
            steps(das_math::powf(positive, 1.7), f64::from(positive).powf(f64::from(1.7_f32))),
            steps(das_math::atan2(x, 3.0), wide.atan2(3.0)),
        ];
        for (slot, steps) in worst.iter_mut().zip(found) {
            slot.1 = slot.1.max(steps);
        }
    }
    println!("worst error, in steps: {worst:?}");
    assert!(worst.iter().all(|(_, steps)| *steps <= 1), "too far from the exact value: {worst:?}");
}

#[test]
fn strange_values_do_not_panic() {
    let mut bits = 1_u32;
    for _ in 0..200_000 {
        bits = bits.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let (a, b) = (f32::from_bits(bits), f32::from_bits(bits.rotate_left(13)));
        for value in [a, f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::MIN_POSITIVE, 0.0, -0.0] {
            black_box((das_math::sin_cos(value), das_math::tan(value), das_math::exp(value)));
            black_box((das_math::asin(value), das_math::acos(value), das_math::ln(value)));
            black_box((das_math::atan2(value, b), das_math::powf(value, b)));
        }
    }
    assert!(das_math::sin(f32::INFINITY).is_nan());
    assert_eq!(das_math::powf(0.0, 0.0), 1.0);
}

#[test]
#[ignore = "budget: run in release by cargo xtask check"]
fn budget_sin_and_powf() {
    fn best(mut run: impl FnMut(f32) -> f32) -> f64 {
        (0..15)
            .map(|_| {
                let start = Instant::now();
                let mut sum = 0.0;
                for i in 0..200_000_u32 {
                    sum += run(black_box(i as f32 * 0.001 + 0.001));
                }
                black_box(sum);
                start.elapsed().as_secs_f64() * 1e9 / 200_000.0
            })
            .fold(f64::MAX, f64::min)
    }
    let (sin, std_sin) = (best(das_math::sin), best(f32::sin));
    let (pow, std_pow) = (best(|x| das_math::powf(x, 1.7)), best(|x| x.powf(1.7)));
    println!("sin {sin:.1} ns (standard {std_sin:.1}), powf {pow:.1} ns (standard {std_pow:.1})");
    assert!(sin < 25.0 && pow < 30.0, "over budget: sin {sin:.1} ns, powf {pow:.1} ns");
}
