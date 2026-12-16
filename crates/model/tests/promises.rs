//! What das_model promises. See trust.toml.

use das_math::Vec3;
use das_model::{Mesh, Model};
use std::collections::HashMap;

fn mesh(text: &str) -> Mesh {
    Model::read(text).unwrap_or_else(|problem| panic!("{problem}")).mesh(1.0)
}

/// Every edge has a triangle on both sides, and they agree on which side is out.
fn holes(mesh: &Mesh) -> usize {
    let mut edges: HashMap<(u32, u32), i32> = HashMap::new();
    for t in mesh.order.chunks(3) {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            *edges.entry((a.min(b), a.max(b))).or_default() += if a < b { 1 } else { -1 };
        }
    }
    edges.values().filter(|sum| **sum != 0).count()
}

fn volume(mesh: &Mesh) -> f32 {
    let at = |i: u32| mesh.points[i as usize].at;
    mesh.order.chunks(3).map(|t| at(t[0]).dot(at(t[1]).cross(at(t[2]))) / 6.0).sum()
}

const BALL: &str = "fine 0.03\npaint red 1 0 0\nball red at 0 1 0 size 1";

#[test]
fn a_surface_is_closed_and_the_right_size() {
    let ball = mesh(BALL);
    assert_eq!(holes(&ball), 0);
    let all = 4.0 / 3.0 * std::f32::consts::PI * 0.125;
    assert!((volume(&ball) / all - 1.0).abs() < 0.02, "{} is not {all}", volume(&ball));
    for p in &ball.points {
        let out = p.at - Vec3::Y;
        assert!((out.length() - 0.5).abs() < 0.004, "{p:?} is not on the ball");
        assert!(out.direction_or(Vec3::Y).dot(p.facing) > 0.995, "{p:?} faces the wrong way");
        assert_eq!(p.color, Vec3::new(1.0, 0.0, 0.0));
    }
    let shapes = mesh(
        "fine 0.02\npaint a 1 1 1\nbox a at 0 0 0 size 0.6 0.4 0.5 round 0.05\nlimb a from 0 0 0 to 0.6 0.5 0 thick 0.12 0.05\n\
         tube a from -0.2 0 0 to -0.7 0 0 thick 0.1\nring a at 0 0.6 0 radius 0.3 thick 0.05 turn 30 0 0",
    );
    assert_eq!(holes(&shapes), 0);
}

#[test]
fn parts_flow_together_and_cut() {
    let two = |blend: &str, second: &str| {
        let text = format!(
            "fine 0.02\npaint a 1 1 1\npaint b 0 0 1\nball a at 0 0 0 size 1\n{second} at 0.6 0 0 size 0.8 {blend}"
        );
        mesh(&text)
    };
    let (hard, soft) = (two("", "ball a"), two("blend 0.2", "ball a"));
    assert!(volume(&soft) > volume(&hard) * 1.005, "blending fills the crease between two parts");
    let cut = two("", "cut ball b");
    let whole = mesh("fine 0.02\npaint a 1 1 1\nball a at 0 0 0 size 1");
    assert!(volume(&cut) < volume(&whole) * 0.95, "a cut takes away");
    let blue = cut.points.iter().filter(|p| p.color == Vec3::new(0.0, 0.0, 1.0)).count();
    assert!(blue > 100, "the inside of a cut has the paint of the cut");
    assert_eq!(holes(&cut), 0);
}

#[test]
fn both_sides_match_and_bones_pull_what_is_theirs() {
    let text = "fine 0.02\npaint a 1 1 1\nbone body at 0 1 0\nboth bone arm in body at 0.3 1 0\n\
                ball body a at 0 1 0 size 0.6\nboth limb arm a from 0.3 1 0 to 0.8 0.8 -0.2 thick 0.08 blend 0.05\n\
                both spot tip in arm at 0.8 0.8 -0.2";
    let model = Model::read(text).unwrap();
    let names: Vec<_> = model.bones.iter().map(|bone| bone.name.as_str()).collect();
    assert_eq!(names, ["body", "arm.r", "arm.l"]);
    assert_eq!(model.bones[2].at, Vec3::new(-0.3, 1.0, 0.0));
    assert_eq!(model.spot("tip.l").map(|spot| (spot.bone, spot.at)), Some((2, Vec3::new(-0.8, 0.8, -0.2))));
    let mesh = model.mesh(1.0);
    for p in &mesh.points {
        assert!((p.weights.iter().sum::<f32>() - 1.0).abs() < 1e-4);
        if p.at.x.abs() > 0.5 {
            let own = if p.at.x > 0.0 { 1 } else { 2 };
            assert_eq!((p.bones[0], p.weights[0]), (own, 1.0), "the end of an arm belongs to that arm");
        }
    }
}

