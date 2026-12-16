use crate::{Form, Part};
use das_math::{Quat, Vec3};

/// A part that is ready to measure from.
pub struct Solid {
    pub part: Part,
    back: Quat,
    /// For limbs and tubes: along the middle line.
    long: f32,
    along: Vec3,
}

impl Solid {
    pub fn new(part: Part) -> Self {
        let to = match part.form {
            Form::Limb { to, .. } | Form::Tube { to, .. } => to,
            _ => Vec3::ZERO,
        };
        Self { part, back: part.turn.inverse(), long: to.length(), along: to.direction_or(Vec3::Y) }
    }

    /// Metres from `at` to its surface. Less than 0 inside. Never more than it really is, except for flat balls.
    pub fn distance(&self, at: Vec3) -> f32 {
        let q = self.back.turn(at - self.part.at);
        match self.part.form {
            Form::Ball { half } => {
                let part = Vec3::new(q.x / half.x, q.y / half.y, q.z / half.z);
                let steep = Vec3::new(part.x / half.x, part.y / half.y, part.z / half.z).length();
                let far = part.length();
                if steep < 1e-6 { -half.x.min(half.y).min(half.z) } else { far * (far - 1.0) / steep }
            }
            Form::Limb { thick: [a, b], .. } => {
                let height = q.dot(self.along);
                let aside = (q - self.along * height).length();
                // The side is a cone that touches both balls.
                let lean = if self.long > 1e-6 { ((a - b) / self.long).clamp(-0.999, 0.999) } else { 0.0 };
                let steep = (1.0 - lean * lean).sqrt();
                let place = height * steep - aside * lean;
                if place < 0.0 {
                    q.length() - a
                } else if place > self.long * steep {
                    (q - self.along * self.long).length() - b
                } else {
                    aside * steep + height * lean - a
                }
            }
            Form::Box { half, round } => {
                let q = q.abs() - half + Vec3::new(round, round, round);
                q.max(Vec3::ZERO).length() + q.x.max(q.y).max(q.z).min(0.0) - round
            }
            Form::Tube { thick, round, .. } => {
                let height = q.dot(self.along);
                let aside = (q - self.along * height).length() - thick + round;
                let end = (height - self.long * 0.5).abs() - self.long * 0.5 + round;
                let out = Vec3::new(aside.max(0.0), end.max(0.0), 0.0).length();
                out + aside.max(end).min(0.0) - round
            }
            Form::Ring { radius, thick } => {
                let aside = (q.x * q.x + q.z * q.z).sqrt() - radius;
                (aside * aside + q.y * q.y).sqrt() - thick
            }
        }
    }

    /// Two corners that everything of it is between.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let part = &self.part;
        let ball = |r: f32| Vec3::new(r, r, r);
        match part.form {
            Form::Limb { to, thick: [a, b] } => {
                let to = part.at + to;
                ((part.at - ball(a)).min(to - ball(b)), (part.at + ball(a)).max(to + ball(b)))
            }
            Form::Tube { to, thick, .. } => {
                let to = part.at + to;
                (part.at.min(to) - ball(thick), part.at.max(to) + ball(thick))
            }
            Form::Ball { half } | Form::Box { half, .. } => self.turned(half),
            Form::Ring { radius, thick } => self.turned(Vec3::new(radius + thick, thick, radius + thick)),
        }
    }

    fn turned(&self, half: Vec3) -> (Vec3, Vec3) {
        let turn = self.part.turn;
        let half = turn.turn(Vec3::X).abs() * half.x
            + turn.turn(Vec3::Y).abs() * half.y
            + turn.turn(Vec3::Z).abs() * half.z;
        (self.part.at - half, self.part.at + half)
    }
}

/// The smaller of two, with a round step between them that is `blend` wide.
pub fn joined(a: f32, b: f32, blend: f32) -> f32 {
    if blend <= 0.0 {
        return a.min(b);
    }
    let near = (blend - (a - b).abs()).max(0.0) / blend;
    #[cfg(fault = "no_blend")]
    let near = near * 0.0;
    a.min(b) - near * near * blend * 0.25
}

/// How far `at` is from all of them together.
pub fn distance(solids: &[&Solid], at: Vec3) -> f32 {
    let mut all = f32::MAX;
    for solid in solids {
        let own = solid.distance(at);
        let blend = solid.part.blend;
        all = if solid.part.cut { -joined(-all, own, blend) } else { joined(all, own, blend) };
    }
    all
}
