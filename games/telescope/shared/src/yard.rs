//! The same joinery defines the picture and the solids used by movement and picking.
//! Group surface details with their backing. Start a new solid across any open space.
use crate::{EYEPIECE, FINDER, TUBE};
use Finish::*;
use das_math::{Quat, Vec3, atan2};

pub const RING_RADIUS: f32 = 0.1215;
pub const RING_OFFSET: f32 = 0.553;
const SUPPORT: f32 = 0.12;

#[derive(Clone, Copy)]
pub enum Finish {
    Grass,
    Stone,
    Flagstone,
    Brick,
    Cedar,
    Oak,
    Cream,
    Pine,
    Teal,
    Slate,
    Iron,
    Brass,
    Steel,
    Rubber,
    Foam,
    Pane,
    Curtain,
    Amber,
    Strip,
    Red,
    Gable,
}

pub struct Piece {
    pub at: Vec3,
    pub size: Vec3,
    pub turn: Quat,
    pub finish: Finish,
}

#[derive(Default)]
pub struct Solid {
    pub pieces: Vec<Piece>,
}

impl Solid {
    fn add(&mut self, finish: Finish, at: [f32; 3], size: [f32; 3]) -> &mut Piece {
        self.pieces.push(Piece {
            at: Vec3::from_array(at),
            size: Vec3::from_array(size),
            turn: Quat::NONE,
            finish,
        });
        self.pieces.last_mut().unwrap()
    }

    /// Centre and full extents, including the corners of tilted boards.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let mut lo = self.pieces[0].at;
        let mut hi = lo;
        for p in &self.pieces {
            let half = (p.turn.right().abs() * p.size.x
                + p.turn.up().abs() * p.size.y
                + p.turn.forward().abs() * p.size.z)
                * 0.5;
            lo = lo.min(p.at - half);
            hi = hi.max(p.at + half);
        }
        ((lo + hi) * 0.5, hi - lo)
    }
}

#[derive(Default)]
struct Yard(Vec<Solid>);

impl Yard {
    fn solid(&mut self, finish: Finish, at: [f32; 3], size: [f32; 3]) -> &mut Solid {
        let mut solid = Solid::default();
        solid.add(finish, at, size);
        self.0.push(solid);
        self.0.last_mut().unwrap()
    }

    fn grounds(&mut self) {
        self.solid(Grass, [0.0, -0.25, 0.0], [80.0, 0.5, 80.0]);
        // One level walking surface across the joints, with a brass north mark.
        let pad = self.solid(Slate, [0.0, 0.012, 0.0], [4.6, 0.034, 4.6]);
        pad.add(Flagstone, [0.0, 0.022, 0.0], [4.16, 0.026, 4.16]);
        for s in [-1.0, 1.0] {
            pad.add(Stone, [2.19 * s, 0.022, 0.0], [0.20, 0.026, 4.58]);
            pad.add(Stone, [0.0, 0.022, 2.19 * s], [4.16, 0.023, 0.20]);
            pad.add(Brass, [0.045 * s, 0.032, -2.19], [0.024, 0.006, 0.17]).turn =
                Quat::around(Vec3::Y, s * 0.54);
        }
        // Leave grass at spawn. Lay the approach stones on one shallow bed.
        let path = self.solid(Slate, [4.70, 0.0, -0.7], [2.6, 0.012, 1.36]);
        for i in 0..4 {
            path.add(Stone, [3.725 + i as f32 * 0.65, 0.005, -0.7], [0.635, 0.018, 1.32]);
        }

        for s in [-1.0, 1.0] {
            for across in [false, true] {
                let distance = if across { 12.55 } else { 12.6 };
                let xyz = |a: f32, y: f32, b: f32| if across { [b, y, a] } else { [a, y, b] };
                let at = |along, y, inset: f32| {
                    let [x, y, z] = xyz(s * (distance - inset), y, along);
                    [x, y, z + 1.55]
                };
                let run = self.solid(Cedar, at(0.0, 0.85, 0.0), xyz(0.12, 1.70, 25.2));
                run.add(Oak, at(0.0, 1.73, 0.0), xyz(0.18, 0.06, 25.2));
                for y in [0.26, 1.46] {
                    run.add(Oak, at(0.0, y, 0.088), xyz(0.06, 0.12, 25.2));
                }
                for i in -4..=4 {
                    let p = i as f32 * 2.52;
                    run.add(Oak, at(p, 0.91, 0.068), xyz(0.17, 1.82, 0.15));
                    run.add(Slate, at(p, 1.84, 0.068), xyz(0.20, 0.04, 0.19));
                }
            }
        }
    }

