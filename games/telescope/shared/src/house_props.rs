//! World-space walk blockers for house_props.pack. Small items share the
//! volume of their support. The bell and switchable lights live in the yard.
use das_math::Vec3;
use das_physics::Solid;

#[allow(clippy::approx_constant)]
pub fn house_prop_solids() -> Vec<Solid> {
    // Floor footprints in the same world frame as the GLBs, plus top height.
    let obstacle = |x0: f32, x1: f32, z0: f32, z1: f32, top: f32| Solid {
        middle: Vec3::new((x0 + x1) * 0.5, (0.36 + top) * 0.5, (z0 + z1) * 0.5),
        size: Vec3::new(x1 - x0, top - 0.36, z1 - z0),
        ..Solid::default()
    };
    vec![
        // Sofa, armchair, coffee table and planter.
        obstacle(-6.612, -4.587, -13.916, -12.999, 1.198),
        obstacle(-7.49, -6.56, -11.51, -10.57, 1.333),
        obstacle(-6.201, -4.998, -12.5, -11.9, 0.768),
        obstacle(-3.77, -3.39, -10.88, -10.5, 0.81),
        // Console under the bell and the living room shelves.
        obstacle(-0.04, 1.00, -13.91, -13.55, 1.18),
        obstacle(-2.485, -1.435, -13.91, -13.59, 2.36),
        // Counter, range, refrigerator, island and two stools.
        obstacle(1.75, 6.238, -10.8, -10.162, 1.27),
        obstacle(5.57, 6.238, -12.975, -10.8, 1.32),
        obstacle(5.47, 6.238, -13.91, -12.975, 2.28),
        obstacle(3., 4.4, -12.84, -12.16, 1.27),
        obstacle(3.13, 3.47, -13.29, -12.95, 1.05),
        obstacle(3.93, 4.27, -13.29, -12.95, 1.05),
        // Bedroom planter.
        obstacle(-3.415, -2.965, -17.595, -17.145, 0.68),
        // Headboard, platform with overhanging duvet, bedside tables and dresser.
        obstacle(-7.808, -7.71, -16.853, -15.147, 1.485),
        obstacle(-7.71, -5.65, -16.866, -15.134, 1.006),
        obstacle(-7.78, -7.32, -15.13, -14.67, 0.8785),
        obstacle(-7.78, -7.32, -17.33, -16.87, 0.8785),
        obstacle(-2.75, -2.29, -17.18, -15.82, 1.22),
        // Tub, vanity and toilet.
        obstacle(-2.12, 0.715, -17.81, -17.07, 0.94),
        obstacle(-2.139, -1.599, -16.12, -15.08, 1.312),
        obstacle(0.04, 0.735, -16.106, -15.694, 1.145),
        // Reading chair, low bookcase and planter.
        obstacle(4.93, 5.85, -15.43, -14.47, 1.471),
        obstacle(0.885, 1.205, -17.11, -16.09, 1.475),
        obstacle(1.637, 2.083, -17.603, -17.157, 0.68),
        // Desk, chair, paired east shelves and paired south shelves.
        obstacle(2.67, 4.33, -17.81, -17.11, 1.12),
        obstacle(3.34, 3.76, -17.10, -16.58, 1.30),
        obstacle(5.9, 6.22, -17.46, -16.41, 2.36),
        obstacle(5.9, 6.22, -16.39, -15.34, 2.36),
        obstacle(3.14, 3.99, -14.40, -14.08, 2.36),
        obstacle(4.01, 4.86, -14.40, -14.08, 2.36),
    ]
}

#[test]
fn furniture_supports_the_bell_lamps_clock_and_encyclopedias() {
    let bell = crate::yard::TOYS.iter().find(|toy| toy.mesh == "toy_bell").unwrap();
    let solids = house_prop_solids();
    for at in [
        bell.pos,
        Vec3::new(0.15, 1.18, -13.66),
        Vec3::new(-7.41, 0.88, -15.035),
        Vec3::new(-7.55, 0.8785, -14.9),
        Vec3::new(-7.55, 0.8785, -17.1),
        Vec3::new(2.86, 1.121, -17.51),
        Vec3::new(1.04, 1.475, -16.29),
    ] {
        assert!(
            solids.iter().any(|solid| {
                let half = solid.size * 0.5;
                let offset = at - solid.middle;
                offset.x.abs() < half.x && offset.z.abs() < half.z && (offset.y - half.y).abs() < 0.002
            }),
            "check the furniture footprint and top height under {at:?}"
        );
    }
}
