//! The mist at the foot of a waterfall, and how loud it is.

use das_ground::Shell;
use das_math::{DVec3, Quat, Random, Vec3, mixed, sin};
use das_render::{Puff, PuffKind, Scene};

/// Mist is drawn up to so many metres away.
const FAR: f32 = 140.0;
/// Seconds that a bit of mist lives.
const LIVES: f64 = 2.2;

/// A waterfall as an ear hears it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Roar {
    /// The same fall always has the same one.
    pub id: u32,
    /// The middle of it, from the eye.
    pub at: Vec3,
    /// About 1 for one of 7 metres.
    pub loud: f32,
}

/// Adds the mist of all falls near an eye, and says where they roar. `eye` and `turn` are as in
/// [`GroundView::show`](crate::GroundView::show).
pub fn spray(shell: &Shell, eye: DVec3, turn: Quat, now: f64, scene: &mut Scene) -> Vec<Roar> {
    let mut roars = Vec::new();
    for (index, fall) in shell.field().falls().iter().enumerate() {
        // Below a dam nothing falls.
        if shell.is_dry(fall.at) {
            continue;
        }
        let foot = (fall.at - eye).narrow();
        let far = foot.length();
        let loud = (fall.tall / 7.0).sqrt() * (fall.wide / 8.0).sqrt();
        roars.push(Roar { id: index as u32, at: turn.turn(foot + fall.up * (fall.tall * 0.3)), loud });
        if far > FAR {
            continue;
        }
        let side = fall.along.cross(fall.up);
        let count = (fall.wide * 1.6).clamp(6.0, 24.0) as u64;
        let thin = 1.0 - far / FAR;
        for i in 0..count {
            // Each bit starts at a time of its own, and somewhere else every time.
            let time = now / LIVES + i as f64 / count as f64;
            let age = (time - time.floor()) as f32;
            let mut random = Random::new(mixed(index as u64 * 64 + i, time.floor() as u64));
            let across = random.between(-0.48, 0.48) * fall.wide;
            let ahead = random.between(0.2, 1.2) + age * random.between(0.6, 2.2);
            let high = 0.2 + age * random.between(0.15, 0.45) * fall.tall;
            let at = foot + side * across + fall.along * ahead + fall.up * high;
            scene.puffs.push(Puff {
                kind: PuffKind::Smoke,
                at: turn.turn(at),
                size: (0.7 + 1.6 * age) * (0.6 + loud * 0.4),
                // Drops take hardly any light away.
                color: Vec3::new(1.0, 1.0, 1.0),
                alpha: 0.5 * sin(age * std::f32::consts::PI) * thin,
                turn: random.between(0.0, 6.0) + age * 0.4,
                seed: random.between(0.0, 100.0),
                soft: 0.8,
                ..Puff::default()
            });
        }
    }
    roars
}

#[cfg(test)]
mod tests {
    use super::*;
    use das_ground::Field;
    use das_ground::Recipe;
    use das_render::Eye;

    fn empty() -> Scene {
        Scene::empty(Eye { turn: Quat::NONE, field_of_view: 1.0, at: DVec3::ZERO })
    }

    #[test]
    fn a_fall_has_mist_only_near_the_eye_and_never_stands_still() {
        let text = "wide 900\nseed 4\nsea -4\nhills scale 500 height 60 rough 0.4\nmatter 1\n";
        let bare = Field::new(Recipe::read(text).unwrap());
        assert!(spray(&Shell::of(bare), DVec3::ZERO, Quat::NONE, 1.0, &mut empty()).is_empty());
        // The first spring that is high enough.
        let spots = (-5..=5).flat_map(|x| (-5..=5).map(move |z| (x * 60, z * 60)));
        let field = spots
            .filter_map(|(x, z)| Recipe::read(&format!("{text}river at {x} 0 {z} wide 8 falls 6\n")).ok())
            .map(Field::new)
            .find(|field| !field.falls().is_empty())
            .expect("a river that falls");
        let shell = Shell::of(field);
        let field = shell.field();
        let fall = field.falls()[0];
        assert!(fall.tall > 1.5 && (fall.along.dot(fall.up)).abs() < 0.01);
        let mist = |off: Vec3, now: f64| {
            let mut scene = empty();
            let roars = spray(&shell, fall.at + off.wide(), Quat::NONE, now, &mut scene);
            assert_eq!(roars.len(), field.falls().len());
            scene.puffs
        };
        let (near, later) = (mist(fall.along * 10.0, 5.0), mist(fall.along * 10.0, 5.3));
        assert!(near.len() >= 6 && near.iter().zip(&later).all(|(a, b)| a.at != b.at));
        // Another fall may be in sight.
        let from_foot = |puff: &Puff| puff.at + fall.along * 10.0;
        let own: Vec<&Puff> =
            near.iter().filter(|puff| from_foot(puff).length() < fall.wide + fall.tall).collect();
        assert!(own.len() >= 6);
        for puff in own {
            assert!(from_foot(puff).dot(fall.up) > 0.0 && (0.0..=0.5).contains(&puff.alpha));
        }
        assert!(mist(fall.up * 5000.0, 5.0).is_empty());
    }
}