    // Ridge along X. The triangular loft closes the space above the flat ceiling.
    fn roof(&mut self, [x, y, z]: [f32; 3], length: f32, span: f32, rise: f32) {
        let run = span * 0.5;
        let pitch = atan2(rise, run);
        let slope = (run * run + rise * rise).sqrt();
        let roof = self.solid(Gable, [x, y + rise * 0.5, z], [length, rise, span]);
        for s in [-1.0, 1.0] {
            let turn = Quat::around(Vec3::X, s * pitch);
            let middle =
                Vec3::new(x, y + rise, z) + turn.turn(Vec3::new(0.0, 0.045, s * (slope + 0.3) * 0.5));
            roof.add(Slate, middle.to_array(), [length + 0.6, 0.11, slope + 0.34]).turn = turn;
            for end in [-1.0, 1.0] {
                roof.add(
                    Cream,
                    [x + end * (length * 0.5 + 0.30), middle.y - 0.05, middle.z],
                    [0.075, 0.17, slope + 0.32],
                )
                .turn = turn;
            }
            roof.add(Cream, [x, y - 0.12, z + s * (run + 0.26)], [length + 0.57, 0.16, 0.085]);
            roof.add(Iron, [x, y - 0.09, z + s * (run + 0.34)], [length + 0.62, 0.085, 0.09]);
        }
        roof.add(Iron, [x, y + rise + 0.09, z], [length + 0.69, 0.08, 0.19]);
    }

    fn shed(&mut self) {
        self.solid(Oak, [8.6, 0.02, -0.7], [5.2, 0.05, 5.0]);
        self.solid(Pine, [11.2, 1.35, -0.7], [0.10, 2.70, 5.0]);
        for s in [-1.0, 1.0] {
            let z = |d: f32| -0.7 + s * d;
            let wall = self.solid(Teal, [8.6, 1.35, z(2.5)], [5.2, 2.7, 0.1]);
            wall.add(Pine, [8.6, 1.29, z(2.445)], [5.10, 2.5, 0.025]);
            wall.add(Oak, [8.6, 0.135, z(2.41)], [5.10, 0.18, 0.06]);
            for i in 0..=6 {
                let x = 6.12 + i as f32 * 0.83;
                wall.add(Oak, [x, 1.35, z(2.402)], [0.09, 2.61, 0.08]);
                wall.add(Cream, [x, 1.35, z(2.56)], [0.075, 2.70, 0.035]);
            }

            // Open sliding leaves, with the innermost jamb exactly 0.95 m off centre.
            let leaf = self.solid(Teal, [6.0, 1.35, z(1.725)], [0.12, 2.7, 1.55]);
            leaf.add(Cream, [5.93, 1.35, z(2.49)], [0.14, 2.70, 0.17]);
            leaf.add(Cream, [5.99, 1.06, z(1.005)], [0.18, 2.12, 0.11]);
            leaf.add(Pine, [5.89, 1.095, z(1.74)], [0.105, 2.07, 1.34]);
            for d in [1.14, 2.34] {
                leaf.add(Cream, [5.82, 1.095, z(d)], [0.055, 2.07, 0.12]);
                leaf.add(Iron, [5.767, 2.09, z(d)], [0.055, 0.28, 0.07]);
            }
            for y in [0.13, 2.06] {
                leaf.add(Cream, [5.82, y, z(1.74)], [0.06, 0.14, 1.08]);
            }
            leaf.add(Cream, [5.82, 1.095, z(1.74)], [0.05, 0.105, 2.06]).turn =
                Quat::around(Vec3::X, s * 1.05);
            leaf.add(Iron, [5.763, 1.03, z(1.14)], [0.07, 0.29, 0.047]);
        }
        let header = self.solid(Cream, [6.0, 2.39, -0.7], [0.12, 0.62, 1.9]);
        header.add(Iron, [5.83, 2.2, -0.7], [0.22, 0.07, 5.06]);
        header.add(Slate, [5.81, 2.34, -0.7], [0.26, 0.105, 0.57]);
        header.add(Amber, [5.77, 2.258, -0.7], [0.15, 0.06, 0.44]);
        let ceiling = self.solid(Pine, [8.6, 2.68, -0.7], [5.2, 0.06, 5.0]);
        for x in [6.12, 7.36, 8.60, 9.84, 11.08] {
            ceiling.add(Oak, [x, 2.575, -0.7], [0.11, 0.15, 4.9]);
        }
        let light = self.solid(Iron, [9.0, 2.61, -0.7], [0.23, 0.09, 2.28]);
        light.add(Strip, [9.0, 2.54, -0.7], [0.17, 0.05, 2.18]);
        self.roof([8.6, 2.70, -0.7], 5.30, 5.1, 0.83);
        let vent = self.solid(Iron, [5.93, 3.02, -0.7], [0.045, 0.36, 0.72]);
        for i in 0..4 {
            vent.add(Cream, [5.89, 2.89 + i as f32 * 0.087, -0.7], [0.06, 0.035, 0.76]);
        }
    }

