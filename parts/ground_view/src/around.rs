//! What an ear outdoors is surrounded by: the sea, a river, woods. For the sounds of nature.

use das_ground::Shell;
use das_math::{DVec3, Quat, Vec3, cos, exp, sin};
use das_physics::Ground;

/// One spot is looked at in each picture, so all of them are known after about a second.
const WAYS: usize = 12;
const FAR: [f32; 5] = [4.0, 12.0, 30.0, 70.0, 150.0];
const SPOTS: usize = WAYS * FAR.len();
/// Trees are counted in a square of so many metres.
const SQUARE: f32 = 14.0;
/// Seconds until most of a change is heard.
const SOFT: f32 = 0.5;

/// Something wide that sounds from one side.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Side {
    /// 1 when it is right here, 0 when it is too far away to be heard.
    pub loud: f32,
    /// Where it comes from, turned as the eye was. It is only a few metres long, so that what plays from there is as loud as
    /// `loud` says. It is short if it comes from all sides.
    pub at: Vec3,
}

/// What is around an ear.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Nature {
    pub sea: Side,
    pub river: Side,
    /// How much of what is near stands under trees, from 0 to 1.
    pub trees: f32,
    /// Metres above the zero level of the land.
    pub height: f32,
}

#[derive(Clone, Copy, Debug, Default)]
struct Spot {
    sea: bool,
    river: bool,
    trees: f32,
}

/// Listens to the land around one ear.
#[derive(Clone, Debug, Default)]
pub struct Surroundings {
    /// Those known so far, the nearest first.
    spots: Vec<Spot>,
    next: usize,
    now: Nature,
    last: Option<(DVec3, f64)>,
}

impl Surroundings {
    /// Call it in every picture. `eye` and `turn` are as in [`GroundView::show`](crate::GroundView::show).
    pub fn listen(&mut self, shell: &Shell, eye: DVec3, turn: Quat, now: f64) -> Nature {
        let up = shell.field().grid.up(eye);
        let other = if up.x.abs() < 0.9 { Vec3::X } else { Vec3::Z };
        let east = up.cross(other).direction_or(Vec3::Z);
        let north = up.cross(east);
        let way = |i: usize| {
            // The rings are turned against each other, so that nothing narrow slips through.
            let (ring, i) = (i / WAYS, i % WAYS);
            let round = (i as f32 + ring as f32 * 0.4) * std::f32::consts::TAU / WAYS as f32;
            east * cos(round) + north * sin(round)
        };
        let look = |i: usize| look(shell, eye + (way(i) * FAR[i / WAYS]).wide());
        let jumped = self.last.is_none_or(|(at, _)| at.distance(eye) > 40.0);
        if jumped {
            (self.spots, self.next) = (Vec::new(), 0);
        }
        if self.spots.len() < SPOTS {
            // Each one is slow where nobody has been, so all at once would make this picture late.
            let known = self.spots.len();
            #[cfg(not(fault = "all_is_heard_at_once"))]
            let until = known + 1;
            #[cfg(fault = "all_is_heard_at_once")]
            let until = SPOTS;
            self.spots.extend((known..until.min(SPOTS)).map(look));
        } else {
            self.spots[self.next] = look(self.next);
            self.next = (self.next + 1) % SPOTS;
        }
        // High up in the air nothing of it is heard.
        let height = shell.field().height_at(eye);
        let above =
            shell.field().grid.locate(eye).height as f32 - height.max(shell.field().recipe().land.sea);
        let thin = exp(-above.max(0.0) / 60.0);
        let side = |is: &dyn Fn(&Spot) -> bool| {
            let (mut sum, mut near) = (Vec3::ZERO, 0.0_f32);
            for (i, _) in self.spots.iter().enumerate().filter(|(_, spot)| is(spot)) {
                let heard = 1.0 / (1.0 + FAR[i / WAYS] / 25.0);
                sum += way(i) * (heard * heard);
                near = near.max(heard * heard);
            }
            let count = self.spots.iter().filter(|spot| is(spot)).count() as f32;
            // A pond is no sea.
            let wide = (count / 5.0).min(1.0);
            let at =
                if near > 0.0 { sum.direction_or(up) * (sum.length() / near).min(1.0) * 4.0 } else { up };
            Side { loud: near * wide.sqrt() * thin, at: turn.turn(at) }
        };
        let mut trees = [0.0_f32; 2];
        for (i, spot) in self.spots.iter().enumerate().filter(|(i, _)| i / WAYS < 4) {
            let heard = 1.0 / (1.0 + FAR[i / WAYS] / 25.0);
            trees[0] += spot.trees * heard;
            trees[1] += heard;
        }
        let goal = Nature {
            sea: side(&|spot| spot.sea),
            river: side(&|spot| spot.river),
            trees: trees[0] / trees[1].max(1e-6) * thin,
            height,
        };
        let seconds = self.last.map_or(0.0, |(_, last)| (now - last).clamp(0.0, 0.5) as f32);
        let part = if jumped { 1.0 } else { 1.0 - exp(-seconds / SOFT) };
        let soft = |from: f32, to: f32| from + (to - from) * part;
        // The way it comes from turns with the eye at once.
        let both = |from: Side, to: Side| Side { loud: soft(from.loud, to.loud), at: to.at };
        self.now = Nature {
            sea: both(self.now.sea, goal.sea),
            river: both(self.now.river, goal.river),
            trees: soft(self.now.trees, goal.trees),
            height,
        };
        self.last = Some((eye, now));
        self.now
    }
}

