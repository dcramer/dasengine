//! Static observing furniture and small, camera-relative yard effects.
use das_client::Models;
use das_math::{Vec3, cos, sin};
use das_render::{Body, Light, Pack, Puff, PuffKind, Scene, named};
use telescope_shared::{gear::IMPORT, sky::DEG};

#[path = "../../shared/src/patio_props.rs"]
pub mod placement;

use placement::{CHAIR, PLANTERS, POST, TABLE};

const PROPS: [(&str, Vec3); 4] =
    [("observing_chair", CHAIR), ("chart_table", TABLE), ("deck_planters", PLANTERS), ("weather_post", POST)];

// Two porch sconces and three bulbs on the sagging deck run in yard_models.py.
const BULBS: [Vec3; 5] = [
    Vec3::new(-2.31, 2.26, -9.7),
    Vec3::new(0.36, 2.26, -9.7),
    Vec3::new(-3.216, 2.818, -6.465),
    Vec3::new(-0.8, 2.738, -6.465),
    Vec3::new(1.616, 2.818, -6.465),
];

// Inner edges of the shrub groups in foliage.rs.
const SHRUBS: [(f32, f32); 5] = [(-10.3, 3.8), (-8.9, 10.8), (-2.3, 10.1), (4.7, 10.4), (10.1, 4.1)];

#[derive(Default)]
pub struct PatioProps {
    pack: Pack,
    // Elapsed simulation time and porch brightness at the previous draw.
    porch: Option<(f32, f32)>,
}

impl PatioProps {
    pub fn load(&mut self, models: &mut Models) {
        self.pack = models.pack("patio_props");
        self.pack.ask_all();
        self.porch = None;
    }

    pub fn draw(&mut self, scene: &mut Scene, elapsed: f32, porch_lit: bool, chart_lamp_on: bool) {
        let eye = scene.eye.at.narrow();
        for (i, (name, anchor)) in PROPS.into_iter().enumerate() {
            let at = anchor - eye;
            let Some(mesh) = self.pack.mesh(name, at.length()) else { continue };
            scene.bodies.push(Body {
                id: named("patio_props", i as u64),
                mesh,
                at,
                turn: IMPORT,
                casts: true,
                ..Body::default()
            });
            if name == "chart_table" && chart_lamp_on {
                // Lens underside at 828 mm. The cone's radius at the slats
                // is 210 mm, just inside the front and back edges.
                scene.lights.push(Light {
                    id: named("chart_lamp", 0),
                    at: at + Vec3::new(0.012, 0.827, 0.),
                    way: -Vec3::Y,
                    color: Vec3::new(1., 0.04, 0.015),
                    strength: 0.9,
                    reach: 1.4,
                    cone: 55. * DEG,
                    shadows: false,
                    air: 0.,
                    size: 0.017,
                    ..Light::default()
                });
            }
        }

        let target: f32 = if porch_lit { 1. } else { 0. };
        let brightness = match self.porch {
            Some((then, level)) if elapsed >= then => {
                let step = (elapsed - then) / 0.8;
                target.clamp(level - step, level + step)
            }
            _ => target,
        };
        self.porch = Some((elapsed, brightness));
        if brightness > 0. {
            for i in 0..9 {
                let phase = i as f32 * 2.4;
                let t = elapsed * (1.4 + 0.035 * i as f32) + phase;
                let flutter = sin(14. * elapsed + phase);
                let drift = Vec3::new(
                    0.19 * cos(t) + 0.021 * flutter,
                    0.13 * sin(1.7 * t) + 0.02 * cos(8. * t),
                    0.18 * sin(t) + 0.04 * cos(3.2 * t),
                );
                scene.puffs.push(Puff {
                    at: BULBS[i % BULBS.len()] + drift - eye,
                    kind: PuffKind::Point,
                    color: Vec3::new(1., 0.81, 0.54),
                    size: 0.02 + 0.006 * flutter,
                    glow: (0.38 + 0.13 * flutter) * brightness,
                    soft: 0.015,
                    ..Puff::default()
                });
            }
        }
        if brightness < 1. {
            for (i, (x, z)) in SHRUBS.into_iter().enumerate() {
                let t = elapsed * (0.77 + i as f32 * 0.057) + i as f32 * 2.4;
                let pulse = 0.5 + 0.5 * sin(t);
                scene.puffs.push(Puff {
                    at: Vec3::new(x + 0.38 * cos(t), 0.79 + 0.21 * sin(1.6 * t), z + 0.3 * sin(0.7 * t))
                        - eye,
                    kind: PuffKind::Point,
                    color: Vec3::new(1., 0.36, 0.035),
                    size: 0.026,
                    glow: 1.15 * pulse * pulse * pulse * pulse * (1. - brightness),
                    soft: 0.03,
                    ..Puff::default()
                });
            }
        }
    }
}