    fn bench(&mut self) {
        let top = TUBE.y - RING_RADIUS - SUPPORT;
        let bench = self.solid(Oak, [10.61, 0.43, TUBE.z], [0.93, 0.73, 3.60]);
        bench.add(Slate, [10.63, 0.098, TUBE.z], [0.85, 0.106, 3.52]);
        bench.add(Pine, [10.57, top - 0.04, TUBE.z], [1.10, 0.08, 3.72]);
        bench.add(Oak, [10.025, top - 0.047, TUBE.z], [0.022, 0.032, 3.68]);
        for s in [-1.0, 1.0] {
            let z = TUBE.z + s * 1.32;
            for y in [0.25, 0.46, 0.67] {
                bench.add(Teal, [10.125, y, z], [0.055, 0.19, 0.83]);
                bench.add(Iron, [10.09, y, z], [0.024, 0.060, 0.31]);
                bench.add(Brass, [10.065, y, z], [0.04, 0.028, 0.26]);
            }
            let door = TUBE.z + s * 0.44;
            bench.add(Pine, [10.125, 0.455, door], [0.055, 0.62, 0.86]);
            bench.add(Oak, [10.09, 0.455, door], [0.025, 0.49, 0.71]);
            bench.add(Brass, [10.07, 0.56, TUBE.z + s * 0.068], [0.06, 0.18, 0.028]);
        }
        // Lift on either side of the bearings. Leave space under the barrel
        // for both forearms and under the low focuser knobs at the front.
        for z in [TUBE.z - RING_OFFSET, TUBE.z + RING_OFFSET] {
            let block = self.solid(Oak, [TUBE.x, top + 0.05, z], [0.30, 0.10, 0.078]);
            block.add(Rubber, [TUBE.x, top + 0.11, z], [0.30, 0.02, 0.078]);
            for side in [-1., 1.] {
                let x = TUBE.x + side * 0.12;
                self.solid(Rubber, [x, top + 0.14, z], [0.052, 0.04, 0.078]);
            }
        }
        let back = self.solid(Teal, [11.10, 1.35, TUBE.z], [0.11, 1.02, 3.7]);
        for z in [-2.5, -0.7, 1.1] {
            back.add(Oak, [11.0, 1.37, z], [0.10, 1.04, 0.085]);
        }
        self.solid(Pine, [10.96, 1.91, TUBE.z], [0.38, 0.06, 3.76]);
    }

    fn case(&mut self) {
        let (x, z) = (0.78, FINDER.z);
        let case = self.solid(Slate, [x, 0.48, z], [1.01, 0.86, 0.44]);
        case.add(Rubber, [x, 0.065, z], [1.04, 0.06, 0.47]);
        case.add(Steel, [x, 0.905, z], [1.04, 0.055, 0.47]);
        for s in [-1.0, 1.0] {
            for t in [-1.0, 1.0] {
                case.add(Steel, [x + s * 0.49, 0.485, z + t * 0.205], [0.053, 0.80, 0.05]);
            }
            case.add(Iron, [x + s * 0.34, 0.853, z + 0.235], [0.089, 0.135, 0.035]);
            case.add(Steel, [x + s * 0.34, 0.86, z + 0.258], [0.055, 0.08, 0.022]);
        }
        case.add(Iron, [x, 0.70, z + 0.233], [0.38, 0.13, 0.03]);
        case.add(Rubber, [x, 0.72, z + 0.26], [0.26, 0.043, 0.04]);

        // Split foam inserts accommodate the different barrel radii.
        for (part, radius) in [(FINDER, 0.044), (EYEPIECE, 0.026)] {
            self.solid(Foam, [part.x, part.y - radius - 0.015, z], [0.50, 0.03, 0.31]);
        }

        let lid = self.solid(Slate, [x, 1.18, z - 0.21], [1.04, 0.51, 0.06]);
        lid.add(Foam, [x, 1.17, z - 0.173], [0.97, 0.41, 0.02]);
        for s in [-1.0, 1.0] {
            lid.add(Steel, [x + s * 0.502, 1.18, z - 0.18], [0.032, 0.50, 0.044]);
            lid.add(Iron, [x + s * 0.30, 0.946, z - 0.17], [0.14, 0.036, 0.05]);
        }
        lid.add(Iron, [x, 1.405, z - 0.174], [0.92, 0.063, 0.07]);
        lid.add(Red, [x, 1.403, z - 0.135], [0.84, 0.024, 0.016]);
    }

