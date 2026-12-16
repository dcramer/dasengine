//! Where the hidden samples of a ground are.
//!
//! They stand in columns along "up", in a square for flat land and in six squares that wrap around a round world. So
//! the same method does both, and a column of a planet is as simple as a column of a field.

use das_math::{DVec3, Vec3};

/// Samples per side of the smallest piece that is drawn, and of every larger one.
pub const TILE: i32 = 32;

/// Towards `u`, `v` and out of a face. `v` across `u` is always up.
const FACES: [[DVec3; 3]; 6] = [
    [DVec3::X, DVec3::Z, DVec3::Y],
    [DVec3::X, back(DVec3::Z), back(DVec3::Y)],
    [DVec3::Z, DVec3::Y, DVec3::X],
    [back(DVec3::Z), DVec3::Y, back(DVec3::X)],
    [DVec3::Y, DVec3::X, DVec3::Z],
    [back(DVec3::Y), DVec3::X, back(DVec3::Z)],
];

const fn back(v: DVec3) -> DVec3 {
    DVec3::new(-v.x, -v.y, -v.z)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid {
    /// 0 for flat land.
    pub radius: f64,
    /// Along one side of a square.
    pub cells: i32,
    /// Metres between two samples of a column. Between two columns it is about the same.
    pub cell: f64,
    /// How often [`TILE`] can be doubled until one piece covers a whole square.
    pub levels: u32,
}

/// A point, in cells along the sides of a square and in metres along up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Located {
    pub face: u8,
    pub x: f64,
    pub y: f64,
    /// Metres above the zero level.
    pub height: f64,
}

/// Makes cells near the edge of a square as large as those in its middle, once the square is bent around a ball. Only
/// roots and products, so that every machine gets the same.
fn bend(u: f64) -> f64 {
    u * (2.0 + u.abs()) / 3.0
}

fn unbend(a: f64) -> f64 {
    let u = (1.0 + 3.0 * a.abs()).sqrt() - 1.0;
    if a < 0.0 { -u } else { u }
}

impl Grid {
    /// `radius` is 0 for flat land, which reaches `wide` metres from its middle. A cell is never larger than `cell`.
    pub fn new(radius: f64, wide: f64, cell: f64) -> Self {
        // The side of a square around a ball is a quarter of the way around.
        let side = if radius > 0.0 { radius * std::f64::consts::FRAC_PI_2 } else { wide * 2.0 };
        let mut levels = 0;
        while f64::from(TILE << levels) * cell < side && levels < 20 {
            levels += 1;
        }
        let cells = TILE << levels;
        Self { radius, cells, cell: side / f64::from(cells), levels }
    }

    pub fn faces(&self) -> u8 {
        if self.radius > 0.0 { 6 } else { 1 }
    }

    pub fn locate(&self, at: DVec3) -> Located {
        let half = f64::from(self.cells) * 0.5;
        if self.radius <= 0.0 {
            return Located { face: 0, x: at.x / self.cell + half, y: at.z / self.cell + half, height: at.y };
        }
        let far = at.length();
        let (mut face, mut most) = (0, f64::MIN);
        for (index, [_, _, out]) in FACES.iter().enumerate() {
            let along = at.dot(*out);
            if along > most {
                (face, most) = (index, along);
            }
        }
        if most <= 0.0 {
            // The very middle of the world.
            return Located { face: 0, x: half, y: half, height: -self.radius };
        }
        let [u, v, _] = FACES[face];
        let part = |way: DVec3| (unbend(at.dot(way) / most) + 1.0) * half;
        Located { face: face as u8, x: part(u), y: part(v), height: far - self.radius }
    }

    /// The point at the zero level of a column, and the way up there. Columns beyond the edge of a square go on as
    /// expected.
    pub fn column(&self, face: u8, x: f64, y: f64) -> (DVec3, DVec3) {
        let half = f64::from(self.cells) * 0.5;
        if self.radius <= 0.0 {
            return (DVec3::new((x - half) * self.cell, 0.0, (y - half) * self.cell), DVec3::Y);
        }
        let [u, v, out] = FACES[usize::from(face)];
        let up = (out + u * bend(x / half - 1.0) + v * bend(y / half - 1.0)).direction_or(out);
        (up * self.radius, up)
    }

    pub fn point(&self, at: Located) -> DVec3 {
        let (zero, up) = self.column(at.face, at.x, at.y);
        zero + up * at.height
    }

    /// The way up at a point.
    pub fn up(&self, at: DVec3) -> Vec3 {
        if self.radius > 0.0 { at.direction_or(DVec3::Y).narrow() } else { Vec3::Y }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use das_math::Random;

    #[test]
    fn there_and_back_again() {
        let mut random = Random::new(1);
        for grid in [Grid::new(0.0, 3000.0, 0.5), Grid::new(900.0, 0.0, 0.5), Grid::new(6.4e6, 0.0, 0.5)] {
            let far = if grid.radius > 0.0 { grid.radius } else { 2000.0 };
            assert!(grid.cell <= 0.5 && grid.cell > 0.24, "{grid:?}");
            for _ in 0..5000 {
                let mut part = || f64::from(random.between(-1.0, 1.0));
                let way = DVec3::new(part(), part(), part());
                let at = if grid.radius > 0.0 {
                    way.direction_or(DVec3::X) * (far + part() * 30.0)
                } else {
                    DVec3::new(way.x * far, way.y * 30.0, way.z * far)
                };
                let found = grid.locate(at);
                assert!(grid.point(found).distance(at) < 1e-6, "{at:?} is {found:?}");
                assert!(found.x >= 0.0 && found.x <= f64::from(grid.cells), "{found:?}");
                // One cell on is about one cell further.
                let next = grid.point(Located { x: found.x + 1.0, ..found });
                let step = next.distance(at) / grid.cell;
                assert!((0.6..1.45).contains(&step), "{step} at {found:?}");
                // Triangles made in this order face out.
                let side = grid.point(Located { y: found.y + 1.0, ..found });
                assert!((side - at).cross(next - at).dot(grid.up(at).wide()) > 0.0);
            }
        }
    }

    #[test]
    fn squares_of_a_ball_share_their_edges() {
        let grid = Grid::new(1000.0, 0.0, 0.5);
        let last = f64::from(grid.cells);
        for face in 0..6 {
            for step in [0.0, 100.0, 777.0, last / 2.0, last - 1.0] {
                for (x, y) in [(0.0, step), (last, step), (step, 0.0), (step, last)] {
                    let at = grid.column(face, x, y).0;
                    let meets = (0..6).filter(|other| *other != face).any(|other| {
                        [0.0, last].iter().any(|edge| {
                            [step, last - step].iter().any(|step| {
                                grid.column(other, *edge, *step).0.distance(at) < 1e-6
                                    || grid.column(other, *step, *edge).0.distance(at) < 1e-6
                            })
                        })
                    });
                    assert!(meets, "face {face} at {x}, {y}");
                }
            }
        }
    }
}