fn look(shell: &Shell, at: DVec3) -> Spot {
    let field = shell.field();
    let land = &field.recipe().land;
    let height = field.height_at(at);
    let sea = height < land.sea - 0.2;
    if sea {
        return Spot { sea, ..Spot::default() };
    }
    let river = shell.water_flow(at).length() > 0.15;
    let there = field.grid.locate(at);
    let wide = (SQUARE * 0.5 / land.cell).ceil() as i32;
    let (x, y) = (there.x as i32, there.y as i32);
    let trees = field.recipe().growths.iter().enumerate();
    let trees = trees.filter(|(_, growth)| growth.trunk > 0.0 && growth.long <= 0.0 && growth.tall > 2.5);
    let count = trees.map(|(which, _)| {
        shell.grown(which, there.face, [x - wide, y - wide], [x + wide, y + wide]).len() as f32
    });
    Spot { sea, river, trees: (count.sum::<f32>() / 3.0).min(1.0) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use das_ground::Recipe;

    fn heard(shell: &Shell, at: DVec3) -> Nature {
        let (mut ears, mut nature) = (Surroundings::default(), Nature::default());
        let up = shell.field().grid.up(at);
        let at = at + (up * (shell.field().height_at(at) + 1.7)).wide();
        for picture in 0..200 {
            nature = ears.listen(shell, at, Quat::NONE, f64::from(picture) / 60.0);
        }
        nature
    }

    #[test]
    fn whoever_arrives_does_not_wait_for_their_ears() {
        let text = "wide 1600\nseed 4\nsea -4\nhills scale 500 height 60\nmatter 1\n";
        let shell = Shell::new(Recipe::read(text).unwrap());
        let mut ears = Surroundings::default();
        ears.listen(&shell, DVec3::Y * 40.0, Quat::NONE, 0.0);
        let first = ears.spots.len();
        (1..60).for_each(|i| _ = ears.listen(&shell, DVec3::Y * 40.0, Quat::NONE, f64::from(i) / 60.0));
        assert!(first < 5 && ears.spots.len() == SPOTS, "{first} at once, and then {}", ears.spots.len());
    }

    #[test]
    fn woods_sea_and_river_are_heard_where_they_are() {
        let text = "wide 1600\nseed 4\nsea -4\nhills scale 500 height 60 rough 0.4\nmatter 1\nmatter 2 height 4 90 below -9 1\ngrow 1 on 2 every 6 share 0.4 parts 150 height 6 80 slope 60 trunk 0.3 tall 9\n";
        let spots = (-5..=5).flat_map(|x| (-5..=5).map(move |z| (x * 60, z * 60)));
        let shell = spots
            .filter_map(|(x, z)| Recipe::read(&format!("{text}river at {x} 0 {z} wide 8 falls 6\n")).ok())
            .map(Shell::new)
            .find(|shell| !shell.field().falls().is_empty())
            .expect("a river that falls");
        let field = shell.field();
        let points: Vec<DVec3> = (-28..=28)
            .flat_map(|x| (-28..=28).map(move |z| DVec3::new(f64::from(x) * 25.0, 0.0, f64::from(z) * 25.0)))
            .collect();
        // On a shore the sea is loud, and it comes from the side where the water is.
        let level = |at: DVec3| field.height_at(at);
        let shore = points
            .iter()
            .flat_map(|at| [DVec3::X, -DVec3::X, DVec3::Z, -DVec3::Z].map(|way| (*at, way)))
            .find(|(at, way)| {
                let dry = [0.0, -12.0, -30.0, -70.0].into_iter().all(|far| level(*at + *way * far) > -3.9);
                dry && [12.0, 30.0, 70.0].into_iter().all(|far| level(*at + *way * far) < -4.3)
            })
            .expect("a shore");
        let beach = heard(&shell, shore.0);
        assert!(beach.sea.loud > 0.25, "{beach:?}");
        assert!(beach.sea.at.direction_or(Vec3::Y).dot(shore.1.narrow()) > 0.4, "{beach:?} at {shore:?}");
        // Far from it, nothing. High above it, nothing either.
        let inland = points.iter().max_by(|a, b| level(**a).total_cmp(&level(**b))).unwrap();
        assert!(heard(&shell, *inland).sea.loud < 0.05);
        let fall = field.falls()[0];
        let bank = heard(&shell, fall.at + (fall.along * 6.0).wide());
        assert!(bank.river.loud > 0.2, "{bank:?}");
        let mut ears = Surroundings::default();
        assert!(ears.listen(&shell, fall.at + DVec3::Y * 900.0, Quat::NONE, 0.0).river.loud < 0.01);
        // Woods are where trees are.
        let woods: Vec<f32> = points.iter().step_by(29).map(|at| heard(&shell, *at).trees).collect();
        assert!(woods.iter().any(|trees| *trees > 0.4) && woods.contains(&0.0), "{woods:?}");
    }
}