    fn house(&mut self) {
        self.solid(Brick, [-0.8, 1.54, -14.0], [14.4, 3.08, 8.0]);
        self.roof([-0.8, 3.08, -14.0], 14.4, 8.0, 1.44);
        let chimney = self.solid(Brick, [3.9, 4.05, -13.2], [0.82, 1.98, 0.76]);
        chimney.add(Stone, [3.9, 5.06, -13.2], [0.97, 0.13, 0.91]);

        let deck = self.solid(Cedar, [-0.8, 0.06, -9.15], [14.4, 0.12, 1.7]);
        deck.add(Oak, [-0.8, 0.058, -8.29], [14.4, 0.115, 0.065]);
        for x in [-5.8, -3.05, 1.55, 4.25] {
            let sash = self.solid(Cream, [x, 1.72, -9.96], [1.96, 1.56, 0.11]);
            sash.add(Stone, [x, 0.91, -9.90], [2.1, 0.10, 0.26]);
            sash.add(Oak, [x, 2.53, -9.93], [2.08, 0.09, 0.18]);
            sash.add(Teal, [x, 1.72, -9.90], [1.80, 1.4, 0.045]);
            for dx in [-0.44, 0.44] {
                for dy in [-0.34, 0.34] {
                    if x == -3.05 {
                        sash.add(Curtain, [x + dx, 1.72 + dy, -9.874], [0.805, 0.595, 0.005]);
                    }
                    sash.add(Pane, [x + dx, 1.72 + dy, -9.862], [0.805, 0.595, 0.012]);
                }
            }
            sash.add(Cream, [x, 1.72, -9.86], [0.056, 1.36, 0.065]);
        }
        let door = self.solid(Cream, [-0.75, 1.32, -9.95], [1.53, 2.40, 0.12]);
        door.add(Teal, [-0.75, 1.26, -9.88], [1.30, 2.28, 0.08]);
        door.add(Pane, [-0.75, 1.78, -9.837], [1.03, 0.97, 0.036]);
        door.add(Oak, [-0.75, 1.78, -9.81], [0.05, 1.0, 0.035]);
        for x in [-1.03, -0.47] {
            door.add(Oak, [x, 0.70, -9.83], [0.47, 0.85, 0.054]);
        }
        door.add(Brass, [-0.18, 1.1, -9.795], [0.083, 0.23, 0.12]);
        let canopy = self.solid(Slate, [-0.75, 2.67, -9.4], [2.45, 0.13, 1.28]);
        canopy.add(Cream, [-0.75, 2.58, -8.79], [2.47, 0.13, 0.10]);
        canopy.add(Iron, [-0.75, 2.56, -9.08], [0.34, 0.095, 0.34]);
        canopy.add(Amber, [-0.75, 2.47, -9.08], [0.26, 0.09, 0.26]);
        for x in [-1.81, 0.31] {
            let post = self.solid(Cream, [x, 1.38, -8.92], [0.14, 2.52, 0.14]);
            post.add(Stone, [x, 0.34, -8.92], [0.23, 0.44, 0.23]);
            post.add(Oak, [x, 2.5, -8.92], [0.23, 0.2, 0.23]);
        }
    }
}

pub fn layout() -> Vec<Solid> {
    let mut yard = Yard::default();
    yard.grounds();
    yard.shed();
    yard.bench();
    yard.case();
    yard.house();
    yard.0
}
