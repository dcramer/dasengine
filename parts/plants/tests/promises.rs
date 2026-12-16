//! Tests behind the promises in trust.toml.

use das_math::{Random, Vec3};
use das_plants::{Blades, LEVELS, Plant, Shape, Size};
use std::time::Instant;

const ALL: &str = "
matter 1                 // for others
plant 1 tree leaves 0.27 0.40 0.12 bark 0.36 0.30 0.24 leaf 0.62 crown 0.42 start 0.30
plant 2 pine leaves 0.19 0.33 0.17 leaf 0.72 crown 0.24 start 0.16
plant 3 bush leaf 0.30 crown 0.75
plant 4 fern leaf 0.16 crown 0.9
plant 5 stone color 0.45 0.43 0.40 surface rock
";
const SIZES: [Size; 5] = [
    Size { tall: 9.0, trunk: 0.26 },
    Size { tall: 11.0, trunk: 0.2 },
    Size { tall: 1.2, trunk: 0.0 },
    Size { tall: 0.7, trunk: 0.0 },
    Size { tall: 1.6, trunk: 1.1 },
];

fn all() -> Vec<(Plant, Size)> {
    Plant::read(ALL).unwrap().into_values().zip(SIZES).collect()
}

/// The highest point, and the furthest to the side.
fn extent(shape: &Shape) -> (f32, f32) {
    let side = |at: Vec3| (at.x * at.x + at.z * at.z).sqrt();
    shape.points.iter().fold((0.0, 0.0), |(high, wide), p| (p.at.y.max(high), side(p.at).max(wide)))
}

fn check(shape: &Shape, what: &str) {
    assert!(shape.order.len().is_multiple_of(3), "{what}");
    assert!(shape.order.iter().all(|i| (*i as usize) < shape.points.len()), "{what} has loose triangles");
    for p in &shape.points {
        assert!(p.at.is_finite() && p.color.is_finite() && p.bends.is_finite(), "{what}: {p:?}");
        assert!((p.facing.length() - 1.0).abs() < 1e-2, "{what} faces nowhere: {p:?}");
    }
}

#[test]
fn every_level_is_sound_and_about_as_large_as_the_finest() {
    for (which, (plant, size)) in all().into_iter().enumerate() {
        for form in 0..12 {
            let mut before = usize::MAX;
            let finest = extent(&plant.grow(size, form, 0));
            for level in 0..LEVELS {
                let what = format!("plant {} with form {form} at level {level}", which + 1);
                let shape = plant.grow(size, form, level);
                check(&shape, &what);
                let many = shape.order.len() / 3;
                assert!(many > 0 && many < before, "{what} has {many} triangles, and the finer one {before}");
                before = many;
                let (high, wide) = extent(&shape);
                // Coarse twigs are larger, and their corners are empty.
                assert!(
                    (-0.2..0.3).contains(&(high / finest.0 - 1.0)),
                    "{what} is {high} m high, not {}",
                    finest.0
                );
                assert!(
                    (-0.2..0.5).contains(&(wide / finest.1 - 1.0)),
                    "{what} is {wide} m wide, not {}",
                    finest.1
                );
            }
            assert!(before <= 60, "{before} triangles far away");
        }
    }
}

#[test]
fn the_same_number_grows_the_same_plant_and_another_number_another() {
    for (plant, size) in all() {
        assert!(plant.grow(size, 7, 1) == plant.grow(size, 7, 1));
        assert!(plant.grow(size, 7, 1) != plant.grow(size, 8, 1));
    }
    // The same on every machine: this number was made on an x86 processor.
    let mut sum = 0_u64;
    for (plant, size) in all() {
        for p in &plant.grow(size, 3, 1).points {
            for part in p.at.to_array().into_iter().chain(p.facing.to_array()) {
                sum = sum.rotate_left(7) ^ u64::from(part.to_bits());
            }
        }
    }
    println!("plants: {sum:#x}");
    assert_eq!(sum, SAME);
}
const SAME: u64 = 0x2a04_6576_3048_5ff4;

#[test]
fn a_plant_survives_being_sent_and_damaged_bytes_are_no_plant_or_a_sound_one() {
    let mut random = Random::new(3);
    for (plant, size) in all() {
        let bytes = plant.to_bytes();
        assert_eq!(Plant::from_bytes(&bytes), Some(plant));
        for _ in 0..300 {
            let mut damaged = bytes;
            damaged[random.below(Plant::BYTES as u32) as usize] ^= 1 << random.below(8);
            if let Some(plant) = Plant::from_bytes(&damaged) {
                check(&plant.grow(size, 1, 2), "a damaged plant");
            }
        }
        assert_eq!(Plant::from_bytes(&bytes[1..]), None);
    }
}

#[test]
fn odd_sizes_are_harmless() {
    for (plant, _) in all() {
        for tall in [f32::NAN, f32::INFINITY, -5.0, 0.0, 1e9] {
            for trunk in [f32::NAN, -1.0, 0.0, 1e9] {
                let shape = plant.grow(Size { tall, trunk }, u32::MAX, 200);
                check(&shape, "an odd size");
            }
        }
    }
}

#[test]
fn mistakes_are_explained() {
    for (line, says) in [
        ("plant", "needs a number and a kind"),
        ("plant 1 palm", "tree, pine, bush, fern, stone"),
        ("plant 1 tree tall 3", "tall is not known here. Use leaves"),
        ("plant 1 tree leaf", "leaf needs a number"),
        ("plant 1 tree leaf 99", "must be from 0.02 to 3"),
        ("plant 1 stone surface cheese", "cheese is not a surface. There is "),
    ] {
        let error = Plant::read(&format!("\n{line}")).unwrap_err();
        assert!(error.starts_with("line 2: ") && error.contains(says), "{line}: {error}");
    }
}

#[test]
fn a_blade_of_grass_stands_on_its_foot_and_sinks_in_at_the_end() {
    let blades = Blades { color: Vec3::new(0.3, 0.4, 0.2), tall: 0.4, thick: 50.0 };
    let mut random = Random::new(1);
    for finer in [0, 1] {
        let mut shape = Shape::default();
        let (foot, up) = (Vec3::new(3.0, 1.0, -2.0), Vec3::new(0.6, 0.8, 0.0));
        blades.add(&mut shape, foot, up, finer, 40.0, &mut random);
        check(&shape, "a blade");
        for p in &shape.points {
            let over = (p.at - foot).dot(up);
            assert!((-0.01..0.55).contains(&over) && p.ends == 40.0, "{p:?}");
            assert!((p.over - over).abs() < 0.2, "it is {over} m up, and says {}", p.over);
        }
    }
}

#[test]
#[ignore = "budget"]
fn budget_plants() {
    let mut worst: f64 = 0.0;
    for (which, (plant, size)) in all().into_iter().enumerate() {
        let mut least = f64::MAX;
        for form in 0..30 {
            let start = Instant::now();
            for level in 0..LEVELS {
                assert!(!plant.grow(size, form % 4, level).order.is_empty());
            }
            least = least.min(start.elapsed().as_secs_f64() * 1e3);
        }
        println!("plant {}: {least:.2} ms for all {LEVELS} levels", which + 1);
        worst = worst.max(least);
    }
    assert!(worst < 5.0, "{worst} ms");
}