#[test]
fn the_same_text_makes_the_same_mesh() {
    let text = "fine 0.03\npaint a 0.2 0.4 0.6\nlimb a from 0 0 0 to 0 1 0.2 thick 0.2 0.1\nball a at 0 1 0 size 0.5 blend 0.1";
    assert!(mesh(text) == mesh(text));
    let far = Model::read(text).unwrap().mesh(3.0);
    assert!(far.order.len() * 5 < mesh(text).order.len(), "far away takes far fewer triangles");
    assert_eq!(holes(&far), 0);
}

#[test]
fn mistakes_are_explained() {
    let start = "paint a 1 1 1\nbone body at 0 1 0\n";
    let cases = [
        ("", "nothing to see"),
        ("ball body a at 0 0 0", "it needs \"size\""),
        ("ball body b at 0 0 0 size 1", "there is no paint \"b\""),
        ("ball boy a at 0 0 0 size 1", "there is no bone \"boy\""),
        ("ball body a at 0 0 size 1", "come three numbers"),
        ("ball body a at 0 0 0 size -1", "must be more than 0"),
        ("bal body a at 0 0 0 size 1", "\"bal\" is nothing known"),
        ("ball body a at 0 0 0 size 1 round 2", "\"round\" does nothing here"),
        ("ball body a at 0 0 0 size 1 size 2", "is there twice"),
        ("paint c 1 1", "needs three numbers"),
        ("paint c 1 1 1 material wood", "there is no material \"wood\""),
        ("bone body at 0 0 0", "two bones"),
        ("fine 0", "at least 0.001"),
        ("limb body a from 0 0 0 to 0 x 0 thick 1", "\"x\" is neither a number"),
        ("limb body a from 0 0 0 to 0 1 0 thick nan", "\"nan\" is neither a number"),
    ];
    for (line, told) in cases {
        let problem = Model::read(&format!("{start}{line}")).unwrap_err();
        assert!(problem.contains(told), "{line}: \"{problem}\" does not say {told}");
        assert!(line.is_empty() || problem.starts_with("line 3: "), "{problem}");
    }
}

#[test]
fn odd_sizes_still_end() {
    // Far too fine for its size, and thinner than its own grid.
    for text in [
        "fine 0.001\npaint a 1 1 1\nbox a at 0 0 0 size 900 0.5 0.5",
        "fine 0.5\npaint a 1 1 1\nlimb a from 0 0 0 to 0 1 0 thick 0.01",
        "paint a 1 1 1\nlimb a from 0 0 0 to 0 0 0 thick 0.1",
        "paint a 1 1 1\nball a at 0 0 0 size 0.1\ncut ball a at 0 0 0 size 1",
    ] {
        let mesh = mesh(text);
        assert!(mesh.points.iter().all(|p| p.at.is_finite() && p.facing.is_finite()));
        assert!(mesh.order.len() < 30_000_000);
    }
}

/// A person of 60 parts, as fine as a game needs. Prints what it took.
#[test]
#[ignore = "for release builds: cargo das check runs it"]
fn budget_a_person() {
    let mut text = "fine 0.016\npaint a 1 1 1\nbone body at 0 1 0\n".to_owned();
    for i in 0..60 {
        let y = 0.05 + i as f32 * 0.03;
        text += &format!("limb body a from -0.2 {y} 0 to 0.2 {y} 0.05 thick 0.08 0.06 blend 0.03\n");
    }
    let model = Model::read(&text).unwrap();
    let mut times: Vec<f32> = (0..5)
        .map(|_| {
            let start = std::time::Instant::now();
            assert!(!model.mesh(1.0).order.is_empty());
            start.elapsed().as_secs_f32() * 1000.0
        })
        .collect();
    times.sort_by(f32::total_cmp);
    println!("a person of 60 parts: {:.0} ms", times[2]);
    assert!(times[2] < 400.0, "making a person took {} ms, and 400 is the most", times[2]);
}

#[test]
fn what_lies_in_a_hole_keeps_its_own_paint() {
    let text = "fine 0.02\npaint shell 0.2 0.2 0.2\npaint inner 0.1 0.9 0.1\npaint light 1 0.8 0.6 glow 7\nbone root at 0 0 0\n\
        box root shell at 0 0 0 size 0.5 0.5 0.5 round 0.03\ncut ball root inner at 0 0 0 size 0.62 0.62 0.62\n\
        cut box root inner at 0 0 0 size 0.1 0.1 0.41\n\
        ball root light at 0 0 0 size 0.4 0.4 0.4\n";
    let mesh = Model::read(text).unwrap().mesh(1.0);
    let (mut lights, mut holes) = (0, 0);
    for point in &mesh.points {
        let far = point.at.length();
        if far < 0.22 {
            lights += 1;
            assert!(point.glow > 6.0 && point.color.x > 0.95, "the ball is painted {point:?}");
        } else if (far - 0.31).abs() < 0.004 && point.at.abs().to_array().into_iter().all(|part| part < 0.2) {
            holes += 1;
            assert!(point.color.y > 0.8 && point.glow < 0.1, "the hole is painted {point:?}");
        }
    }
    assert!(lights > 500 && holes > 100, "{lights} and {holes}");
}
