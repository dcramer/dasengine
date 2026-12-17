//! Finds the places that are worth a look. The land comes from a text, so nobody has to note where they are.

use das_ground::{Grown, Shell};
use das_math::{DVec3, Quat, Vec3, cos, sin};
use das_place::Spot;
use valley_shared::VIEWS;

/// How far one looks for them from the meadow, in metres.
const FAR: f32 = 2600.0;

/// Somebody who stands on the ground at `at` and looks towards a point.
fn stand(land: &Shell, at: DVec3, to: DVec3) -> Spot {
    let at = land.first_surface(at);
    let up = at.narrow().direction_or(Vec3::Y);
    let way = (to - at).narrow();
    let flat = (way - up * way.dot(up)).direction_or(Vec3::Z);
    Spot { at, turn: Quat::facing(flat, up), ..Spot::default() }
}

/// Points around the meadow, near ones first.
fn around(top: DVec3, apart: f32) -> impl Iterator<Item = DVec3> {
    let rings = (FAR / apart) as u32;
    (1..=rings).flat_map(move |ring| {
        let (far, count) = (ring as f32 * apart, ring * 6);
        (0..count).map(move |i| {
            let way = i as f32 / count as f32 * std::f32::consts::TAU;
            top + Vec3::new(sin(way) * far, 0.0, cos(way) * far).wide()
        })
    })
}

/// One for each of [`VIEWS`]. What this land does not have is the meadow again.
pub fn find(land: &Shell) -> [Spot; VIEWS.len()] {
    let recipe = land.field().recipe();
    let radius = f64::from(recipe.land.radius);
    let top = land.first_surface(DVec3::Y * radius);
    let high = |at: DVec3| land.field().height_at(at);
    let meadow = stand(land, top, top + DVec3::new(0.3, 0.0, -1.0));

    // From the bank below the highest fall, a little to its side.
    let nearest = |at: DVec3| at.distance(top);
    let falls = land.field().falls().iter().filter(|fall| nearest(fall.at) < f64::from(FAR));
    let fall = falls.max_by(|a, b| a.tall.total_cmp(&b.tall)).map(|fall| {
        let side = fall.along.cross(fall.up);
        let from = fall.along * (fall.wide * 1.6 + 9.0) + side * (fall.wide * 0.5 + 2.5);
        stand(land, fall.at + from.wide(), fall.at)
    });

    // On the sand where most of the open sea is in sight, and half along the shore.
    let turned = |i: u32| i as f32 / 24.0 * std::f32::consts::TAU;
    let wet = |at: DVec3, way: f32| {
        let out = Vec3::new(sin(way), 0.0, cos(way));
        [60.0, 160.0, 320.0].iter().all(|far| high(at + (out * *far).wide()) < -1.0)
    };
    let open = |at: DVec3| (0..24).filter(|i| wet(at, turned(*i))).count();
    let sand = around(top, 40.0).filter(|at| (0.8..2.4).contains(&high(*at))).take(60);
    let coast = sand.max_by_key(|at| open(*at)).map(|at| {
        // The first way over water after one over land.
        let shore = (0..24).find(|i| wet(at, turned(*i)) && !wet(at, turned((*i + 23) % 24)));
        let way = turned(shore.unwrap_or(0)) + 0.35;
        stand(land, at, at + Vec3::new(sin(way) * 60.0, 0.0, cos(way) * 60.0).wide())
    });

    // Where most trees are near, but none is in the way.
    let growths = &recipe.growths;
    let tree = |grown: &Grown| growths[usize::from(grown.which)].tall > 3.0;
    let shade = |at: DVec3| {
        if land.nearest_that(land.first_surface(at), 3.0, tree).is_some() {
            return 0;
        }
        let here = land.field().grid.locate(at);
        let (x, y) = (here.x as i32, here.y as i32);
        let trees = (0..growths.len()).filter(|which| growths[*which].tall > 3.0);
        trees.map(|which| land.grown(which, here.face, [x - 16, y - 16], [x + 16, y + 16]).len()).sum()
    };
    let wood = around(top, 45.0).take(1000).max_by_key(|at| shade(*at));
    let wood = wood.map(|at| stand(land, at, top));

    // High up, where the land falls away in front.
    let most = around(top, 60.0).map(high).fold(0.0, f32::max);
    let falls_away = |at: DVec3, own: f32, way: f32| {
        let out = Vec3::new(sin(way), 0.0, cos(way));
        let lower = |far: &f32| high(at + (out * *far).wide()) < own - far * 0.2;
        [12.0, 30.0, 60.0, 120.0, 250.0, 500.0].iter().filter(|far| lower(far)).count()
    };
    let ledges = around(top, 60.0).map(|at| (at, high(at))).filter(|(_, own)| *own > most * 0.6).take(120);
    let ways = ledges.flat_map(|(at, own)| (0..24).map(move |i| (at, own, turned(i))));
    let ledge = ways.max_by_key(|(at, own, way)| (falls_away(*at, *own, *way), *own as i32));
    let heights = ledge
        .map(|(at, _, way)| stand(land, at, at + Vec3::new(sin(way) * 60.0, 0.0, cos(way) * 60.0).wide()));

    [Some(meadow), fall, coast, wood, heights].map(|view| view.unwrap_or(meadow))
}
