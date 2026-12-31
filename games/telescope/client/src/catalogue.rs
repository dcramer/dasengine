//! J2000 catalogue. Only the camera and the visible stars move each frame.
use das_client::Models;
use das_math::{Quat, Random, Vec3, acos, cos, exp, ln, powf, sin, sin_cos, tan};
use das_render::{Body, Eye, Item, Mesh, MeshId, MeshPoint, Pack, Puff, PuffKind, Scene, named};
use std::collections::BTreeMap;
use std::f32::consts::TAU;
use telescope_shared::astro_cam::{SensorMode, TargetSpectralClass};
#[cfg(test)]
use telescope_shared::sky::SIDEREAL;
use telescope_shared::sky::{AXES, DEG, Optic, SkyState, TIME_SCALE, angles, equatorial, night_light};
use telescope_shared::sky_events;

const ARCSEC: f32 = DEG / 3600.;
const ARCMIN: f32 = DEG / 60.;
const VIOLET: Vec3 = Vec3::new(0.48, 0.24, 1.);
const RED: Vec3 = Vec3::new(1., 0.31, 0.14);
const BLUE: Vec3 = Vec3::new(0.22, 0.49, 1.);

pub const OPTIC_NEWTONIAN: u8 = 1;
pub const OPTIC_ACHROMAT: u8 = 2;
pub const OPTIC_CATADIOPTRIC: u8 = 3;

/// Optical conditions for a single view. Defaults give the live, unfiltered sky.
#[derive(Clone, Copy, Debug, Default)]
pub struct SkyRenderParams<'a> {
    /// 0 leaves the design unspecified. Eyepiece choice alone does not identify the tube.
    pub optic_design: u8,
    pub defocus_arcsec: f32,
    pub bahtinov_error_mm: Option<f32>,
    /// 0 = clear, 1 = ND25 Moon filter, 2 = UHC nebula filter.
    pub filter: u8,
    /// Primary mirror alignment error in the eyepiece frame.
    pub collim_x_arcmin: f32,
    pub collim_y_arcmin: f32,
    /// Combined atmospheric and mirror thermal FWHM, in arcseconds.
    pub seeing_arcsec: f32,
    /// From dry (0) to heavy dew (1).
    pub dew_haze: f32,
    /// Remove lunar light and occultation while preserving twilight and lamps.
    pub moonless: bool,
    /// Active CMOS/IR sensor mode (`0 = visual/RGB`, `1 = H-α 656nm`, `2 = O-III 501nm`, `3 = Near-IR 850nm`).
    pub sensor_mode: u8,
    /// Accumulated live-stack depth (`ln(1 + sub_count)`, `0.0` for live visual / single frame).
    pub stack_depth: f32,
    /// Width / height of the live sensor viewport.
    pub aspect: f32,
    pub preview: Option<&'a telescope_shared::astro_cam::ObservatoryProgress>,
    /// Additional Milky Way vividness boost for dark-sky observing sites (`0.0` Backyard → `1.0` Bortle 1).
    pub site_milky_way: f32,
    /// Measured camera stack elongation. Zero and unity both mean round stars.
    pub star_elongation: f32,
}

impl SkyRenderParams<'_> {
    // Only add tube signatures when the view supplies a design or seeing.
    fn simulate_optics(self) -> bool {
        matches!(self.optic_design, OPTIC_NEWTONIAN | OPTIC_ACHROMAT | OPTIC_CATADIOPTRIC)
            || self.seeing_arcsec > 0.
    }

    fn transmission(self) -> f32 {
        match self.filter {
            1 => 0.25,
            2 => 0.55,
            _ => 1.,
        }
    }

    fn contrast(self) -> f32 {
        1. - 0.65 * self.dew_haze.clamp(0., 1.)
    }

    fn diffuse_gain(self, line: bool) -> f32 {
        self.contrast()
            * match (self.filter, line) {
                (2, true) => 2.6,
                (2, false) => 0.28,
                _ => self.transmission(),
            }
    }
}

#[derive(Clone, Copy)]
struct Star {
    eq: Vec3,
    magnitude: f32,
    bv: f32,
    companion_arcsec: Option<f32>,
}

impl Star {
    fn tight(self) -> bool {
        self.companion_arcsec.is_some_and(|sep| sep < 6.)
    }
}

#[derive(Default)]
struct Cell {
    bright: Vec<usize>,
    axis: usize,
    // Faint stars stay packed in wasm memory, brightest first within each cell.
    faint: &'static [[u8; 4]],
}

#[derive(Default)]
pub struct Catalogue {
    epoch_light: f32,
    bright: Vec<Star>,
    cells: BTreeMap<[i32; 3], Cell>,
    lines: Vec<[Vec3; 2]>,
    yard: Pack,
    moon: Pack,
    sky: Pack,
    // Mesh and its epoch orientation relative to J2000.
    globes: [(MeshId, Quat); 3],
    phase_globe: MeshId,
    ice_giant: MeshId,
    pub(super) deep: Pack,
    atlas: Vec<Deep>,
    gaia: Vec<GaiaField>,
    doubles: Vec<Star>,
}

fn cell(coordinate: f32) -> i32 {
    (coordinate * 50.).floor() as i32
}

impl Cell {
    fn stars(&self, key: [i32; 3], faintest: f32) -> impl Iterator<Item = Star> {
        // sky_assets.cjs stores two 12-bit offsets. Recover the third coordinate
        // on the signed hemisphere furthest from its equator.
        let k = self.axis;
        let i = (k + 1) % 3;
        let j = (k + 2) % 3;
        let sign = if key[k] < 0 { -1. } else { 1. };
        let coordinate =
            move |axis: usize, bits: u32| (key[axis] as f32 + ((bits & 4095) as f32 + 0.5) / 4096.) / 50.;
        self.faint.iter().map(|&b| u32::from_le_bytes(b)).map_while(move |bits| {
            let magnitude = 8. + (bits >> 27) as f32 * (4.2 / 31.);
            if magnitude >= faintest {
                return None;
            }
            let mut p = [0.; 3];
            p[i] = coordinate(i, bits >> 12);
            p[j] = coordinate(j, bits);
            p[k] = sign * (1. - p[i] * p[i] - p[j] * p[j]).sqrt();
            let bv = ((bits >> 24) & 7) as f32 * (3. / 7.) - 0.5;
            Some(Star { eq: Vec3::new(p[0], p[1], p[2]), magnitude, bv, companion_arcsec: None })
        })
    }
}

// Orthographic offsets keep the positional precision even at the pole.
// Only decode rows in overlapping fields, stopping at the live limit.
struct GaiaField {
    centre: Vec3,
    east: Vec3,
    north: Vec3,
    radius: f32,
    rows: &'static [[u8; 6]],
}

impl GaiaField {
    fn load() -> Vec<Self> {
        let mut fields = Vec::new();
        let mut bytes = &include_bytes!("../data/gaia_fields.bin")[..];
        while let Some((header, rest)) = bytes.split_first_chunk::<16>() {
            let [ra, dec, radius, count] = *header.as_chunks::<4>().0.first_chunk::<4>().unwrap();
            let centre = equatorial(f32::from_le_bytes(ra) * DEG, f32::from_le_bytes(dec) * DEG);
            let east = Vec3::Z.cross(centre).direction().unwrap();
            let (rows, tail) = rest.split_at(u32::from_le_bytes(count) as usize * 6);
            fields.push(Self {
                centre,
                east,
                north: centre.cross(east),
                radius: f32::from_le_bytes(radius) * DEG,
                rows: rows.as_chunks().0,
            });
            bytes = tail;
        }
        fields
    }

    fn stars(&self, faintest: f32) -> impl Iterator<Item = Star> {
        self.rows.iter().map_while(move |&[a, b, c, d, e, f]| {
            let photometry = u16::from_le_bytes([e, f]);
            let magnitude = 8. + f32::from(photometry >> 7) / 50.;
            if magnitude >= faintest {
                return None;
            }
            let x = f32::from(i16::from_le_bytes([a, b])) * 1e-6;
            let y = f32::from(i16::from_le_bytes([c, d])) * 1e-6;
            let eq = self.centre * (1. - x * x - y * y).sqrt() + self.east * x + self.north * y;
            let bv = (f32::from(photometry & 127) * 8. + 3.5) / 300. - 0.5;
            Some(Star { eq, magnitude, bv, companion_arcsec: None })
        })
    }
}

// Replace the two blended entries around θ¹ Ori with A–F. Offset
// from C in the tangent plane, with position angles east of north.
fn trapezium() -> [Star; 6] {
    let c = object_data("M42").eq;
    let a = companion(c, 12.8, 312.);
    [
        (a, 6.73, -0.25),
        (companion(a, 8.8, 32.), 7.96, -0.25),
        (c, 5.13, -0.28),
        (companion(a, 21.4, 97.), 6.71, -0.25),
        (companion(a, 4.5, 350.), 11.1, 0.9),
        (companion(c, 4.6, 121.), 11.5, 0.1),
    ]
    .map(|(eq, magnitude, bv)| Star { eq, magnitude, bv, companion_arcsec: None })
}

fn companion(primary: Vec3, arcsec: f32, pa: f32) -> Vec3 {
    let east = Vec3::Z.cross(primary).direction_or(Vec3::Y);
    let (s, c) = sin_cos(pa * DEG);
    let (radial, axial) = sin_cos(arcsec * ARCSEC);
    primary * axial + (east * s + primary.cross(east) * c) * radial
}

// WDS position angles run east from north. For this single observing night
// the orbits in pairs.ts give PAs of 51.56, 153.41 and 326.66 degrees.
// Even the tight pairs stay separate in the catalogue. The angular point
// spread blends them at low power and splits them as magnification rises.
fn double_stars() -> Vec<Star> {
    let mut stars = Vec::new();
    for (ra, dec, (ma, ca), (mb, cb), sep, pa) in [
        (292.6803, 27.9597, (3.08, 1.13), (5.11, -0.10), 34.3, 54.), // Albireo
        (281.0848, 39.6701, (5., 0.16), (6.1, 0.18), 2.3, 345.),     // ε¹ Lyr
        (281.0951, 39.6129, (5.2, 0.17), (5.4, 0.20), 2.4, 75.4),    // ε² Lyr
        (200.9814, 54.9254, (2.2, 0.06), (3.9, 0.12), 14.4, 153.),   // Mizar
        (113.649_414, 31.888_279, (1.93, 0.03), (2.97, 0.10), 5.5, 51.56), // Castor
        (316.724_8, 38.749_416, (5.35, 1.07), (6.10, 1.31), 31.8, 153.41), // 61 Cyg
        (30.9748, 42.3297, (2.2, 1.5), (4.9, -0.10), 9.4, 62.9),     // Almach
        (12.276_208, 57.815_193, (3.52, 0.58), (7.36, 1.39), 13.4, 326.66), // Achird
        (194.006_96, 38.318_39, (2.85, -0.03), (5.52, 0.34), 19.3, 229.), // Cor Caroli
        (221.246_41, 27.074_972, (2.58, 1.15), (4.81, 0.02), 2.9, 345.), // Izar
    ] {
        let a = equatorial(ra * DEG, dec * DEG);
        let b = companion(a, sep, pa);
        stars.push(Star { eq: a, magnitude: ma, bv: ca, companion_arcsec: Some(sep) });
        stars.push(Star { eq: b, magnitude: mb, bv: cb, companion_arcsec: Some(sep) });
    }
    // Alcor is already an independent mag 4.0 entry 709″ from Mizar.
    stars
}

// A few bright entries fall outside a 4″ match because the catalogues
// have different proper-motion epochs. Mask only the measured aliases in
// stars.bin, leaving faint neighbours (including Gaia stars) intact.
fn bright_aliases() -> [Vec3; 7] {
    [
        (200.984_91, 54.920_483), // Mizar B
        (113.652_36, 31.890_52),  // Castor B
        (12.273_874, 57.815_21),  // Achird
        (316.721_92, 38.749_424), // 61 Cyg A and B, each in both catalogues
        (316.712_4, 38.741_913),
        (316.718_08, 38.734_833),
        (316.727_42, 38.742_043),
    ]
    .map(|(ra, dec)| equatorial(ra * DEG, dec * DEG))
}

// J2000 object centres (degrees), visual diameters (arcmin), PA E of N,
// integrated V and effective emitting area of the packed map (arcsec²).
// OpenNGC (Verga et al., CC BY-SA 4.0), Harris 2010 for globular centres
// and V, and the simulator visual atlas for the individual Veil arcs,
// bright shells and adopted V estimates. See data/CREDITS.md. In particular
// NGC 2024, NGC 2237, NGC 6960 and M16 are estimates. None means no
// reliable axis. A single diameter is treated as a circular footprint.
// The last column integrates linear emission over the cutout, including
// its feathered edge. The three companions have no independent plate.
struct Object {
    eq: Vec3,
    major: f32,
    minor: f32,
    pa: Option<f32>,
    magnitude: f32,
    area: f32,
}

fn object_data(name: &str) -> Object {
    let (ra, dec, major, minor, pa, magnitude, area) = match name {
        "M31" => (10.684791, 41.269056, 177.83, 69.66, Some(35.), 3.44, 919970.),
        "M33" => (23.462042, 30.660222, 62.09, 36.73, Some(23.), 5.79, 1321900.),
        "M8" => (270.92196, -24.380167, 90., 40., None, 5.8, 3521300.),
        "M42" => (83.818667, -5.3896667, 66., 60., None, 4., 76269.),
        "M51" => (202.46963, 47.195167, 13.71, 11.67, Some(163.), 8.36, 33546.),
        "M81" => (148.88821, 69.065306, 21.63, 11.25, Some(157.), 6.92, 78400.),
        "M82" => (148.96971, 69.679389, 10.99, 5.11, Some(66.), 8.3, 22631.),
        "M104" => (189.99762, -11.623056, 8.45, 4.91, Some(90.), 8.59, 19850.),
        "M57" => (283.39587, 33.028583, 1.43, 1.05, Some(60.), 8.8, 2019.3),
        "M27" => (299.90158, 22.721028, 8., 5.6, Some(14.), 7.4, 54895.),
        "M17" => (275.19629, -16.171528, 12.6, 12.6, None, 7., 690630.),
        "M1" => (83.633208, 22.014472, 6., 4., Some(125.), 8.4, 20585.),
        "M3" => (205.54842, 28.37728, 16.2, 16.2, None, 6.19, 14773.),
        "M4" => (245.89675, -26.52575, 28.2, 28.2, None, 5.63, 83477.),
        "M16" => (274.70071, -13.807222, 35., 28., None, 8., 411660.),
        "M20" => (270.67546, -22.971889, 28., 28., None, 8.5, 238530.),
        "NGC2024" => (85.427374, -1.8562778, 30., 30., None, 10., 32487.),
        "NGC7000" => (314.82142, 44.528778, 120., 100., None, 4., 6682600.),
        "NGC6960" => (311.49242, 30.595139, 70., 18., Some(167.), 8., 84960.),
        "NGC6992" => (314.07946, 31.74275, 75., 33., Some(19.), 7., 118360.),
        "NGC2237" => (97.727541, 5.0491667, 80., 60., None, 9., 2690900.),
        "M101" => (210.80225, 54.348944, 23.99, 23.07, Some(28.), 7.9, 15546.),
        "NGC253" => (11.887999, -25.288222, 26.79, 4.58, Some(53.), 7.2, 12149.),
        "IC434" => (85.253667, -2.453778, 90., 30., None, 11., 109620.),
        "M2" => (323.36258, -0.82325, 8.4, 8.4, None, 6.47, 5206.3),
        "M10" => (254.28771, -4.100306, 9.3, 9.3, None, 6.6, 27198.),
        "M12" => (251.80908, -1.94853, 11.1, 11.1, None, 6.7, 35905.),
        "M71" => (298.44371, 18.779194, 6.9, 6.9, None, 8.19, 38758.),
        "M79" => (81.04454, -24.524722, 7.2, 7.2, None, 7.73, 2021.6),
        "M92" => (259.28079, 43.135944, 14.4, 14.4, None, 6.44, 3994.3),
        "M43" => (83.88075, -5.2674722, 12., 10., None, 7., 11598.),
        "M78" => (86.690916, 0.0793056, 8., 6., None, 8., 24371.),
        "NGC2438" => (115.45996, -14.735778, 1.07, 1.07, None, 10.8, 1654.),
        "NGC7293" => (337.41071, -20.837333, 16.33, 16.33, None, 7.3, 146720.),
        "M76" => (25.582041, 51.575472, 2.7, 1.8, Some(35.), 10.1, 4328.5),
        "M97" => (168.69879, 55.019028, 3.58, 3.58, None, 9.9, 17010.),
        "NGC6543" => (269.63912, 66.633194, 0.367, 0.267, Some(20.), 8.3, 66.558),
        "NGC2392" => (112.29483, 20.911833, 0.783, 0.717, None, 8.6, 291.47),
        "NGC7009" => (316.04496, -11.36325, 0.7, 0.52, Some(70.), 8., 377.14),
        "M63" => (198.95554, 42.029278, 11.83, 7.16, Some(103.), 8.61, 5329.4),
        "M64" => (194.18183, 21.682972, 10.52, 5.33, Some(114.), 8.52, 6160.4),
        "M65" => (169.733, 13.092361, 7.64, 1.97, Some(173.), 9.32, 3174.4),
        "M66" => (170.06233, 12.991528, 10.28, 4.61, Some(168.), 8.92, 3861.6),
        "NGC3628" => (170.07071, 13.589694, 11.04, 3.44, Some(104.), 9.45, 4500.6),
        "M74" => (24.173958, 15.783667, 9.89, 9.33, Some(87.), 9.31, 2616.6),
        "M77" => (40.669624, -0.0132778, 6.11, 5.61, Some(12.), 9.29, 1932.8),
        "M94" => (192.72108, 41.120444, 7.74, 6.68, Some(105.), 8.24, 5372.8),
        "M106" => (184.73958, 47.303972, 16.98, 7.24, Some(150.), 8.4, 6393.1),
        "M108" => (167.87904, 55.674111, 8.7, 2.2, Some(79.), 10.05, 2802.4),
        "M109" => (179.39992, 53.374528, 8.07, 5.64, Some(78.), 9.88, 1396.5),
        "NGC891" => (35.639208, 42.349139, 13.03, 3.03, Some(22.), 10.01, 5937.3),
        "NGC4565" => (189.08658, 25.987667, 16.75, 2.89, Some(135.), 9.6, 2983.2),
        "M84" => (186.26558, 12.886972, 7.41, 6.44, Some(133.), 9.1, 2629.6),
        "M86" => (186.54892, 12.946222, 11.53, 8.43, Some(128.), 8.86, 3604.2),
        "M87" => (187.70592, 12.391111, 7.11, 6.67, Some(153.), 9., 3975.3),
        "NGC4388" => (186.44479, 12.662083, 5.38, 1.29, Some(91.), 11.02, 623.85),
        "NGC4435" => (186.91871, 13.078944, 3.03, 2.14, Some(12.), 10.96, 611.99),
        "NGC4438" => (186.93996, 13.008833, 9.16, 4.02, Some(27.), 10.92, 1649.7),
        "NGC4473" => (187.45362, 13.429361, 4.27, 2.51, Some(100.), 10.09, 976.83),
        "NGC4477" => (187.50917, 13.636611, 3.7, 3.22, Some(26.), 10.31, 904.77),
        "M13" => (250.42183, 36.45986, 16.5, 16.5, None, 5.78, 42172.),
        "M22" => (279.09975, -23.90475, 12.6, 12.6, None, 5.1, 102210.),
        "M5" => (229.63842, 2.081028, 15., 15., None, 5.65, 29573.),
        "M15" => (322.49304, 12.167, 11.1, 11.1, None, 6.2, 8448.),
        "M11" => (282.77496, -6.2700278, 14., 14., None, 5.8, 141820.),
        "NGC7662" => (351.47458, 42.534944, 0.53, 0.47, None, 8.3, 461.03),
        "M32" => (10.674291, 40.865278, 7.74, 4.86, Some(170.), 8.13, 0.),
        "M110" => (10.092, 41.685306, 16.22, 9.59, Some(170.), 8.15, 0.),
        "NGC5195" => (202.49829, 47.266139, 5.5, 4.36, Some(79.), 9.58, 0.),
        _ => panic!("Missing visual data for {name}. Add its J2000 position and photometry to object_data"),
    };
    // Round once, after converting the catalogue degrees to radians.
    let radians = |angle: f64| (angle * (std::f64::consts::PI / 180.)) as f32;
    Object { eq: equatorial(radians(ra), radians(dec)), major, minor, pa, magnitude, area }
}

impl Object {
    // Flux relative to one square arcsecond of 21.9 mag/arcsec² sky.
    fn flux(&self) -> f32 {
        powf(10., 0.4 * (21.9 - self.magnitude))
    }

    fn mean_brightness(&self) -> f32 {
        self.flux() / (TAU * 450. * self.major * self.minor)
    }

    fn axis(&self, north: Vec3, east: Vec3) -> Vec3 {
        let (s, c) = sin_cos(self.pa.unwrap_or(0.) * DEG);
        north * c + east * s
    }

    // Convolving a circular Gaussian with a line of Gaussian-weighted
    // centres produces an ellipse. Normalise by the actual sum of samples
    // so changing the aspect ratio does not change the integrated flux.
    fn envelope(&self, dir: Vec3, north: Vec3, mut cloud: impl FnMut(Vec3, f32, f32)) {
        let axis = self.axis(north, north.cross(dir));
        let ratio = self.major / self.minor;
        let extent = (ratio * ratio - 1.).sqrt();
        let steps = (5. * extent).ceil() as i32;
        let t = |i: i32| i as f32 / steps.max(1) as f32;
        let weight = |i| exp(-6.931_472 * t(i) * t(i));
        let sum: f32 = (-steps..=steps).map(weight).sum();
        // Integral of the truncated point shader is π r² / 6.985.
        let peak = 6.985 * ratio * self.mean_brightness() / sum;
        for i in -steps..=steps {
            let radius = self.minor * 0.5;
            let offset = axis * (extent * radius * t(i) * ARCMIN);
            cloud((dir + offset).direction_or(dir), radius, peak * weight(i));
        }
    }
}

struct Deep {
    name: &'static str,
    eq: Vec3,
    // Survey registration and crop radius are independent of object geometry.
    plate: Vec3,
    object: Object,
    companions: Vec<Object>,
    half: f32,
    peak: f32,
    camera_peak: f32,
    line: bool,
    resolved: &'static [f32],
    cluster: Option<Globular>,
}

impl Deep {
    fn new(
        name: &'static str,
        ra: f32,
        dec: f32,
        half: f32,
        sb: f32,
        line: bool,
        resolved: &'static [f32],
    ) -> Self {
        let object = object_data(name);
        let eq = object.eq;
        // These plates have their own pointing (e.g. midway between
        // M51 and NGC 5195). Analytic profiles centre on the object.
        let plate = match name {
            "M51" | "M8" | "NGC6992" | "NGC2237" | "IC434" | "M104" | "M82" => {
                equatorial(ra * DEG, dec * DEG)
            }
            _ => eq,
        };
        // Fraction of M11's V light in Gaia rows within 7′, in one
        // magnitude steps. Clip at unity as the field includes foreground.
        let resolved: &'static [f32] =
            if name == "M11" { &[0., 0.0817, 0.1653, 0.1889, 0.5159, 0.7337, 0.8976, 1.] } else { resolved };
        let companions = match name {
            "M31" => vec![object_data("M32"), object_data("M110")],
            "M51" => vec![object_data("NGC5195")],
            _ => Vec::new(),
        };
        let flux = object.flux() + companions.iter().map(Object::flux).sum::<f32>();
        Self {
            name,
            eq,
            plate,
            peak: flux / object.area,
            object,
            companions,
            cluster: globular_halo(name, eq),
            half: half * ARCMIN,
            camera_peak: powf(10., 0.4 * (21.9 - sb)),
            line,
            resolved,
        }
    }

    fn major_radius(&self) -> f32 {
        self.object.major * (0.5 * ARCMIN)
    }

    // deep_sky.cjs packs large maps at 1024, fine at 512 and the rest
    // at 256. Crossfade to angular profiles when a texel covers several
    // design pixels. Keep the camera survey and the wide finding view.
    fn profile_weight(&self, field: &Field) -> f32 {
        if field.optic.is_camera() || !field.optic.is_eyepiece() {
            return 0.;
        }
        let width = match self.name {
            "M31" | "M33" | "M42" | "M8" => 1024.,
            "M17" | "M27" | "M51" | "M57" | "M82" | "M104" | "M1" | "M16" | "NGC7000" | "NGC6960"
            | "NGC6992" | "NGC2237" | "IC434" | "M20" | "M101" | "M81" | "NGC2024" | "NGC253" | "M4"
            | "M3" => 512.,
            _ => 256.,
        };
        let pixels = tan(self.half) * HEIGHT / (field.slope * width);
        smooth((pixels - 2.) / 3.) * smooth((field.optic.power() - 130.) / 260.)
    }

    // The atlas tabulates how much cluster light individual Gaia points
    // account for, for each integer limiting magnitude starting at eight.
    fn diffuse(&self, limit: f32) -> f32 {
        if self.resolved.is_empty() {
            return self.peak;
        }
        let at = (limit - 8.).clamp(0., (self.resolved.len() - 1) as f32);
        let a = self.resolved[at.floor() as usize];
        let b = self.resolved[at.ceil() as usize];
        self.peak * (1. - a - (b - a) * at.fract())
    }

    fn spectral_class(&self) -> TargetSpectralClass {
        // The atlas includes both arcs of the Veil and more line emitters
        // than the shared camera target list.
        match self.name {
            "NGC6992" | "NGC2438" | "NGC7293" | "M76" | "M97" | "NGC6543" | "NGC2392" | "NGC7009" => {
                TargetSpectralClass::PlanetaryRemnant
            }
            "M78" => TargetSpectralClass::DustyCore,
            _ => match TargetSpectralClass::from_target_id(self.name) {
                TargetSpectralClass::BroadbandDeepSky if self.line => TargetSpectralClass::EmissionNebula,
                class => class,
            },
        }
    }
}

struct Globular {
    core: f32,
    giants: Vec<Star>,
    grain: Vec<ClusterMember>,
}

struct ClusterMember {
    eq: Vec3,
    tint: Vec3,
    flux: f32,
    // Magnification at which this star separates. Zero denotes background grain.
    resolve_at: f32,
    lane: f32,
}

// The Propeller is a dearth of faint stars just southeast of M13's
// centre. Keep the three soft, uneven gaps fixed on the sky (arcmin).
fn propeller(east: f32, north: f32) -> f32 {
    let x = east - 0.68;
    let y = north + 0.75;
    let mut lane: f32 = 0.;
    for (s, c, length) in [(0.24, 0.97, 1.1), (0.78, -0.63, 1.35), (-0.96, -0.28, 1.6)] {
        let along = (x * s + y * c) / length;
        let across = x * c - y * s - 0.12 * along * along;
        lane = lane.max(
            smooth((1. - along) / 0.45) * smooth((along + 0.14) / 0.2) * smooth(1. - across.abs() / 0.18),
        );
    }
    lane
}

// Sample the projected King law once, in catalogue space. Draw from
// 1/(1+x²) including the polar Jacobian, then reject the tidal cutoff.
// These represent unresolved members in the survey light, in addition
// to the measured Gaia positions. Radii are in arcminutes.
fn globular_halo(name: &str, eq: Vec3) -> Option<Globular> {
    let (seed, core, tidal, tip): (u64, f32, f32, f32) = match name {
        "M13" => (13, 0.62, 11., 11.9),
        "M3" => (3, 0.55, 12., 12.3),
        "M5" => (5, 0.43, 11., 12.),
        "M15" => (15, 0.19, 8., 12.4),
        "M22" => (22, 1.33, 14., 10.8),
        _ => return None,
    };
    let east = Vec3::Z.cross(eq).direction_or(Vec3::Y);
    let north = eq.cross(east);
    let mut rng = Random::new(seed);
    let edge = 1. + (tidal / core) * (tidal / core);
    let log_edge = ln(edge);
    // Keep the original magnitude-ranked giants. Sample the fainter
    // population separately so its mottling stays put as the view changes.
    const GIANTS: usize = 184;
    const GRAIN: usize = 3584;
    const INNER: usize = 1536;
    let mut giants = Vec::with_capacity(GIANTS);
    let mut grain = Vec::with_capacity(GRAIN + INNER);
    while grain.len() < GRAIN + INNER {
        let q = exp(rng.unit() * log_edge);
        let acceptance = 1. - (q / edge).sqrt();
        if !rng.chance(acceptance * acceptance) {
            continue;
        }
        let radius = core * (q - 1.).sqrt();
        // Append the crowded inner population last to preserve every
        // earlier position. Feather the boundary over the outer arcminute.
        let inner = grain.len() >= GRAIN;
        if inner && !rng.chance(smooth(3.5 - radius)) {
            continue;
        }
        let (s, c) = sin_cos(TAU * rng.unit());
        let eq = (eq + (east * s + north * c) * (radius * ARCMIN)).direction_or(eq);
        // Invert dN/dF ∝ F^-1.75 over four magnitudes for the faint bed.
        let rank = if giants.len() < GIANTS || inner {
            rng.unit().sqrt()
        } else {
            ln(1. + 15. * rng.unit()) / ln(16.)
        };
        let lane = if name == "M13" { propeller(radius * s, radius * c) } else { 0. };
        if inner {
            // Continue below the giant tip with blue horizontal branch
            // stars, a few hotter stragglers and a warmer subgiant branch.
            let bv = if rng.chance(0.32) { rng.between(-0.28, 0.25) } else { rng.between(0.28, 0.86) };
            grain.push(ClusterMember {
                eq,
                tint: color(bv),
                flux: powf(10., -0.4 * (2.3 + 1.8 * rank)),
                // At equal magnitude split the less crowded outskirts first.
                resolve_at: 145. + 60. * core / (core + radius) + 360. * rank * rank,
                lane,
            });
            continue;
        }
        let bv = if rng.chance(0.12) {
            rng.between(-0.16, 0.24)
        } else {
            1.48 - 0.83 * rank + rng.between(-0.14, 0.14)
        };
        if giants.len() < GIANTS {
            giants.push(Star { eq, bv, magnitude: tip + 2.3 * rank, companion_arcsec: None });
        } else {
            let flux = powf(10., -0.4 * (1. + 4. * rank));
            grain.push(ClusterMember {
                eq,
                tint: color(0.54).blend(color(bv), 0.45 + 0.55 * flux.sqrt()),
                flux,
                resolve_at: 0.,
                lane,
            });
        }
    }
    giants.sort_by(|a, b| a.magnitude.total_cmp(&b.magnitude));
    Some(Globular { core, giants, grain })
}

impl Globular {
    // Fade the broad envelope first, then its last trace at tiny pupils.
    fn resolved_fraction(optic: Optic) -> f32 {
        if optic.is_camera() {
            return 0.;
        }
        let power = optic.power();
        0.92 * smooth((power - 240.) / 200.) + 0.08 * smooth((power - 300.) / 400.)
    }

    fn draw_core(&self, scene: &mut Scene, sky: &SkyState, field: &Field, dir: Vec3, light: f32, split: f32) {
        let power = field.optic.power();
        let detail = smooth((power - 65.) / 65.);
        let visual = field.optic.is_eyepiece() && !field.optic.is_camera();
        if !visual && detail <= 0. {
            return;
        }
        let gain = (power / 133.).clamp(1., 2.);
        let light = light * gain.sqrt();
        // The compact unresolved centre is visible before individual stars
        // separate. Use the night model's response below 0.1 linear,
        // handing back to the resolved population as the plate fades.
        // The broad survey and sky still follow pupil area exactly.
        const KNEE: f32 = 0.1;
        let haze = if visual && light < KNEE {
            let seen = KNEE * powf(light / KNEE, 0.42);
            // Start alongside the broad envelope, but fade over the
            // longer 400× interval of the compact population. Otherwise
            // the 9 mm + 2× SCT view goes dark as the plate disappears.
            light + (seen - light) * (1. - smooth((power - 240.) / 400.))
        } else {
            light
        };
        let mist_light = if visual { haze } else { haze * detail };
        let core = self.core * ARCMIN;
        let mist = Puff {
            kind: PuffKind::Point,
            at: dir * DEEP_DISTANCE,
            color: field.diffuse_color(Vec3::new(1., 0.95, 0.85)),
            ..Puff::default()
        };
        // A few per cent of the smooth light remains unresolved even
        // when the survey plate has gone. The overlapping Gaussians
        // approximate the flat centre and falling wings of the King law.
        for (radius, peak) in [(8., 0.26), (3.5, 0.86), (1.45, 1.38)] {
            scene.puffs.push(Puff {
                size: radius * core * DEEP_DISTANCE,
                glow: mist_light * peak * (1. - 0.98 * split),
                ..mist
            });
        }
        if detail <= 0. {
            return;
        }
        // As the pupil shrinks only the centre of a faint seeing disc
        // remains visible. Include the Airy FWHM at 550 nm in quadrature.
        let unit = field.slope / HEIGHT;
        let seeing = field.params.seeing_arcsec.max(0.);
        let airy = split * 116. / field.optic.aperture_mm();
        let blur = ARCSEC * (0.32 - 0.08 * split) * (seeing * seeing + airy * airy).sqrt();
        let focus = field.defocus_pixels() * unit;
        // Put the fading envelope into the stellar peaks. Roll off
        // the gain for the much brighter centres of M3 and M15.
        // Resolved stars retain their own exposure and luminosity function.
        let grain_exposure = |light: f32| {
            let grain = light * detail * gain;
            let stellar = 3. * grain / (1. + grain / 0.04);
            grain + split * (stellar - grain)
        };
        let resolved_light = grain_exposure(light);
        let blended_light = grain_exposure(haze);
        let silver = color(0.30);
        let limb = cos(sky.radius(0));
        for (i, star) in self.grain.iter().enumerate() {
            let resolved = star.resolve_at > 0.;
            let visibility = if resolved {
                if field.optic.is_camera() || power <= star.resolve_at {
                    continue;
                }
                smooth((power - star.resolve_at) / 95.) * (0.40 + 1.55 * split)
            } else {
                1.
            };
            let centre = sky.to_world(star.eq);
            if centre.y <= 0. || centre.dot(sky.moon) > limb || !field.contains(centre, 0.) {
                continue;
            }
            let gap = 1. - 0.90 * star.lane * split;
            // A sparse sample of the same King distribution leaves small,
            // irregular patches of unresolved light between the stars.
            if split > 0. && i % 8 == 0 && !resolved {
                // Weight a portion by the density again for a steeper
                // projected Plummer profile, (1 + r²/rc²)^-2.
                let r2 = (centre - dir).length_squared() / (core * core);
                let patch = 0.09 + 0.14 / (1. + r2);
                scene.puffs.push(Puff {
                    at: centre * DEEP_DISTANCE,
                    size: 0.80 * core * DEEP_DISTANCE,
                    glow: mist_light * split * gap * patch,
                    ..mist
                });
            }
            let distance = if resolved { STAR_DISTANCE } else { DEEP_DISTANCE };
            // As the horizontal branch separates, let its brighter
            // members cover more of a pixel. Leave the Propeller gaps
            // at their existing threshold contrast.
            let branch = if resolved { split * (1. - star.lane) * smooth(visibility - 0.5) } else { 0. };
            let width = unit * (1.62 + 1.16 * star.flux.sqrt() + 0.55 * split + 9. * branch * star.flux);
            let sharp = (width * width + blur * blur).sqrt();
            let spread = (sharp * sharp + focus * focus).sqrt();
            // The diffuse gain already dims with exit pupil. Compress the
            // seeing loss for threshold points, but retain full defocus.
            let focus_loss = sharp / spread;
            let contrast = width / sharp;
            // Extend the faint end as the crowding lifts. A soft knee
            // keeps unresolved blends behind even the brighter members.
            let scale = if resolved {
                1. + branch * (8. * star.flux - 0.72)
            } else {
                1. / (1. + split * (0.2 + 8. * star.flux))
            };
            let peak = (0.36 + 95. * star.flux) * scale * contrast * (contrast + split * (1. - contrast));
            let grain_light = if resolved { resolved_light } else { blended_light };
            let tint = if resolved { star.tint } else { star.tint.blend(silver, 0.65 * split) };
            let point = Puff {
                at: centre * distance,
                size: spread * distance,
                glow: grain_light * peak * visibility * gap * focus_loss * focus_loss,
                color: field.diffuse_color(tint),
                ..mist
            };
            field.expose(scene, centre, point);
        }
    }
}

fn color(index: f32) -> Vec3 {
    let table = [
        (-0.4, Vec3::new(0.42, 0.64, 1.0)),
        (0.0, Vec3::new(0.86, 0.92, 1.0)),
        (0.4, Vec3::new(0.96, 0.96, 1.0)),
        (0.65, Vec3::new(1.0, 0.95, 0.86)),
        (1.0, Vec3::new(1.0, 0.84, 0.64)),
        (1.5, Vec3::new(1.0, 0.64, 0.32)),
        (2.2, Vec3::new(1.0, 0.52, 0.26)),
        (3.0, Vec3::new(1.0, 0.4, 0.18)),
    ];
    for [(a, lo), (b, hi)] in table.array_windows() {
        if index <= *b {
            return lo.blend(*hi, ((index - a) / (b - a)).max(0.0));
        }
    }
    table[7].1
}

// The angular sizes are independent of screen resolution. This is the design
// height used for point spread and for deciding when a disc is resolvable.
const HEIGHT: f32 = 1050.;
const STAR_DISTANCE: f32 = 115.;
const BODY_DISTANCE: f32 = 122.;
const EVENT_DISTANCE: f32 = BODY_DISTANCE - 0.5;
const SATELLITE_DISTANCE: f32 = BODY_DISTANCE + 1.;
const DEEP_DISTANCE: f32 = 128.;
const DOME_RADIUS: f32 = 135.;
// At 1600 m the largest refraction is < 0.6 degrees. Include rounding of
// catalogue coordinates and the dot product at the field stop as well.
const MARGIN: f32 = 0.012;

struct Field<'a> {
    optic: Optic,
    sensor: SensorMode,
    pole: Vec3,
    forward: Vec3,
    right: Vec3,
    up: Vec3,
    slope: f32,
    edge: f32,
    params: SkyRenderParams<'a>,
}

impl<'a> Field<'a> {
    #[cfg(test)]
    fn new(eye: Eye, optic: Optic, defocus_arcsec: f32) -> Self {
        Self::with_params(eye, optic, SkyRenderParams { defocus_arcsec, ..Default::default() })
    }

    fn with_params(eye: Eye, optic: Optic, mut params: SkyRenderParams<'a>) -> Self {
        use telescope_shared::items::{PART_BURROW_127, PART_MERIDIAN_8};
        if let Optic::Custom { tube_kind, .. } | Optic::Camera { tube_kind, .. } = optic
            && matches!(tube_kind, PART_BURROW_127 | PART_MERIDIAN_8)
        {
            params.optic_design = OPTIC_CATADIOPTRIC;
        }
        let sensor = SensorMode::from_u8(params.sensor_mode);
        if sensor == SensorMode::NearInfrared && params.seeing_arcsec > 0. {
            params.seeing_arcsec *= sensor.seeing_multiplier();
        }
        Self {
            optic,
            sensor,
            pole: AXES[2],
            forward: eye.turn.forward(),
            right: eye.turn.right(),
            up: eye.turn.up(),
            slope: tan(eye.field_of_view * 0.5),
            edge: cos(optic.field() * 0.51),
            params,
        }
    }

    // Preview transmission after the visual sky's brightness compression.
    fn sky_transmission(&self) -> f32 {
        match self.sensor {
            SensorMode::RgbBroadband => 1.,
            SensorMode::HAlpha | SensorMode::OiiiNarrowband => 0.18,
            SensorMode::NearInfrared => 0.25,
        }
    }

    // The packed survey skins can retain their own colour. Put the
    // passband directly on additive structure as well as the body tint.
    fn diffuse_color(&self, visual: Vec3) -> Vec3 {
        match self.sensor {
            SensorMode::RgbBroadband => visual,
            SensorMode::HAlpha => Vec3::new(1., 0.14, 0.20),
            SensorMode::OiiiNarrowband => Vec3::new(0.42, 0.94, 0.86),
            SensorMode::NearInfrared => Vec3::new(1., 0.78, 0.56),
        }
    }

    // The renderer fades highlights towards white, especially cyan.
    // Roll off bright stacks before adding the knots to the map, leaving
    // faint emission and the contrast within each cutout intact.
    fn diffuse_glow(&self, glow: f32) -> f32 {
        let knee = match self.sensor {
            SensorMode::HAlpha => 1.2,
            SensorMode::OiiiNarrowband => 0.38,
            _ => return glow,
        };
        let excess = (glow - knee).max(0.);
        glow.min(knee) + excess / (1. + excess / (0.7 * knee))
    }

    fn stellar_response(&self, visual: Vec3, bv: f32) -> (Vec3, f32) {
        // The continuum still gives bright stars a white centre. Cool
        // stars contribute less light around the oxygen doublet.
        match self.sensor {
            SensorMode::RgbBroadband => (visual, 1.),
            SensorMode::HAlpha => (Vec3::new(1., 0.60, 0.66), 1.),
            SensorMode::OiiiNarrowband => (Vec3::new(0.66, 1., 0.94), 1. - 0.30 * smooth(bv / 1.5)),
            SensorMode::NearInfrared => (self.diffuse_color(visual), 1.),
        }
    }

    // A conservative test in catalogue space saves refracting the entire field.
    fn equatorial(&self, sky: &SkyState) -> Self {
        Self {
            forward: sky.to_equatorial(self.forward),
            up: sky.to_equatorial(self.up),
            right: sky.to_equatorial(self.right),
            edge: cos(self.optic.field() * 0.51 + MARGIN),
            ..*self
        }
    }

    fn aspect(&self) -> f32 {
        if self.params.aspect > 0. { self.params.aspect } else { 16. / 9. }
    }

    fn contains(&self, dir: Vec3, margin: f32) -> bool {
        let depth = dir.dot(self.forward);
        if self.optic.is_camera() {
            // Project onto the sensor plane. Include the limb or at least two pixels
            // of the stellar PSF, including at the corners of a wide sensor.
            let pad = margin.max(4. * self.slope / HEIGHT);
            let height = (depth + pad) * self.slope;
            return depth > 0.
                && dir.dot(self.up).abs() <= height + pad
                && dir.dot(self.right).abs() <= height * self.aspect() + pad;
        }
        if !self.optic.is_naked_eye() {
            return depth >= self.edge;
        }
        let height = (depth + margin) * self.slope * 1.01;
        // Include 32:9 screens and a border for points straddling the edge.
        depth + margin > 0.
            && dir.dot(self.up).abs() <= height + margin
            && dir.dot(self.right).abs() <= height * 3.6 + margin
    }

    fn overlaps(&self, dir: Vec3, radius: f32) -> bool {
        if self.optic.is_naked_eye() || self.optic.is_camera() {
            self.contains(dir, radius)
        } else {
            dir.dot(self.forward) >= cos(self.optic.field() * 0.5 + radius)
        }
    }

    fn defocus_pixels(&self) -> f32 {
        if self.optic.is_eyepiece() && self.params.defocus_arcsec > 1.5 {
            self.params.defocus_arcsec * ARCSEC / (2. * self.slope) * HEIGHT
        } else {
            0.
        }
    }

    fn limit(&self, sky: &SkyState) -> f32 {
        let limit = self.optic.limit(&sky.night);
        if self.optic.is_camera() {
            return limit + 0.75 * self.params.stack_depth.clamp(0., 4.);
        }
        if self.optic.is_naked_eye() {
            return limit.min(6.5);
        }
        if !self.optic.is_eyepiece() {
            return limit.min(10.5);
        }
        // Under a dark sky even small pupils reach the shared optical
        // ceiling. Allow up to a tenth of a magnitude of averted vision
        // there, tapering to zero at the Bortle 4 site.
        limit + 0.1 * smooth((sky.night.sqm - 21.1) / 0.9) * sky.adapt
    }

    fn pupil_area(&self) -> f32 {
        // Prime focus has no visual exit pupil.
        if self.optic.is_camera() {
            return 1.;
        }
        let ratio = (self.optic.aperture_mm() / (7. * self.optic.power())).min(1.);
        ratio * ratio
    }

    // Compact features also drive the dark-adapted contrast response.
    // Their light already includes pupil area A, so the added term falls
    // as A^0.42 (the night model's brightness response). Keep the survey,
    // sky and broad halos linear, and leave filter and stray-light losses intact.
    fn scotopic_gain(&self) -> f32 {
        if self.optic.is_eyepiece() && !self.optic.is_camera() {
            powf(self.pupil_area(), 0.42 - 1.)
        } else {
            0.
        }
    }

    // The camera preview and unresolved stellar grain retain the
    // original compressed response calibrated against the survey.
    fn stellar_gain(&self) -> f32 {
        let pupil = self.optic.aperture_mm() / self.optic.power();
        1.25 * powf(pupil.min(7.) / 5., 1.35) * (5. / pupil).sqrt().max(1.)
    }

    fn airy_diameter(&self) -> f32 {
        // First dark minimum to first dark minimum at 550 nm, radians.
        2.44 * 0.00055 / self.optic.aperture_mm()
    }

    fn seeing_fwhm(&self) -> f32 {
        let airy = self.airy_diameter() * (1.028 / 2.44);
        let seeing = self.params.seeing_arcsec.max(0.) * ARCSEC;
        (airy * airy + seeing * seeing).sqrt()
    }

    fn point(&self, at: Vec3, bv: f32, magnitude: f32, stops: f32) -> Puff {
        self.source(at, bv, magnitude, stops, false)
    }

    fn source(&self, at: Vec3, bv: f32, magnitude: f32, stops: f32, tight: bool) -> Puff {
        // Use the local limiting magnitude for threshold dust. Above threshold
        // grow in magnitudes (log flux), tying the bright end to the star
        // itself so extra aperture doesn't turn the entire field into jewels.
        let visible = smooth((stops + 0.75) / 0.75);
        let dust = (stops / 2.2).clamp(0., 1.);
        let above = (stops - 2.2).max(0.);
        let sampling = smooth((self.optic.power() - 45.) / 80.);
        let mut diameter = if self.optic.is_naked_eye() {
            1.5 + 0.55 * dust + 1.45 * above.min(1.8) + 0.42 * (above - 1.8).clamp(0., 4.)
        } else {
            let wide = 1.4
                + 0.65 * dust
                + 0.19 * above.min(4.)
                + smooth(above / 3.)
                    * (0.64 * (8.5 - magnitude).clamp(0., 5.)
                        + 1.1 * (3.5 - magnitude).clamp(0., 2.5)
                        + 1.74 * (1. - magnitude).clamp(0., 1.));
            let fine = 1.35
                + 0.20 * stops.clamp(0., 3.)
                + 0.225 * (stops - 3.).clamp(0., 6.)
                + 0.64 * (5. - magnitude).clamp(0., 5.) * smooth((stops - 3.) / 3.);
            wide + sampling * (fine - wide)
        };
        let mut peak = if stops < 2.2 {
            0.10 * powf(6.5, dust)
        } else {
            let gain = if self.optic.is_naked_eye() { 0.42 } else { 0.11 };
            0.65 + above * (0.55 + gain * above)
        };
        if (tight || self.params.simulate_optics()) && !self.optic.is_camera() {
            // A common sampling floor for focused stellar cores. The
            // separate glare wings carry the bright-star shoulders.
            let floor = 1.85;
            let focus = sampling * smooth((2.5 - self.params.defocus_arcsec) / 0.5);
            let width = diameter + focus * (diameter.min(floor) - diameter);
            let concentration = diameter / width;
            peak *= concentration * concentration;
            diameter = width;
        }
        // Tighten the sampled core before convolving with atmospheric
        // seeing and defocus. Keep faint points above the sampling floor.
        if self.sensor != SensorMode::RgbBroadband {
            let width = if self.sensor.is_narrowband() { 0.90 } else { 0.80 };
            diameter = (diameter * width).max(1.35);
        }
        if self.optic.is_eyepiece() {
            // PuffKind::Point falls as 2^(-10 r²), so its full support
            // diameter is sqrt(10) times its FWHM. Convolve in angle,
            // then conserve integrated light across the enlarged disc.
            let pixels = HEIGHT / (2. * self.slope);
            let blur = if self.optic.is_camera() {
                1.5 * self.params.seeing_arcsec.max(0.) * ARCSEC * smooth((stops - 3.) / 3.)
            } else {
                10_f32.sqrt() * self.seeing_fwhm()
            };
            let spread = (diameter * diameter + blur * blur * pixels * pixels).sqrt();
            let ratio = diameter / spread;
            peak *= ratio * ratio;
            diameter = spread;
        }
        let blur_px = self.defocus_pixels();
        if blur_px > 0. {
            // Measure the spread in units of the sharp disc. Keep the
            // peak visible even once the sprite reaches its size cap.
            let blur = (blur_px / diameter).min(8.);
            // Only the largest cores need more than the usual 56 px.
            let cap = (11. * diameter).clamp(56., 112.);
            diameter = diameter.hypot(blur_px).min(cap);
            peak /= 1. + 0.35 * powf(blur, 1.5);
        }
        let tint = color(bv);
        // The brightest cores approach white after tone mapping. Retain the
        // catalogue colour in their shoulders.
        let jewel = smooth((4. - magnitude) / 3.) * smooth(above / 2.);
        let saturation = if self.optic.is_naked_eye() { (stops / 6.).clamp(0., 1.) } else { 0. };
        let shoulder = tint.blend(tint.each_times(tint), saturation);
        let tint = shoulder.blend(shoulder.each_times(tint), 0.42 * jewel);
        peak *= 1. + 0.23 * jewel;
        let (tint, throughput) = self.stellar_response(tint, bv);
        Puff {
            kind: PuffKind::Point,
            at,
            size: diameter * at.dot(self.forward) * self.slope / HEIGHT,
            color: tint,
            glow: visible * peak * self.params.transmission() * self.params.contrast() * throughput,
            ..Puff::default()
        }
    }

    fn focused(&self) -> f32 {
        smooth((2.5 - self.params.defocus_arcsec) / 0.5) * smooth(2.5 - self.params.seeing_arcsec)
    }

    fn scatter(&self, scene: &mut Scene, star: Star, dir: Vec3, stops: f32) {
        let eye = self.optic.is_naked_eye();
        if stops <= 2.8 || (eye && star.magnitude >= 2.) || self.star_test(star, stops) {
            return;
        }
        let sampling = smooth((self.optic.power() - 45.) / 80.);
        let bright = ((8.5 - star.magnitude) / 8.5).clamp(0., 1.);
        let tint = if star.bv < 0. {
            Vec3::new(1., 1., 1.).blend(BLUE, (-star.bv / 0.16).min(1.))
        } else {
            let rgb = color(star.bv);
            Vec3::new(1., 1., 1.).blend(rgb.each_times(rgb), (star.bv / 0.65).min(1.))
        };
        // A-type stars such as Vega have B−V near zero. Keep a cool
        // shoulder around the white core even at that calibration point.
        let blue_white = smooth((2. - star.magnitude) / 1.5) * smooth(1. - star.bv.abs() / 0.32);
        let tint = tint.blend(Vec3::new(0.78, 0.88, 1.), blue_white);
        let (tint, throughput) = self.stellar_response(tint, star.bv);
        let at = dir * STAR_DISTANCE;
        // Fade out the centred scatter as the pupil comes into view.
        let scatter = if self.optic.is_eyepiece() && star.magnitude < 3.5 {
            smooth((6. - self.params.defocus_arcsec) / 2.)
        } else {
            1.
        };
        let gain = scatter
            * (1. + 0.28 * smooth((3. - star.magnitude) / 2.))
            * smooth((stops - 2.8) / 2.)
            * self.params.transmission()
            * self.params.contrast()
            * throughput
            * self.sky_transmission();
        let mut halo = |diameter: f32, peak: f32| {
            let blur = if self.optic.is_eyepiece() && !self.optic.is_camera() {
                10_f32.sqrt() * self.seeing_fwhm() * HEIGHT / (2. * self.slope)
            } else {
                0.
            };
            let spread = (diameter * diameter + blur * blur).sqrt().hypot(self.defocus_pixels()).min(112.);
            let scale = diameter / spread;
            scene.puffs.push(Puff {
                kind: PuffKind::Point,
                at,
                size: spread * at.dot(self.forward) * self.slope / HEIGHT,
                color: tint,
                glow: gain * peak * scale * scale,
                ..Puff::default()
            });
        };
        if eye {
            let jewel = ((2. - star.magnitude) / 3.5).min(1.);
            halo(8. + 12. * jewel, 0.48 * jewel);
            return;
        }
        let tight = if star.tight() { sampling } else { 0. };
        let strength = bright * bright;
        let threshold = 4.5 + 0.5 * sampling;
        let jewel = threshold - star.magnitude;
        let tier = (jewel / threshold).clamp(0., 1.);
        let glare = if self.params.simulate_optics() {
            sampling * (1. - tight) * smooth(2. - star.magnitude)
        } else {
            0.
        };
        if glare > 0. {
            // Positive, concentric Gaussians approximate a Moffat wing.
            // Each octave carries less flux, with no off-axis maxima.
            let scale = 1. + 0.09 * (1. - star.magnitude);
            let light = strength * glare;
            for (width, peak) in [(64., 0.004), (32., 0.026), (16., 0.14), (8., 0.68)] {
                halo(width * scale, peak * light);
            }
            if glare == 1. {
                return;
            }
        }
        let blend = 1. - glare;
        if tight < 1. && jewel > 0. {
            let width = 24. + 22. * tier - sampling * (2. + 2. * tier);
            halo(width, 0.12 * strength * smooth(jewel) * blend * (1. - tight));
        }
        let width = 12. + 12. * tier - sampling * (3. + tier);
        let peak = (0.78 - 0.35 * sampling) * (1. - tight) + 0.009 * tight;
        halo(width, peak * (0.01 + strength) * blend);
    }

    fn star_test(&self, star: Star, stops: f32) -> bool {
        self.optic.is_eyepiece()
            && self.params.defocus_arcsec > 6.
            && (star.magnitude < 3.5 || stops > 4.)
            && self.params.bahtinov_error_mm.is_none()
            && matches!(self.params.optic_design, OPTIC_NEWTONIAN | OPTIC_CATADIOPTRIC | OPTIC_ACHROMAT)
    }

    fn pupil_image(&self, scene: &mut Scene, core: Puff) {
        // POINT_LIGHT cuts off at one puff radius. The innermost
        // obstructed zone therefore stops at 0.65 * (1 - 0.27) R.
        let lens = self.params.optic_design == OPTIC_ACHROMAT;
        let vanes = self.params.optic_design == OPTIC_NEWTONIAN;
        if lens {
            scene.puffs.push(Puff { size: 0.58 * core.size, glow: 0.38 * core.glow, ..core });
        }
        // Shift the secondary shadow while keeping the outer pupil fixed.
        // Interpolate the intervening zones so the illuminated annulus narrows
        // on one side and broadens on the other, including at large errors.
        let shadow = if vanes {
            let optics = telescope_shared::optics_sim::RigOptics {
                collim_x_arcmin: self.params.collim_x_arcmin,
                collim_y_arcmin: self.params.collim_y_arcmin,
                ..Default::default()
            };
            let (x, y) = optics.collimation_donut_offset(telescope_shared::items::PART_BIG_TUB_8);
            ((self.right * x + self.up * y) * 0.75).shortened_to(0.26)
        } else {
            Vec3::ZERO
        };
        let mut zone = |radius: f32, count: usize, width: f32, peak: f32| {
            let shift = shadow * ((0.93 - radius) / 0.28);
            let quadrant = count / 4;
            for i in 0..count {
                // Straddle each spider axis, leaving out the sample on either side.
                if vanes && (i % quadrant == 0 || i % quadrant == quadrant - 1) {
                    continue;
                }
                let angle = TAU * (i as f32 + 0.5) / count as f32;
                let (s, c) = sin_cos(angle + 12. * DEG);
                scene.puffs.push(Puff {
                    at: core.at + ((self.right * c + self.up * s) * radius + shift) * core.size,
                    size: width * core.size,
                    glow: core.glow * peak,
                    ..core
                });
            }
        };
        if lens {
            zone(0.30, 20, 0.18, 0.16);
            zone(0.48, 32, 0.17, 0.14);
        }
        for (radius, peak) in [(0.65, 0.14), (0.79, 0.095), (0.93, 0.19)] {
            zone(radius, 48, 0.27 * radius, peak);
        }
    }

    fn scintillate(&self, core: &mut Puff, star: Star, altitude_sine: f32, elapsed: f64) {
        if self.optic.power() > 12. || star.magnitude >= 2.2 || altitude_sine >= sin(28. * DEG) {
            return;
        }
        let weight = smooth((sin(28. * DEG) - altitude_sine) / (sin(28. * DEG) - sin(12. * DEG)))
            * smooth(altitude_sine / sin(5. * DEG))
            * smooth((2.2 - star.magnitude) / 0.6);
        let phase = star.eq.dot(Vec3::new(347., 731., 173.));
        let t = elapsed as f32;
        let wave =
            0.58 * sin(17.1 * t + phase) + 0.27 * cos(31.7 * t - phase) + 0.15 * sin(49.3 * t + phase * 2.);
        let hue = 0.72 * cos(13.4 * t + phase) + 0.28 * sin(25.9 * t - phase);
        let flash = if hue > 0. { Vec3::new(1., 0.77, 0.49) } else { Vec3::new(0.55, 0.79, 1.) };
        core.glow *= 1. + 0.29 * weight * wave;
        core.color = core.color.blend(flash, 0.36 * weight * hue.abs());
    }

    // Integrate the point spread along the exposure, conserving flux
    // and centroid. At the pole there is no preferred drift direction.
    fn expose(&self, scene: &mut Scene, dir: Vec3, core: Puff) {
        let elongation = self.params.star_elongation;
        if self.optic.is_camera()
            && elongation > 1.08
            && let Some(east) = self.pole.cross(dir).direction()
        {
            // Match the second moments of the shader's Gaussian core
            // convolved with a uniform line at 2.5× elongation.
            let length = 1.45 * (elongation - 1.);
            let count = (length / 0.42).ceil().clamp(3., 32.) as usize;
            let step = length / count as f32;
            let radius = core.size * (step / 0.42).max(1.);
            let scale = core.size / radius;
            for i in 0..count {
                let offset = (i as f32 + 0.5) * step - length * 0.5;
                scene.puffs.push(Puff {
                    at: core.at + east * (offset * core.size),
                    size: radius,
                    glow: core.glow * scale * scale / count as f32,
                    ..core
                });
            }
        } else {
            scene.puffs.push(core);
        }
    }

    fn star(&self, scene: &mut Scene, star: Star, dir: Vec3, stops: f32, elapsed: f64) {
        let at = dir * STAR_DISTANCE;
        let mut core = self.source(at, star.bv, star.magnitude, stops, star.tight());
        if self.optic.power() > 45. && self.params.seeing_arcsec > 0. {
            let phase = star.eq.dot(Vec3::new(917., 331., 127.));
            let time = elapsed as f32;
            let wave = 0.6 * cos(11.7 * time + phase) + 0.4 * cos(19.1 * time + 2. * phase);
            core.glow *= 1.
                + 0.018 * self.params.seeing_arcsec.min(5.) * wave * smooth((self.optic.power() - 45.) / 80.);
        }
        self.scintillate(&mut core, star, dir.y, elapsed);
        if self.star_test(star, stops) {
            // The client's full-frame defocus disc would convolve the
            // pupil a second time, averaging the ring into its own shadow.
            // Keep that pass for extended targets without a bright test star.
            if star.magnitude < 3.5 {
                scene.look.blur = 0.;
            }
            self.pupil_image(scene, core);
            return;
        }
        if self.optic.is_eyepiece() && self.optic.is_inverted() && stops > 4. {
            self.coma(scene, &mut core, stops);
        }
        self.expose(scene, dir, core);
        if !self.optic.is_eyepiece() {
            return;
        }
        // Bright single stars have strong scatter wings. At empty
        // magnification the annulus is sampled even on ordinary stars.
        if self.params.simulate_optics() && self.params.defocus_arcsec < 2.5 && !self.optic.is_camera() {
            let visibility = if star.companion_arcsec.is_some() {
                smooth((self.optic.power() - 65.) / 65.)
            } else {
                smooth((self.optic.power() / self.optic.aperture_mm() - 1.7) / 0.5)
                    * smooth(8. - star.magnitude)
            };
            if visibility > 0. {
                self.airy_ring(scene, Puff { glow: core.glow * visibility, ..core }, star, elapsed);
            }
        }
        if star.magnitude >= 3. {
            return;
        }
        if let Some(error) = self.params.bahtinov_error_mm {
            bahtinov_spikes(scene, self, dir, at, star.magnitude, star.bv, error);
        }
        if !self.params.simulate_optics() {
            return;
        }
        self.spider(scene, dir, core, star.magnitude, stops);
        if star.magnitude < 2.5 && self.sensor == SensorMode::RgbBroadband {
            self.fringes(scene, dir, core, star.magnitude, star.bv);
        }
    }

    // Only point sources produce thin rays. Across a resolved globe the
    // offset patterns from the illuminated surface wash each other out.
    fn spider(&self, scene: &mut Scene, dir: Vec3, core: Puff, mag: f32, stops: f32) {
        // A dark sky also reveals the vanes on third-magnitude stars
        // in wide fields. Fade them with local extinction and glare.
        let limit = if self.optic.power() >= 100. { 3. } else { 2.2 + 0.8 * smooth(stops + mag - 12.) };
        if mag >= limit
            || self.params.optic_design != OPTIC_NEWTONIAN
            || self.params.bahtinov_error_mm.is_some()
        {
            return;
        }
        let right = self.right.along_plane(dir).direction_or(self.right);
        let up = right.cross(dir);
        let (s, c) = sin_cos(12. * DEG);
        let x = right * c + up * s;
        let y = up * c - right * s;
        let brightness = ((limit - mag) / limit).clamp(0., 1.4);
        let pixel = 2. * core.at.dot(self.forward) * self.slope / HEIGHT;
        let reach = pixel * (8. + 31. * brightness);
        // Spark fades symmetrically as 1 - t⁴. Overlap opposite rays across
        // the origin so their sum falls monotonically out to each tip.
        for axis in [x, y, -x, -y] {
            scene.puffs.push(Puff {
                kind: PuffKind::Spark,
                at: core.at + axis * (0.25 * reach),
                way: axis * (1.5 * reach),
                size: pixel * (0.85 + 0.25 * brightness),
                glow: core.glow * 0.035 * brightness,
                ..core
            });
        }
    }

    fn violet(&self, mag: f32, bv: f32) -> f32 {
        if self.params.optic_design != OPTIC_ACHROMAT || mag >= 1.8 {
            return 0.;
        }
        let brightness = ((1.8 - mag) / 1.8).min(1.);
        (0.14 + 0.14 * brightness) * (1. - bv.clamp(-0.3, 1.5) * 0.35)
    }

    // Offset of each colour from green. At 1600 m the full split is
    // 1.3″ cot(altitude). Ease out over 26–28° and saturate smoothly
    // within the seeing disc, even on the horizon.
    fn dispersion(&self, dir: Vec3, distance: f32, size: f32) -> Option<(Vec3, f32)> {
        if self.optic.power() < 100. || dir.y >= sin(28. * DEG) {
            return None;
        }
        let up = Vec3::Y - dir * dir.y;
        let fade = ((sin(28. * DEG) - dir.y) / (sin(28. * DEG) - sin(26. * DEG))).min(1.);
        let split = 1.3 * ARCSEC * distance * up.length();
        let offset = 0.5 * split / dir.y.hypot(split / size);
        Some((up.direction_or(self.up) * offset, fade * fade * (3. - 2. * fade)))
    }

    fn fringes(&self, scene: &mut Scene, dir: Vec3, core: Puff, mag: f32, bv: f32) {
        // Point sprites add light. Apply opacity to glow as well as recording it in alpha.
        let alpha = self.violet(mag, bv);
        if alpha > 0. {
            scene.puffs.push(Puff {
                size: 2. * core.size,
                color: VIOLET,
                alpha,
                glow: core.glow * alpha * 0.25,
                ..core
            });
        }
        if let Some((offset, fade)) = self.dispersion(dir, core.at.length(), core.size) {
            for (shift, color) in [(-offset, RED), (offset, BLUE)] {
                scene.puffs.push(Puff { at: core.at + shift, color, glow: core.glow * 0.09 * fade, ..core });
            }
        }
    }

    // Only visible, resolved bodies should engage the full-frame lens pass.
    // Cameras are included in is_eyepiece(). Apply image motion before
    // drawing limb fringes or cloning the globe for Saturn's rings.
    fn disc_optics(&self, scene: &mut Scene, disc: &mut Body, elapsed: f64, lit: f32) {
        let power = self.optic.power();
        if !self.optic.is_eyepiece() || power < 80. {
            return;
        }
        let seeing = self.params.seeing_arcsec.max(0.);
        let radius = disc_blur_arcsec(power, self.optic.aperture_mm(), seeing);
        scene.look.blur = scene.look.blur.max(radius * ARCSEC / (2. * self.slope));

        if power >= 120. && seeing > 0. {
            // The sky clock is accelerated. Keep the waves in real Hz and
            // reduce phase before narrowing to preserve motion late at night.
            let seconds = elapsed / f64::from(TIME_SCALE);
            let wave = |hz: f64| sin(TAU * (seconds * hz).fract() as f32);
            let x = 0.65 * wave(2.7) + 0.35 * wave(5.9);
            let y = 0.72 * wave(3.4) - 0.28 * wave(6.3);
            // Each axis stays within 0.18 FWHM. Ease in at high power,
            // keeping even very low targets within a pixel of their true place.
            let fraction = 0.12 + 0.06 * smooth((power - 120.) / 80.);
            let amplitude =
                (fraction * seeing * ARCSEC).min(1.4 * self.slope / HEIGHT) * smooth(seeing / 1.6);
            disc.at += (self.right * x + self.up * y) * (BODY_DISTANCE * amplitude);
        }

        let haze = self.params.dew_haze.clamp(0., 1.);
        if haze > 0. {
            // Scatter a little of the transmitted light into a broad veil.
            // Put it in front of the mesh so it also fills dark surface detail.
            scene.puffs.push(Puff {
                kind: PuffKind::Point,
                at: disc.at * 0.98,
                size: disc.scale.x * 4.5,
                color: disc.tint,
                glow: disc.glow * lit * 0.03 * haze,
                ..Puff::default()
            });
            disc.glow *= 1. - 0.10 * haze;
        }
    }

    // Resolved discs mask light at their centres. Spread the spectrum along
    // the limb instead, accounting for the projected flattening of the giants.
    fn limb(&self, scene: &mut Scene, disc: &Body, axes: Vec3, violet: f32, sun: Option<Vec3>) {
        let dir = -disc.turn.forward();
        let radius = disc.scale.x;
        let pixel = 2. * BODY_DISTANCE * self.slope / HEIGHT;
        let size = (4. * pixel).min(radius * 1.8);
        let split = if sun.is_some() { None } else { self.dispersion(dir, BODY_DISTANCE, size) };
        // A resolved surface already supplies the overlapping centre of
        // the spectrum. Only its outer tails escape beyond the limb.
        let split = split.map(|(offset, fade)| {
            if disc.id == named("mars", 0) || disc.id == named("saturn", 0) {
                // Limit the exposed strip on small globes. Projecting the
                // remaining colour through the seeing disc softens its peak.
                let width = offset.length();
                let rim = (0.14 * radius).min(0.40 * size);
                let fraction = rim / rim.hypot(width);
                (offset * fraction, fade * 0.38)
            } else {
                (offset, fade)
            }
        });
        let venus = disc.id == named("venus", 0);
        if !venus && violet == 0. && split.is_none() {
            return;
        }
        let right = disc.turn.right() * axes.x;
        let up = disc.turn.up() * axes.y;
        let count = (TAU * radius / (0.48 * size)).ceil() as usize;
        for i in 0..count {
            let (s, c) = sin_cos(TAU * i as f32 / count as f32);
            let radial = right * c + up * s;
            let at = disc.at + radial * radius;
            let lit = sun.map_or(1., |sun| radial.dot(sun).clamp(0., 1.));
            if lit <= 0. || !self.overlaps(at / at.length(), size / BODY_DISTANCE) {
                continue;
            }
            let glow = disc.glow * self.params.contrast() * lit;
            let edge = Puff { kind: PuffKind::Point, at, size, ..Puff::default() };
            if venus {
                // A few pixels of forward scatter on the sunward limb only.
                scene.puffs.push(Puff { color: disc.tint, glow: glow * 0.045, ..edge });
            }
            if violet > 0. {
                scene.puffs.push(Puff { color: VIOLET, alpha: violet, glow: glow * violet * 0.25, ..edge });
            }
            if let Some((offset, fade)) = split {
                let side = radial.dot(offset.direction_or(self.up));
                let (color, shift) = if side > 0. { (BLUE, offset) } else { (RED, -offset) };
                scene.puffs.push(Puff {
                    at: at + shift,
                    color,
                    glow: glow * 0.09 * fade * side.abs(),
                    ..edge
                });
            }
        }
    }

    fn airy_ring(&self, scene: &mut Scene, core: Puff, star: Star, elapsed: f64) {
        // First maximum at 1.63 λ/D (550 nm). Never enlarge the
        // annulus to fit a pixel. Seeing and sampling dilute its peak.
        let radius = self.airy_diameter() * (1.63 / 2.44) * STAR_DISTANCE;
        let pixel = 2. * core.at.dot(self.forward) * self.slope / HEIGHT;
        let resolved = self.focused()
            * smooth(radius / (1.5 * pixel))
            * (1. - smooth((self.params.seeing_arcsec - 1.2) / 2.2));
        let turbulence = ((self.params.seeing_arcsec - 1.4) / 1.1).clamp(0., 1.);
        let phase = star.eq.dot(Vec3::new(917., 331., 127.));
        let time = elapsed as f32;
        // Two travelling waves break the ring into arcs without moving its centre.
        for i in 0..20 {
            let angle = TAU * i as f32 / 20.;
            let (s, c) = sin_cos(angle);
            let wave =
                0.6 * cos(3. * angle + phase + 8.3 * time) + 0.4 * cos(2. * angle - phase - 13.1 * time);
            let shimmer = 1. + (0.06 + 0.92 * turbulence) * wave;
            scene.puffs.push(Puff {
                at: core.at + (self.right * c + self.up * s) * radius,
                size: (0.54 + 0.6 * turbulence) * radius,
                glow: core.glow * (0.00001 + 0.0018 * resolved) * shimmer,
                ..core
            });
        }
    }

    fn coma(&self, scene: &mut Scene, core: &mut Puff, stops: f32) {
        let offset = self.right * self.params.collim_x_arcmin + self.up * self.params.collim_y_arcmin;
        let Some(axis) = offset.direction() else { return };
        let side = axis.cross(self.forward);
        // Third-order coma diameter 3θ/(16 F²) for the f/5.9 Newtonian.
        // A primary tilt deflects the reflected ray by twice that angle.
        let error = offset.length().min(30.);
        let length = STAR_DISTANCE
            * ARCSEC
            * (0.645 * error + self.params.defocus_arcsec.clamp(0., 120.) * (0.025 * error).min(0.35));
        let fraction = (error * 0.06).min(0.45) * ((stops - 4.) / 2.).min(1.);
        // Sample inside the point's half-maximum width, even at 267×.
        // Midpoint weights integrate the linear taper to one. Divide by
        // relative area as the fan widens so only the lost core flux moves.
        let steps = (length / (0.44 * core.size)).ceil().max(5.) as usize;
        for i in 0..steps {
            let t = (i as f32 + 0.5) / steps as f32;
            let along = t * length;
            let at = core.at + axis * along;
            let size = core.size.max(0.65 * along);
            let scale = core.size / size;
            let glow = core.glow * fraction * (2. * (1. - t) / steps as f32) * scale * scale;
            // Resolve two overlapping shoulders inside the ±30° wedge
            // only as it becomes wider than the seeing disc.
            let wing = (1. - scale).min(0.22);
            scene.puffs.push(Puff { at, size, glow: glow * (1. - 2. * wing), ..*core });
            if wing > 0. {
                let across = side * (0.34 * along);
                for at in [at - across, at + across] {
                    scene.puffs.push(Puff { at, size, glow: glow * wing, ..*core });
                }
            }
        }
        core.glow *= 1. - fraction;
    }
}

fn disc_blur_arcsec(power: f32, aperture_mm: f32, seeing: f32) -> f32 {
    // Airy core FWHM at 550 nm is ~116″ / D(mm). Add independent widths
    // in quadrature. The renderer samples a uniform disc (sigma = R/2),
    // so match a Gaussian seeing profile with R = 2 FWHM / 2.355.
    // At empty magnification (1.5–2× per mm) broaden the effective
    // diffraction width toward the Rayleigh limit of 138″ / D.
    let empty = smooth((power / aperture_mm - 1.5) / 0.5);
    let airy = (116. + 22. * empty) / aperture_mm;
    let fwhm = (seeing * seeing + airy * airy).sqrt();
    // Ease in the lens pass as the core becomes visible. Broad seeing
    // discs become apparent sooner than sub-2″ detail.
    let visibility = smooth((power - 80.) / 210. * (fwhm / 2.).max(1.));
    (2. / 2.355) * fwhm * visibility
}

fn smooth(value: f32) -> f32 {
    let t = value.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn extinction(height: f32) -> f32 {
    let air = 1. / (height + 0.05 * exp(-11. * height));
    0.17 * (air.min(20.) - 1.)
}

fn lamp_level(sky: &SkyState) -> f32 {
    let base = night_light(angles(sky.sun).1, angles(sky.moon).1, sky.phase, 0.);
    ((sky.night.total - base.total) / 420.).max(0.)
}

// Survey textures carry the fine luminance structure. Lay translucent
// ridges over them in the tangent plane, with offsets and radii in arcmin.
// The gain already includes exit pupil, adaptation, extinction and filter.
fn draw_structure(
    scene: &mut Scene,
    field: &Field,
    sky: &SkyState,
    name: &str,
    dir: Vec3,
    light: f32,
    dark: f32,
) {
    let n = sky.axes[2].along_plane(dir).direction_or(field.up);
    let e = n.cross(dir);
    let uhc = field.params.filter == 2;
    let oiii = field.sensor == SensorMode::OiiiNarrowband;
    let ir = field.sensor == SensorMode::NearInfrared;
    let oxygen = if uhc { Vec3::new(0.51, 1., 0.86) } else { Vec3::new(0.72, 1., 0.91) };
    let mist = Vec3::new(0.84, 0.95, 1.);
    let ivory = Vec3::new(1., 0.93, 0.79);
    let mut cloud = |delta: Vec3, radius: f32, tint, peak: f32| {
        let centre = if delta == Vec3::ZERO { dir } else { (dir + delta * ARCMIN).direction_or(dir) };
        if peak > 0. && centre.y > 0. && field.overlaps(centre, radius * ARCMIN) {
            scene.puffs.push(Puff {
                kind: PuffKind::Point,
                at: centre * DEEP_DISTANCE,
                size: radius * ARCMIN * DEEP_DISTANCE,
                color: field.diffuse_color(tint),
                glow: light * peak,
                ..Puff::default()
            });
        }
    };
    match name {
        "M42" if ir => {
            // The Huygens continuum and the embedded ridge behind the Fish's
            // Mouth persist where blue scattered light and line wings fade.
            let bn = n * 1.02 - e * 0.59;
            cloud(Vec3::ZERO, 3.5, ivory, 0.56);
            cloud(n * 0.38 - e * 0.29, 5.1, ivory, 0.11);
            cloud(bn, 1.35, ivory, 0.38);
            for (east, north, peak) in
                [(0., 0., 0.92), (0.12, -0.13, 0.43), (0.06, -0.19, 0.28), (-0.24, 0.17, 0.19)]
            {
                let pos = bn + e * east + n * north;
                cloud(pos, 0.32, ivory, 0.15 * peak);
                cloud(pos, 0.094, ivory, peak);
            }
            for i in -48..=48 {
                let t = i as f32 / 48.;
                let ridge = bn + n * (2.9 * t) + e * (0.64 * t + 0.19 * sin(6. * t));
                let density = (1. - t * t) * (1. + 0.28 * cos(25. * t) + 0.16 * sin(41. * t));
                cloud(ridge, 0.92, ivory, 0.014 * density);
                cloud(ridge + e * (0.06 * sin(17. * t)), 0.24, ivory, 0.068 * density);
                let fold = bn + e * (1.86 * t) - n * (0.23 + 1.65 * t * t);
                cloud(fold, 0.17 + 0.12 * t * t, ivory, 0.048 * density);
            }
            embedded_orion(scene, field, sky, dir, n, e, dark);
        }
        "M42" => {
            let huygens = 1. + 2. * field.scotopic_gain();
            if oiii || !field.optic.is_camera() {
                // High-excitation folds on the inner wall facing θ¹ Ori.
                for i in 0..64 {
                    let t = i as f32 / 63.;
                    let pos = e * (3.2 * t - 1.3) + n * (1.3 * t * t - 1.15 + 0.08 * sin(17. * t));
                    let crest = 0.064 + 0.036 * cos(44. * t);
                    cloud(
                        pos,
                        0.21 + 0.05 * sin(25. * t),
                        oxygen,
                        crest * huygens * if oiii { 1. } else { 0.55 },
                    );
                }
            }
            cloud(Vec3::ZERO, 3.8, oxygen, 0.16 * huygens);
            cloud(-n * 0.38 - e * 0.32, 1.9, oxygen, 0.12 * huygens);
            cloud(-n * 2., 8., mist, 0.033);
            // Two lips of the Fish's Mouth. Leave a dark wedge NE of θ¹ Ori.
            for i in 0..12 {
                let t = i as f32 / 11.;
                cloud(n * (0.8 + 3. * t) - e * (0.7 + t), 1.45 + t, oxygen, 0.034 * (1. - t));
                cloud(e * (0.8 + 4. * t) - n * (0.5 + 0.7 * t), 1.6, oxygen, 0.036 * (1. - t));
            }
            for side in [-1., 1.] {
                for i in 0..26 {
                    let t = i as f32 / 25.;
                    let rim = e * (side * (1.6 + 14. * t)) + n * (1.6 * sin(4. * t) - 11. * t * t - side);
                    let width = 2. + 2.6 * t;
                    let fade = (1. - t) * (0.85 + 0.15 * cos(21. * t + side));
                    cloud(rim, width, oxygen, 0.026 * fade);
                    cloud(rim - n * width, width * 2., mist, 0.008 * fade);
                    if !uhc && field.optic.aperture_mm() >= 180. && dark > 0.7 {
                        cloud(
                            rim + n * (0.68 * width),
                            width,
                            Vec3::new(1., 0.71, 0.75),
                            0.009 * fade * smooth((dark - 0.7) / 0.3),
                        );
                    }
                }
            }
        }
        "M43" => {
            // Bright rim curling around NU Ori, north of the dark lane.
            cloud(Vec3::ZERO, 1.2, mist, 0.32);
            if ir {
                return;
            }
            for i in 0..72 {
                let t = i as f32 / 71.;
                let (s, c) = sin_cos(4.6 * t - 0.9);
                let pos = e * (0.8 * s) + n * (1.4 * c);
                cloud(pos, 0.26 + 0.4 * t, oxygen, 0.08 * sin(0.5 * TAU * t));
            }
        }
        "M27" => dumbbell(dir, n, e, oxygen, mist, field, cloud),
        "M8" => {
            // Hourglass and the two bright banks of the Lagoon.
            cloud(-e * 9. - n * 0.5, 2.5, oxygen, 0.32);
            for (x, y, r, peak) in [
                (-7., 1., 10., 0.24),
                (-3., 5., 11., 0.13),
                (1., -5., 9., 0.18),
                (9., -2., 15., 0.08),
                (16., 1., 22., 0.04),
            ] {
                cloud(e * x + n * y, r, oxygen, peak);
            }
        }
        "M20" => {
            // Three sectors around the dust lanes. The blue northern lobe
            // reflects a stellar continuum, which a UHC filter rejects.
            for angle in [0.4, 2.5, 4.6] {
                let (s, c) = sin_cos(angle);
                cloud((e * s + n * c) * 3. - n, 6., oxygen, 1.35);
            }
            cloud(n * 8. + e, 11., Vec3::new(0.61, 0.79, 1.), if uhc { 0.08 } else { 0.75 });
        }
        "NGC6960" | "NGC6992" => veil(name == "NGC6960", n, e, oxygen, mist, oiii, cloud),
        "M1" => {
            let scale = 0.071;
            for strand in -1..=1 {
                let k = strand as f32;
                for i in -48..=48 {
                    let t = i as f32 / 48.;
                    let x = -15. * t + k * 23. * (1. - t * t);
                    let ripple = sin(13. * t + k) + 0.36 * cos(29. * t - k);
                    let pos = (n * (32. * t) + e * (x + ripple)) * scale;
                    let fade = (1. - t * t) * (0.7 + 0.3 * sin(18. * t + k * 4.));
                    cloud(pos, 2.5 * scale, oxygen, 0.24 * fade);
                    if strand == 0 {
                        cloud(pos, 7. * scale, mist, 0.055 * fade);
                    }
                }
            }
        }
        "M31" if ir => infrared_andromeda(field, sky, dir, n, e, ivory, cloud),
        "M31" | "M51" | "M33" | "M81" | "M82" => {
            let galaxy = object_data(name);
            let major = galaxy.axis(n, e);
            let minor = major.cross(dir);
            let scale = galaxy.major * 0.5;
            let aspect = galaxy.minor / galaxy.major;
            // Keep the nucleus compact even when a single survey texel
            // spans tens of pixels. M33 has a weak, almost absent bulge.
            let bulge = match name {
                "M33" => 0.12,
                "M82" => 0.35,
                _ => 1.,
            };
            // The shared Andromeda plate averages over the bright nuclei.
            // Resolve the inner bulge separately from the much wider disc.
            let contrast = if name == "M31" { field.scotopic_gain() } else { 0. };
            if !field.optic.is_camera() {
                let nucleus = bulge * (1. + 2. * contrast);
                cloud(Vec3::ZERO, 0.13, ivory, 1.5 * nucleus);
                cloud(Vec3::ZERO, 0.42, ivory, 0.85 * nucleus);
            }
            cloud(Vec3::ZERO, 0.035 * scale, ivory, 0.19 * bulge * (1. + 7. * contrast));
            for i in -12..=12 {
                let t = i as f32 / 12.;
                cloud(major * (scale * 0.15 * t), scale * 0.12, ivory, 0.033 * bulge * exp(-4. * t * t));
                cloud(major * (scale * 0.54 * t), scale * 0.36, ivory, 0.006 * (1. - t * t));
            }
            if name == "M82" {
                // Knotted starburst lane and two minor-axis outflows.
                let mut rng = Random::new(82);
                for i in -64..=64 {
                    let t = i as f32 / 64.;
                    let ridge = major * (2.2 * t) + minor * (0.06 * sin(13. * t) + rng.between(-0.05, 0.05));
                    cloud(ridge, rng.between(0.09, 0.22), ivory, rng.between(0.02, 0.18) * (1. - t * t));
                    cloud(minor * (2.4 * t), 0.38 + 0.23 * t.abs(), mist, 0.008 * (1. - t * t));
                }
            } else {
                for side in [-1., 1.] {
                    for i in 0..128 {
                        let t = i as f32 / 127.;
                        let (s, c) = sin_cos(5.4 * t + 0.4);
                        let pos = (major * c + minor * (aspect * s)) * (side * scale * (0.09 + 0.68 * t));
                        let arm = if name == "M31" { 0.003 } else { 0.028 };
                        cloud(pos, scale * (0.07 + 0.09 * t), mist, arm * (1. - t));
                    }
                }
            }
            let offset = |eq| (sky.to_world(eq) - dir) / ARCMIN;
            match name {
                "M31" => {
                    let m32 = offset(object_data("M32").eq);
                    let m110 = offset(object_data("M110").eq);
                    let m32_gain = 1. + 3. * contrast;
                    let m110_gain = 1. + 6. * contrast;
                    cloud(m32, 2.4, ivory, 0.35 * m32_gain);
                    cloud(m32, 0.32, ivory, 1.1 * m32_gain);
                    cloud(m110, 9., ivory, 0.06);
                    cloud(m110, 3.6, ivory, 0.11 * m110_gain);
                    cloud(m110, 0.65, ivory, 0.16 * m110_gain);
                }
                "M51" => {
                    let companion = offset(object_data("NGC5195").eq);
                    cloud(companion, 1.4, ivory, 0.36);
                    cloud(companion, 0.22, ivory, 0.93);
                }
                "M33" => {
                    let ngc604 = offset(equatorial(23.638_292 * DEG, 30.784_89 * DEG));
                    cloud(ngc604, 0.96, oxygen, 0.76);
                    cloud(ngc604, 0.27, oxygen, 0.42);
                }
                _ => {}
            }
        }
        _ => {}
    }
}

// A statistical population behind OMC-1, separate from the six catalogued
// Trapezium stars. Keep the same stars as the stack reaches fainter members.
fn embedded_orion(scene: &mut Scene, field: &Field, sky: &SkyState, dir: Vec3, n: Vec3, e: Vec3, dark: f32) {
    let limit = field.limit(sky);
    let limb = cos(sky.radius(0));
    let mut rng = Random::new(1976);
    for _ in 0..170 {
        let (s, c) = sin_cos(TAU * rng.unit());
        let radius = rng.unit();
        let r = 4.2 * (radius * radius);
        let north = r * c;
        let east = 0.58 * r * s + 0.22 * north;
        let delta = n * (north + 0.82) + e * (east - 0.47);
        let pos = (dir + delta * ARCMIN).direction_or(dir);
        // Cool stars behind the ridge suffer roughly half the visual
        // extinction at 850 nm. Sample magnitudes before field clipping.
        let av = 2. + 6. * exp(-east * east);
        let mag = 8.1 + 5.8 * rng.unit().sqrt() + 0.5 * av;
        let stops = limit - mag - extinction(pos.y);
        if stops > -0.75 && pos.y > 0. && field.contains(pos, 0.) && pos.dot(sky.moon) <= limb {
            let mut star = field.point(pos * STAR_DISTANCE, 1.5, mag, stops);
            // Give the brighter, unresolved members enough coverage to
            // survive sampling between pixels, as for the Ring's dwarf.
            let pixel = 2. * star.at.dot(field.forward) * field.slope / HEIGHT;
            star.size = star.size.max(pixel * (0.84 + 0.66 * smooth(stops / 3.)));
            star.glow *= dark;
            field.expose(scene, pos, star);
        }
    }
}

fn dumbbell(
    dir: Vec3,
    n: Vec3,
    e: Vec3,
    oxygen: Vec3,
    mist: Vec3,
    field: &Field,
    mut cloud: impl FnMut(Vec3, f32, Vec3, f32),
) {
    let contrast = field.scotopic_gain();
    let lobes = 1. + 3.5 * contrast;
    let axis = n * 0.97 + e * 0.24;
    let waist = axis.cross(dir);
    if field.sensor == SensorMode::NearInfrared {
        // Low-ionisation knots in the outer skin outlast the [O III]
        // interior. Trace the two interrupted caps and the lateral ears.
        for side in [-1., 1.] {
            cloud(axis * (side * 1.84), 3.1, mist, 0.44);
            for i in -48..=48 {
                let t = i as f32 / 48.;
                let density = (1. - t * t) * (1. + 0.54 * cos(17. * t + side) + 0.34 * sin(39. * t));
                let cap = axis * (2.85 - 1.24 * t * t + 0.09 * sin(11. * t + side)) + waist * (2.3 * t);
                cloud(cap * side, 0.87, mist, 0.28 * density);
                cloud(cap * side, 0.26, mist, 0.65 * density);
                cloud(cap * (side * 0.76), 1.04, mist, 0.12 * density);
                let ear = waist * (3.42 - 1.32 * t * t) + axis * (2.15 * t);
                cloud(ear * side, 0.48, mist, 0.074 * density);
            }
        }
        return;
    }
    // A narrow throat opens into two scalloped, limb-brightened
    // caps. Leave the transverse ears mostly to the survey map.
    cloud(Vec3::ZERO, 1.9, oxygen, 0.28 * (1. + 6. * contrast));
    let mut rng = Random::new(27);
    for side in [-1., 1.] {
        cloud(axis * (side * 1.85), 3.15, oxygen, 0.56 * lobes);
        cloud(waist * (side * 3.1), 2.5, mist, 0.041);
        // Dust shadows modulate the light emitted behind them.
        // Work in lobe coordinates so the obscuration stays fixed
        // between filters without darkening the foreground sky.
        let dust: [_; 8] = std::array::from_fn(|_| {
            (rng.between(-1.45, 1.45), rng.between(1.12, 2.4), rng.between(0.16, 0.41))
        });
        let transmission = |x: f32, y: f32| {
            let mut pass = 1.;
            for (cx, cy, r) in dust {
                let dx = (x - cx) / r;
                let dy = (y - cy) / (1.4 * r);
                pass *= 0.18 + 0.82 * smooth(dx * dx + dy * dy);
            }
            pass
        };
        // Curved ribs fan out from the waist. Let a few fold
        // across one another and catch the light at their tips.
        for _ in 0..15 {
            let root = rng.between(-0.91, 0.91);
            let tip = 1.7 * root + rng.between(-0.6, 0.6);
            let bend = rng.between(-0.44, 0.44);
            let height = 2.63 - 0.23 * tip * tip + rng.between(-0.26, 0.14);
            let peak = rng.between(0.025, 0.11);
            for j in 1..18 {
                let t = j as f32 / 18.;
                let y = 0.56 + (height - 0.56) * t;
                let x = root + (tip - root) * t + bend * sin(3.7 * t) + 0.034 * cos(19. * t + tip);
                let pos = (axis * y + waist * x) * side;
                let light = lobes * peak * transmission(x, y) * smooth(3. * t) * smooth(6. * (1. - t));
                cloud(pos, 0.74 - 0.23 * t, oxygen, light);
            }
        }
        for _ in 0..3 {
            let mid = rng.between(-1.5, 1.5);
            let span = rng.between(0.33, 0.87);
            let inset = rng.between(0.08, 0.56);
            for j in -9..=9 {
                let t = j as f32 / 10.;
                let x = mid + span * t;
                let y = 2.72 - 0.24 * x * x - inset + 0.05 * sin(8. * x + side);
                let pos = (axis * y + waist * x) * side;
                cloud(pos, 0.52, oxygen, 0.084 * lobes * (1. - t * t) * transmission(x, y));
            }
        }
        for i in -16..=16 {
            let t = i as f32 / 16.;
            let edge = 2.68 - 1.12 * t * t + 0.08 * sin(11. * t + side);
            let pos = (axis * edge + waist * (2.12 * t)) * side;
            let peak = lobes * rng.between(0.072, 0.16) * (1. - 0.54 * t * t);
            cloud(pos, 1.1, oxygen, peak);
            cloud(pos * 0.74, 1.26, oxygen, 0.38 * peak * transmission(1.57 * t, 0.74 * edge));
            if field.sensor == SensorMode::OiiiNarrowband {
                cloud(pos + axis * (0.15 * side), 0.45, oxygen, 1.65 * peak);
            }
            let throat = 0.55 + 1.41 * t * t;
            cloud(waist * (side * throat) + axis * (1.67 * t), 0.86, oxygen, 0.048 * lobes);
            cloud((waist * (3.6 - t * t) + axis * (2. * t)) * side, 1., oxygen, 0.006);
        }
    }
}

fn veil(
    west: bool,
    n: Vec3,
    e: Vec3,
    oxygen: Vec3,
    mist: Vec3,
    oiii: bool,
    mut cloud: impl FnMut(Vec3, f32, Vec3, f32),
) {
    // East offsets sampled along the cutouts every 4′ north,
    // from −32′ to +32′. The eastern arc folds back on itself.
    let ridge = if west {
        [12., 9., 7., 5.4, 4.3, 2.6, 1.7, 1.3, 0.3, -0.8, -1.2, -0.5, 0.1, 0., 1.5, 3., 5.]
    } else {
        [15., 12., 8., 5.5, 3.2, 3.5, 5., 10.2, 14.1, 16., 15.4, 13., 10.6, 7.3, 5., 3., 1.]
    };
    let mut rng = Random::new(if west { 6960 } else { 6992 });
    // Fracture one continuous front at several scales. Secondary
    // sheets run between irregularly spaced points on that front
    // or trail away into the diffuse gas.
    let mut front = [Vec3::ZERO; 513];
    for (i, x) in ridge.into_iter().enumerate() {
        front[32 * i] = n * (4. * i as f32 - 32.) + e * x;
    }
    for step in [16, 8, 4, 2, 1] {
        for i in (step..512).step_by(2 * step) {
            let offset = rng.between(-0.24, 0.24) * (step as f32).sqrt();
            front[i] = (front[i - step] + front[i + step]) * 0.5 + e * offset;
        }
    }
    let width = if oiii { 0.64 } else { 0.84 };
    let mut density = 0.5;
    for (i, &pos) in front.iter().enumerate() {
        let t = i as f32 / 256. - 1.;
        density = (density + rng.between(-0.19, 0.19)).clamp(0.06, 1.);
        let fade = (1. - t * t) * density;
        cloud(pos, width * (0.53 + 0.6 * density), oxygen, 0.28 * fade);
        if i % 5 == 0 {
            cloud(pos, 3.6, mist, 0.065 * fade);
        }
    }
    for _ in 0..38 {
        let start = rng.between(18., 414.) as usize;
        let length = rng.between(14., 91.) as usize;
        let fork = rng.chance(0.44);
        let reach = rng.between(0.55, 3.9) * if rng.chance(0.5) { 1. } else { -1. };
        let breadth = width * rng.between(0.55, 1.38);
        let peak = rng.between(0.038, 0.19);
        let mut fracture = 0.;
        for i in 0..=length {
            let t = i as f32 / length as f32;
            let split = if fork { t } else { 4. * t * (1. - t) };
            fracture = 0.81 * fracture + rng.between(-0.13, 0.13);
            let pos = front[start + i] + e * ((reach + fracture) * split);
            let joint = smooth(1. - 4. * split);
            let fade = if fork { 1. - t } else { 1. };
            cloud(
                pos,
                breadth * (1. - 0.43 * split),
                oxygen,
                peak * fade * (0.72 + joint) * rng.between(0.45, 1.2),
            );
        }
    }
}

fn infrared_andromeda(
    field: &Field,
    sky: &SkyState,
    dir: Vec3,
    n: Vec3,
    e: Vec3,
    ivory: Vec3,
    mut cloud: impl FnMut(Vec3, f32, Vec3, f32),
) {
    // PA 38°, inclination 77°. At 780 kpc the 10 kpc ring has
    // a semi-major axis of 44′. The old bulge is much rounder
    // than the inclined disc seen through the optical dust lanes.
    let major = n * 0.788 + e * 0.616;
    let minor = major.cross(dir);
    cloud(Vec3::ZERO, 0.42, ivory, 0.43);
    cloud(Vec3::ZERO, 2.1, ivory, 0.34);
    cloud(Vec3::ZERO, 16., ivory, 0.18);
    for i in -32..=32 {
        let t = i as f32 / 32.;
        let bulge = exp(-5. * t * t);
        cloud(major * (12. * t), 9., ivory, 0.039 * bulge);
        cloud(major * (31. * t), 19., ivory, 0.012 * bulge);
        let disc = exp(-3. * t * t) * (1. - 0.21 * t);
        cloud(major * (65. * t), 21., ivory, 0.013 * disc);
    }
    // A continuous inner arm broadens into the off-centre ring.
    // Weight by projected path length so the foreshortened ends
    // don't pile up into bright handles.
    for i in 0..384 {
        let angle = TAU * i as f32 / 384.;
        let (s, c) = sin_cos(angle);
        let arm = major * c + minor * (0.225 * s);
        let density = 1. + 0.42 * s + 0.18 * cos(3. * angle + 0.8) - 0.12 * sin(7. * angle);
        let r = 44. + 1.7 * sin(2. * angle - 0.4) + 0.8 * cos(5. * angle);
        let ring = major * -3.2 + minor * 0.72 + arm * r;
        let step = s.hypot(0.225 * c);
        cloud(ring, 6.8 + 1.6 * c, ivory, 0.009 * density * step);
        let fold = 1. + 0.34 * cos(9. * angle) + 0.19 * sin(14. * angle);
        cloud(ring, 3.1 + 0.54 * s, ivory, 0.012 * density * step * fold);
        let t = i as f32 / 384.;
        let stream = arm * (9. + 33. * t);
        let fade = smooth(6. * t) * smooth(4. * (1. - t));
        cloud(stream, 4.2 + 4. * t, ivory, 0.007 * density * fade * (0.16 + step));
    }

    // Sparse stellar continuum across the halo, independent of
    // the spiral coordinates. Keep it at the camera sampling scale.
    let mut rng = Random::new(206);
    let pixel = 2. * field.slope / (HEIGHT * ARCMIN);
    for _ in 0..380 {
        let (s, c) = sin_cos(TAU * rng.unit());
        let r = 52. * rng.unit().sqrt();
        let pos = (major * c + minor * (0.71 * s)) * r;
        let flux = rng.unit();
        cloud(pos, pixel * (0.76 + 0.52 * flux), ivory, 0.004 + 0.036 * flux * flux);
    }
    cloud(-e * 25. - n * 31.7, 4.1, ivory, 0.056); // NGC 206
    let m32 = (sky.to_world(object_data("M32").eq) - dir) / ARCMIN;
    let m110 = (sky.to_world(object_data("M110").eq) - dir) / ARCMIN;
    cloud(m32, 4.8, ivory, 0.084);
    cloud(m32, 1.52, ivory, 0.24);
    cloud(m32, 0.44, ivory, 0.18);
    cloud(m110, 3.4, ivory, 0.093);
    cloud(m110, 1.05, ivory, 0.052);
    for i in -10..=10 {
        let t = i as f32 / 10.;
        cloud(m110 + (n - e * 0.25) * (6. * t), 6., ivory, 0.015 * exp(-3. * t * t));
    }
}

fn ring_nebula(
    field: &Field,
    dir: Vec3,
    north: Vec3,
    oxygen: Vec3,
    mut cloud: impl FnMut(Vec3, f32, Vec3, f32),
) {
    // The survey ridge lies 21–25″ from the dwarf.
    // Let the faint outer envelope diffuse beyond it
    // while keeping the interior folds clear of the hole.
    let east = north.cross(dir);
    let oiii = field.sensor == SensorMode::OiiiNarrowband;
    let mut rng = Random::new(57);
    let shell = |angle: f32, r: f32| {
        let (s, c) = sin_cos(angle);
        let delta = north * (21. * c + 2.2 * s) + east * (25. * s + 2.2 * c);
        let ridge = r + 0.043 * sin(5. * angle) + 0.021 * cos(13. * angle + 0.6);
        (dir + delta * (ridge * ARCSEC)).direction_or(dir)
    };
    if field.sensor == SensorMode::NearInfrared {
        // The low-excitation condensations sit just outside the oxygen rim.
        for i in 0..128 {
            let angle = TAU * i as f32 / 128.;
            let density = 1. + 0.44 * cos(2. * angle) + 0.35 * sin(7. * angle);
            let knot = shell(angle, 1.22 + 0.035 * sin(17. * angle));
            cloud(knot, 9. / 60., oxygen, 0.085 * density);
            cloud(knot, 3.5 / 60., oxygen, 0.19 * density * rng.unit());
        }
        return;
    }
    for i in 0..96 {
        let angle = TAU * i as f32 / 96.;
        let density = 1. + 0.32 * cos(2. * angle) + 0.27 * sin(5. * angle + 0.5);
        let width = 11. + 2.7 * cos(3. * angle);
        cloud(shell(angle, 1.), width / 60., oxygen, 0.061 * density);
        cloud(shell(angle, 1.23), 17. / 60., oxygen, 0.018 * density);
    }
    for _ in 0..23 {
        let start = TAU * rng.unit();
        let span = rng.between(0.23, 1.18);
        let depth = rng.between(0.64, 1.03);
        let slope = rng.between(-0.19, 0.25);
        let width = rng.between(2.3, 5.1);
        let peak = rng.between(0.036, 0.11) * if oiii { 1.52 } else { 1. };
        let steps = (span * 84. / width).ceil() as usize;
        for i in 1..steps {
            let t = i as f32 / steps as f32;
            let r = depth + slope * t + 0.036 * sin(8. * t + start);
            let pos = shell(start + span * t, r);
            cloud(pos, width / 60., oxygen, peak * sin(TAU * 0.5 * t));
        }
    }
}

fn draw_pleiades_nebulosity(scene: &mut Scene, sky: &SkyState, field: &Field) {
    let centre = sky.to_world(equatorial(56.75 * DEG, 24.117 * DEG));
    if centre.y <= 0. || !field.overlaps(centre, 1.1 * DEG) {
        return;
    }
    // SQM alone cannot distinguish lunar skyglow from nearby white lights.
    // A half Moon at 30° gives moonlight ≈ 0.06 in the shared night model.
    let dark = smooth((sky.night.sqm - 18.6) / 1.9);
    let moon = 1. - 0.65 * smooth(sky.night.moonlight * field.sky_transmission() / 0.022);
    let lamps = 10. * lamp_level(sky) * field.sky_transmission();
    let pupil = field.optic.aperture_mm() / field.optic.power();
    // Merope scatters blue starlight. Unlike a buried stellar bulge,
    // little of the reflected continuum remains at 850 nm.
    let reflection = match field.sensor {
        SensorMode::NearInfrared => 0.055,
        sensor => sensor.spectral_contrast_multiplier(TargetSpectralClass::DustyCore),
    };
    let gain = dark * moon * sky.adapt / (1. + lamps * lamps)
        * if field.optic.is_camera() {
            0.32 + 0.68 * (pupil / 5.).min(1.)
        } else {
            1.65 * field.pupil_area()
        }
        * field.params.diffuse_gain(false)
        * reflection
        * exp(-0.14 * (1. / (centre.y + 0.06) - 1.).max(0.));
    if gain <= 0. {
        return;
    }

    let dust = Puff {
        kind: PuffKind::Point,
        color: field.diffuse_color(Vec3::new(0.38, 0.66, 1.)),
        ..Puff::default()
    };
    let at = |ra, dec| sky.to_world(equatorial(ra * DEG, dec * DEG));
    let cloud = |scene: &mut Scene, dir: Vec3, radius: f32, peak: f32| {
        if dir.y > 0. && field.overlaps(dir, radius * ARCMIN) {
            scene.puffs.push(Puff {
                at: dir * DEEP_DISTANCE,
                size: radius * ARCMIN * DEEP_DISTANCE,
                glow: peak * gain,
                ..dust
            });
        }
    };
    // Position angles are measured east of celestial north, independent of
    // tube roll and inversion. Offsets and cloud radii are in arcminutes.
    let axis = |dir: Vec3, pa: f32| {
        let north = sky.axes[2].along_plane(dir).direction_or(Vec3::Y);
        let (s, c) = sin_cos(pa * DEG);
        north * c + north.cross(dir) * s
    };
    let offset = |dir: Vec3, delta: Vec3| (dir + delta * ARCMIN).direction_or(dir);
    let merope = at(56.581, 23.948);
    let fan = axis(merope, 205.);
    let across = fan.cross(merope);
    cloud(scene, merope, 12., 0.037);
    cloud(scene, offset(merope, fan * 0.6), 2.4, 0.067); // IC 349
    cloud(scene, offset(merope, fan * 5.), 13., 0.025);
    cloud(scene, offset(merope, fan * 11. + across * 1.4), 17., 0.014);
    let maia = at(56.457, 24.368); // NGC 1432
    let plume = axis(maia, 42.);
    cloud(scene, maia, 13., 0.032);
    cloud(scene, offset(maia, plume * 4.), 10., 0.021);
    cloud(scene, offset(maia, plume * 9.), 11., 0.011);
    cloud(scene, at(56.219, 24.113), 19., 0.025); // Electra
    cloud(scene, at(56.871, 24.105), 23., 0.022); // Alcyone
    cloud(scene, at(56.303, 24.467), 15., 0.018); // Taygeta
    cloud(scene, at(57.291, 24.053), 17., 0.016); // Atlas and Pleione
    cloud(scene, centre, 56., 0.008);

    // A hooked, tapering edge on Maia’s much fainter north-east plume.
    for i in 0..10 {
        let t = i as f32 / 9.;
        let delta = plume * (2. + 10. * t) + plume.cross(maia) * (3. * t * t - 1.);
        cloud(scene, offset(maia, delta), 4.5 - 2. * t, 0.009 * (1. - 0.8 * t));
    }

    // NGC 1435. Diffuse patches between the folds, displaced from the
    // bright edges where we look through the sheet almost edge-on.
    for (along, side, radius, peak) in [
        (2.3, -1.4, 3.4, 0.015),
        (4.1, -2.6, 4.8, 0.010),
        (5.6, 1.9, 5.3, 0.012),
        (6.8, 3.1, 2.8, 0.006),
        (8.5, -1.6, 6.7, 0.009),
        (11.9, -3.4, 4.3, 0.005),
    ] {
        cloud(scene, offset(merope, fan * along + across * side), radius, peak);
    }

    // Fan the edges out at different angles. Integrate along each fibre
    // in units of its local width so a thin edge never breaks into beads.
    let mut rng = Random::new(1435);
    for i in 0..29 {
        let (side, start, length, angle, radius, peak) = match i {
            0 => (-0.91, -0.72, 19.08, -10., 0.29, 0.014),
            1 => (0.58, 1.34, 10.1, 21., 0.52, 0.010),
            2 => (-3.6, 2.6, 6.2, 13., 0.19, 0.009),
            _ => {
                let start = rng.between(-1.4, 12.);
                let length = 0.8 + 7.6 * rng.unit() * rng.unit();
                (
                    rng.between(-4.2, 3.7),
                    start,
                    length.min(17.5 - start),
                    rng.between(-25., 23.),
                    rng.between(0.26, 1.4),
                    rng.between(0.003, 0.019),
                )
            }
        };
        let pitch = tan(angle * DEG);
        let phase = rng.unit() * TAU;
        let bend = rng.between(-0.47, 0.35) * length.min(12.) / 4.5;
        let gap = rng.between(0.18, 0.84);
        let mut along = 0.03;
        while along < length {
            let t = along / length;
            let x = side
                + pitch * along
                + bend * sin(5.8 * t + phase)
                + 0.09 * sin(1.2 * along + phase)
                + 0.024 * cos(3.7 * along - phase);
            let width = radius * (0.78 + 0.45 * t + 0.24 * sin(7. * t + phase) + 0.11 * cos(2.8 * along));
            let density = 0.74 + 0.21 * sin(13. * t + phase) + 0.13 * cos(4.1 * along - phase);
            let tear = smooth((t - gap).abs() * 7.);
            let fade = smooth(9. * t) * smooth(5. * (1. - t)) * (1. - 0.51 * t);
            let light = 1.45 * peak * density * fade * tear;
            let delta = fan * (start + along) + across * x;
            cloud(scene, offset(merope, delta), width, light);
            along += 0.21 * width;
        }
    }
}

// The shared ephemeris exposes the apparent directions. Recover the missing
// depth by projecting epoch::GALILEAN's cosine and sine terms onto the
// epoch sightline in equatorial Jupiter radii (positive away from Earth).
// Rows follow SkyState::galilean: period (days), depth terms, radius (km),
// B−V and a surface colour correction relative to the stellar B−V curve.
const GALILEAN: [(f32, f32, f32, f32, f32, Vec3); 4] = [
    (1.76914, 4.2740, 4.0786, 1821.6, 1.17, Vec3::new(1., 1., 0.55)), // Io
    (3.55118, 2.6946, 8.9075, 1560.8, 0.83, Vec3::new(0.81, 1.04, 1.34)), // Europa
    (7.15455, 14.9373, -0.6252, 2634.1, 0.83, Vec3::new(1., 1., 0.94)), // Ganymede
    (16.689, 4.6809, 25.7353, 2410.3, 0.86, Vec3::new(0.88, 0.78, 0.76)), // Callisto
];

// Follow the ray away from the Sun to its first intersection with the
// oblate cloud tops. Stretch the polar axis as in sky_assets.cjs.
fn jovian_shadow(moon: Vec3, sun: Vec3, observer: Vec3, pole: Vec3) -> Option<Vec3> {
    let stretch = |v: Vec3| v + pole * (v.dot(pole) * (0.0649 / 0.9351));
    let origin = stretch(moon);
    let ray = stretch(sun);
    let a = ray.length_squared();
    let b = origin.dot(ray);
    let discriminant = b * b - a * (origin.length_squared() - 1.);
    if b <= 0. || discriminant <= 0. {
        return None;
    }
    let hit = moon - sun * ((b - discriminant.sqrt()) / a);
    (stretch(hit).dot(stretch(observer)) > 0.).then_some(hit)
}

// J2000 rotational north poles (IAU). The position angle on the sky
// includes both the obliquity and the inclination of the orbit.
fn planet_pole(sky: &SkyState, index: usize) -> Vec3 {
    let (ra, dec) = match index {
        3 => (317.68, 52.89),
        4 => (268.06, 64.50),
        _ => (40.589, 83.537),
    };
    let p = equatorial(ra * DEG, dec * DEG);
    (sky.axes[0] * p.x + sky.axes[1] * p.y + sky.axes[2] * p.z).direction_or(sky.axes[2])
}

fn spin(sky: &SkyState, index: usize, elapsed: f64) -> Quat {
    let hours = [24.623, 9.925, 10.656][index - 3];
    Quat::around(planet_pole(sky, index), TAU * (elapsed / (3600. * hours)) as f32)
}

// The survey pack contains flat, pre-lit projections. Turning those edge
// on would collapse the disc. Bake bands and albedo markings into oblate
// globes once, in the same epoch frame as the rings and limb overlays.
fn planet_mesh(index: usize, pole: Vec3) -> Mesh {
    let detailed = (3..=5).contains(&index);
    let meridian = (-Vec3::Z).along_plane(pole).direction_or(Vec3::X);
    let east = pole.cross(meridian);
    let flattening = match index {
        4 => 0.0649,
        5 => 0.098,
        _ => 0.,
    };
    // +Y faces the Sun on the inner planets. Stop at the terminator
    // so the entire night side retains the actual sky behind it.
    let phase = index == 1;
    let rows = if detailed || phase { 64 } else { 32 };
    let first = if phase { rows / 2 } else { 0 };
    let columns = 2 * rows;
    let mut mesh = Mesh::default();
    for j in first..=rows {
        let lat = (j as f32 / rows as f32 - 0.5) * TAU * 0.5;
        let (y, span) = sin_cos(lat);
        for i in 0..=columns {
            let lon = TAU * (i as f32 / columns as f32 - 0.5);
            let (s, c) = sin_cos(lon);
            let normal = pole * y + (meridian * c + east * s) * span;
            let white = Vec3::new(1., 1., 1.);
            let color = match index {
                1 => white * ((0.22 + 0.46 * smooth(y / 0.10)) + 0.32 * y),
                3 => {
                    let mare = smooth(0.55 + 0.46 * sin(3. * lon + 6. * y) + 0.27 * cos(7. * lon - 8. * y));
                    Vec3::new(0.95, 0.63, 0.40)
                        .blend(Vec3::new(0.52, 0.34, 0.25), mare * span)
                        .blend(white, smooth((-y - 0.90) / 0.07))
                }
                4 => {
                    let wave = 0.012 * sin(11. * lon + 29. * y) + 0.006 * cos(17. * lon - 47. * y);
                    let belt = (y + wave).abs();
                    let brown = smooth((belt - 0.10) / 0.065) * smooth((0.39 - belt) / 0.095);
                    let bands = Vec3::new(0.97, 0.89, 0.76)
                        .blend(Vec3::new(0.66, 0.42, 0.32), brown)
                        .blend(Vec3::new(0.55, 0.49, 0.43), smooth((belt - 0.4) * 1.7))
                        * (0.94 + 0.05 * sin(59. * (y + wave)));
                    // Great Red Spot near 22° south, with a pale turbulent collar.
                    let dx = (lon + 0.48) / 0.155;
                    let dy = (y + 0.375) / 0.085;
                    let r = (dx * dx + dy * dy).sqrt();
                    bands
                        .blend(white, 0.48 * smooth((1.65 - r) * 2.))
                        .blend(Vec3::new(0.88, 0.40, 0.23), smooth((1.22 - r) * 2.6))
                }
                5 => {
                    Vec3::new(0.98, 0.88, 0.67).blend(Vec3::new(0.56, 0.53, 0.46), y * y)
                        * (0.93 + 0.045 * sin(27. * y + 0.18 * cos(7. * lon)) + 0.025 * cos(53. * y))
                }
                _ => white,
            };
            let a = mesh.points.len() as u32;
            mesh.points.push(MeshPoint {
                at: normal - pole * (y * flattening),
                facing: normal,
                color,
                glow: 1.,
                roughness: 1.,
                ..Default::default()
            });
            if i > 0 && j > first {
                let b = a - columns - 1;
                if j > 1 {
                    mesh.order.extend([b - 1, b, a]);
                }
                if j < rows {
                    mesh.order.extend([b - 1, a, a - 1]);
                }
            }
        }
    }
    mesh
}

// In the globe frame +Y points at the Sun, so the terminator is a
// great circle and the illuminated fraction is (1 - sun·dir) / 2.
// Use the ephemeris Sun distance and compute planet range from angular radius.
#[cfg(test)]
fn planet_sun(sky: &SkyState, dir: Vec3, angular: f32, km: f32) -> Vec3 {
    let sun_au = sky.distance_au(8);
    let planet_au = km / (149_597_870.7 * sin(angular));
    (sky.sun * sun_au - dir * planet_au).direction_or(-dir)
}

fn lunar_mesh(phase: f32) -> &'static str {
    if phase < 0.28 {
        "moon_crescent"
    } else if phase < 0.42 {
        "moon"
    } else if phase < 0.64 {
        "moon_half"
    } else if phase < 0.88 {
        "moon_gibbous"
    } else {
        "moon_full"
    }
}

fn draw_galilean(
    scene: &mut Scene,
    sky: &SkyState,
    field: &Field,
    limit: f32,
    elapsed: f64,
    globe: Option<Vec3>,
) {
    let jupiter = sky.body(4).0;
    let radius = sky.radius(4);
    // Even Callisto stays within 27 radii of Jupiter. Include the
    // same one-percent field-stop margin as Field::contains.
    if !field.overlaps(jupiter, 27. * radius + 0.01 * field.optic.field()) {
        return;
    }
    // Subtract the two observer-relative positions in AU before normalizing.
    let sun = (sky.sun * sky.distance_au(8) - jupiter * sky.distance_au(4)).direction_or(-jupiter);
    // Jupiter's J2000 north pole (RA 268.06°, Dec +64.50°).
    let pole = planet_pole(sky, 4);
    for (i, ((dir, mag), (period, x, y, km, bv, surface))) in
        sky.galilean().into_iter().zip(GALILEAN).enumerate()
    {
        let (s, c) = sin_cos(TAU * (elapsed / 86400.) as f32 / period);
        let depth = x * c + y * s;
        let offset = (dir - jupiter).along_plane(jupiter) / radius;
        let moon = offset * (1. + depth * radius) + jupiter * depth;
        if let Some(centre) = globe
            && field.optic.power() >= 100.
            && let Some(hit) = jovian_shadow(moon, sun, -jupiter, pole)
        {
            // A small opaque sphere in front of the globe masks the bands.
            let distance = BODY_DISTANCE - 0.1;
            let at = (centre + hit.along_plane(jupiter) * radius) * distance;
            // The umbra contracts by the apparent solar radius (~0.051°)
            // per unit of travel. Include the pixel response at high power.
            let umbra = km / 71492. - moon.distance(hit) * 0.00089;
            let angular = umbra * radius;
            let sample = 1.65 * field.slope / HEIGHT;
            let r = distance * (angular * angular + sample * sample).sqrt();
            scene.items.push(Item {
                id: named("Galilean shadow", i as u64),
                at,
                size: Vec3::new(2. * r, 2. * r, 2. * r),
                rounding: r,
                color: Vec3::ZERO,
                roughness: 1.,
                ..Item::default()
            });
        }
        // The shared table lists Callisto at 5.7. Use 5.6 for this view.
        let mag = if i == 3 { 5.6 } else { mag };
        if dir.y <= 0. || !field.contains(dir, 0.) {
            continue;
        }
        let local = limit - extinction(dir.y);
        let stops = local - mag;
        if stops <= -0.75 {
            continue;
        }
        let distance = if globe.is_some() && depth < 0. && offset.length() < 1.1 {
            BODY_DISTANCE - 0.5
        } else {
            SATELLITE_DISTANCE
        };
        // Unresolved moons share one seeing profile. Normalize the linear
        // luminance so the measured magnitudes already account for albedo.
        let mut point = field.point(dir * distance, bv, 4.6, local - 4.6);
        point.color = point.color.each_times(surface);
        let [r, g, b] = point.color.to_array().map(|v| powf(v, 2.2));
        let luminance = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        point.glow *= 0.75 * powf(10., -0.4 * (mag - 4.6)) * smooth((stops + 0.75) / 0.75) / luminance;
        scene.puffs.push(point);
    }
}

// JPL Horizons sat441l Saturn-relative vectors at JD 2459144.536753 TDB
// (02:15 UTC on Oct 22, minus light time). Project onto the equator used
// by sky_assets.cjs. For this one night use the epoch radii in Saturn
// radii and instantaneous angular rates in radians/day, including Titan's
// faster motion near periapsis. The mesh axes are west, north, observer.
fn saturn_moons(sky: &SkyState, elapsed: f64) -> [(Vec3, f32, f32); 4] {
    let dir = sky.body(5).0;
    let frame = Quat::facing(-dir, sky.axes[2]);
    let major = frame.turn(Vec3::new(0.992911, 0.118862, 0.));
    let minor = frame.turn(Vec3::new(-0.045851, 0.383016, 0.));
    let days = (elapsed / 86400.) as f32;
    let radius = sky.radius(5);
    [
        (19.69731, 143.093_9, 0.417263, 8.4, 1.28), // Titan
        (8.74335, 60.03227, 1.391455, 9.7, 0.72),   // Rhea
        (4.88897, -33.3938, 3.328282, 10.3, 0.65),  // Tethys
        (6.25883, -18.30485, 2.298246, 10.4, 0.68), // Dione
    ]
    .map(|(r, phase, rate, magnitude, bv)| {
        let (s, c) = sin_cos(phase * DEG + days * rate);
        let moon = dir + (major * c + minor * s) * (r * radius);
        (moon.direction_or(dir), magnitude, bv)
    })
}

impl Catalogue {
    pub fn load(&mut self, models: &mut Models) {
        let epoch = SkyState::epoch();
        self.epoch_light = epoch.night.total;
        self.yard = models.pack("yard");
        self.moon = models.pack("moon");
        self.moon.ask_all();
        let to_equatorial = Quat::from_axes(AXES[0], AXES[1], AXES[2]).inverse();
        self.globes = [3, 4, 5].map(|index| {
            let frame = Quat::facing(-epoch.body(index).0, AXES[2]);
            let pole = frame.inverse().turn(planet_pole(&epoch, index));
            (models.add_mesh(&planet_mesh(index, pole)), to_equatorial * frame)
        });
        self.phase_globe = models.add_mesh(&planet_mesh(1, Vec3::Y));
        self.ice_giant = models.add_mesh(&planet_mesh(6, Vec3::Y));
        self.deep = models.pack("deep");
        self.deep.ask_all();
        self.atlas = Vec::from(include!("../data/deep_atlas.rs"));
        self.gaia = GaiaField::load();
        self.doubles = double_stars();
        self.sky = models.pack("sky");
        for name in ["milkyway", "jupiter", "saturn", "rings", "mars"] {
            self.sky.ask(name);
        }
        self.lines = include_bytes!("../data/lines.bin")
            .as_chunks::<16>()
            .0
            .iter()
            .map(|row| {
                let [a, b, c, d] = row.as_chunks::<4>().0.first_chunk::<4>().unwrap().map(f32::from_le_bytes);
                [equatorial(a * DEG, b * DEG), equatorial(c * DEG, d * DEG)]
            })
            .collect();
        self.bright.clear();
        self.cells.clear();
        let mut bytes = &include_bytes!("../data/sky_tiles.bin")[..];
        while let Some((&[x, y, z, axis, lo, hi], rest)) = bytes.split_first_chunk::<6>() {
            let (rows, tail) = rest.split_at(usize::from(u16::from_le_bytes([lo, hi])) * 4);
            let key = [x, y, z].map(|v| i32::from(v as i8));
            self.cells
                .insert(key, Cell { axis: usize::from(axis), faint: rows.as_chunks().0, ..Cell::default() });
            bytes = tail;
        }
        for &[a, b, c, d, e, f, g, h] in include_bytes!("../data/stars.bin").as_chunks::<8>().0 {
            let a = u32::from_le_bytes([a, b, c, d]);
            let b = u32::from_le_bytes([e, f, g, h]);
            let ra = (a >> 10) as f32 / 4194304. * 360.;
            let dec = (b >> 10) as f32 / 4194304. * 180. - 90.;
            self.bright.push(Star {
                eq: equatorial(ra * DEG, dec * DEG),
                magnitude: (a & 1023) as f32 / 50. - 2.,
                companion_arcsec: None,
                bv: (b & 1023) as f32 / 300. - 0.5,
            });
        }
        self.bright.sort_by(|a, b| a.magnitude.total_cmp(&b.magnitude));
        for (i, star) in self.bright.iter().enumerate() {
            self.cells.entry(star.eq.to_array().map(cell)).or_default().bright.push(i);
        }
    }

    fn candidates(&self, field: &Field, faintest: f32, mut visit: impl FnMut(Star)) {
        if field.optic.is_naked_eye() {
            self.bright.iter().copied().take_while(|s| s.magnitude < faintest).for_each(visit);
            return;
        }
        let radius = if field.optic.is_camera() {
            field.slope * field.aspect().hypot(1.)
        } else {
            field.optic.field() * 0.51
        } + MARGIN;
        let mut nearby = Vec::new();
        let members = trapezium();
        // Keep the same component positions in the binoculars, finder
        // and eyepiece. The PSF determines whether they appear blended.
        let orion = field.forward.distance(members[0].eq) < radius + ARCMIN;
        if orion {
            members.iter().copied().filter(|s| s.magnitude < faintest).for_each(&mut visit);
        }
        let mut doubles = Vec::new();
        for &[a, b] in self.doubles.as_chunks::<2>().0 {
            if field.forward.distance(a.eq) > radius + ARCMIN {
                continue;
            }
            doubles.extend([a.eq, b.eq]);
            for star in [a, b] {
                if star.magnitude < faintest {
                    visit(star);
                }
            }
        }
        let aliases = (!doubles.is_empty()).then(bright_aliases);
        let mut visit = |star: Star| {
            if orion && members.iter().any(|s| s.eq.distance(star.eq) < 2. * ARCSEC)
                || doubles.iter().any(|eq| eq.distance(star.eq) < 4. * ARCSEC)
                || star.magnitude < 8.
                    && aliases.as_ref().is_some_and(|old| old.iter().any(|eq| eq.distance(star.eq) < ARCSEC))
            {
                return;
            }
            visit(star);
        };
        if field.optic.is_eyepiece() {
            for patch in &self.gaia {
                if patch.centre.distance(field.forward) < radius + patch.radius {
                    nearby.push(patch);
                    patch.stars(faintest).for_each(&mut visit);
                }
            }
        }
        let range = |v| cell(v - radius)..=cell(v + radius);
        let z = range(field.forward.z);
        for x in range(field.forward.x) {
            for y in range(field.forward.y) {
                let row = [x, y, *z.start()]..=[x, y, *z.end()];
                for (&key, group) in self.cells.range(row) {
                    let bright = group.bright.iter().map(|&i| self.bright[i]);
                    bright.take_while(|s| s.magnitude < faintest).for_each(&mut visit);
                    // Gaia replaces Tycho inside the survey footprint.
                    group
                        .stars(key, faintest)
                        .filter(|s| !nearby.iter().any(|g| g.centre.distance(s.eq) < g.radius))
                        .for_each(&mut visit);
                }
            }
        }
    }

    #[cfg(test)]
    pub fn draw(&self, scene: &mut Scene, optic: Optic) {
        self.draw_at(scene, optic, &SkyState::epoch(), false, 0.);
    }

    /// Use the server's night clock and eye adaptation for all views. The chart
    /// toggle only overlays the reference figures, leaving star selection alone.
    #[cfg(test)]
    pub fn draw_at(
        &self,
        scene: &mut Scene,
        optic: Optic,
        sky: &SkyState,
        show_constellations: bool,
        defocus_arcsec: f32,
    ) {
        self.draw_full(scene, optic, sky, show_constellations, defocus_arcsec, None);
    }

    /// Full sky draw including optional Bahtinov 3-spike diffraction rendering on bright stars.
    #[cfg(test)]
    pub fn draw_full(
        &self,
        scene: &mut Scene,
        optic: Optic,
        sky: &SkyState,
        show_constellations: bool,
        defocus_arcsec: f32,
        bahtinov_error_mm: Option<f32>,
    ) {
        // The original entry point only receives the sky rotation. Recover
        // the server clock (including time skips) over the 9.5-hour night.
        let pole = telescope_shared::eq_sim::EqSetup::true_ncp();
        let start = AXES[0].along_plane(pole);
        let now = sky.axes[0].along_plane(pole);
        let angle = das_math::atan2(now.cross(start).dot(pole), start.dot(now));
        self.draw_extended(
            scene,
            optic,
            sky,
            f64::from(angle) / SIDEREAL,
            show_constellations,
            SkyRenderParams { defocus_arcsec, bahtinov_error_mm, ..Default::default() },
        );
    }

    /// Elapsed seconds use the same epoch as SkyState::at.
    pub fn draw_extended(
        &self,
        scene: &mut Scene,
        optic: Optic,
        sky: &SkyState,
        elapsed: f64,
        show_constellations: bool,
        params: SkyRenderParams,
    ) {
        if self.bright.is_empty() {
            return;
        }
        let mut view_sky = *sky;
        if params.moonless {
            // Recover the lamp contribution using the same night model.
            let sun = angles(sky.sun).1;
            if sky.night.moonlight > 0. {
                view_sky.night = night_light(sun, -90. * DEG, 0., lamp_level(sky));
                view_sky.night.faintest -= 2.5 * (1. - sky.adapt);
            }
            view_sky.moon = -Vec3::Y;
        }
        // The Moon anchors the shared ISS trajectory even in a moonless view.
        let mut event_sky = *sky;
        event_sky.night = view_sky.night;
        let sky = &view_sky;
        let field = Field { pole: sky.axes[2], ..Field::with_params(scene.eye, optic, params) };
        let eq = field.equatorial(sky);
        let limit = field.limit(sky);
        let limb = cos(sky.radius(0));
        let wash = (sky.night.moonlight * 2.).min(1.)
            * 2.2
            * if params.filter == 1 { 0.25 } else { 1. }
            * field.sky_transmission();
        self.beacon(scene, &field);
        self.background(scene, sky, &field);
        self.deep_sky(scene, sky, &field, limit);
        if !optic.is_naked_eye() {
            draw_pleiades_nebulosity(scene, sky, &field);
        }
        self.bodies(scene, sky, &field, limit, elapsed);
        self.candidates(&eq, limit + 0.75, |star| {
            if !eq.contains(star.eq, MARGIN) {
                return;
            }
            let dir = sky.to_world(star.eq);
            let dot = dir.dot(sky.moon);
            if dir.y <= 0. || dot > limb || !field.contains(dir, 0.) {
                return;
            }
            let glare = if wash > 0. { wash * exp(-4. * acos(dot.clamp(-1., 1.))) } else { 0. };
            let stops = limit - star.magnitude - extinction(dir.y) - glare;
            if stops > -0.75 {
                field.scatter(scene, star, dir, stops);
                field.star(scene, star, dir, stops, elapsed);
            }
        });
        draw_sky_events(scene, &event_sky, &field, elapsed, limit);
        if show_constellations {
            self.figures(scene, sky, &field);
        }
    }

    fn beacon(&self, scene: &mut Scene, field: &Field) {
        let Some(mesh) = self.yard.mesh("horizon", 0.) else { return };
        let Some(horizon) = scene.bodies.iter_mut().find(|body| body.mesh == mesh) else { return };
        // Only the two mast lamps emit in the horizon batch. Keep their
        // physical lenses below the exposure that washes red out to amber.
        horizon.glow = 0.065;
        // yard_models.py scales the reference mast to one eighth. Project
        // from the actual eye, including the offset of the optical axis.
        let tip = Vec3::new(-250., 62., 560.) * 0.125 - scene.eye.at.narrow();
        let dir = tip.direction_or(Vec3::Y);
        if !field.contains(dir, 0.) {
            return;
        }
        let pulse = 0.5 + 0.5 * cos((scene.seconds % 2.) as f32 * TAU / 2.);
        scene.puffs.push(Puff {
            kind: PuffKind::Point,
            // Just clear the 128 mm lens radius without shifting its bearing.
            at: tip - dir * 0.18,
            size: 0.26,
            soft: 0.01,
            color: Vec3::new(1., 0.05, 0.03),
            glow: 0.5 + 0.55 * pulse * pulse,
            ..Puff::default()
        });
    }

    fn background(&self, scene: &mut Scene, sky: &SkyState, field: &Field) {
        // Preserve the yard's epoch lighting scale, compress brighter twilight without washing out.
        scene.sky.strength *= powf((sky.night.total / self.epoch_light).clamp(0.15, 14.0), 0.42);
        scene.sky.strength *= match field.params.filter {
            1 | 2 => 0.25,
            _ => 1.,
        };
        scene.sky.strength *= field.sky_transmission() * field.pupil_area();
        let darkness = ((sky.night.sqm - 19.35) / 1.65).clamp(0., 1.) * sky.adapt;
        // Keep the warm horizon and twilight, deepen the adapted zenith.
        scene.sky.above = scene.sky.above.each_times(Vec3::new(
            1. - 0.06 * darkness,
            1. - 0.23 * darkness,
            1. - 0.10 * darkness,
        ));
        if darkness > 0.
            && let Some(mesh) = self.sky.mesh("milkyway", 0.)
        {
            let [x, y, z] = sky.axes;
            let mw_site_boost = 1.0 + 0.65 * field.params.site_milky_way.clamp(0., 1.);
            // The unresolved stellar continuum is a second layer of sky
            // brightness, independent of the horizon gradient.
            let mw_gain = if field.sensor.is_narrowband() {
                field.sky_transmission()
            } else {
                field.sensor.spectral_contrast_multiplier(TargetSpectralClass::DustyCore)
            };
            scene.bodies.push(Body {
                id: named("milky way", 0),
                mesh,
                turn: Quat::from_axes(x, y, z),
                scale: Vec3::new(DOME_RADIUS, DOME_RADIUS, DOME_RADIUS),
                // The clear pass adds emission over the yard's horizon gradient.
                clear: 1.,
                casts: false,
                tint: field.diffuse_color(Vec3::new(0.9, 0.95, 1.)),
                // Unresolved light follows the same pupil law as the sky.
                glow: darkness
                    * mw_site_boost
                    * mw_gain
                    * field.params.diffuse_gain(false)
                    * if field.optic.is_camera() {
                        0.022 + 0.038 * (field.optic.aperture_mm() / field.optic.power() / 7.).sqrt()
                    } else {
                        0.155 * field.pupil_area()
                    },
                ..Body::default()
            });
        }
    }

    fn deep_sky(&self, scene: &mut Scene, sky: &SkyState, field: &Field, limit: f32) {
        // As in the reference light.ts, compress sky brightness for the
        // adapted eye, then express map peaks relative to a 21.9 SQM sky.
        let background = 34.08 * exp(20.7233 - 0.92104 * sky.night.sqm);
        let seen = 0.0029 * powf(background / 130., 0.42);
        let gain = seen / (1. + seen / 0.3) * (65. / background);
        let view = if field.optic.is_camera() {
            let depth =
                (0.25 + (field.optic.aperture_mm() - 80.) / 500. - 0.4 * (1. - sky.adapt)).clamp(0., 1.);
            field.stellar_gain() * (0.75 + 0.55 * depth)
        } else {
            // One linear exposure for all visual instruments. Aperture
            // increases image scale at fixed pupil, never surface brightness.
            2.45 * field.pupil_area()
        };
        let gain = gain * view * (0.35 + 0.65 * sky.adapt);
        let dark = smooth((sky.night.sqm - 18.6) / 1.9) * sky.adapt;
        let structure_gain = if !field.optic.is_naked_eye() && dark > 0. {
            let stray = (10. * lamp_level(sky) + 35. * sky.night.moonlight) * field.sky_transmission();
            dark / (1. + stray * stray)
        } else {
            0.
        };
        for object in &self.atlas {
            let dir = sky.to_world(object.eq);
            let plate = sky.to_world(object.plate);
            if dir.y <= 0. {
                continue;
            }
            // Include partial discs, e.g. when looking along Andromeda's arms.
            if !field.overlaps(plate, object.half) && !field.overlaps(dir, object.major_radius()) {
                continue;
            }
            // Gaia's M57 patch lacks the central white dwarf. It sits
            // just at the limit of the 203 mm tube under dark skies.
            if object.name == "M57"
                && field.optic.is_eyepiece()
                && field.optic.power() > 150.
                && dark > 0.
                && field.contains(dir, 0.)
                && dir.dot(sky.moon) <= cos(sky.radius(0))
            {
                // Model a 1.2 mag gain from averted vision at full dark
                // adaptation, local to this blue-white pinpoint.
                let magnitude = 15.2;
                let stops = limit + 1.2 * dark * smooth((field.optic.power() - 150.) / 100.)
                    - magnitude
                    - extinction(dir.y);
                if stops > -0.75 {
                    let mut star = field.point(dir * STAR_DISTANCE, -0.3, magnitude, stops);
                    // Give the dwarf enough coverage to survive a pixel
                    // corner and compensate for its blue spectrum.
                    star.size = star.size.max(2.2 * star.at.dot(field.forward) * field.slope / HEIGHT);
                    star.glow *= 3.5 * dark;
                    field.expose(scene, dir, star);
                }
            }
            let Some(mesh) = self.deep.mesh(object.name, 0.) else { continue };
            // The same stars emerge from the outskirts inwards as the
            // apparent spacing grows. Transfer light out of the diffuse map.
            let mut resolved = 0.;
            let mut split = 0.;
            if let Some(cluster) = &object.cluster
                && field.optic.power() > 65.
            {
                let power = field.optic.power();
                let limb = cos(sky.radius(0));
                let high = smooth((power - 65.) / 35.);
                split = Globular::resolved_fraction(field.optic);
                let concentrate = if field.optic.is_camera() { 0. } else { smooth((power - 150.) / 250.) };
                let blur = 0.27 * field.seeing_fwhm() * STAR_DISTANCE;
                let diameter = 2.2_f32.hypot(field.defocus_pixels());
                for (rank, star) in cluster.giants.iter().enumerate() {
                    let radius = star.eq.distance(object.eq) / ARCMIN;
                    let separation = power - 65. - 105. / (1. + radius);
                    let crowding = smooth(separation / 88.);
                    let point_dir = sky.to_world(star.eq);
                    let stops = limit - star.magnitude - extinction(point_dir.y);
                    if stops <= -0.75 || crowding <= 0. {
                        continue;
                    }
                    resolved += crowding * smooth((stops + 0.75) / 0.75);
                    if point_dir.y > 0. && point_dir.dot(sky.moon) <= limb && field.contains(point_dir, 0.) {
                        let mut point =
                            field.point(point_dir * STAR_DISTANCE, star.bv, star.magnitude, stops);
                        // The brightest giants stand out sooner against the
                        // unresolved core. Taper into the ordinary halo.
                        let giant = high * smooth((80. - rank as f32) / 36.) * smooth(separation / 14.);
                        point.glow *= crowding + 8. * giant;
                        // Keep the brightest cores visible across pixel corners.
                        let unit = point.at.dot(field.forward) * field.slope / HEIGHT;
                        point.size = point.size.max(2.2 * unit * giant);
                        // At high power the full seeing disc buries even
                        // the giant tip below the peaks of the faint bed.
                        // Concentrate its light into the visible central
                        // lobe, keeping the wider skirt on lesser giants.
                        let bright = concentrate * smooth((giant - 0.55) / 0.35);
                        if bright > 0. {
                            let core = (diameter * unit).hypot(blur).min(point.size);
                            let size = point.size + bright * (core - point.size);
                            let ratio = point.size / size;
                            point.size = size;
                            point.glow *= ratio * ratio;
                            point.color = point.color.blend(color(0.45), 0.40 * bright);
                        }
                        field.expose(scene, point_dir, point);
                    }
                }
                resolved /= cluster.giants.len() as f32;
            }
            let air = exp(-0.14 * (1. / (dir.y + 0.06) - 1.).max(0.));
            let calibration = if field.optic.is_camera() {
                let boost = if object.name == "M57" && field.optic.power() >= 100. { 2.8 } else { 1. };
                boost * object.camera_peak / object.peak
            } else {
                1.
            };
            let spectral_boost = if field.sensor != SensorMode::RgbBroadband {
                field.sensor.spectral_contrast_multiplier(object.spectral_class())
            } else {
                1.0
            };
            let stack_lift = 1.0 + 0.65 * field.params.stack_depth.clamp(0., 4.);
            let glow = object.diffuse(limit)
                * (1. - 0.20 * resolved)
                * gain
                * air
                * field.params.diffuse_gain(object.line)
                * calibration
                * spectral_boost
                * stack_lift;
            // Preview only. Normalize against white and preserve HDR highlights.
            let glow = if let Some(obs_prog) = field.params.preview
                && glow < 1.
            {
                obs_prog.preview_stretch(glow)
            } else {
                glow
            };
            let glow = field.diffuse_glow(glow);
            // Compact nuclei, lobes and shells already include sky brightness, air
            // and adaptation in glow. The extra broad-halo stray-light suppression
            // used to extinguish their high-power profiles in the illuminated yard.
            let compact = !field.optic.is_camera()
                && field.optic.is_eyepiece()
                && matches!(object.name, "M31" | "M27" | "M57");
            // Recover some contrast as the exit pupil darkens the background.
            // Combined with the scotopic term, the recovered light still falls
            // as pupil area to the power 0.10 (0.42 - 0.32).
            let structure_gain = if compact {
                structure_gain + (1. - structure_gain) * 0.32 * powf(field.pupil_area(), -0.32)
            } else {
                structure_gain
            };
            let radius = DEEP_DISTANCE * tan(object.half);
            let neutral = Vec3::new(0.92, 0.98, 1.);
            let ivory = Vec3::new(1., 0.93, 0.79);
            let uhc = field.params.filter == 2;
            if structure_gain > 0. {
                // Preserve filament contrast as the whole image dims.
                let relief = match object.name {
                    "M27" if field.optic.is_camera() => {
                        1. + 1.65 * smooth((field.optic.power() - 100.) / 150.)
                    }
                    "NGC6960" | "NGC6992" => 2.4,
                    _ => 1.,
                };
                let light = glow * structure_gain * relief;
                // Veil ridges and Lagoon offsets are in plate coordinates.
                let origin = if matches!(object.name, "NGC6992" | "M8") { plate } else { dir };
                draw_structure(scene, field, sky, object.name, origin, light, dark);
            }
            if let Some(cluster) = &object.cluster {
                // At high power the stellar core replaces the survey plate.
                // Its exposure already includes sky brightness, adaptation
                // and extinction. Applying the extra nebular contrast loss
                // here erased the core under porch lights as the plate faded.
                let grain = if field.optic.is_camera() {
                    glow * structure_gain
                } else {
                    glow * object.camera_peak / object.peak * field.stellar_gain() / view
                        * (field.optic.aperture_mm() / 203.).min(1.)
                };
                if grain > 0. {
                    cluster.draw_core(scene, sky, field, dir, grain, split);
                }
            }
            let glow = glow * (1. - split);
            let dark = if compact && object.name == "M57" { dark.max(0.85) } else { dark };
            let mut cloud = |centre: Vec3, arcmin: f32, color, fraction: f32| {
                let radius = arcmin * ARCMIN;
                if dark > 0. && field.overlaps(centre, radius) {
                    scene.puffs.push(Puff {
                        kind: PuffKind::Point,
                        at: centre * DEEP_DISTANCE,
                        size: radius * DEEP_DISTANCE,
                        color: field.diffuse_color(color),
                        glow: fraction * dark * glow,
                        ..Puff::default()
                    });
                }
            };
            let tint = match object.name {
                "M31" | "M33" | "M51" | "M81" | "M82" | "M104" => {
                    // M32 shares Andromeda's map. Warm only the central
                    // condensations, leaving the faint arms nearly neutral.
                    if object.name == "M104" {
                        cloud(dir, object.half / ARCMIN * 0.12, ivory, 0.12);
                    }
                    neutral.blend(ivory, 0.45 * dark)
                }
                "M57" => {
                    // The packed map is monochrome. Keep the [O III] doublet
                    // distinct even below the diffuse cone-response threshold.
                    let oxygen = Vec3::new(if uhc { 0.34 } else { 0.48 }, 1., 0.91);
                    if (field.optic.is_eyepiece()
                        || (field.optic.is_camera()
                            && matches!(field.sensor, SensorMode::RgbBroadband | SensorMode::OiiiNarrowband)))
                        && dark > 0.
                    {
                        let north = sky.axes[2].along_plane(dir).direction_or(field.up);
                        let shell = 1. + 2.5 * field.scotopic_gain() * structure_gain;
                        ring_nebula(field, dir, north, oxygen, |pos, radius, color, peak| {
                            cloud(pos, radius, color, peak * shell);
                        });
                    }
                    oxygen
                }
                "M78" => neutral.blend(Vec3::new(0.68, 0.84, 1.), dark),
                _ if object.line => {
                    let teal = if uhc { Vec3::new(0.52, 1., 0.85) } else { Vec3::new(0.69, 1., 0.91) };
                    let cones = smooth((glow - 0.004) / 0.116);
                    neutral.blend(teal, 0.45 * dark + 0.55 * cones)
                }
                _ => neutral,
            };
            // Survey plates trace visible light. Attenuate that component
            // independently of the penetrating stellar continuum and knots.
            let glow = if field.sensor == SensorMode::NearInfrared {
                glow * match object.name {
                    "M42" | "M43" => 0.18,
                    "M78" => 0.055,
                    "M27" | "M57" => 0.44,
                    "M31" => 0.88,
                    _ => 1.,
                }
            } else {
                glow
            };
            let profile = object.profile_weight(field);
            let glow = if object.name == "M27" && !field.optic.is_naked_eye() { 0.5 * glow } else { glow };
            if profile > 0. && glow > 0. {
                let exposure = profile * glow / object.peak;
                let mut envelope = |source: &Object| {
                    let centre = sky.to_world(source.eq);
                    let north = sky.axes[2].along_plane(centre).direction_or(field.up);
                    source.envelope(centre, north, |pos, radius, peak| {
                        if field.overlaps(pos, radius * ARCMIN) {
                            scene.puffs.push(Puff {
                                kind: PuffKind::Point,
                                at: pos * DEEP_DISTANCE,
                                size: radius * ARCMIN * DEEP_DISTANCE,
                                color: field.diffuse_color(tint),
                                glow: exposure * peak,
                                ..Puff::default()
                            });
                        }
                    });
                };
                // Replace the missing broad light from the survey, including
                // companions sharing a plate. The narrow knots stay fixed.
                envelope(&object.object);
                object.companions.iter().for_each(envelope);
            }
            if profile >= 1. || glow <= 0. {
                continue;
            }
            scene.bodies.push(Body {
                id: named(object.name, 0),
                mesh,
                at: plate * DEEP_DISTANCE,
                turn: Quat::facing(plate, sky.axes[2]),
                scale: Vec3::new(radius, radius, radius),
                clear: 1.,
                casts: false,
                glow: glow * (1. - profile),
                tint: field.diffuse_color(tint),
                ..Body::default()
            });
        }
    }

    fn bodies(&self, scene: &mut Scene, sky: &SkyState, field: &Field, limit: f32, elapsed: f64) {
        if sky.phase >= 0.03
            && sky.moon.y > -sky.radius(0)
            && let Some(mesh) =
                self.moon.mesh(lunar_mesh(sky.phase), 0.).or_else(|| self.moon.mesh("moon", 0.))
        {
            let r = BODY_DISTANCE * tan(sky.radius(0));
            // The lunar map was baked with the yard zenith up at the epoch.
            let [x, y, z] = sky.axes;
            let up = x * AXES[0].y + y * AXES[1].y + z * AXES[2].y;
            let gain = if field.optic.is_naked_eye() { 2. } else { 0.48 };
            let mut disc = Body {
                id: named("lunar disc", 0),
                mesh,
                at: sky.moon * BODY_DISTANCE,
                turn: Quat::facing(-sky.moon, up),
                scale: Vec3::new(r, r, r),
                glow: gain
                    * (0.85 + sky.night.moonlight * 3.)
                    * if field.params.filter == 1 { 0.28 } else { field.params.transmission() },
                casts: false,
                ..Body::default()
            };
            if field.overlaps(sky.moon, sky.radius(0)) {
                field.disc_optics(scene, &mut disc, elapsed, sky.phase);
                if field.optic.is_eyepiece() && field.params.optic_design == OPTIC_ACHROMAT {
                    field.limb(scene, &disc, Vec3::new(1., 1., 1.), 0.24, Some(sky.sun));
                }
            }
            scene.bodies.push(disc);
        }
        let mut jupiter_globe = None;
        for (i, bv) in [0.9, 0.65, 1.45, 0.85, 1., 0.1, 0.].into_iter().enumerate() {
            let index = i + 1;
            let (dir, mag) = sky.body(index);
            let angular = sky.body_radius(index);
            let limb = if index == 5 { 2.4 * angular } else { angular };
            if dir.y <= 0. || !field.overlaps(dir, limb) || dir.dot(sky.moon) > cos(sky.radius(0)) {
                continue;
            }
            let stops = limit - mag - extinction(dir.y);
            if stops <= -0.75 {
                continue;
            }
            let radius = tan(angular);
            let pixels = radius * HEIGHT / field.slope;
            let core = field.point(dir * BODY_DISTANCE, bv, mag, stops);
            let optical = field.optic.is_eyepiece() && field.params.simulate_optics();
            let resolved =
                if index >= 6 { pixels >= 0.9 || field.optic.power() >= 120. } else { pixels >= 1.25 };
            if !field.optic.is_naked_eye() && resolved {
                let name = ["mercury", "venus", "mars", "jupiter", "saturn", "uranus", "neptune"][i];
                let frame = Quat::facing(-dir, sky.axes[2]);
                let r = radius * BODY_DISTANCE;
                let mut disc = Body {
                    id: named(name, 0),
                    at: dir * BODY_DISTANCE,
                    turn: frame,
                    scale: Vec3::new(r, r, r),
                    glow: 2.2 * powf(10., -0.4 * extinction(dir.y)) * field.params.transmission(),
                    casts: false,
                    ..Body::default()
                };
                match index {
                    1 | 2 => {
                        let sun =
                            (sky.sun * sky.distance_au(8) - dir * sky.distance_au(index)).direction_or(-dir);
                        disc.mesh = self.phase_globe;
                        disc.clear = 1.;
                        disc.tint =
                            if index == 1 { Vec3::new(0.79, 0.72, 0.65) } else { Vec3::new(1., 0.97, 0.86) };
                        if index == 2 {
                            // Leave headroom for the cloud deck's shading near the terminator.
                            disc.glow *= 0.52;
                        }
                        field.disc_optics(scene, &mut disc, elapsed, 0.5 * (1. - sun.dot(dir)));
                        if optical {
                            field.limb(scene, &disc, Vec3::new(1., 1., 1.), field.violet(mag, bv), Some(sun));
                        }
                        disc.turn = Quat::between(Vec3::Y, sun);
                    }
                    6 | 7 => {
                        disc.mesh = self.ice_giant;
                        disc.tint = if index == 6 {
                            Vec3::new(0.61, 0.93, 0.94)
                        } else {
                            Vec3::new(0.30, 0.52, 0.98)
                        };
                        disc.glow *= if index == 6 { 0.68 } else { 0.48 };
                        field.disc_optics(scene, &mut disc, elapsed, 1.);
                    }
                    _ => {
                        let Some(mesh) = self.sky.mesh(name, 0.) else {
                            scene.puffs.push(core);
                            continue;
                        };
                        disc.mesh = mesh;
                        field.disc_optics(scene, &mut disc, elapsed, 1.);
                        if index == 4 {
                            jupiter_globe = Some(disc.at / BODY_DISTANCE);
                        }
                        if index == 5
                            && let Some(mesh) = self.sky.mesh("rings", 0.)
                        {
                            scene.bodies.push(Body {
                                id: named("rings", 0),
                                mesh,
                                glow: disc.glow * 2.,
                                ..disc.clone()
                            });
                        }
                        let shape = self.sky.outline(name);
                        if optical && let Some(shape) = &shape {
                            field.limb(scene, &disc, shape.high, field.violet(mag, bv), None);
                        }
                        if pixels >= 3. {
                            // The pole stays fixed in J2000 as the sightline
                            // changes from night to night.
                            let [x, y, z] = sky.axes;
                            let (globe, epoch) = self.globes[index - 3];
                            // Older packs have a flat projection that would
                            // disappear edge-on. Prefer a textured globe.
                            if !shape.is_some_and(|s| s.low.z < -0.5 && s.high.z > 0.5) {
                                disc.mesh = globe;
                            }
                            disc.turn = spin(sky, index, elapsed) * Quat::from_axes(x, y, z) * epoch;
                        }
                    }
                }
                scene.bodies.push(disc);
                continue;
            }
            scene.puffs.push(core);
            if optical {
                let dawes = 116. / field.optic.aperture_mm();
                if mag < 0. && 2. * angular < dawes.max(field.params.seeing_arcsec) * ARCSEC {
                    field.spider(scene, dir, core, mag, stops);
                }
                field.fringes(scene, dir, core, mag, bv);
            }
        }
        if !field.optic.is_naked_eye() {
            draw_galilean(scene, sky, field, limit, elapsed, jupiter_globe);
            for (dir, mag, bv) in saturn_moons(sky, elapsed) {
                let stops = limit - mag - extinction(dir.y);
                if dir.y > 0. && field.contains(dir, 0.) && stops > -0.75 {
                    scene.puffs.push(field.point(dir * SATELLITE_DISTANCE, bv, mag, stops));
                }
            }
        }
    }

    fn figures(&self, scene: &mut Scene, sky: &SkyState, field: &Field) {
        for &[a, b] in &self.lines {
            let (mut a, mut b) = (sky.to_world(a), sky.to_world(b));
            if a.y <= 0. && b.y <= 0. {
                continue;
            }
            if a.y < 0. {
                a = a.blend(b, -a.y / (b.y - a.y));
            }
            if b.y < 0. {
                b = b.blend(a, -b.y / (a.y - b.y));
            }
            // Project the chord tangent to the star sphere. Even the
            // middle of a long or horizon-clipped line stays behind the hills.
            let a = a.direction_or(b);
            let b = b.direction_or(a);
            let scale = STAR_DISTANCE / ((a + b) * 0.5).length();
            let gap = (0.012 / a.distance(b)).min(0.3);
            let at = (a + b) * (0.5 * scale);
            let depth = at.dot(field.forward);
            if depth <= 0. {
                continue;
            }
            scene.puffs.push(Puff {
                kind: PuffKind::Spark,
                at,
                way: (b - a) * (scale * (1. - 2. * gap)),
                size: depth * field.slope * 2.2 / HEIGHT,
                color: Vec3::new(0.32, 0.56, 1.),
                glow: 0.19,
                ..Puff::default()
            });
        }
    }
}

// Sparks are additive in paint.wgsl. During transit an opaque, coal-dark
// rectangle underneath each segment supplies the actual lunar occultation.
fn station(scene: &mut Scene, field: &Field, iss: sky_events::IssSighting, point: Puff) {
    let span = EVENT_DISTANCE * iss.angular_size_arcsec * ARCSEC;
    let across = iss.vel_dir.cross(iss.dir);
    let transit = iss.in_lunar_transit;
    let mut index = 0;
    let mut segment = |x: f32, y: f32, dx: f32, dy: f32, width: f32, color: Vec3| {
        let at = point.at + (across * x + iss.vel_dir * y) * span;
        let way = (across * dx + iss.vel_dir * dy) * span;
        let width = width * span;
        let color = if transit { Vec3::new(0.025, 0.03, 0.04) } else { color };
        if transit {
            scene.items.push(Item {
                id: named("ISS", index),
                at,
                turn: Quat::facing(iss.dir, way),
                size: Vec3::new(width, way.length(), span * 0.015),
                color,
                glow: 0.01,
                ..Item::default()
            });
            index += 1;
        }
        scene.puffs.push(Puff {
            kind: PuffKind::Spark,
            at,
            way,
            size: (width * 1.4).max(EVENT_DISTANCE * field.slope * 2. / HEIGHT),
            color,
            alpha: 0.95,
            glow: if transit { 0.01 } else { 0.18 * point.glow },
            soft: 0.01,
            ..Puff::default()
        });
    };
    let white = Vec3::new(1., 0.98, 0.9);
    segment(0., 0., 1., 0., 0.055, white);
    segment(0., 0., 0., 0.36, 0.10, white);
    // Two pairs of panels on each side of the central modules.
    for side in [-1., 1.] {
        for end in [-1., 1.] {
            for x in [0.30, 0.44] {
                segment(side * x, end * 0.19, 0., 0.36, 0.095, Vec3::new(0.92, 0.68, 0.39));
            }
        }
    }
}

fn draw_sky_events(scene: &mut Scene, sky: &SkyState, field: &Field, elapsed: f64, limit: f32) {
    let light = |dir: Vec3, mag: f32, color: Vec3| {
        let mut p = field.point(dir * EVENT_DISTANCE, 0., mag, limit - mag - extinction(dir.y));
        p.color = color;
        p
    };
    if let Some(mut iss) = sky_events::iss_pass(elapsed, sky)
        && iss.dir.y > 0.
        && field.contains(iss.dir, 0.)
    {
        iss.in_lunar_transit &= !field.params.moonless;
        let mut p = light(iss.dir, iss.mag, Vec3::new(1., 0.91, 0.72));
        p.glow *= iss.sunlit;
        if field.optic.power() >= 30. && (p.glow > 0. || iss.in_lunar_transit) {
            station(scene, field, iss, p);
        } else if p.glow > 0. && !iss.in_lunar_transit {
            scene.puffs.push(p);
        }
    }
    for sat in sky_events::active_satellites(elapsed, sky) {
        if field.contains(sat.dir, 0.) {
            let mut p = light(sat.dir, sat.mag, Vec3::new(0.92, 0.95, 1.));
            p.glow *= sat.sunlit;
            if p.glow > 0. {
                scene.puffs.push(p);
            }
        }
    }
    if let Some(jet) = sky_events::active_aircraft(elapsed) {
        let wing = jet.vel_dir.cross(jet.dir) * (2.65 * DEG / 60.);
        let aft = -jet.vel_dir * (2.5 * DEG / 60.);
        let red = Vec3::new(1., 0.16, 0.10);
        let green = Vec3::new(0.16, 1., 0.36);
        // The combined magnitude includes the flash. Keep the navigation
        // lights at their steady magnitude and isolate the white tail strobe.
        let nav_mag = 3.4;
        let flash = if jet.strobe_white > 0.2 { 1.6 * jet.strobe_white } else { 0. };
        for (offset, color, mag, pulse) in [
            (-wing, red, nav_mag, 0.65),
            (wing, green, nav_mag, 0.65),
            (aft, Vec3::new(1., 1., 1.), jet.mag, flash),
            (Vec3::ZERO, red, jet.mag, jet.beacon_red),
        ] {
            let dir = (jet.dir + offset).direction_or(jet.dir);
            if pulse > 0. && field.contains(dir, 0.) {
                let mut p = light(dir, mag, color);
                p.glow *= pulse;
                scene.puffs.push(p);
            }
        }
    }
    for meteor in sky_events::active_meteors(elapsed, sky) {
        let peak = light(meteor.head, meteor.mag, meteor.color).glow * meteor.alpha;
        if peak <= 0. {
            continue;
        }
        let mut a = meteor.tail;
        for i in 1..=12 {
            let t = i as f32 / 12.;
            let b = meteor.tail.blend(meteor.head, t).direction_or(meteor.head);
            let dir = a.blend(b, 0.5).direction_or(b);
            if field.overlaps(dir, a.distance(b) * 0.5) {
                scene.puffs.push(Puff {
                    kind: PuffKind::Spark,
                    at: dir * EVENT_DISTANCE,
                    way: (b - a) * (EVENT_DISTANCE * 1.08),
                    size: EVENT_DISTANCE * field.slope / HEIGHT * (1.3 + 3. * t),
                    color: meteor.color,
                    glow: peak * t * t,
                    ..Puff::default()
                });
            }
            a = b;
        }
    }
    if let Some(comet) = sky_events::comet_state(elapsed, sky) {
        let radius = comet.coma_arcmin * DEG / 120.;
        let length = comet.tail_deg * DEG;
        if !field.overlaps(comet.dir, length + radius) {
            return;
        }
        let mut coma = light(comet.dir, comet.mag, comet.color);
        if coma.glow <= 0. {
            return;
        }
        // Spread integrated light over the coma, with a soft central condensation.
        coma.at = comet.dir * DEEP_DISTANCE;
        coma.size = radius * DEEP_DISTANCE;
        let pupil = field.optic.aperture_mm() / field.optic.power();
        let contrast = (130. / sky.night.total).min(1.).sqrt();
        coma.glow *= 0.032 * (pupil / 5.).min(1.) * contrast;
        if field.overlaps(comet.dir, radius) {
            scene.puffs.push(coma);
            // A slightly paler, unresolved condensation inside the green coma.
            scene.puffs.push(Puff {
                size: coma.size * 0.24,
                color: coma.color.blend(Vec3::new(1., 1., 1.), 0.4),
                glow: coma.glow * 0.18,
                ..coma
            });
        }
        // Nest the streaks at the coma and stagger their soft ends so
        // the light fades down the tail without a row of bright knots.
        for i in 0..10 {
            let t = (i as f32 + 0.5) / 10.;
            let segment = t * length;
            let dir = (comet.dir + comet.tail_dir * (segment * 0.5)).direction_or(comet.dir);
            let width = radius * (0.35 + 0.85 * t);
            if dir.y > 0. && field.overlaps(dir, width + segment * 0.5) {
                scene.puffs.push(Puff {
                    kind: PuffKind::Spark,
                    at: dir * DEEP_DISTANCE,
                    way: comet.tail_dir * (segment * DEEP_DISTANCE),
                    size: width * DEEP_DISTANCE,
                    glow: coma.glow * 0.055 * (1. - t),
                    ..coma
                });
            }
        }
    }
}

/// Emit 3 crisp Bahtinov diffraction spikes on bright stars: two fixed X-spikes at ±20°
/// plus a central horizontal spike that slides off-center proportionally to `error_mm`.
fn bahtinov_spikes(
    scene: &mut Scene,
    field: &Field,
    dir: Vec3,
    star_pos: Vec3,
    magnitude: f32,
    bv: f32,
    error_mm: f32,
) {
    let depth = star_pos.dot(field.forward);
    if depth <= 0.0 {
        return;
    }
    let right = (field.right - dir * field.right.dot(dir)).direction_or(field.right);
    let up = right.cross(dir).direction_or(field.up);
    let px = depth * field.slope / HEIGHT;
    let transmission = field.params.transmission() * field.params.contrast();
    let brightness = ((3.0 - magnitude) / 3.0).clamp(0.15, 1.0);
    let half_len_px = 42.0 + 78.0 * brightness;
    let len = 2.0 * half_len_px * px;
    let width = (1.8 + 1.0 * brightness) * px;
    let white = Vec3::new(1., 1., 1.);
    let tint = color(bv).blend(white, 0.2);
    let (s20, c20) = sin_cos(20.0 * DEG);

    for sign in [1.0_f32, -1.0] {
        let axis = right * c20 + up * (sign * s20);
        scene.puffs.push(Puff {
            kind: PuffKind::Spark,
            at: star_pos,
            way: axis * len,
            size: width,
            color: tint,
            alpha: 0.72,
            glow: (0.45 + 0.85 * brightness) * transmission,
            ..Puff::default()
        });
    }

    let shift_px = (error_mm * 14.0).clamp(-half_len_px * 0.75, half_len_px * 0.75);
    scene.puffs.push(Puff {
        kind: PuffKind::Spark,
        at: star_pos + up * (shift_px * px),
        way: right * (len * 1.08),
        size: width * 1.1,
        color: tint.blend(white, 0.25),
        alpha: 0.85,
        glow: (0.60 + brightness) * transmission,
        ..Puff::default()
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use das_math::atan2;
    use das_render::{MeshId, NoCard};
    use std::io::Read;
    use telescope_shared::sky::{BODIES, moon_radius, pointing};

    fn load() -> Catalogue {
        let mut catalogue = Catalogue::default();
        catalogue.load(&mut Models::finished(&mut |_| MeshId::made(0)));
        catalogue
    }

    fn view(tube: Quat, optic: Optic) -> Scene {
        Scene::empty(Eye { at: Vec3::ZERO.wide(), turn: optic.turn(tube), field_of_view: optic.fov() })
    }

    fn eyepiece(tube_kind: u32, eyepiece_kind: u32, barlow: bool) -> Optic {
        Optic::Custom { tube_kind, eyepiece_kind, barlow, diagonal: false }
    }

    // Western Double Cluster pointing (h Persei), in J2000 degrees.
    const NGC869: (f32, f32) = (34.75, 57.13);

    fn zoom_series() -> [Optic; 6] {
        use telescope_shared::items::*;
        [
            eyepiece(PART_BIG_TUB_8, PART_EYEPIECE_40, false),
            Optic::Plossl9,
            Optic::Plossl9Barlow,
            eyepiece(PART_BIG_TUB_8, PART_EYEPIECE_6, true),
            eyepiece(PART_BURROW_127, PART_EYEPIECE_6, true),
            eyepiece(PART_MERIDIAN_8, PART_EYEPIECE_6, true),
        ]
    }

    #[test]
    fn limits_follow_aperture_adaptation_and_observing_site() {
        use telescope_shared::astro_cam::SiteId;
        use telescope_shared::items::*;
        use telescope_shared::seasons::{MoonMode, NightConfig, NightPreset};
        let night = NightConfig::for_preset(NightPreset::Autumn, MoonMode::NewMoon);
        let sites = [SiteId::BackyardPatio, SiteId::MountainObservatory];
        let mut last = [0.; 2];
        for (optic, range) in [
            (Optic::Eye, 5.5..=6.5),
            (Optic::Binoculars, 9.5..=10.5),
            (Optic::Larkspur9Barlow, 11.8..=12.4),
            (eyepiece(PART_BURROW_127, PART_EYEPIECE_9, false), 12.8..=13.4),
            (Optic::Plossl9, 13.8..=14.5),
        ] {
            let field = Field::new(view(Quat::NONE, optic).eye, optic, 0.);
            let limits = sites.map(|site| {
                let limit = |adapt| field.limit(&SkyState::at_site(0., 0., adapt, night, site));
                assert!(limit(1.) > limit(0.4));
                limit(1.)
            });
            println!("{optic:?} Bortle 4 / 1 {limits:?}");
            assert!(limits[0] < limits[1]);
            for i in 0..2 {
                assert!(range.contains(&limits[i]) && limits[i] > last[i]);
            }
            last = limits;
        }
        let sky = SkyState::at_site(0., 0., 1., night, sites[0]);
        let limits = [
            PART_EYEPIECE_40,
            PART_EYEPIECE_32,
            PART_EYEPIECE_20,
            PART_EYEPIECE_13,
            PART_EYEPIECE_9,
            PART_EYEPIECE_6,
            PART_EYEPIECE_6,
        ]
        .into_iter()
        .enumerate()
        .map(|(i, kind)| {
            let optic = eyepiece(PART_BIG_TUB_8, kind, i == 6);
            Field::new(view(Quat::NONE, optic).eye, optic, 0.).limit(&sky)
        })
        .collect::<Vec<_>>();
        assert!(limits.array_windows().all(|[a, b]| b > a), "{limits:?}");
    }

    #[test]
    fn angular_psf_and_double_star_valleys_follow_seeing() {
        use telescope_shared::items::*;
        let pairs = double_stars();
        let separation = |a: Vec3, b: Vec3| a.distance(b) / ARCSEC;
        for (i, expected) in [34.3, 2.3, 2.4, 14.4, 5.5, 31.8, 9.4, 13.4, 19.3, 2.9].into_iter().enumerate() {
            let a = pairs[2 * i];
            let b = pairs[2 * i + 1];
            assert!((separation(a.eq, b.eq) - expected).abs() < 0.03);
        }
        assert!((separation(pairs[2].eq, pairs[4].eq) - 208.).abs() < 0.5);
        let catalogue = load();
        let alcor = catalogue
            .bright
            .iter()
            .find(|star| separation(star.eq, equatorial(201.306_18 * DEG, 54.987_946 * DEG)) < 1.)
            .unwrap();
        assert!((separation(pairs[6].eq, alcor.eq) / 60. - 11.8).abs() < 0.05);
        for optic in [Optic::Binoculars, Optic::Finder, Optic::Plossl9] {
            for &[a, b] in pairs.as_chunks::<2>().0 {
                let field = Field::new(view(Quat::facing(a.eq, Vec3::Z), optic).eye, optic, 0.);
                let mut components = Vec::new();
                catalogue.candidates(&field, 9., |s| {
                    if separation(s.eq, a.eq).min(separation(s.eq, b.eq)) < 4. {
                        components.push(s.eq);
                    }
                });
                assert_eq!(components, [a.eq, b.eq]);
            }
        }
        let [a, b, c, d, _, _] = trapezium().map(|s| s.eq);
        for (u, v, expected) in
            [(a, b, 8.8), (a, c, 12.8), (a, d, 21.4), (b, c, 16.74), (b, d, 19.39), (c, d, 13.15)]
        {
            assert!((separation(u, v) - expected).abs() < 0.04);
        }
        let low = eyepiece(PART_MERIDIAN_8, PART_EYEPIECE_40, false);
        for pair in [&pairs[2..4], &pairs[4..6]] {
            let valley = |optic, seeing_arcsec| {
                let mut scene = view(Quat::facing(pair[0].eq, Vec3::Z), optic);
                let field = Field::with_params(
                    scene.eye,
                    optic,
                    SkyRenderParams { seeing_arcsec, ..Default::default() },
                );
                for &star in pair {
                    field.star(&mut scene, star, star.eq, 14. - star.magnitude, 0.);
                }
                let at = |i: usize| pair[i].eq * STAR_DISTANCE;
                let y = |p| profile(&scene.puffs, p);
                y(at(0).blend(at(1), 0.5)) / y(at(0)).min(y(at(1)))
            };
            assert!(valley(low, 0.7) > 1.);
            for optic in [Optic::Plossl9, Optic::Plossl9Barlow] {
                assert!(valley(optic, 0.7) < 0.55);
                assert!(valley(optic, 1.2) < 0.8);
                assert!(valley(optic, 3.4) > 1.);
            }
        }
    }

    #[test]
    fn diffraction_and_seeing_convolve_in_angle_at_every_power() {
        for seeing_arcsec in [0., 0.7, 1.2, 3.4] {
            let mut previous = 0.;
            for optic in zoom_series() {
                let field = Field::with_params(
                    view(Quat::NONE, optic).eye,
                    optic,
                    SkyRenderParams { seeing_arcsec, ..Default::default() },
                );
                let diameter = 2.44 * 550e-6 / optic.aperture_mm();
                assert!((field.airy_diameter() / diameter - 1.).abs() < 1e-5);
                let pixel = 2. * field.slope / HEIGHT;
                let core = field.point(field.forward * STAR_DISTANCE, 0.2, 12., 2.);
                let width = 2. * core.size / (pixel * STAR_DISTANCE);
                let sampling = if optic.power() < 45. { 1.4 + 0.65 * 2. / 2.2 } else { 1.75 };
                let fwhm = (width * width - sampling * sampling).sqrt() / 10_f32.sqrt();
                let expected = (1.028 * 550e-6 / optic.aperture_mm()).hypot(seeing_arcsec * ARCSEC) / pixel;
                assert!((fwhm - expected).abs() < 0.001);
                if optic.aperture_mm() == 203. {
                    assert!(fwhm > previous);
                    previous = fwhm;
                }
            }
        }
    }

    #[test]
    fn companion_nuclei_follow_j2000_at_high_power() {
        let catalogue = deep_catalogue();
        let optic = zoom_series()[5];
        for (name, ra, dec, hour) in [
            ("M32", 10.674_29, 40.865_28, 4.),
            ("M110", 10.092, 41.685_31, 4.),
            ("NGC5195", 202.498_29, 47.266_14, -5.),
            ("M43", 83.880_75, -5.267_472, 8.),
        ] {
            let mut sky = SkyState::at(hour * 3600., 0., 1.);
            sky.sun = -Vec3::Y;
            sky.moon = -Vec3::Y;
            sky.night = night_light(-90. * DEG, -90. * DEG, 0., 0.);
            let dir = sky.to_world(equatorial(ra * DEG, dec * DEG));
            let mut scene = view(Quat::facing(dir, Vec3::Y), optic);
            let field = Field::new(scene.eye, optic, 0.);
            catalogue.deep_sky(&mut scene, &sky, &field, field.limit(&sky));
            let at = dir * DEEP_DISTANCE;
            assert!(
                scene.puffs.iter().any(|p| p.at.distance(at) < ARCSEC * DEEP_DISTANCE && p.glow > 0.),
                "{name}"
            );
            assert!(
                profile(&scene.puffs, at)
                    > profile(&scene.puffs, at + field.right * (DEEP_DISTANCE * ARCMIN)),
                "{name}"
            );
        }
    }

    #[test]
    fn diffuse_halo_and_sky_share_the_exit_pupil_law() {
        use telescope_shared::items::*;
        let catalogue = deep_catalogue();
        for (name, hours, halo_radius) in [("M31", 4., 32.01), ("M42", 8., 8.)] {
            let mut sky = SkyState::at(hours * 3600., 0., 1.);
            sky.moon = -Vec3::Y;
            sky.night = night_light(-90. * DEG, -90. * DEG, 0., 0.);
            let dir = sky.to_world(object_data(name).eq);
            let samples = [(PART_EYEPIECE_40, false), (PART_EYEPIECE_13, false), (PART_EYEPIECE_6, true)]
                .map(|(ep, barlow)| {
                    let optic = eyepiece(PART_BIG_TUB_8, ep, barlow);
                    let mut scene = view(Quat::facing(dir, Vec3::Y), optic);
                    scene.sky.strength = 1.;
                    let field = Field::new(scene.eye, optic, 0.);
                    catalogue.background(&mut scene, &sky, &field);
                    catalogue.deep_sky(&mut scene, &sky, &field, field.limit(&sky));
                    let halo = scene
                        .puffs
                        .iter()
                        .filter(|p| (p.size / (DEEP_DISTANCE * ARCMIN) - halo_radius).abs() < 0.1)
                        .map(|p| p.glow)
                        .fold(0., f32::max);
                    assert!(halo > 0., "{name} {optic:?}");
                    (halo, scene.sky.strength, optic.aperture_mm() / optic.power())
                });
            for [a, b] in samples.array_windows() {
                let ratio = b.2 / a.2;
                assert!(a.0 > b.0 && a.1 > b.1);
                assert!((b.0 / a.0 - ratio * ratio).abs() < 1e-5);
                assert!((b.1 / a.1 - ratio * ratio).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn default_yard_compact_profiles_survive_9mm_barlow_and_dim_with_pupil() {
        use telescope_shared::{astro_cam::SiteId, house_state::HouseLights, items::*, seasons::NightConfig};
        let lights = HouseLights::default();
        let sky = SkyState::at_site(
            0.,
            lights.stray_lamps(true),
            lights.adapt,
            NightConfig::default(),
            SiteId::BackyardPatio,
        );
        let catalogue = deep_catalogue();
        for name in ["M31", "M27", "M57"] {
            let dir = sky.to_world(object_data(name).eq);
            let north = sky.axes[2].along_plane(dir).direction().unwrap();
            let east = north.cross(dir);
            for tube in [PART_BIG_TUB_8, PART_LARKSPUR_80, PART_BURROW_127, PART_MERIDIAN_8] {
                let values = [
                    (PART_EYEPIECE_32, false),
                    (PART_EYEPIECE_32, true),
                    (PART_EYEPIECE_9, false),
                    (PART_EYEPIECE_9, true),
                ]
                .map(|(ep, barlow)| {
                    let optic = eyepiece(tube, ep, barlow);
                    let mut scene = view(Quat::facing(dir, Vec3::Y), optic);
                    let field = Field::new(scene.eye, optic, 0.);
                    catalogue.deep_sky(&mut scene, &sky, &field, field.limit(&sky));
                    let sample = |offset| profile(&scene.puffs, (dir + offset * ARCSEC) * DEEP_DISTANCE);
                    match name {
                        "M27" => sample((north * 0.97 + east * 0.24) * 111.),
                        "M57" => (0..64)
                            .map(|i| {
                                let (s, c) = sin_cos(TAU * i as f32 / 64.);
                                sample((north * c + east * s) * 23.)
                            })
                            .fold(0., f32::max),
                        _ => sample(Vec3::ZERO),
                    }
                });
                println!("yard {name} tube {tube} profile {values:?}");
                assert!(values.windows(2).all(|y| y[0] > y[1]));
                assert!(values[3] > 0.0033);
            }
        }
    }

    #[test]
    fn compact_emission_dims_but_survives_at_400x_on_the_summit() {
        use telescope_shared::astro_cam::SiteId;
        use telescope_shared::items::*;
        use telescope_shared::seasons::{MoonMode, NightConfig, NightPreset};

        let catalogue = deep_catalogue();
        let optics = [
            eyepiece(PART_BIG_TUB_8, PART_EYEPIECE_40, false),
            eyepiece(PART_BIG_TUB_8, PART_EYEPIECE_13, false),
            Optic::Plossl9,
            Optic::Plossl9Barlow,
            eyepiece(PART_BIG_TUB_8, PART_EYEPIECE_6, true),
        ];
        let night = NightConfig::for_preset(NightPreset::Autumn, MoonMode::NewMoon);
        for (name, hours) in [("M31", 4.), ("M32", 4.), ("M110", 4.), ("M42", 8.), ("M57", 0.), ("M27", 0.)] {
            let sky = SkyState::at_site(hours * 3600., 0., 1., night, SiteId::MountainObservatory);
            assert!((sky.night.sqm - 21.99).abs() < 0.02, "{name} {}", sky.night.sqm);
            let dir = sky.to_world(object_data(name).eq);
            let north = sky.axes[2].along_plane(dir).direction().unwrap();
            let east = north.cross(dir);
            let samples = optics.map(|optic| {
                let mut scene = view(Quat::facing(dir, Vec3::Y), optic);
                let field = Field::new(scene.eye, optic, 0.);
                catalogue.deep_sky(&mut scene, &sky, &field, field.limit(&sky));
                // Require the angular profiles alone to carry the core, excluding
                // both the survey plate and stars such as the central dwarf.
                let sample = |offset| profile(&scene.puffs, (dir + offset * ARCSEC) * DEEP_DISTANCE);
                // Test opposite halves of the shell, both lobes, or the
                // nucleus and inner glow 30″ away from it.
                match name {
                    "M57" => [-1., 1.].map(|side| {
                        (0..32)
                            .map(|i| {
                                let (s, c) = sin_cos(TAU * i as f32 / 64.);
                                sample((north * c + east * s) * (23. * side))
                            })
                            .fold(0., f32::max)
                    }),
                    "M27" => [-1., 1.].map(|side| sample((north * 0.97 + east * 0.24) * (111. * side))),
                    _ => [sample(Vec3::ZERO), sample(north * 30.)],
                }
            });
            println!("{name} 30× through 400× linear luminance {samples:?}");
            for [a, b] in samples.array_windows() {
                assert!(a[0] > b[0] && a[1] > b[1], "{name} {samples:?}");
            }
            // At unit eyepiece exposure, finish.wgsl's as_seen clips below
            // 0.0033. These linear bands give about 28–90 and 18–55 sRGB
            // levels respectively for the nucleus/ring and the two lobes.
            let visible = match name {
                "M31" | "M57" => 0.045..=0.18,
                "M27" => 0.030..=0.093,
                _ => 0.018..=0.18,
            };
            let [peak, other] = samples[4];
            assert!(visible.contains(&peak), "{name} {samples:?}");
            if matches!(name, "M57" | "M27") {
                assert!(visible.contains(&other), "{name} {samples:?}");
            } else {
                assert!(other > 0.008 && other < peak, "{name} {samples:?}");
            }
        }
    }

    #[test]
    fn plates_give_way_to_angular_structure_and_gaia_members() {
        let catalogue = deep_catalogue();
        for optic in zoom_series() {
            let mut sky = SkyState::epoch();
            sky.moon = -Vec3::Y;
            sky.night = night_light(-90. * DEG, -90. * DEG, 0., 0.);
            for name in
                ["M31", "M33", "M51", "M81", "M82", "M42", "M43", "M57", "M27", "NGC6960", "NGC6992", "M11"]
            {
                let target = catalogue.atlas.iter().find(|d| d.name == name).unwrap();
                let mut sky = (0..24)
                    .map(|h| SkyState::at(f64::from(h) * 3600., 0., 1.))
                    .max_by(|a, b| a.to_world(target.eq).y.total_cmp(&b.to_world(target.eq).y))
                    .unwrap();
                sky.moon = -Vec3::Y;
                sky.night = night_light(-90. * DEG, -90. * DEG, 0., 0.);
                let dir = sky.to_world(target.eq);
                let mut scene = view(Quat::facing(dir, Vec3::Y), optic);
                let field = Field::new(scene.eye, optic, 0.);
                catalogue.deep_sky(&mut scene, &sky, &field, field.limit(&sky));
                let body = scene.bodies.iter().find(|b| b.id == named(name, 0));
                if optic.power() >= 400. && matches!(name, "M31" | "M42" | "NGC6960" | "NGC6992" | "M11") {
                    assert!(body.is_none(), "{name} {optic:?}");
                }
                assert!(body.is_some() || scene.puffs.iter().any(|p| p.glow > 0.), "{name} {optic:?}");
                if name == "M57" {
                    assert!(body.is_some());
                }
            }
            for (name, ra, dec) in [
                ("M45", 56.75, 24.117),
                ("NGC869", NGC869.0, NGC869.1),
                ("NGC884", 35.634, 57.144),
                ("M35", 92.271, 24.339),
                ("M37", 88.076, 32.553),
                ("M44", 130.093, 19.672),
                ("M11", 282.775, -6.27),
            ] {
                let centre = equatorial(ra * DEG, dec * DEG);
                let field = Field::new(view(Quat::facing(centre, Vec3::Z), optic).eye, optic, 0.);
                let patch = catalogue.gaia.iter().find(|g| g.centre.distance(centre) < g.radius).unwrap();
                let limit = field.limit(&sky);
                let mut stars = Vec::new();
                catalogue.candidates(&field, limit, |s| {
                    if field.contains(s.eq, 0.) {
                        stars.push(s.eq)
                    }
                });
                let expected: Vec<_> = patch.stars(limit).filter(|s| field.contains(s.eq, 0.)).collect();
                assert!(expected.iter().all(|s| stars.contains(&s.eq)), "{name} {optic:?}");
                if name == "NGC869" && optic.power() == 400. {
                    let core = expected.iter().filter(|s| s.eq.distance(centre) < ARCMIN).count();
                    println!("NGC 869 at 400×: {core} Gaia stars in the central arcminute");
                    assert!(core >= 5, "h Persei has only {core} stars within 1′ of the pointing");
                }
                if optic.power() <= 133.4 {
                    assert!(expected.iter().any(|s| s.magnitude > 12.2), "{name} {optic:?}");
                }
            }
        }
    }

    fn single_star(
        optic: Optic,
        params: SkyRenderParams,
        altitude: f32,
        magnitude: f32,
        bv: f32,
        elapsed: f64,
    ) -> Vec<Puff> {
        let tube = pointing(0., altitude * DEG);
        let mut scene = view(tube, optic);
        let field = Field::with_params(scene.eye, optic, params);
        let star = Star { eq: -Vec3::Z, magnitude, bv, companion_arcsec: None };
        field.star(&mut scene, star, tube.forward(), 12. - magnitude, elapsed);
        scene.puffs
    }

    #[test]
    fn spider_and_secondary_spectrum_follow_the_tube_and_mask() {
        let clear = SkyRenderParams::default();
        let mirror = SkyRenderParams { optic_design: OPTIC_NEWTONIAN, ..clear };
        let lens = SkyRenderParams { optic_design: OPTIC_ACHROMAT, ..clear };
        let draw = |params, mag, bv| single_star(Optic::Plossl, params, 65., mag, bv, 0.);
        assert_eq!(clear.optic_design, 0);
        assert_eq!(draw(clear, 0., 0.).len(), 1);
        assert_eq!(draw(mirror, 2.2, 0.).len(), 1);
        assert_eq!(draw(lens, 1.8, 0.).len(), 1);
        for optic in [Optic::Eye, Optic::Finder] {
            for params in [lens, mirror] {
                assert_eq!(single_star(optic, params, 12., 0., 0., 0.).len(), 1);
            }
        }
        let masked = SkyRenderParams { bahtinov_error_mm: Some(0.), ..mirror };
        assert_eq!(draw(masked, 0., 0.).iter().filter(|p| p.kind == PuffKind::Spark).count(), 3);
        let mirror_image = draw(mirror, 0., 0.);
        let (core, rays) = mirror_image.split_first().unwrap();
        assert_eq!(rays.len(), 4);
        let dim = draw(mirror, 2., 0.);
        for (i, ray) in rays.iter().enumerate() {
            assert_eq!(ray.kind, PuffKind::Spark);
            let axis = ray.way.direction().unwrap();
            assert!(axis.dot(rays[(i + 1) % 4].way.direction().unwrap()).abs() < 1e-6);
            assert!(axis.dot(rays[(i + 2) % 4].way.direction().unwrap()) < -0.99999);
            assert!((ray.at - core.at).dot(axis) > 0.);
            assert!(ray.glow > dim[1].glow && ray.way.length() > dim[1].way.length());
        }
        let angle = acos(rays[0].way.direction().unwrap().dot(-Vec3::X)) / DEG;
        assert!((angle - 12.).abs() < 0.001);
        let lens_image = draw(lens, 0., 0.);
        let [core, halo] = lens_image.as_slice() else { panic!("expected a core and violet halo") };
        assert_eq!(halo.kind, PuffKind::Point);
        assert_eq!(halo.color, Vec3::new(0.48, 0.24, 1.));
        assert_eq!(halo.at, core.at);
        assert_eq!(halo.size / core.size, 2.);
        assert!(halo.glow < core.glow * 0.1 && halo.glow > 0.);
        assert!((halo.alpha - 0.28).abs() < 1e-6);
        assert!(draw(lens, 1., 0.)[1].alpha < halo.alpha);
        assert!((draw(lens, 0., 1.)[1].alpha / halo.alpha - 0.65).abs() < 1e-6);
        println!(
            "{} spider rays at {angle}°, halo radius {}×, alpha {}",
            rays.len(),
            halo.size / core.size,
            halo.alpha
        );
    }

    fn load_solar_system(catalogue: &Catalogue) {
        let mut moon = Vec::new();
        flate2::read::GzDecoder::new(&include_bytes!("../assets/moon.pack")[..])
            .read_to_end(&mut moon)
            .unwrap();
        catalogue.moon.more(&moon).unwrap();
        catalogue.sky.more(&pack_bytes()).unwrap();
        let mut card = NoCard::default();
        while catalogue.moon.take_one(&mut card).unwrap() {}
        while catalogue.sky.take_one(&mut card).unwrap() {}
    }

    #[test]
    fn mars_softens_with_seeing_and_power_while_the_half_moon_stays_crisp() {
        use telescope_shared::items::{PART_BURROW_127, PART_EYEPIECE_6, PART_MERIDIAN_8};

        let catalogue = load();
        load_solar_system(&catalogue);
        let mut sky = SkyState::epoch();
        sky.phase = 0.5;
        let blur_px = |dir, name, optic: Optic, seeing_arcsec| {
            let mut scene = view(Quat::facing(dir, Vec3::Y), optic);
            let params = SkyRenderParams { seeing_arcsec, ..Default::default() };
            catalogue.draw_extended(&mut scene, optic, &sky, 0., false, params);
            assert!(scene.bodies.iter().any(|body| body.id == named(name, 0)));
            scene.look.blur * HEIGHT
        };
        let barlow = |tube_kind| Optic::Custom {
            tube_kind,
            eyepiece_kind: PART_EYEPIECE_6,
            barlow: true,
            diagonal: false,
        };
        let mars = sky.body(3).0;
        let conditions = [0.7, 1.2, 1.6, 2.1, 3.4];
        let mut previous = [0.; 5];
        for optic in [Optic::Plossl9, Optic::Plossl9Barlow, barlow(PART_BURROW_127), barlow(PART_MERIDIAN_8)]
        {
            let radii = conditions.map(|seeing| blur_px(mars, "mars", optic, seeing));
            println!("Mars {:.1}× blur radii {radii:.3?} px", optic.power());
            assert!(radii.windows(2).all(|pair| pair[0] < pair[1]));
            assert!(radii.iter().zip(previous).all(|(&new, old)| new > old));
            if optic == Optic::Plossl9Barlow {
                assert!(radii[1] > 0.7 && radii[2] < 2. && radii[4] > 2.5);
                // No stock 4.5 mm eyepiece. Project the same 203 mm tube
                // at twice the 9 mm Barlow power as well as testing real trains.
                let power = 2. * optic.power();
                let pixels = HEIGHT * ARCSEC * power / (2. * tan(31. * DEG));
                let high = conditions.map(|s| disc_blur_arcsec(power, optic.aperture_mm(), s) * pixels);
                println!("Mars {power:.1}× projected blur radii {high:.3?} px");
                assert!(high.windows(2).all(|pair| pair[0] < pair[1]));
                assert!(high.iter().zip(radii).all(|(&new, old)| new > old));
            }
            previous = radii;
        }
        assert_eq!(blur_px(mars, "mars", Optic::PlosslBarlow, 3.4), 0.);
        assert!(
            blur_px(mars, "mars", Optic::Larkspur9Barlow, 0.) > blur_px(mars, "mars", Optic::Plossl9, 0.)
        );
        for seeing in [0.7, 1.2] {
            let radius = blur_px(sky.moon, "lunar disc", Optic::Plossl9, seeing);
            println!("Half Moon 133× at {seeing}″ blur radius {radius:.3} px");
            assert!(radius <= 0.15);
        }
        assert!(blur_px(sky.moon, "lunar disc", Optic::Plossl9Barlow, 3.4) > 2.5);
    }

    #[test]
    fn resolved_discs_shimmer_together_with_their_limbs_and_scatter_light_in_dew() {
        use telescope_shared::items::PART_MERIDIAN_8;

        fn body<'a>(scene: &'a Scene, name: &str) -> &'a Body {
            scene.bodies.iter().find(|b| b.id == named(name, 0)).unwrap()
        }

        let catalogue = load();
        load_solar_system(&catalogue);
        let sky = SkyState::epoch();
        let draw = |dir, optic: Optic, seeing_arcsec, dew_haze, elapsed| {
            let mut scene = view(Quat::facing(dir, Vec3::Y), optic);
            let params = SkyRenderParams { seeing_arcsec, dew_haze, ..Default::default() };
            let field = Field::with_params(scene.eye, optic, params);
            catalogue.bodies(&mut scene, &sky, &field, 15., elapsed);
            scene
        };
        let optic = Optic::Camera { tube_kind: PART_MERIDIAN_8, barlow: true };
        let saturn = sky.body(5).0;
        let frame = |time| draw(saturn, optic, 3.4, 0., time);
        let first = frame(0.);
        let second = frame(0.3);
        let shifted = body(&second, "saturn").at;
        assert_eq!(shifted, body(&frame(0.3), "saturn").at);
        assert_eq!(shifted, body(&second, "rings").at);
        let movement = shifted.distance(body(&first, "saturn").at) / (BODY_DISTANCE * ARCSEC);
        assert!(movement > 0.1 && movement <= 0.28 * 3.4);
        assert!(first.look.blur * HEIGHT > 2.);
        let calm = draw(saturn, optic, 0.7, 0., 0.3);
        assert!(body(&calm, "saturn").at.distance(saturn * BODY_DISTANCE) < 0.08 * BODY_DISTANCE * ARCSEC);

        for (dir, name) in [(sky.moon, "lunar disc"), (sky.body(4).0, "jupiter")] {
            let clear = draw(dir, optic, 2.1, 0., 0.3);
            let damp = draw(dir, optic, 2.1, 1., 0.3);
            let disc = body(&damp, name);
            let dry = body(&clear, name).glow;
            assert!(disc.glow < dry && disc.glow > 0.8 * dry);
            assert!(damp.puffs.iter().any(|p| {
                p.size > disc.scale.x
                    && p.at.length() < BODY_DISTANCE
                    && p.glow > 0.
                    && p.at.direction_or(dir).distance(dir) < disc.scale.x / BODY_DISTANCE
            }));
            assert!(disc.at.distance(dir * BODY_DISTANCE) > 0.);
        }
        // The Moon can be loaded while outside the field. Leave unrelated views alone.
        let empty = draw(pointing(0., 80. * DEG).forward(), optic, 3.4, 1., 0.);
        assert_eq!(empty.look.blur, 0.);
        assert!(empty.puffs.is_empty());
    }

    #[test]
    fn small_globes_keep_a_faint_prismatic_rim_at_low_altitude() {
        let catalogue = load();
        load_solar_system(&catalogue);
        let optic = Optic::Plossl9Barlow;
        for (name, index, elapsed) in [("mars", 3, 83040.), ("saturn", 5, 4800.)] {
            let sky = SkyState::at(elapsed, 0., 1.);
            let dir = sky.body(index).0;
            assert!((16.0..19.0).contains(&(angles(dir).1 / DEG)));
            let mut scene = view(Quat::facing(dir, Vec3::Y), optic);
            let params = SkyRenderParams { seeing_arcsec: 1.6, ..Default::default() };
            let field = Field::with_params(scene.eye, optic, params);
            catalogue.bodies(&mut scene, &sky, &field, field.limit(&sky), elapsed);
            let disc = scene.bodies.iter().find(|b| b.id == named(name, 0)).unwrap();
            for (color, sign) in [(RED, -1.), (BLUE, 1.)] {
                let rim = scene
                    .puffs
                    .iter()
                    .filter(|p| p.color == color)
                    .max_by(|a, b| a.glow.total_cmp(&b.glow))
                    .unwrap();
                let fraction = rim.glow / disc.glow;
                assert!((0.01..0.04).contains(&fraction), "{name} rim {fraction}");
                let delta = rim.at - disc.at;
                assert!(delta.y * sign > 0.7 * disc.scale.x);
                assert!(delta.length() < 1.15 * disc.scale.x);
            }
        }
    }

    #[test]
    fn resolved_planets_lose_spider_rays_but_keep_the_sunlit_limb_and_lens_fringes() {
        let catalogue = load();
        load_solar_system(&catalogue);
        let draw = |sky: &SkyState, dir, optic, optic_design| {
            let mut scene = view(Quat::facing(dir, Vec3::Y), optic);
            let params = SkyRenderParams { optic_design, ..Default::default() };
            let field = Field::with_params(scene.eye, optic, params);
            catalogue.bodies(&mut scene, sky, &field, optic.limit(&sky.night), 0.);
            scene
        };
        let mirror_params = SkyRenderParams { optic_design: OPTIC_NEWTONIAN, ..Default::default() };
        // Sirius, Vega and Alcyone, using the catalogue magnitudes.
        for (ra, dec) in [(101.287, -16.716), (279.235, 38.784), (56.871, 24.105)] {
            let eq = equatorial(ra * DEG, dec * DEG);
            let star = catalogue.bright.iter().find(|s| s.eq.distance(eq) < 3. * ARCSEC).unwrap();
            let image = single_star(Optic::Plossl9, mirror_params, 65., star.magnitude, star.bv, 0.);
            assert_eq!(image.iter().filter(|p| p.kind == PuffKind::Spark && p.glow > 0.).count(), 4);
            let mut wide = view(pointing(0., 65. * DEG), Optic::Plossl);
            let field = Field::with_params(wide.eye, Optic::Plossl, mirror_params);
            let limit = field.optic.limit(&night_light(-30. * DEG, -30. * DEG, 0., 0.));
            field.star(&mut wide, *star, field.forward, limit - star.magnitude, 0.);
            assert_eq!(wide.puffs.iter().filter(|p| p.kind == PuffKind::Spark && p.glow > 0.).count(), 4);
        }
        for index in 2..=4 {
            let sky = SkyState::at(if index == 2 { 10. * 3600. } else { 0. }, 0., 1.);
            let dir = sky.body(index).0;
            let mirror = draw(&sky, dir, Optic::Plossl9, OPTIC_NEWTONIAN);
            let lens = draw(&sky, dir, Optic::Larkspur9Barlow, OPTIC_ACHROMAT).puffs;
            let name = ["venus", "mars", "jupiter"][index - 2];
            let disc = mirror.bodies.iter().find(|b| b.id == named(name, 0)).unwrap();
            assert_eq!(disc.scale.x, BODY_DISTANCE * tan(sky.body_radius(index)));
            assert!(mirror.puffs.iter().all(|p| p.kind != PuffKind::Spark && p.color != VIOLET));
            if index == 2 {
                assert!(disc.glow > 0. && disc.glow < 1.2 && !mirror.puffs.is_empty());
                for p in &mirror.puffs {
                    assert!((p.at - disc.at).dot(disc.turn.up()) > 0.);
                    assert!(p.glow <= 0.05 * disc.glow);
                }
            }
            assert!(lens.iter().all(|p| p.kind != PuffKind::Spark));
            let violet: Vec<_> = lens.iter().filter(|p| p.color == VIOLET).collect();
            assert!(!violet.is_empty());
            let radius = BODY_DISTANCE * tan(sky.body_radius(index));
            for p in &violet {
                let r = p.at.distance(dir * BODY_DISTANCE);
                assert!(r >= 0.9 * radius && r <= 1.01 * radius && p.glow > 0.);
            }
            if index == 4 {
                for (color, sign) in [(RED, -1.), (BLUE, 1.)] {
                    assert!(
                        lens.iter()
                            .any(|p| p.color == color
                                && (p.at.y - dir.y * BODY_DISTANCE) * sign > 0.8 * radius)
                    );
                }
            }
            println!("{} violet sample(s) on {}", violet.len(), ["Venus", "Mars", "Jupiter"][index - 2]);
        }
        let sky = SkyState::epoch();
        let moon = draw(&sky, sky.moon, Optic::Larkspur32, OPTIC_ACHROMAT).puffs;
        let lit: Vec<_> = moon.iter().filter(|p| p.color == VIOLET).collect();
        assert!(!lit.is_empty());
        for p in &lit {
            let radial = p.at - sky.moon * BODY_DISTANCE;
            assert!((radial.length() / BODY_DISTANCE - tan(sky.radius(0))).abs() < 1e-6);
            assert!(radial.dot(sky.sun) > 0. && p.glow > 0.);
        }
        println!("{} violet points along the sunlit lunar limb", lit.len());
        let mirror = draw(&sky, sky.moon, Optic::Plossl, OPTIC_NEWTONIAN).puffs;
        assert!(mirror.iter().all(|p| p.color != VIOLET && p.kind != PuffKind::Spark));
    }

    #[test]
    fn atmospheric_split_tracks_zenith_even_in_an_inverted_view() {
        for (optic, optic_design) in
            [(Optic::Plossl9, OPTIC_NEWTONIAN), (Optic::Larkspur9Barlow, OPTIC_ACHROMAT)]
        {
            let params = SkyRenderParams { optic_design, ..Default::default() };
            let draw = |alt| single_star(optic, params, alt, 1., 0., 0.);
            let low = draw(12.);
            let core = low[0];
            let red = low.iter().find(|p| p.color == RED).unwrap();
            let blue = low.iter().find(|p| p.color == BLUE).unwrap();
            assert!(red.color.x > red.color.z && blue.color.z > blue.color.x);
            let (s, c) = sin_cos(12. * DEG);
            let up = Vec3::new(0., c, s);
            for (fringe, sign) in [(red, -1.), (blue, 1.)] {
                let delta = fringe.at - core.at;
                assert!(delta.direction().unwrap().dot(up) * sign > 0.999);
                assert!(fringe.glow > 0. && fringe.glow < core.glow * 0.1);
            }
            let arc = ARCSEC * STAR_DISTANCE;
            let split = (blue.at - red.at).dot(up) / arc;
            let raw = 1.3 / tan(12. * DEG);
            assert!((split - raw / 1_f32.hypot(raw * arc / core.size)).abs() < 0.01);
            assert!(split < core.size / arc);
            assert!(draw(27.).iter().any(|p| p.color == RED && p.glow < red.glow));
            for alt in [28.1, 65.] {
                assert!(draw(alt).iter().all(|p| p.color != RED && p.color != BLUE));
            }
            let faint = single_star(optic, params, 12., 2.5, 0., 0.);
            assert!(faint.iter().all(|p| p.color != RED && p.color != BLUE));
            println!("{optic:?} at 12°: {raw}″ unclamped, {split}″ between red and blue");
        }
        let params = SkyRenderParams { seeing_arcsec: 1., ..Default::default() };
        assert_eq!(single_star(Optic::Plossl, params, 12., 1., 0., 0.).len(), 1);
    }

    // Linear luminance from paint.wgsl's POINT_LIGHT, before exposure
    // and tone mapping. Sample in the common tangent plane at the star.
    fn peak_y(p: &Puff) -> f32 {
        let [r, g, b] = p.color.to_array().map(|v| powf(v, 2.2));
        p.glow * (0.2126 * r + 0.7152 * g + 0.0722 * b)
    }

    fn profile(image: &[Puff], at: Vec3) -> f32 {
        image
            .iter()
            .filter(|p| p.kind == PuffKind::Point)
            .map(|p| {
                let r = p.at.distance(at) / p.size;
                peak_y(p) * (powf(2., -10. * r * r) - 1. / 1024.).max(0.)
            })
            .sum()
    }

    #[test]
    fn magnitude_controls_footprint_and_integrated_light_in_every_optic() {
        let night = night_light(-30. * DEG, -30. * DEG, 0., 0.);
        for optic in [Optic::Eye, Optic::Finder, Optic::Plossl, Optic::Plossl9, Optic::Plossl9Barlow] {
            let mut scene = view(Quat::NONE, optic);
            let field = Field::new(scene.eye, optic, 0.);
            let px = 2. * STAR_DISTANCE * field.slope / HEIGHT;
            let at = field.forward * STAR_DISTANCE;
            if optic == Optic::Eye {
                for (mag, expected) in [(5., 1.5..2.2), (3., 3.4..5.), (2., 3.4..5.)] {
                    let spark = field.point(at, 0., mag, optic.limit(&night) - mag);
                    assert!(expected.contains(&(2. * spark.size / px)));
                }
            }
            let measurements = [0., 6., 10.].map(|magnitude| {
                scene.puffs.clear();
                let star = Star { eq: field.forward, magnitude, bv: 0., companion_arcsec: None };
                let stops = optic.limit(&night) - magnitude;
                if stops > -0.75 {
                    field.scatter(&mut scene, star, field.forward, stops);
                    field.star(&mut scene, star, field.forward, stops, 0.);
                }
                // Diameter above 0.015 linear Y and exact integral of each
                // truncated Gaussian over its disc, in design pixels.
                let width = (0..=480)
                    .find(|&i| profile(&scene.puffs, at + field.right * (i as f32 * 0.05 * px)) < 0.015)
                    .unwrap() as f32
                    * 0.1;
                let light: f32 = scene
                    .puffs
                    .iter()
                    .map(|p| {
                        let r = p.size / px;
                        peak_y(p)
                            * r
                            * r
                            * (TAU / 2.)
                            * (1023. / (10240. * std::f32::consts::LN_2) - 1. / 1024.)
                    })
                    .sum();
                let diameter = scene.puffs.last().map_or(0., |p| 2. * p.size / px);
                println!(
                    "{optic:?} mag {magnitude} core {diameter:.4} px width {width:.2} px integral {light:.6}"
                );
                (width, light)
            });
            for [a, b] in measurements.array_windows() {
                assert!(a.0 > 1.5 * b.0 && a.1 > 3. * b.1, "{optic:?} {measurements:?}");
            }
            for stops in [0., 1., 2.19, 2.99] {
                let point = field.point(at, 0., optic.limit(&night) - stops, stops);
                let measured = 2. * point.size / px;
                // Test the sampling footprint and conserved light with
                // the 550 nm Airy term removed in quadrature.
                let airy = if optic.is_eyepiece() {
                    1.028 * 0.00055 / optic.aperture_mm() * STAR_DISTANCE / px
                } else {
                    0.
                };
                let diameter = (measured * measured - 10. * airy * airy).sqrt();
                let light = point.glow * measured * measured / (diameter * diameter);
                if stops < 2.2 {
                    assert!((1.349..=2.051).contains(&diameter) && (0.099..=0.65).contains(&light));
                }
                if optic.power() >= 100. {
                    assert!((1.349..=1.951).contains(&diameter));
                }
            }
        }
    }

    #[test]
    fn close_doubles_scale_with_power_and_keep_their_catalogue_positions() {
        let catalogue = load();
        for (index, hours) in [(2, 0.), (4, 0.), (8, 9.)] {
            let sky = SkyState::at(hours * 3600., 0., 1.);
            let [a, b] = [&catalogue.doubles[index], &catalogue.doubles[index + 1]]
                .map(|star| sky.to_world(star.eq) * STAR_DISTANCE);
            for seeing_arcsec in [1., 3.] {
                let measure = |optic| {
                    let mut scene = view(Quat::facing(a, Vec3::Y), optic);
                    let params = SkyRenderParams {
                        optic_design: if optic.is_inverted() { OPTIC_NEWTONIAN } else { OPTIC_ACHROMAT },
                        seeing_arcsec,
                        ..Default::default()
                    };
                    catalogue.draw_extended(&mut scene, optic, &sky, hours * 3600., false, params);
                    let pixel = 2. * STAR_DISTANCE * tan(optic.fov() * 0.5) / HEIGHT;
                    let [left, right] = [a, b].map(|pos| {
                        scene
                            .puffs
                            .iter()
                            .filter(|p| p.at == pos)
                            .max_by(|p, q| p.glow.total_cmp(&q.glow))
                            .unwrap()
                    });
                    let gap = (right.at - left.at).along_plane(scene.eye.turn.forward()).length() / pixel;
                    let y = |pos| profile(&scene.puffs, pos);
                    let ratio = y(left.at.blend(right.at, 0.5)) / y(left.at).min(y(right.at));
                    println!(
                        "pair {index} {optic:?} seeing {seeing_arcsec} sky {:.4}″ image {gap:.5} px midpoint/dimmer {ratio:.6}",
                        a.distance(b) / (ARCSEC * STAR_DISTANCE)
                    );
                    if index == 8 {
                        assert!(gap > 2.45 && ratio < if seeing_arcsec == 1. { 0.02 } else { 0.6 });
                    } else if optic == Optic::Plossl {
                        assert!(gap < 0.4 && ratio > 0.95);
                        let other = sky.to_world(catalogue.doubles[6 - index].eq) * STAR_DISTANCE;
                        assert!(scene.puffs.iter().any(|p| p.at == other && p.glow > 1.));
                        assert!((32.5..33.5).contains(&(left.at.distance(other) / pixel)));
                    } else {
                        if optic == Optic::Plossl9Barlow {
                            assert!(gap > 2.45);
                        } else {
                            assert!((1.25..1.4).contains(&gap));
                        }
                        // Seeing is a FWHM. A 3″ disc fills the valley of
                        // a 2.3″ double even at 267×. At 1″, the smaller
                        // aperture leaves the two lobes barely touching.
                        if seeing_arcsec == 3. {
                            assert!(ratio > 1.);
                        } else if optic == Optic::Larkspur9Barlow {
                            assert!((0.65..1.1).contains(&ratio));
                        } else {
                            assert!((0.05..0.65).contains(&ratio));
                        }
                    }
                    gap
                };
                let high = measure(Optic::Plossl9Barlow);
                for optic in [Optic::Larkspur9Barlow, Optic::Plossl9] {
                    assert!((high / measure(optic) - 2.).abs() < 0.001);
                }
                if index != 8 {
                    assert!((high / measure(Optic::Plossl) - 2400. / 9. / 37.5).abs() < 0.001);
                }
            }
        }
    }

    #[test]
    fn sirius_and_vega_fall_off_monotonically_even_in_calm_seeing() {
        let catalogue = load();
        for (ra, dec, sky) in
            [(279.235, 38.784, SkyState::epoch()), (101.287, -16.716, SkyState::at(10. * 3600., 0., 1.))]
        {
            let star = catalogue
                .bright
                .iter()
                .find(|s| s.eq.distance(equatorial(ra * DEG, dec * DEG)) < 3. * ARCSEC)
                .unwrap();
            let dir = sky.to_world(star.eq);
            for optic in [Optic::Plossl9, Optic::Plossl9Barlow, Optic::Larkspur9Barlow] {
                for seeing_arcsec in [1., 3.] {
                    let mut scene = view(Quat::facing(dir, Vec3::Y), optic);
                    let params = SkyRenderParams {
                        optic_design: if optic.is_inverted() { OPTIC_NEWTONIAN } else { OPTIC_ACHROMAT },
                        seeing_arcsec,
                        ..Default::default()
                    };
                    catalogue.draw_extended(&mut scene, optic, &sky, 0., false, params);
                    let centre = dir * STAR_DISTANCE;
                    let pixel = 2. * STAR_DISTANCE * tan(optic.fov() * 0.5) / HEIGHT;
                    assert!(
                        scene
                            .puffs
                            .iter()
                            .filter(|p| p.at.distance(centre) < 5. * pixel)
                            .all(|p| p.kind == PuffKind::Spark || p.at == centre)
                    );
                    let core = scene
                        .puffs
                        .iter()
                        .filter(|p| p.at == centre)
                        .max_by(|a, b| a.glow.total_cmp(&b.glow))
                        .unwrap();
                    let fwhm = 0.632 * core.size / pixel;
                    let angular = (seeing_arcsec * seeing_arcsec
                        + (116.6 / optic.aperture_mm()) * (116.6 / optic.aperture_mm()))
                    .sqrt();
                    let blur = angular * STAR_DISTANCE * ARCSEC / pixel;
                    assert!(fwhm >= 0.995 * blur && fwhm <= blur.hypot(1.15));
                    for angle in [0., 9.] {
                        let (s, c) = sin_cos(angle * DEG);
                        let step = scene.eye.turn.turn(Vec3::new(c, s, 0.)) * pixel;
                        let y: [f32; 65] =
                            std::array::from_fn(|i| profile(&scene.puffs, centre + step * (i as f32 * 0.25)));
                        assert!(y.array_windows().all(|[a, b]| a > b));
                        assert!(y[24] > 0. && y[64] < 0.01 * y[0]);
                    }
                }
            }
        }
    }

    #[test]
    fn airy_ring_scales_with_aperture_and_shimmers_reproducibly() {
        for optic in [Optic::Plossl9Barlow, Optic::Larkspur9Barlow] {
            let draw = |seeing_arcsec, elapsed| {
                let params = SkyRenderParams { seeing_arcsec, ..Default::default() };
                let mut scene = view(Quat::NONE, optic);
                let field = Field::with_params(scene.eye, optic, params);
                let albireo = double_stars()[0];
                field.star(&mut scene, albireo, -Vec3::Z, 9., elapsed);
                scene.puffs
            };
            let calm = draw(1., 0.);
            let (core, ring) = calm.split_first().unwrap();
            assert_eq!(ring.len(), 20);
            let px = 2. * tan(optic.fov() * 0.5) / (HEIGHT * ARCSEC);
            let radius = 185. / optic.aperture_mm();
            assert!((1.0..1.4).contains(&(radius / px)));
            let mut sum = 0.;
            for (i, p) in ring.iter().enumerate() {
                assert_eq!(p.kind, PuffKind::Point);
                let measured = p.at.distance(core.at) / (STAR_DISTANCE * ARCSEC);
                assert!((measured - radius).abs() < 0.01);
                sum += measured;
                let chord = p.at.distance(ring[(i + 1) % ring.len()].at);
                assert!(chord > 0.5 * p.size && chord < 0.632 * p.size);
                assert!((0.0012..0.0019).contains(&(p.glow / core.glow)));
            }
            // The annular contribution still has a distinct maximum along
            // each lobe and across the seam, on the physical angular scale.
            for angle in [0., 9.] {
                let (s, c) = sin_cos(angle * DEG);
                let step = Vec3::new(c, s, 0.) * (radius * STAR_DISTANCE * ARCSEC);
                let y = |r| profile(ring, core.at + step * r);
                assert!(y(1.) > 3. * y(0.57) && y(1.) > 2. * y(1.43));
                assert!(y(1.) < 0.004 * peak_y(core));
            }
            let profile =
                |image: &[Puff]| image[1..].iter().map(|p| p.glow / image[0].glow).collect::<Vec<_>>();
            let calm = profile(&calm);
            assert_eq!(calm, profile(&draw(1., 0.)));
            assert_ne!(calm, profile(&draw(1., 0.1)));
            let contrast = |values: &[f32]| {
                values.iter().copied().fold(0., f32::max) / values.iter().copied().fold(1., f32::min)
            };
            let rough = profile(&draw(3., 0.));
            assert!(contrast(&calm) < 1.15 && contrast(&rough) > 3.);
            println!(
                "{optic:?} mean radius {:.5} px (target {radius}″), peak/trough calm {}, turbulent {}",
                sum / ring.len() as f32 / px,
                contrast(&calm),
                contrast(&rough)
            );
            let params = SkyRenderParams { seeing_arcsec: 1., ..Default::default() };
            let defocused = SkyRenderParams { defocus_arcsec: 2.5, ..params };
            let mut scene = view(Quat::NONE, optic);
            let field = Field::with_params(scene.eye, optic, defocused);
            field.star(&mut scene, double_stars()[0], -Vec3::Z, 9., 0.);
            assert_eq!(scene.puffs.len(), 1);
            assert_eq!(single_star(optic, defocused, 65., 1., 0., 0.).len(), 1);
            assert_eq!(single_star(optic, params, 65., 1., 0., 0.).len(), 1);
            assert_eq!(single_star(optic, params, 65., 2.8, 0., 0.).len(), 1);
        }
    }

    fn all(catalogue: &Catalogue) -> impl Iterator<Item = Star> {
        catalogue
            .bright
            .iter()
            .copied()
            .chain(catalogue.cells.iter().flat_map(|(&key, cell)| cell.stars(key, f32::INFINITY)))
    }

    #[test]
    fn indexed_views_match_a_full_scan_of_the_sky() {
        let catalogue = load();
        let key = |at: Vec3| at.to_array().map(f32::to_bits);
        let members = trapezium();
        let aliases = bright_aliases();
        let blended = |eq: Vec3| {
            members.iter().any(|s| s.eq.distance(eq) < 2. * ARCSEC)
                || catalogue.doubles.iter().any(|s| s.eq.distance(eq) < 4. * ARCSEC)
        };
        // Build the combined catalogue independently of the camera and field index.
        // Bit mask of views using each row, including components
        // blended by the eye but present in wide optical fields.
        const EYE: u8 = 1;
        const FINDER: u8 = 2;
        const SCOPE: u8 = 4;
        let base = all(&catalogue).enumerate().map(|(i, s)| {
            let covered = i >= catalogue.bright.len()
                && catalogue.gaia.iter().any(|g| g.centre.distance(s.eq) < g.radius);
            let old = i < catalogue.bright.len() && aliases.iter().any(|eq| eq.distance(s.eq) < ARCSEC);
            let views = if old || blended(s.eq) {
                EYE
            } else if covered {
                EYE | FINDER
            } else {
                EYE | FINDER | SCOPE
            };
            (s, views)
        });
        let gaia = catalogue
            .gaia
            .iter()
            .flat_map(|g| g.stars(f32::INFINITY))
            .filter(|s| !blended(s.eq))
            .map(|s| (s, SCOPE));
        let multiples =
            members.into_iter().chain(catalogue.doubles.iter().copied()).map(|s| (s, FINDER | SCOPE));
        let combined: Vec<_> = base.chain(gaia).chain(multiples).collect();
        for hours in [0., 1., 6.] {
            let sky = SkyState::at(hours * 3600., 0., 1.);
            // Refract every star first, without cell bounds or an equatorial
            // field cut. Keep only stars that clear the horizon and lunar disc.
            let limb = cos(sky.radius(0));
            let wash = (sky.night.moonlight * 2.).min(1.) * 2.2;
            let mut visible = Vec::new();
            for &(star, scope) in &combined {
                let dir = sky.to_world(star.eq);
                let dot = dir.dot(sky.moon);
                if dir.y > 0. && dot <= limb {
                    visible.push((
                        dir,
                        star.magnitude,
                        extinction(dir.y),
                        wash * exp(-4. * acos(dot.clamp(-1., 1.))),
                        STAR_DISTANCE,
                        scope,
                    ));
                }
            }
            // No meshes have arrived in this test. Planets must fall back to points.
            for index in 1..BODIES.len() {
                let (dir, mag) = sky.body(index);
                if dir.y > 0. && dir.dot(sky.moon) <= limb {
                    visible.push((dir, mag, extinction(dir.y), 0., BODY_DISTANCE, EYE | FINDER | SCOPE));
                }
            }
            for (dir, mag) in sky
                .galilean()
                .into_iter()
                .chain(saturn_moons(&sky, hours * 3600.).map(|(dir, mag, _)| (dir, mag)))
            {
                if dir.y > 0. {
                    visible.push((dir, mag, extinction(dir.y), 0., SATELLITE_DISTANCE, FINDER | SCOPE));
                }
            }
            for tube in [
                Quat::facing(sky.to_world(members[0].eq), Vec3::Y),
                Quat::facing(sky.to_world(catalogue.doubles[0].eq), Vec3::Y),
                Quat::facing(sky.body(4).0, Vec3::Y),
                Quat::facing(sky.body(5).0, Vec3::Y),
                Quat::facing(sky.moon, Vec3::Y),
                pointing(213.0 * DEG, 17.0 * DEG),
                pointing(359.98 * DEG, 89.95 * DEG),
                pointing(0.02 * DEG, 40.0 * DEG),
                pointing(90.0 * DEG, -4.0 * DEG),
                pointing(315. * DEG, 0.1 * DEG),
            ] {
                for optic in [Optic::Eye, Optic::Finder, Optic::Plossl, Optic::Plossl9] {
                    let mut scene = view(tube, optic);
                    let elapsed = hours * 3600.;
                    catalogue.draw_extended(&mut scene, optic, &sky, elapsed, false, Default::default());
                    let mut actual: Vec<_> = scene.puffs.iter().map(|p| key(p.at)).collect();
                    let mut expected = Vec::new();
                    let turn = scene.eye.turn;
                    let limit = optic.limit(&sky.night);
                    let slope = tan(optic.fov() / 2.) * 1.01;
                    let edge = cos(0.51 * optic.field());
                    let mask = match optic {
                        Optic::Eye => EYE,
                        Optic::Finder => FINDER,
                        _ => SCOPE,
                    };
                    for &(dir, mag, air, glare, distance, scope) in &visible {
                        if scope & mask == 0 {
                            continue;
                        }
                        if limit - mag - air - glare <= -0.75 {
                            continue;
                        }
                        let depth = turn.forward().dot(dir);
                        let inside = if optic == Optic::Eye {
                            let height = depth * slope;
                            dir.dot(turn.up()).abs() <= height && dir.dot(turn.right()).abs() <= 3.6 * height
                        } else {
                            depth >= edge
                        };
                        if inside {
                            expected.push(key(dir * distance));
                            if distance == STAR_DISTANCE && limit - mag - air - glare > 2.8 {
                                let tight = catalogue
                                    .doubles
                                    .iter()
                                    .any(|star| star.tight() && sky.to_world(star.eq) == dir);
                                let halos = match optic {
                                    Optic::Eye => usize::from(mag < 2.),
                                    Optic::Plossl9 => 1 + usize::from(mag < 5. && !tight),
                                    _ => 1 + usize::from(mag < 4.5),
                                };
                                expected.extend(std::iter::repeat_n(key(dir * distance), halos));
                            }
                        }
                    }
                    // These foreground and solar-system objects have no catalogue entries.
                    let field = Field::new(scene.eye, optic, 0.);
                    let mut events = view(tube, optic);
                    draw_sky_events(&mut events, &sky, &field, elapsed, limit);
                    expected.extend(events.puffs.iter().map(|p| key(p.at)));
                    actual.sort_unstable();
                    expected.sort_unstable();
                    assert_eq!(actual, expected, "{optic:?} at {tube:?} after {hours}h");
                }
            }
        }
    }

    #[test]
    fn the_beacon_tracks_the_physical_tip_from_every_optic() {
        let catalogue = load();
        let mut bytes = Vec::new();
        flate2::read::GzDecoder::new(&include_bytes!("../assets/yard.pack")[..])
            .read_to_end(&mut bytes)
            .unwrap();
        catalogue.yard.ask("horizon");
        catalogue.yard.more(&bytes).unwrap();
        let mut card = NoCard::default();
        while catalogue.yard.take_one(&mut card).unwrap() {}
        let mesh = catalogue.yard.mesh("horizon", 0.).unwrap();
        let tip = Vec3::new(-31.25, 7.75, 70.);
        for optic in [Optic::Eye, Optic::Finder, Optic::Plossl] {
            let eye = if optic == Optic::Eye { Vec3::new(4., 1.65, 0.) } else { telescope_shared::BEARING };
            let ray = (tip - eye).direction().unwrap();
            let mut scene = view(Quat::facing(ray, Vec3::Y), optic);
            scene.eye.at = eye.wide();
            scene.bodies.push(Body { mesh, ..Body::default() });
            let field = Field::new(scene.eye, optic, 0.);
            for seconds in [0., 1.] {
                scene.seconds = seconds;
                catalogue.beacon(&mut scene, &field);
            }
            let [bright, dim] = scene.puffs.as_slice() else { panic!("expected one beacon per frame") };
            assert!(bright.glow > dim.glow && dim.glow > 0.);
            assert_eq!(bright.color, Vec3::new(1., 0.05, 0.03));
            assert_eq!(bright.kind, PuffKind::Point);
            assert!(bright.at.direction().unwrap().distance(ray) < 1e-6);
            assert!((tip - eye).length() - bright.at.length() > 0.128 + bright.soft);
        }
    }

    #[test]
    fn star_points_and_entire_figure_chords_clear_the_ridges() {
        let catalogue = load();
        for heading in [0., 90., 180., 270.] {
            let mut scene = view(pointing(heading * DEG, 15. * DEG), Optic::Eye);
            catalogue.draw_at(&mut scene, Optic::Eye, &SkyState::epoch(), true, 0.);
            let mut stars = 0;
            let mut lines = 0;
            for p in scene.puffs {
                assert!(p.at.length() >= 114.);
                if p.kind == PuffKind::Spark {
                    let t = (-p.at.dot(p.way) / p.way.length_squared()).clamp(-0.5, 0.5);
                    assert!((p.at + p.way * t).length() >= 114.);
                    lines += 1;
                } else if p.kind == PuffKind::Point && (p.at.length() - 115.).abs() < 0.001 {
                    stars += 1;
                }
            }
            assert!(stars > 100 && lines > 10);
        }
    }

    #[test]
    fn saturn_moons_follow_the_projected_rings_and_advance_with_the_clock() {
        let catalogue = load();
        load_solar_system(&catalogue);
        let draw = |optic, elapsed| {
            let sky = SkyState::at(elapsed, 0., 1.);
            let mut scene = view(Quat::facing(sky.body(5).0, Vec3::Y), optic);
            catalogue.draw_extended(&mut scene, optic, &sky, elapsed, false, Default::default());
            scene
        };
        let moons = |scene: &Scene| {
            scene
                .puffs
                .iter()
                .copied()
                .filter(|p| (p.at.length() - SATELLITE_DISTANCE).abs() < 0.001)
                .collect::<Vec<_>>()
        };
        assert!(moons(&draw(Optic::Eye, 0.)).is_empty());
        let epoch = saturn_moons(&SkyState::epoch(), 0.);
        assert!(epoch[0].2 > 1.1);
        for optic in [Optic::Plossl, Optic::Plossl9, Optic::Plossl9Barlow] {
            let positions = [0., 1800., 3600.].map(|elapsed| {
                let scene = draw(optic, elapsed);
                let rings = scene.bodies.iter().find(|b| b.id == named("rings", 0)).unwrap();
                let centre = rings.at / BODY_DISTANCE;
                let points = moons(&scene);
                assert_eq!(points.len(), 4);
                assert!(points.array_windows().all(|[a, b]| a.glow > b.glow));
                std::array::from_fn::<_, 4, _>(|i| {
                    let p = points[i];
                    assert_eq!(p.color, color([1.28, 0.72, 0.65, 0.68][i]));
                    let offset = rings.turn.inverse().turn(p.at / SATELLITE_DISTANCE - centre) / ARCSEC;
                    let (s, c) = sin_cos(6.826 * DEG);
                    let x = c * offset.x + s * offset.y;
                    let y = (c * offset.y - s * offset.x) / 0.38575;
                    let radius = x.hypot(y);
                    assert!((radius - [163.56, 72.60, 40.60, 51.97][i]).abs() < 0.2);
                    if elapsed == 0. {
                        // Independent Horizons sky offsets, west and north.
                        let (w, n) = [(-134.31, 21.56), (33.13, 28.35), (34.72, -4.88), (49.74, -0.37)][i];
                        assert!((offset.x - w).hypot(offset.y - n) < 1.);
                    }
                    Vec3::new(x, y, 0.)
                })
            });
            for i in 0..4 {
                let [a, b, c] = positions.map(|p| p[i]);
                let angle = |from: Vec3, to: Vec3| atan2(from.cross(to).z, from.dot(to)) / DEG;
                println!("Saturn {optic:?} moon {i} radius {:.4}″ advance {:.4}°/h", a.length(), angle(a, c));
                assert!((angle(a, c) - [0.996, 3.322, 7.945, 5.487][i]).abs() < 0.12);
                assert!((angle(a, b) - angle(b, c)).abs() < 0.15);
            }
        }
    }

    #[test]
    fn plossl_frames_the_four_galilean_moons_as_ganymede_emerges() {
        let catalogue = load();
        catalogue.sky.more(&pack_bytes()).unwrap();
        let mut card = NoCard::default();
        while catalogue.sky.take_one(&mut card).unwrap() {}
        for (hours, offsets) in [(0., [76.84, 172.29, 13.48, 495.27]), (1.75, [53.28, 163.67, 30.48, 490.74])]
        {
            let sky = SkyState::at(hours * 3600., 0., 1.);
            let planet = sky.body(4).0;
            let mut scene = view(Quat::facing(planet, Vec3::Y), Optic::Plossl);
            catalogue.draw_at(&mut scene, Optic::Plossl, &sky, false, 0.);
            let disc = scene.bodies.iter().find(|b| b.id == named("jupiter", 0)).unwrap();
            assert!((disc.at.length() - 122.).abs() < 0.001);
            let mut light = [0.; 4];
            for (i, ((dir, _), expected)) in sky.galilean().into_iter().zip(offsets).enumerate() {
                let p = scene.puffs.iter().find(|p| p.at.direction().unwrap().distance(dir) < 1e-6).unwrap();
                assert!(p.kind == PuffKind::Point && p.glow > 0.);
                assert!(p.at.length() > disc.at.length());
                let [r, g, b] = p.color.to_array();
                match i {
                    0 => assert!(r > g && g > 2. * b),
                    1 => assert!(r < g && g < b),
                    2 => assert!(r > g && g > b && b > 0.65),
                    _ => assert!(r > g && g > b && b < 0.6),
                }
                light[i] = peak_y(p) * p.size * p.size;
                let offset = dir.distance(planet) * 3600. / DEG;
                println!("+{hours}h satellite offset {offset:.2} arcsec");
                // Differential refraction compresses the line low over the horizon.
                assert!((offset - expected).abs() < 0.15);
                if hours == 1.75 {
                    assert!((30.0..600.0).contains(&offset));
                }
            }
            for (flux, mag) in light.into_iter().zip([5., 5.3, 4.6, 5.6]) {
                let relative = flux / light[2];
                println!("+{hours}h mag {mag} relative flux {relative:.6}");
                assert!((relative - powf(10., -0.4 * (mag - 4.6))).abs() < 0.01);
            }
        }
    }

    #[test]
    fn jovian_shadows_require_a_sunward_moon_and_a_visible_intersection() {
        let front = Vec3::Z;
        let moon = front * 6.;
        let hit = |moon, sun| jovian_shadow(moon, sun, front, Vec3::Y);
        assert_eq!(hit(moon, front), Some(front));
        assert_eq!(hit(-moon, front), None);
        assert_eq!(hit(moon + Vec3::X * 1.1, front), None);
        assert_eq!(hit(moon + Vec3::Y * 0.95, front), None); // oblate limb
        let sun = Vec3::new(0.18, 0., 1.).direction().unwrap();
        let spot = hit(moon + Vec3::X * 1.2, sun).unwrap();
        assert!((spot.length() - 1.).abs() < 1e-5 && (0.29..0.30).contains(&spot.x));
        // A grazing ray can strike the illuminated far side.
        let far = Vec3::new(0.995, 0., -0.1).direction().unwrap();
        assert_eq!(hit(far + sun * 6., sun), None);
    }

    #[test]
    fn io_shadow_advances_over_the_bands_only_on_a_resolved_disc() {
        let catalogue = load();
        load_solar_system(&catalogue);
        let draw = |hours, optic| {
            let elapsed = hours * 3600.;
            let sky = SkyState::at(elapsed, 0., 1.);
            let planet = sky.body(4).0;
            let mut scene = view(Quat::facing(planet, Vec3::Y), optic);
            let field = Field::new(scene.eye, optic, 0.);
            catalogue.bodies(&mut scene, &sky, &field, optic.limit(&sky.night), elapsed);
            scene
        };
        // At the epoch Ganymede is behind the disc. Extrapolate the
        // shared orbit to Io's next shadow ingress, beyond the playable night.
        assert!(draw(0., Optic::Plossl9Barlow).items.is_empty());
        assert!(draw(26.6, Optic::Plossl).items.is_empty());
        for optic in [Optic::Larkspur9Barlow, Optic::Plossl9Barlow] {
            assert!(draw(26., optic).items.is_empty());
            let transit = |hours| {
                let scene = draw(hours, optic);
                assert_eq!(scene.items, draw(hours, optic).items);
                let [shadow] = scene.items.as_slice() else { panic!("expected Io shadow at +{hours}h") };
                let disc = scene.bodies.iter().find(|b| b.id == named("jupiter", 0)).unwrap();
                assert_eq!(shadow.id, named("Galilean shadow", 0));
                assert_eq!(shadow.color, Vec3::ZERO);
                assert!(shadow.at.length() < disc.at.length() && shadow.rounding > 0.);
                let angle = shadow.at.direction().unwrap().distance(disc.at.direction().unwrap());
                let offset = angle * BODY_DISTANCE / disc.scale.x;
                let diameter = shadow.size.x * HEIGHT / (2. * shadow.at.length() * tan(optic.fov() * 0.5));
                println!("Io +{hours}h {optic:?} offset {offset:.5} radii, diameter {diameter:.5} px");
                assert!((1.6..2.5).contains(&diameter));
                offset
            };
            let first = transit(26.6);
            let second = transit(26.7);
            assert!(first < 1. && first > second + 0.05);
        }
    }

    #[test]
    fn faint_stars_across_the_observable_sky() {
        let catalogue = load();
        assert_eq!(catalogue.bright.len(), 45310);
        assert_eq!(all(&catalogue).count(), 1_900_814);
        for (name, ra, dec) in [
            ("Moon", 281.51, -25.54),
            ("Vega", 279.23, 38.78),
            ("Polaris", 37.95, 89.264),
            ("Orion", 83.82, -5.39),
            ("M31", 10.68, 41.27),
            ("Southern horizon", 0., -49.9),
        ] {
            let target = equatorial(ra * DEG, dec * DEG);
            let edge = cos(Optic::Plossl.field() / 2.);
            let count = all(&catalogue).filter(|s| s.magnitude > 8.5 && s.eq.dot(target) > edge).count();
            assert!(count > 10, "{name} only has {count} faint stars");
        }
    }

    // Count each focused source once. Only allow successively wider,
    // fainter wings sharing its exact centre.
    fn cores(scene: &Scene) -> impl Iterator<Item = &Puff> {
        scene.puffs.chunk_by(|a, b| a.at == b.at).map(|image| match image {
            [core] => core,
            [outer @ .., halo, core] if outer.len() <= 1 => {
                if let [wing] = outer {
                    assert_eq!(wing.kind, PuffKind::Point);
                    assert!(wing.size > 1.8 * halo.size && wing.glow < halo.glow);
                }
                assert_eq!(halo.kind, PuffKind::Point);
                assert_eq!(core.kind, PuffKind::Point);
                assert!((halo.at.length() - STAR_DISTANCE).abs() < 0.001);
                assert!(halo.size > 2. * core.size && halo.glow < 0.1 * core.glow);
                core
            }
            _ => panic!("duplicate images at {:?}", image[0].at),
        })
    }

    #[test]
    fn local_tiles_cover_the_whole_finder_while_approaching_the_moon() {
        let catalogue = load();
        let sky = SkyState::epoch();
        let moon = sky.moon;
        let axis = Quat::facing(moon, Vec3::Y);
        let mut around = [0; 16];
        for star in all(&catalogue) {
            if star.eq.distance(BODIES[0].0) > 8. * DEG {
                continue;
            }
            let dir = sky.to_world(star.eq);
            let d = dir.distance(moon);
            if star.magnitude > 8.5 && d > 5. * DEG && d < 6. * DEG {
                let v = axis.inverse().turn(dir);
                let angle = atan2(v.y, v.x) / DEG;
                around[((angle + 180.) / 22.5) as usize % 16] += 1;
            }
        }
        assert!(around.iter().all(|&n| n > 5), "empty faint-star sector {around:?}");
        for optic in [Optic::Finder, Optic::Plossl] {
            let mut scene = view(axis, optic);
            catalogue.draw(&mut scene, optic);
            assert!(!scene.puffs.is_empty());
            let mut range = (f32::MAX, 0_f32);
            for p in cores(&scene) {
                assert_eq!(p.kind, PuffKind::Point);
                let depth = p.at.dot(moon);
                let width = p.size * 1050. / (depth * tan(optic.fov() / 2.));
                range = (range.0.min(width), range.1.max(width));
                assert!(p.at.direction().unwrap().distance(moon) >= moon_radius() - 0.0001);
            }
            let (min, max) = if optic == Optic::Finder { (1.4, 7.616) } else { (1.608, 4.534) };
            assert!((range.0 - min).abs() < 0.01 && (range.1 - max).abs() < 0.01, "{optic:?} {range:?}");
        }
    }

    #[test]
    fn eye_points_keep_brightness_and_colour_separate_from_diameter() {
        let mut scene = view(Quat::NONE, Optic::Eye);
        let field = Field::new(scene.eye, Optic::Eye, 0.);
        for (stops, bv) in [(6., 0.), (4., 1.5), (1., 0.), (0., 0.)] {
            scene.puffs.push(field.point(-Vec3::Z * STAR_DISTANCE, bv, 6. - stops, stops));
        }
        let p = &scene.puffs;
        assert!(p[0].glow > 2. * p[1].glow && p[1].glow > 5. * p[2].glow && p[2].glow > p[3].glow);
        assert!(p[0].color.z > p[0].color.x && p[1].color.x > p[1].color.z);
        let diameter = p[0].size * HEIGHT / (STAR_DISTANCE * field.slope);
        assert!((diameter - 5.5).abs() < 1e-5);
    }

    fn pack_bytes() -> Vec<u8> {
        let mut plain = Vec::new();
        flate2::read::GzDecoder::new(&include_bytes!("../assets/sky.pack")[..])
            .read_to_end(&mut plain)
            .unwrap();
        plain
    }

    #[test]
    fn milky_way_uvs_are_equatorial_and_face_inward_after_import() {
        use das_asset::{Arriving, POINT_BYTES, Part, UV_REACH};
        let parts = Arriving::default().more(&pack_bytes()).unwrap();
        let Some(Part::Contents(contents)) = parts.first() else { panic!("missing sky pack directory") };
        let mesh = parts
            .iter()
            .find_map(|part| match part {
                Part::Level { shape, level: 0, mesh } if contents.shapes[*shape].name == "milkyway" => {
                    Some(mesh)
                }
                _ => None,
            })
            .unwrap();
        let mut positions = Vec::new();
        for point in mesh.points.as_chunks::<POINT_BYTES>().0 {
            let f = |i: usize| f32::from_le_bytes(point[i..i + 4].try_into().unwrap());
            let uv = |i: usize| f32::from(i16::from_le_bytes([point[i], point[i + 1]])) * UV_REACH / 32767.;
            let p = Vec3::new(f(0), f(4), f(8));
            let expected = equatorial((0.5 - uv(20)) * 360. * DEG, (0.5 - uv(22)) * 180. * DEG);
            assert!(p.distance(expected) < 0.001);
            positions.push(p);
        }
        for &[i, j, k] in mesh.order.as_chunks::<3>().0 {
            let [a, b, c] = [i, j, k].map(|n| positions[n as usize]);
            assert!((b - a).cross(c - a).dot(a) < 0.);
        }
    }

    #[test]
    fn the_pack_resolves_planets_and_rotates_the_dome_and_figures() {
        let catalogue = load();
        catalogue.sky.more(&pack_bytes()).unwrap();
        let mut card = NoCard::default();
        while catalogue.sky.take_one(&mut card).unwrap() {}
        assert!(catalogue.sky.is_whole());
        let sky = SkyState::epoch();
        for (i, name, arcsec) in [(3, "mars", 21.57), (4, "jupiter", 38.01), (5, "saturn", 16.61)] {
            let dir = sky.body(i).0;
            let axis = Quat::facing(dir, Vec3::Y);
            for optic in [Optic::Eye, Optic::Finder, Optic::Plossl, Optic::Plossl9] {
                let mut scene = view(axis, optic);
                catalogue.draw_at(&mut scene, optic, &sky, false, 0.);
                let body = |name| scene.bodies.iter().find(|b| b.id == named(name, 0));
                let resolved =
                    matches!(optic, Optic::Plossl | Optic::Plossl9) || (optic == Optic::Finder && i == 4);
                assert_eq!(body(name).is_some(), resolved);
                assert_eq!(body("rings").is_some(), resolved && i == 5);
                assert_eq!(
                    scene.puffs.iter().any(|p| p.at.distance(dir * BODY_DISTANCE) < 0.0001),
                    !resolved
                );
                if let Some(disc) = body(name) {
                    let diameter = 2. * atan2(disc.scale.x, disc.at.length()) / DEG * 3600.;
                    assert!((diameter - arcsec).abs() < 0.02, "{name} {diameter}");
                    assert!(disc.turn.forward().distance(-dir) < 1e-6);
                    assert!(disc.turn.up().dot(sky.axes[2]) > 0.9);
                }
            }
        }
        let rings = catalogue.sky.outline("rings").unwrap();
        assert!(rings.high.z > 2. && rings.low.z < -2.);
        assert!((rings.high.x - 2.31).abs() < 0.02 && (rings.high.y - 0.93).abs() < 0.02);
        let mut glow = Vec::new();
        for (hours, lamps) in [(5., 0.), (0., 0.), (5., 1.), (-2., 0.)] {
            let sky = SkyState::at(hours * 3600., lamps, 1.);
            let mut scene = view(pointing(0., 0.9), Optic::Eye);
            catalogue.draw_at(&mut scene, Optic::Eye, &sky, true, 0.);
            assert!(scene.puffs.iter().any(|p| p.kind == PuffKind::Spark));
            let dome = scene.bodies.iter().find(|b| b.id == named("milky way", 0));
            if let Some(b) = dome {
                assert_eq!(b.at, Vec3::ZERO);
                assert_eq!(b.scale, Vec3::new(135., 135., 135.));
                assert!(b.turn.turn(Vec3::X).distance(sky.axes[0]) < 1e-6);
                assert!(b.turn.turn(Vec3::Z).distance(sky.axes[2]) < 1e-6);
            }
            glow.push(dome.map_or(0., |b| b.glow));
        }
        assert!(glow[0] > glow[1] && glow[1] > glow[2] && glow[3] == 0., "{glow:?}");
    }

    fn deep_bytes() -> Vec<u8> {
        let mut bytes = Vec::new();
        flate2::read::GzDecoder::new(&include_bytes!("../assets/deep.pack")[..])
            .read_to_end(&mut bytes)
            .unwrap();
        bytes
    }

    #[test]
    fn imported_maps_keep_west_to_the_right_and_north_at_the_top() {
        use das_asset::{Arriving, POINT_BYTES, Part, UV_REACH};
        let mut count = 0;
        for part in Arriving::default().more(&deep_bytes()).unwrap() {
            let Part::Level { level: 0, mesh, .. } = part else { continue };
            count += 1;
            let mut positions = Vec::new();
            let mut texture = Vec::new();
            for p in mesh.points.as_chunks::<POINT_BYTES>().0 {
                let f = |i: usize| f32::from_le_bytes(p[i..i + 4].try_into().unwrap());
                let uv = |i: usize| f32::from(i16::from_le_bytes([p[i], p[i + 1]])) * UV_REACH / 32767.;
                assert_eq!(f(8), 0.);
                positions.push(Vec3::new(f(0), f(4), f(8)));
                texture.push(Vec3::new(uv(20), -uv(22), 0.));
            }
            // A map covers the entire skin or a quarter, without a flip or rotation.
            let full = [0.25, 0.5].into_iter().any(|scale| {
                let origin = texture[0] - positions[0] * scale;
                positions.iter().zip(&texture).all(|(&p, &uv)| (origin + p * scale).distance(uv) < 0.001)
            });
            assert!(full);
            for &[i, j, k] in mesh.order.as_chunks::<3>().0 {
                let [a, b, c] = [i, j, k].map(|i| positions[i as usize]);
                assert!((b - a).cross(c - a).z > 0.);
            }
        }
        assert_eq!(count, 66);
    }

    fn deep_catalogue() -> Catalogue {
        let catalogue = load();
        catalogue.deep.more(&deep_bytes()).unwrap();
        let mut card = NoCard::default();
        while catalogue.deep.take_one(&mut card).unwrap() {}
        assert!(catalogue.deep.is_whole());
        assert_eq!(catalogue.deep.names().len(), 66);
        assert_eq!(catalogue.atlas.len(), 66);
        catalogue
    }

    fn aimed(catalogue: &Catalogue, sky: &SkyState, optic: Optic, ra: f32, dec: f32) -> Scene {
        let dir = sky.to_world(equatorial(ra * DEG, dec * DEG));
        let mut scene = view(Quat::facing(dir, Vec3::Y), optic);
        catalogue.draw_at(&mut scene, optic, sky, false, 0.);
        scene
    }

    #[test]
    fn trapezium_diamond_splits_in_the_huygens_core_and_m57_has_a_central_star() {
        let catalogue = deep_catalogue();
        let draw = |name, optic, hours| {
            let elapsed = hours * 3600.;
            let sky = SkyState::at(elapsed, 0., 1.);
            let target = catalogue.atlas.iter().find(|o| o.name == name).unwrap();
            let dir = sky.to_world(target.eq);
            let mut scene = view(Quat::facing(dir, Vec3::Y), optic);
            let params = SkyRenderParams { moonless: true, seeing_arcsec: 1., ..Default::default() };
            catalogue.draw_extended(&mut scene, optic, &sky, elapsed, false, params);
            (sky, dir, scene)
        };
        for optic in [Optic::Plossl9, Optic::Plossl9Barlow, zoom_series()[3], zoom_series()[5]] {
            let (sky, dir, scene) = draw("M42", optic, 8.);
            let core = scene.puffs.iter().find(|p| p.at == dir * DEEP_DISTANCE).unwrap();
            assert!(core.glow > 0. && core.color.y > core.color.z && core.color.z > core.color.x);
            let members = trapezium();
            let points = std::array::from_fn::<_, 4, _>(|i| {
                let star = members[i];
                assert_eq!(star.magnitude, [6.73, 7.96, 5.13, 6.71][i]);
                let at = sky.to_world(star.eq) * STAR_DISTANCE;
                // Beyond 267× the resolved seeing disc covers more
                // pixels. Its peak may fall by at most the area ratio.
                let scale = (Optic::Plossl9Barlow.power() / optic.power()).min(1.);
                let p = scene.puffs.iter().find(|p| p.at == at && p.glow > scale * scale).unwrap();
                assert!(p.color.z > p.color.y && p.color.y > p.color.x);
                assert!(at.distance(dir * STAR_DISTANCE) < 17. * ARCSEC * STAR_DISTANCE);
                p
            });
            for (i, a) in points.iter().enumerate() {
                for b in &points[i + 1..] {
                    let separation = a.at.distance(b.at) / (STAR_DISTANCE * ARCSEC);
                    println!("Trapezium {optic:?} {separation:.4}″");
                    assert!((8.7..21.5).contains(&separation));
                    assert!(a.at.distance(b.at) > a.size + b.size);
                }
            }
        }
        let (_, dir, scene) = draw("M57", Optic::Plossl9Barlow, 0.);
        let centre = scene.puffs.iter().find(|p| p.at == dir * STAR_DISTANCE).unwrap();
        println!("M57 central star glow {:.6}", centre.glow);
        // The same light is distributed over the seeing disc.
        let diameter = centre.size * HEIGHT / (STAR_DISTANCE * tan(scene.eye.field_of_view * 0.5));
        let flux = centre.glow * diameter * diameter;
        assert!((0.7..0.9).contains(&flux) && centre.color.z > centre.color.x);
        // Even if the centre lands on the corner of four pixels.
        let step = STAR_DISTANCE * tan(scene.eye.field_of_view * 0.5) / HEIGHT;
        let corner = centre.at + (scene.eye.turn.right() + scene.eye.turn.up()) * step;
        assert!(profile(&[*centre], corner) > 0.003);
    }

    #[test]
    fn packed_emission_and_angular_profiles_integrate_to_the_catalogue_flux() {
        for target in include!("../data/deep_atlas.rs") {
            let source = &target.object;
            let scale = if matches!(target.name, "M31" | "M33" | "M42" | "M8") { 0.5 } else { 0.25 };
            let sample = atlas_map(target.name, scale);
            let mut sum = 0_f64;
            for i in -128..128 {
                for j in -128..128 {
                    let x = (i as f32 + 0.5) / 128.;
                    let y = (j as f32 + 0.5) / 128.;
                    if x * x + y * y < 1. {
                        sum += f64::from(sample(x, y));
                    }
                }
            }
            let step = target.half / (128. * ARCSEC);
            let area = sum as f32 * step * step;
            assert!((area / source.area - 1.).abs() < 0.001, "{} area {area}", target.name);
            let total = source.flux() + target.companions.iter().map(Object::flux).sum::<f32>();
            assert!((area * target.peak / total - 1.).abs() < 0.001);
            let mut flux = 0.;
            source.envelope(Vec3::Z, Vec3::Y, |_, r, peak| {
                let radius = 60. * r;
                let integral = TAU * 0.5 * (1023. / (10240. * std::f32::consts::LN_2) - 1. / 1024.);
                flux += peak * radius * radius * integral;
            });
            assert!((flux / source.flux() - 1.).abs() < 0.001, "{}", target.name);
        }
    }

    // Sample the packed monochrome cutout at about one arcsecond per
    // texel. The Ring occupies a quarter of its shared skin.
    fn m57_map() -> impl Fn(f32, f32) -> f32 {
        atlas_map("M57", 0.25)
    }

    fn atlas_map(name: &str, scale: f32) -> impl Fn(f32, f32) -> f32 {
        use das_asset::{Arriving, FIRST_SKIN, Part, SKIN, UV_REACH, blocks};
        let parts = Arriving::default().more(&deep_bytes()).unwrap();
        let Part::Contents(index) = &parts[0] else { panic!("no atlas index") };
        let shape = index.shapes.iter().position(|o| o.name == name).unwrap();
        let mesh = parts
            .iter()
            .find_map(|part| match part {
                Part::Level { shape: id, level: 0, mesh } if *id == shape => Some(mesh),
                _ => None,
            })
            .unwrap();
        let p = &mesh.points;
        let uv = |i| f32::from(i16::from_le_bytes([p[i], p[i + 1]])) * UV_REACH / 32767.;
        let u = uv(20) - scale * f32::from_le_bytes(p[..4].try_into().unwrap());
        let v = uv(22) + scale * f32::from_le_bytes(p[4..8].try_into().unwrap());
        let glow = f32::from(p[30]) * 8. / 255.;
        let layer = usize::from(p[31] - FIRST_SKIN);
        let texture = parts
            .into_iter()
            .find_map(|part| match part {
                Part::Skin { skin, sizes } if skin == layer => {
                    sizes.into_iter().find(|(level, _)| *level == 1)
                }
                _ => None,
            })
            .unwrap()
            .1;
        move |west, north| {
            let width = SKIN / 2;
            let x = ((u + scale * west) * width as f32) as usize;
            let y = ((v - scale * north) * width as f32) as usize;
            let start = (y / 4 * (width / 4) + x / 4) * 16;
            let block = blocks::unpack_color(texture.color[start..start + 16].try_into().unwrap());
            let srgb = f32::from(block[y % 4 * 4 + x % 4][0]) / 255.;
            glow * if srgb <= 0.04045 { srgb / 12.92 } else { powf((srgb + 0.055) / 1.055, 2.4) }
        }
    }

    const CAMERA: Optic = Optic::Camera { tube_kind: telescope_shared::items::PART_BIG_TUB_8, barlow: false };

    fn camera_view(catalogue: &Catalogue, eq: Vec3, hours: f64, sensor: SensorMode) -> Scene {
        let elapsed = hours * 3600.;
        let sky = SkyState::at(elapsed, 0., 1.);
        let mut scene = view(Quat::facing(sky.to_world(eq), Vec3::Y), CAMERA);
        let params = SkyRenderParams {
            sensor_mode: sensor.as_u8(),
            stack_depth: 3.,
            seeing_arcsec: 3.,
            moonless: true,
            ..Default::default()
        };
        catalogue.draw_extended(&mut scene, CAMERA, &sky, elapsed, false, params);
        scene
    }

    #[test]
    fn narrowband_camera_separates_orion_and_ring_emission_from_the_sky() {
        let catalogue = deep_catalogue();
        catalogue.sky.more(&pack_bytes()).unwrap();
        let mut card = NoCard::default();
        while catalogue.sky.take_one(&mut card).unwrap() {}
        for (name, hours, sensor, arcsec, scale) in
            [("M42", 8., SensorMode::HAlpha, 90., 0.5), ("M57", 0., SensorMode::OiiiNarrowband, 23., 0.25)]
        {
            let target = catalogue.atlas.iter().find(|o| o.name == name).unwrap();
            let rgb = camera_view(&catalogue, target.eq, hours, SensorMode::RgbBroadband);
            let scene = camera_view(&catalogue, target.eq, hours, sensor);
            let sky = scene.sky.strength / rgb.sky.strength;
            let dome = |s: &Scene| s.bodies.iter().find(|b| b.id == named("milky way", 0)).unwrap().glow;
            assert!((sky - 0.18).abs() < 1e-5 && dome(&scene) / dome(&rgb) <= 0.30);

            // Sample the Huygens region or the Ring ridge. Include the
            // additive gas knots, excluding foreground stars and sky.
            let body = scene.bodies.iter().find(|b| b.id == named(name, 0)).unwrap();
            let map = atlas_map(name, scale);
            let linear = |c: Vec3| Vec3::from_array(c.to_array().map(|v| powf(v, 2.2)));
            let knots: Vec<_> =
                scene.puffs.iter().filter(|p| (p.at.length() - DEEP_DISTANCE).abs() < 0.001).collect();
            assert!(!knots.is_empty() && knots.iter().all(|p| p.color == body.tint));
            let mut light = Vec3::ZERO;
            for i in 0..64 {
                let (s, c) = sin_cos(TAU * i as f32 / 64.);
                let r = arcsec * ARCSEC / target.half;
                let pos = body.at + body.turn.turn(Vec3::new(s, c, 0.)) * (arcsec * ARCSEC * DEEP_DISTANCE);
                light += linear(body.tint) * (map(s * r, c * r) * body.glow);
                for p in &knots {
                    let d = p.at.distance(pos) / p.size;
                    light += linear(p.color) * (p.glow * (powf(2., -10. * d * d) - 1. / 1024.).max(0.));
                }
            }
            let [r, g, b] = (light / 64.).to_array();
            println!("{name} linear RGB {:?}, sky {sky:.6}×", [r, g, b]);
            if sensor == SensorMode::HAlpha {
                println!("R/G {:.6}, R/B {:.6}", r / g, r / b);
                assert!(r / g > 3. && r / b > 2.5 && b > g);
            } else {
                println!("G/R {:.6}, B/R {:.6}", g / r, b / r);
                assert!(g / r > 4. && b / r > 3. && g > b);
                // Near unit green, finish.wgsl starts washing the ridge
                // below 2.2:1 displayed G/R despite the linear ratio.
                assert!(g < 0.95, "O-III ridge too bright to retain its hue: {g}");
            }
        }
    }

    #[test]
    fn infrared_stack_resolves_orion_through_the_dust_and_loses_the_outer_wings() {
        let camera = Optic::Camera { tube_kind: telescope_shared::items::PART_MERIDIAN_8, barlow: false };
        let catalogue = deep_catalogue();
        let target = catalogue.atlas.iter().find(|o| o.name == "M42").unwrap();
        let map = atlas_map("M42", 0.5);
        let elapsed = 8. * 3600.;
        let sky = SkyState::at(elapsed, 0., 1.);
        let dir = sky.to_world(target.eq);
        let measure = |sensor: SensorMode| {
            let mut scene = view(Quat::facing(dir, Vec3::Y), camera);
            let params = SkyRenderParams {
                sensor_mode: sensor.as_u8(),
                stack_depth: ln(13.),
                seeing_arcsec: 0.65,
                moonless: true,
                ..Default::default()
            };
            catalogue.draw_extended(&mut scene, camera, &sky, elapsed, false, params);
            let plate = scene.bodies.iter().find(|b| b.id == named("M42", 0)).unwrap();
            let stars = scene
                .puffs
                .iter()
                .filter(|p| {
                    (p.at.length() - STAR_DISTANCE).abs() < 0.001
                        && p.at.distance(dir * STAR_DISTANCE) < 4. * ARCMIN * STAR_DISTANCE
                })
                .count();
            // Remove tint and foreground stars. Sample equal areas on the
            // survey plus the additive knots, before display contrast.
            let knots: Vec<_> =
                scene.puffs.iter().filter(|p| (p.at.length() - DEEP_DISTANCE).abs() < 0.001).collect();
            let mut core = 0.;
            let mut wings = 0.;
            for y in -40..=40 {
                for x in -40..=40 {
                    let west = x as f32 * 0.25;
                    let north = y as f32 * 0.25;
                    let radius = west.hypot(north);
                    let area = if radius < 2. {
                        &mut core
                    } else if (5.0..10.0).contains(&radius) {
                        &mut wings
                    } else {
                        continue;
                    };
                    let offset = Vec3::new(west, north, 0.) * ARCMIN;
                    let at = plate.at + plate.turn.turn(offset) * DEEP_DISTANCE;
                    *area += plate.glow * map(offset.x / target.half, offset.y / target.half);
                    for p in &knots {
                        let d = p.at.distance(at) / p.size;
                        if d < 1. {
                            *area += p.glow * (powf(2., -10. * d * d) - 1. / 1024.);
                        }
                    }
                }
            }
            println!("{sensor:?} Orion core {core}, wings {wings}, stellar cores {stars}");
            (core, wings, stars)
        };
        let (core, wings, stars) = measure(SensorMode::RgbBroadband);
        let (ir_core, ir_wings, ir_stars) = measure(SensorMode::NearInfrared);
        assert!(ir_wings < wings * 0.35 && ir_core > core * 0.55);
        assert!(ir_core / ir_wings > 3. * core / wings);
        assert!(ir_stars > stars + 30);
    }

    #[test]
    fn infrared_camera_resolves_andromeda_suppresses_blue_reflection_and_narrows_stars() {
        let catalogue = deep_catalogue();
        let andromeda = catalogue.atlas.iter().find(|o| o.name == "M31").unwrap().eq;
        let merope = equatorial(56.581 * DEG, 23.948 * DEG);
        for (eq, hours) in [(andromeda, 4.), (merope, 5.)] {
            let rgb = camera_view(&catalogue, eq, hours, SensorMode::RgbBroadband);
            let ir = camera_view(&catalogue, eq, hours, SensorMode::NearInfrared);
            let dust = |scene: &Scene| {
                if eq == andromeda {
                    let map = scene.bodies.iter().find(|b| b.id == named("M31", 0)).unwrap();
                    (map.glow, map.tint)
                } else {
                    let wisps = scene.puffs.iter().filter(|p| {
                        p.size < ARCMIN * DEEP_DISTANCE && (p.at.length() - DEEP_DISTANCE).abs() < 0.001
                    });
                    let tint = wisps.clone().next().unwrap().color;
                    let flux = wisps.map(|p| p.glow * p.size * p.size).sum::<f32>();
                    (flux, tint)
                }
            };
            let (glow, tint) = dust(&ir);
            let gain = glow / dust(&rgb).0;
            let sky = ir.sky.strength / rgb.sky.strength;
            println!("IR dust {gain:.6}×, sky {sky:.6}×, contrast {:.6}×", gain / sky);
            assert!((sky - 0.25).abs() < 1e-5);
            if eq == andromeda {
                assert!(gain > 2.);
                let at = ir.bodies.iter().find(|b| b.id == named("M31", 0)).unwrap().at;
                let halo = |scene: &Scene| {
                    scene
                        .puffs
                        .iter()
                        .filter(|p| {
                            let r = p.at.distance(at) / (DEEP_DISTANCE * ARCMIN);
                            (p.at.length() - DEEP_DISTANCE).abs() < 0.001
                                && (2.0..20.0).contains(&r)
                                && p.size < DEEP_DISTANCE * ARCMIN
                                && p.glow > 0.01 * glow
                        })
                        .count()
                };
                println!("M31 sub-arcminute halo stars RGB {}, IR {}", halo(&rgb), halo(&ir));
                assert!(halo(&ir) >= halo(&rgb) + 10);
                // Resolved halo points stay faint and stellar. There must
                // be no intermediate-sized bright knots outlining an arm.
                let unit = DEEP_DISTANCE * ARCMIN;
                for p in &ir.puffs {
                    if (p.at.length() - DEEP_DISTANCE).abs() < 0.001
                        && (2.0..20.0).contains(&(p.at.distance(at) / unit))
                        && p.size < 2. * unit
                    {
                        assert!(p.size < 0.08 * unit && p.glow < 0.05 * glow);
                    }
                }
                assert!(profile(&ir.puffs, at) / glow > 2. * profile(&rgb.puffs, at) / dust(&rgb).0);
            } else {
                assert!(gain > 0. && gain < 0.1);
            }
            assert_eq!(tint, Vec3::new(1., 0.78, 0.56));
        }
        let core = |mode: SensorMode| {
            let params =
                SkyRenderParams { sensor_mode: mode.as_u8(), seeing_arcsec: 3., ..Default::default() };
            let field = Field::with_params(view(Quat::NONE, CAMERA).eye, CAMERA, params);
            (field.params.seeing_arcsec, field.point(-Vec3::Z * STAR_DISTANCE, 0., 6., 8.).size)
        };
        let (seeing, width) = core(SensorMode::RgbBroadband);
        let (ir_seeing, ir_width) = core(SensorMode::NearInfrared);
        println!("IR seeing {ir_seeing:.4}″, core width {:.6}×", ir_width / width);
        assert!((ir_seeing / seeing - 0.55).abs() < 1e-5 && ir_width < 0.8 * width);
    }

    #[test]
    fn infrared_andromeda_has_an_inclined_disc_and_two_compact_companions() {
        let catalogue = deep_catalogue();
        let sky = SkyState::at(4. * 3600., 0., 1.);
        let eq = catalogue.atlas.iter().find(|o| o.name == "M31").unwrap().eq;
        let dir = sky.to_world(eq);
        let north = sky.axes[2].along_plane(dir).direction().unwrap();
        let east = north.cross(dir);
        let major = north * 0.788 + east * 0.616;
        let minor = major.cross(dir);
        let mut scene = view(Quat::facing(dir, north), Optic::Finder);
        let params = SkyRenderParams { sensor_mode: SensorMode::NearInfrared.as_u8(), ..Default::default() };
        let field = Field::with_params(scene.eye, Optic::Finder, params);
        draw_structure(&mut scene, &field, &sky, "M31", dir, 1., 1.);
        let sample =
            |offset: Vec3| profile(&scene.puffs, (dir + offset * ARCMIN).direction_or(dir) * DEEP_DISTANCE);
        assert!(sample(major * 5.) > sample(minor * 5.));
        assert!(sample(major * 16.) > 3. * sample(minor * 16.));
        for companion in [-east * 0.47 - north * 24.23, -east * 26.5 + north * 24.9] {
            assert!(sample(companion) > 2. * sample(companion + east * 2.));
        }
        // Follow the projected minor-axis crossings of the 10 kpc ring.
        let centre = major * -3.2 + minor * 0.72;
        let near = sample(centre + minor * 9.9);
        let far = sample(centre - minor * 9.9);
        assert!(near > 1.2 * far && far > 0., "M31 ring crossings {near} vs {far}");
    }

    #[test]
    fn narrowband_camera_tightens_stars_and_attenuates_red_stars_in_oxygen() {
        let star = |sensor: SensorMode, bv| {
            let params = SkyRenderParams { sensor_mode: sensor.as_u8(), ..Default::default() };
            single_star(CAMERA, params, 60., 5., bv, 0.)[0]
        };
        let rgb = star(SensorMode::RgbBroadband, -0.2);
        let ruby = star(SensorMode::HAlpha, -0.2);
        let cyan = star(SensorMode::OiiiNarrowband, -0.2);
        assert!(ruby.size < rgb.size && ruby.color.x > ruby.color.z && ruby.color.z > ruby.color.y);
        assert!(cyan.size < rgb.size && cyan.color.y > cyan.color.z && cyan.color.z > cyan.color.x);
        assert!(star(SensorMode::OiiiNarrowband, 1.5).glow < cyan.glow);
    }

    #[test]
    fn m57_oxygen_emission_surrounds_a_dark_hole_with_and_without_uhc() {
        let catalogue = deep_catalogue();
        let sky = SkyState::epoch();
        let target = catalogue.atlas.iter().find(|o| o.name == "M57").unwrap();
        let dir = sky.to_world(target.eq);
        let at = dir * DEEP_DISTANCE;
        let map = m57_map();
        let linear = |tint: Vec3| Vec3::from_array(tint.to_array().map(|v| powf(v, 2.2)));
        for optic in [Optic::Larkspur9Barlow, Optic::Plossl9, Optic::Plossl9Barlow] {
            for filter in [0, 2] {
                let mut scene = view(Quat::facing(dir, Vec3::Y), optic);
                let params = SkyRenderParams { filter, moonless: true, ..Default::default() };
                catalogue.draw_extended(&mut scene, optic, &sky, 0., false, params);
                let ring = scene.bodies.iter().find(|b| b.id == named("M57", 0)).unwrap();
                let knots: Vec<_> = scene
                    .puffs
                    .iter()
                    .copied()
                    .filter(|p| p.at.distance(at) < 30. * ARCSEC * DEEP_DISTANCE)
                    .collect();
                assert_eq!(profile(&knots, at), 0.);
                // Mean emitted linear RGB around the ridge and inside it,
                // before sky background, stellar light and tone mapping.
                let mean = |arcsec: f32| {
                    let mut sum = Vec3::ZERO;
                    for i in 0..64 {
                        let (s, c) = sin_cos(TAU * i as f32 / 64.);
                        let r = arcsec * ARCSEC / target.half;
                        let pos =
                            at + ring.turn.turn(Vec3::new(s, c, 0.)) * (arcsec * ARCSEC * DEEP_DISTANCE);
                        sum += linear(ring.tint) * (map(s * r, c * r) * ring.glow);
                        for p in &knots {
                            let d = p.at.distance(pos) / p.size;
                            sum += linear(p.color) * (p.glow * (powf(2., -10. * d * d) - 1. / 1024.).max(0.));
                        }
                    }
                    sum / 64.
                };
                let ridge = mean(23.);
                let hole = mean(6.);
                println!("M57 {optic:?} filter {filter} ridge {ridge:?}, hole {hole:?}");
                assert!(ridge.y > 1.35 * ridge.x && ridge.z > 1.25 * ridge.x && ridge.y > ridge.z);
                assert!(ridge.y > 2.5 * hole.y);
                if optic == Optic::Plossl9Barlow {
                    let dwarf = scene.puffs.iter().find(|p| p.at == dir * STAR_DISTANCE).unwrap();
                    let step = STAR_DISTANCE * tan(optic.fov() * 0.5) / HEIGHT;
                    let corner = dwarf.at + (scene.eye.turn.right() + scene.eye.turn.up()) * step;
                    assert!(dwarf.color.z > dwarf.color.x && profile(&[*dwarf], corner) > 0.003);
                }
            }
        }
    }

    #[test]
    fn pleiades_reflection_nebulosity_blooms_under_dark_sky_and_fades_in_glare_and_uhc() {
        let catalogue = load();
        let elapsed = 5. * 3600.;
        let dark = SkyState::at(elapsed, 0., 1.);
        let merope = dark.to_world(equatorial(56.581 * DEG, 23.948 * DEG));
        let north = dark.axes[2].along_plane(merope).direction().unwrap();
        let east = north.cross(merope);
        let draw = |optic, sky: &SkyState, filter, moonless| {
            let mut scene = view(Quat::facing(merope, Vec3::Y), optic);
            let params = SkyRenderParams { filter, moonless, ..Default::default() };
            catalogue.draw_extended(&mut scene, optic, sky, elapsed, false, params);
            scene
                .puffs
                .into_iter()
                .filter(|p| {
                    (p.at.length() - DEEP_DISTANCE).abs() < 0.001 && p.color == Vec3::new(0.38, 0.66, 1.)
                })
                .collect::<Vec<_>>()
        };
        assert!(draw(Optic::Eye, &dark, 0, true).is_empty());
        let mut half = dark;
        half.phase = 0.5;
        half.moon = pointing(0., 30. * DEG).forward();
        half.night = night_light(angles(half.sun).1, angles(half.moon).1, half.phase, 0.);
        let lit = SkyState::at(elapsed, 0.35, 1.);
        for optic in [Optic::Finder, Optic::Plossl, Optic::Plossl9, Optic::Plossl9Barlow] {
            let clear = draw(optic, &dark, 0, true);
            assert!(clear.iter().all(|p| p.kind == PuffKind::Point && p.glow > 0.));
            let unit = ARCMIN * DEEP_DISTANCE;
            let at = merope * DEEP_DISTANCE;
            let (s, c) = sin_cos(205. * DEG);
            let along = north * c + east * s;
            let across = along.cross(merope);
            let fibres: Vec<_> = clear.iter().copied().filter(|p| p.size < unit).collect();
            assert!(fibres.iter().any(|p| p.size < 0.18 * unit));
            assert!(fibres.iter().any(|p| p.size > 0.8 * unit));
            let reach = fibres.iter().map(|p| (p.at - at).dot(along) / unit).fold(0., f32::max);
            // The stop clips the outer filaments at high power.
            if optic.power() < 100. {
                assert!((17.9..18.6).contains(&reach));
            }
            let inner = fibres.iter().filter(|p| p.at.distance(at) < 6. * unit).count();
            assert!(inner > 100);
            // Count resolved maxima across a 7′ slice in the inner fan.
            let cut: Vec<_> = (-35..=35)
                .map(|i| profile(&fibres, at + (along * 3.7 + across * (i as f32 * 0.1)) * unit))
                .collect();
            let peaks = cut.array_windows().filter(|[a, b, c]| b > a && b > c).count();
            let asymmetry: f32 = cut.iter().zip(cut.iter().rev()).map(|(a, b)| (a - b).abs()).sum();
            println!("{optic:?} Merope inner samples {inner}, transverse peaks {peaks}");
            assert!(peaks >= 4 && asymmetry > 0.45 * cut.iter().sum::<f32>());
            if optic.power() < 100. {
                for (ra, dec) in
                    [(56.457, 24.368), (56.219, 24.113), (56.871, 24.105), (56.303, 24.467), (57.291, 24.053)]
                {
                    let at = dark.to_world(equatorial(ra * DEG, dec * DEG)) * DEEP_DISTANCE;
                    assert!(clear.iter().any(|p| p.kind == PuffKind::Point && p.at == at && p.glow > 0.01));
                }
            }
            let peak = |image: &[Puff]| image.iter().find(|p| p.at == merope * DEEP_DISTANCE).unwrap().glow;
            let glow = peak(&clear);
            let ratio = |sky, filter, moonless| peak(&draw(optic, sky, filter, moonless)) / glow;
            let lunar = ratio(&half, 0, false);
            let glare = ratio(&lit, 0, true);
            let pupil = optic.aperture_mm() / (7. * optic.power());
            assert!((glow / (pupil * pupil) - 0.0608).abs() < 0.001);
            assert!((0.3..0.4).contains(&lunar) && glare < 0.08);
            assert!((ratio(&dark, 2, true) - 0.28).abs() < 1e-5);
            assert!((ratio(&dark, 1, true) - 0.25).abs() < 1e-5);
            assert!((ratio(&half, 0, true) - 1.).abs() < 1e-5);
            assert!((ratio(&SkyState::at(elapsed, 0., 0.7), 0, true) - 0.7).abs() < 1e-5);
            println!(
                "{optic:?} Merope peak {glow:.7}, half Moon {lunar:.6}×, lamps {glare:.6}×, fan {reach:.3}′"
            );
        }
    }

    #[test]
    fn bright_stars_emit_luminous_scatter_halos_while_keeping_doubles_resolved() {
        let catalogue = load();
        let sky = SkyState::at(5. * 3600., 0., 1.);
        let eq = equatorial(56.871 * DEG, 24.105 * DEG);
        let alcyone = catalogue.bright.iter().find(|s| s.eq.distance(eq) < 2. * ARCSEC).unwrap();
        let dir = sky.to_world(alcyone.eq);
        for optic in [Optic::Finder, Optic::Plossl, Optic::Plossl9, Optic::Plossl9Barlow] {
            let draw = |magnitude, bv| {
                let mut scene = view(Quat::facing(dir, Vec3::Y), optic);
                let field = Field::new(scene.eye, optic, 0.);
                let star = Star { eq: alcyone.eq, magnitude, bv, companion_arcsec: None };
                let stops = optic.limit(&sky.night) - magnitude - extinction(dir.y);
                field.scatter(&mut scene, star, dir, stops);
                field.star(&mut scene, star, dir, stops, 0.);
                scene.puffs
            };
            let bright = draw(2.8, -0.09);
            let [outer, halo, core] = bright.as_slice() else { panic!("expected scatter and core") };
            let faint = draw(8.5, -0.09);
            let field_star = faint.last().unwrap();
            let px = |p: &Puff| p.size * HEIGHT / (p.at.dot(dir) * tan(optic.fov() * 0.5));
            let y = |p: &Puff| p.color.dot(Vec3::new(0.2126, 0.7152, 0.0722)) * p.glow * (1. - 1. / 1024.);
            assert_eq!(halo.at, core.at);
            assert!(halo.color.z > halo.color.y && halo.color.y > halo.color.x);
            assert!((12.0..24.1).contains(&px(halo)) && halo.size > 2. * core.size);
            assert_eq!(outer.at, core.at);
            assert!((24.0..46.1).contains(&px(outer)) && outer.size > 1.8 * halo.size);
            assert!(outer.glow < halo.glow && outer.glow > 0.01);
            assert!(halo.size > faint[0].size && halo.glow > 0.05 && core.glow > 2. * field_star.glow);
            if optic.power() < 100. {
                assert!(core.size > 1.4 * field_star.size);
            }
            let vega = draw(0.02, 0.)[0].color;
            let capella = draw(0.08, 0.79)[0].color;
            assert!(vega.z > vega.y && vega.y > vega.x);
            assert!(capella.x > capella.y && capella.y > capella.z);
            let gold = draw(2.8, 1.5)[0].color;
            assert!(gold.x > gold.y && gold.y > gold.z);
            assert_eq!(draw(2.8, 0.)[0].color, Vec3::new(1., 1., 1.));
            let mut scene = view(Quat::facing(dir, Vec3::Y), optic);
            let params = SkyRenderParams { moonless: true, ..Default::default() };
            catalogue.draw_extended(&mut scene, optic, &sky, 5. * 3600., false, params);
            let actual: Vec<_> = scene.puffs.iter().filter(|p| p.at == dir * STAR_DISTANCE).collect();
            let [outer, wing, centre] = actual.as_slice() else { panic!("expected three points at Alcyone") };
            assert!(outer.size > wing.size && outer.glow < wing.glow);
            assert!(wing.size > centre.size && wing.color.z > wing.color.x);
            for (name, p) in [
                ("core", core),
                ("halo", halo),
                ("field", field_star),
                ("Alcyone core", *centre),
                ("Alcyone halo", *wing),
            ] {
                println!(
                    "{optic:?} {name} diameter {:.5}px, glow {:.7}, linear peak Y {:.7}",
                    px(p),
                    p.glow,
                    y(p)
                );
            }
        }
        let sky = SkyState::epoch();
        let scene = aimed(&catalogue, &sky, Optic::Plossl9, 281.0848, 39.6701);
        let pair = [&catalogue.doubles[2], &catalogue.doubles[3]].map(|star| {
            let at = sky.to_world(star.eq) * STAR_DISTANCE;
            let image: Vec<_> = scene.puffs.iter().filter(|p| p.at == at).collect();
            let [halo, core] = image.as_slice() else { panic!("expected ε Lyrae core and halo") };
            assert!(halo.glow < core.glow * 0.02 && halo.size > core.size);
            *core
        });
        let separation = pair[0].at.distance(pair[1].at);
        assert!(separation > 0.632 * pair[0].size.max(pair[1].size));
        println!(
            "ε Lyrae {:.5}″ apart, FWHM {:.5}″",
            separation / (STAR_DISTANCE * ARCSEC),
            0.632 * pair[0].size / (STAR_DISTANCE * ARCSEC)
        );
    }

    #[test]
    fn deep_maps_face_the_eye_with_north_up_and_west_right_between_hills_and_dome() {
        let catalogue = deep_catalogue();
        let hours: Vec<_> = (0..24).map(|h| SkyState::at(f64::from(h) * 3600., 0., 1.)).collect();
        for object in &catalogue.atlas {
            let altitude = |sky: &SkyState| sky.to_world(object.eq).y;
            let sky = hours.iter().max_by(|a, b| altitude(a).total_cmp(&altitude(b))).unwrap();
            let dir = sky.to_world(object.eq);
            let mut scene = view(Quat::facing(dir, Vec3::Y), Optic::Plossl9);
            catalogue.draw_at(&mut scene, Optic::Plossl9, sky, false, 0.);
            let body = scene.bodies.iter().find(|b| b.id == named(object.name, 0)).unwrap();
            assert_eq!(Some(body.mesh), catalogue.deep.mesh(object.name, 0.));
            assert!(body.at.length() > 110. && (body.at.length() - 128.).abs() < 0.001);
            assert!(body.at.length().hypot(body.scale.x) < DOME_RADIUS);
            let west = object.plate.cross(Vec3::Z).direction().unwrap();
            assert!(sky.to_equatorial(body.turn.right()).dot(west) > 0.9999);
            assert!(sky.to_equatorial(body.turn.up()).dot(west.cross(object.plate)) > 0.9999);
            assert!(body.turn.forward().distance(sky.to_world(object.plate)) < 1e-5);
            assert!(object.plate.distance(object.eq) < object.half);
            assert!(body.glow > 0. && body.clear == 1. && !body.casts);
        }
        for (id, ra, dec, hours) in [
            ("M31", 10.685, 41.269, 4.),
            ("M42", 83.819, -5.39, 8.),
            ("M57", 283.396, 33.03, 0.),
            ("M27", 299.9, 22.72, 0.),
            ("M13", 250.42, 36.46, 0.),
        ] {
            let sky = SkyState::at(hours * 3600., 0., 1.);
            let scene = aimed(&catalogue, &sky, Optic::Plossl9, ra, dec);
            let body = scene.bodies.iter().find(|b| b.id == named(id, 0)).unwrap();
            assert!(body.at.direction().unwrap().distance(scene.eye.turn.forward()) < 0.03 * DEG, "{id}");
            assert!(scene.bodies.iter().all(|b| b.at.y > 0. && b.at.dot(scene.eye.turn.forward()) > 0.));
        }
    }

    #[test]
    fn moonless_atlas_keeps_faint_structure_and_lamp_contrast() {
        let catalogue = deep_catalogue();
        for (name, hours) in [
            ("M42", 8.),
            ("M31", 4.),
            ("NGC6960", 0.),
            ("NGC6992", 0.),
            ("M8", 0.),
            ("M27", 0.),
            ("M57", 0.),
            ("M78", 8.),
        ] {
            let object = catalogue.atlas.iter().find(|o| o.name == name).unwrap();
            let elapsed = hours * 3600.;
            let peak = |optic, lamps| {
                let sky = SkyState::at(elapsed, lamps, 1.);
                let dir = sky.to_world(object.eq);
                let mut scene = view(Quat::facing(dir, Vec3::Y), optic);
                let params = SkyRenderParams { moonless: true, ..Default::default() };
                catalogue.draw_extended(&mut scene, optic, &sky, elapsed, false, params);
                scene.bodies.iter().find(|b| b.id == named(name, 0)).unwrap().glow
            };
            let wide = peak(Optic::Plossl, 0.);
            let high = peak(Optic::Plossl9, 0.);
            let lit = peak(Optic::Plossl, 1.);
            println!("{name} New Moon 32 mm {wide:.7}, 9 mm {high:.7}, lamps 32 mm {lit:.7}");
            // Compare exposure per unit surface brightness. A fixed
            // minimum peak overexposes extended objects like the Lagoon.
            assert!(wide / object.peak > 0.0008 && lit < 0.5 * wide);
            let ratio = 9. / 32.;
            assert!((high / wide - ratio * ratio).abs() < 0.0001);
        }
    }

    #[test]
    fn deep_sky_fades_in_glare_and_in_a_small_exit_pupil() {
        let catalogue = deep_catalogue();
        let glow = |hours, lamps, adapt, optic, ra| {
            let sky = SkyState::at(hours * 3600., lamps, adapt);
            let scene = aimed(&catalogue, &sky, optic, ra, -5.39);
            scene.bodies.iter().find(|b| b.id == named("M42", 0)).map_or(0., |b| b.glow)
        };
        let peak = glow(8., 0., 1., Optic::Plossl, 83.82);
        assert!(peak > glow(8., 1., 1., Optic::Plossl, 83.82));
        assert!(peak > glow(8., 0., 0., Optic::Plossl, 83.82));
        assert!(peak > glow(8., 0., 1., Optic::Plossl9, 83.82));
        assert!(glow(8., 0., 1., Optic::Plossl9, 84.5) > 0.); // only the wing in view
        assert_eq!(glow(8., 0., 1., Optic::Plossl9, 86.), 0.);
        assert_eq!(glow(0., 0., 1., Optic::Plossl, 83.82), 0.); // below horizon
    }

    #[test]
    fn gaia_resolves_faint_members_of_both_clusters_in_perseus_orion_and_messier_fields() {
        let catalogue = load();
        assert_eq!(catalogue.gaia.len(), 90);
        assert_eq!(catalogue.gaia.iter().map(|g| g.rows.len()).sum::<usize>(), 194_201);
        for (name, ra, dec, hours, minimum) in [
            ("M13", 250.425, 36.467, 0., 80),
            ("M15", 322.49, 12.17, 1., 60),
            ("M45", 56.75, 24.117, 6., 12),
            ("NGC869", NGC869.0, NGC869.1, 5., 100),
            ("NGC884", 35.6, 57.14, 5., 100),
            ("M42", 83.8186, -5.3897, 8., 35),
        ] {
            let sky = SkyState::at(hours * 3600., 0., 1.);
            let optic = Optic::Plossl9;
            let scene = aimed(&catalogue, &sky, optic, ra, dec);
            let limit = optic.limit(&sky.night);
            let target = equatorial(ra * DEG, dec * DEG);
            let patch = catalogue.gaia.iter().find(|g| g.centre.distance(target) < g.radius).unwrap();
            let faint = patch
                .stars(limit)
                .filter(|star| {
                    let dir = sky.to_world(star.eq);
                    star.magnitude > 12.2
                        && star.magnitude + extinction(dir.y) < limit
                        && dir.dot(scene.eye.turn.forward()) > cos(optic.field() / 2.)
                        && scene.puffs.iter().any(|p| p.at == dir * STAR_DISTANCE && p.glow > 0.)
                })
                .count();
            println!("{name}: {faint} visible Gaia stars beyond 12.2, limit {limit:.2}");
            assert!(faint >= minimum, "{name} resolved only {faint}");
            if name == "M42" {
                for member in trapezium() {
                    let at = sky.to_world(member.eq) * STAR_DISTANCE;
                    assert_eq!(
                        cores(&scene)
                            .filter(|p| p.at.distance(at) < STAR_DISTANCE * 2. * DEG / 3600.)
                            .count(),
                        1
                    );
                }
            }
        }
    }

    #[test]
    fn zooming_from_eye_to_finder_32mm_9mm_resolves_monotonically_fainter_magnitudes() {
        let catalogue = load();
        let sky = SkyState::at(5. * 3600., 0., 1.);
        let target = sky.to_world(equatorial(NGC869.0 * DEG, NGC869.1 * DEG));
        let key = |at: Vec3| at.to_array().map(f32::to_bits);
        let mut previous = 0.;
        for (optic, expected) in [
            (Optic::Eye, 6.16),
            (Optic::Finder, 10.16),
            (Optic::Plossl, 13.36),
            (Optic::Plossl9, 14.06),
            (Optic::Plossl9Barlow, 14.17),
        ] {
            let scene = aimed(&catalogue, &sky, optic, NGC869.0, NGC869.1);
            let points: BTreeMap<_, _> = scene
                .puffs
                .iter()
                .filter(|p| p.kind == PuffKind::Point)
                .map(|p| (key(p.at), p.glow))
                .collect();
            let limit = optic.limit(&sky.night);
            assert!((limit - expected).abs() < 0.01);
            // Count stars inside the inscribed field, excluding the sub-threshold
            // fade. Look each up independently in the original survey rows.
            let mut count = 0;
            let mut faintest = 0_f32;
            let edge = cos(optic.field() * 0.5);
            let mut measure = |star: Star| {
                let dir = sky.to_world(star.eq);
                if dir.dot(target) > edge && star.magnitude + extinction(dir.y) <= limit {
                    let at = key(dir * STAR_DISTANCE);
                    assert!(points.get(&at).is_some_and(|g| *g > 0.), "{optic:?} mag {}", star.magnitude);
                    count += 1;
                    faintest = faintest.max(star.magnitude);
                }
            };
            if optic.is_eyepiece() {
                let patch = catalogue
                    .gaia
                    .iter()
                    .find(|p| p.centre.distance(sky.to_equatorial(target)) < p.radius)
                    .unwrap();
                patch.stars(limit).for_each(&mut measure);
            } else {
                all(&catalogue).filter(|s| s.magnitude < limit).for_each(&mut measure);
            }
            println!("NGC 869 {optic:?} limit {limit:.3}, {count} points, faintest {faintest:.3}");
            assert!(faintest > previous && limit - faintest < 0.18);
            previous = faintest;
        }
    }

    #[test]
    fn uhc_filter_boosts_emission_nebulae_and_suppresses_galaxies_while_moon_filter_dims_moon() {
        let catalogue = deep_catalogue();
        load_solar_system(&catalogue);
        let render = |dir, sky: &SkyState, optic, params| {
            let mut scene = view(Quat::facing(dir, Vec3::Y), optic);
            scene.sky.strength = 1.;
            catalogue.draw_extended(&mut scene, optic, sky, 0., false, params);
            scene
        };
        let clear = SkyRenderParams::default();
        let uhc = SkyRenderParams { filter: 2, ..clear };
        let nd = SkyRenderParams { filter: 1, ..clear };
        let dew = SkyRenderParams { dew_haze: 1., ..clear };
        let ratio = |a: f32, b: f32, expected: f32| assert!((a / b - expected).abs() < 1e-5);
        for (name, hours, line) in [
            ("M42", 8., true),
            ("M31", 4., false),
            ("M33", 4., false),
            ("M8", 0., true),
            ("M57", 0., true),
            ("M27", 0., true),
            ("NGC6960", 0., true),
            ("NGC6992", 0., true),
            ("NGC7000", 0., true),
            ("NGC2237", 8., true),
        ] {
            let sky = SkyState::at(hours * 3600., 0., 1.);
            let object = catalogue.atlas.iter().find(|o| o.name == name).unwrap();
            let dir = sky.to_world(object.eq);
            let draw = |optic, params| render(dir, &sky, optic, params);
            let body = |scene: &Scene| scene.bodies.iter().find(|b| b.id == named(name, 0)).unwrap().clone();
            let low = draw(Optic::Plossl, clear);
            let peak = body(&low).glow;
            let high = body(&draw(Optic::Plossl9, clear)).glow;
            let barlow = body(&draw(Optic::Plossl9Barlow, clear)).glow;
            let filtered = draw(Optic::Plossl, uhc);
            println!(
                "{name} 32mm {peak:.6}, 9mm {high:.6}, 9mm 2x {barlow:.6}, UHC 32mm {:.6}",
                body(&filtered).glow
            );
            assert!(peak > high && high > barlow && barlow > 0.);
            ratio(body(&filtered).glow, peak, if line { 2.6 } else { 0.28 });
            ratio(filtered.sky.strength, low.sky.strength, 0.25);
            ratio(body(&draw(Optic::Plossl, dew)).glow, peak, 0.35);
            if name == "M42" {
                assert!(body(&filtered).tint.x < body(&low).tint.x);
                let star = |scene: &Scene| {
                    scene.puffs.iter().find(|p| (p.at.length() - STAR_DISTANCE).abs() < 0.001).unwrap().glow
                };
                ratio(star(&filtered), star(&low), 0.55);
                ratio(star(&draw(Optic::Plossl, nd)), star(&low), 0.25);
                let dome = |optic| {
                    draw(optic, clear)
                        .bodies
                        .into_iter()
                        .find(|b| b.id == named("milky way", 0))
                        .unwrap()
                        .glow
                };
                assert!(dome(Optic::Plossl) > dome(Optic::Plossl9) && dome(Optic::Plossl9Barlow) > 0.);
            }
        }
        let sky = SkyState::epoch();
        let lunar = |params| render(sky.moon, &sky, Optic::Plossl, params);
        let disc = |scene: Scene| scene.bodies.into_iter().find(|b| b.id == named("lunar disc", 0));
        ratio(disc(lunar(nd)).unwrap().glow, disc(lunar(clear)).unwrap().glow, 0.28);
        let dark = lunar(SkyRenderParams { moonless: true, ..clear });
        assert!(dark.sky.strength < lunar(clear).sky.strength && disc(dark).is_none());
    }

    #[test]
    fn double_stars_albireo_and_epsilon_lyrae_resolve_into_distinct_components_in_eyepiece() {
        let catalogue = load();
        let mut epsilon = Vec::new();
        for (ra, dec, hours, separation, pa) in [
            (292.6803, 27.9597, 0., 34.3, 54.),
            (281.0848, 39.6701, 0., 2.3, 345.),
            (281.0951, 39.6129, 0., 2.4, 75.4),
            (200.9814, 54.9254, 0., 14.4, 153.),
            (113.6494, 31.8883, 9., 5.5, 51.56),
            (316.7248, 38.7494, 0., 31.8, 153.41),
            (30.9748, 42.3297, 4., 9.4, 62.9),
            (12.2762, 57.8152, 4., 13.4, 326.66),
            (194.00696, 38.31839, -5., 19.3, 229.),
            (221.24641, 27.07497, -4., 2.9, 345.),
        ] {
            let sky = SkyState::at(hours * 3600., 0., 1.);
            let centre = equatorial(ra * DEG, dec * DEG);
            let dir = sky.to_world(centre);
            let scene = aimed(&catalogue, &sky, Optic::Plossl9, ra, dec);
            let mut near: Vec<_> = cores(&scene)
                .filter(|p| p.at.distance(dir * STAR_DISTANCE) < 60. * ARCSEC * STAR_DISTANCE)
                .collect();
            near.sort_by(|a, b| b.glow.total_cmp(&a.glow));
            let [a, b, ..] = near.as_slice() else { panic!("missing components at RA {ra}") };
            let delta = (b.at - a.at) / (STAR_DISTANCE * ARCSEC);
            assert!((delta.length() - separation).abs() < 0.12, "{ra}: {}", delta.length());
            let north = sky.axes[2].along_plane(dir).direction().unwrap();
            let east = north.cross(dir);
            let angle = atan2(delta.dot(east), delta.dot(north));
            assert!(cos(angle - pa * DEG) > 0.999, "{ra}: {}", angle / DEG);
            assert!(a.glow > b.glow && b.glow > 0.);
            assert!(
                near.iter()
                    .skip(2)
                    .all(|p| p.at.distance(a.at).min(p.at.distance(b.at)) > 4. * ARCSEC * STAR_DISTANCE)
            );
            if separation == 34.3 {
                assert!(a.color.x > a.color.z && b.color.z > b.color.x);
            }
            if separation < 3. {
                assert!(a.at.distance(b.at) > 0.632 * a.size);
                if ra > 280. {
                    epsilon.push(a.at);
                }
            }
            if separation == 14.4 {
                let wide = aimed(&catalogue, &sky, Optic::Plossl, ra, dec);
                let alcor = sky.to_world(equatorial(201.3062 * DEG, 54.9879 * DEG));
                assert_eq!(
                    cores(&wide)
                        .filter(|p| p.at.distance(alcor * STAR_DISTANCE) < 4. * ARCSEC * STAR_DISTANCE)
                        .count(),
                    1
                );
            }
        }
        assert!((epsilon[0].distance(epsilon[1]) / (STAR_DISTANCE * ARCSEC) - 208.).abs() < 1.);
    }

    #[test]
    fn newtonian_fan_overlaps_and_conserves_light_at_267x() {
        let optic = Optic::Plossl9Barlow;
        for tilt in [7.2, 30.] {
            let mut scene = view(Quat::NONE, optic);
            let params = SkyRenderParams { collim_x_arcmin: tilt, ..Default::default() };
            let field = Field::with_params(scene.eye, optic, params);
            let star = Star { eq: -Vec3::Z, magnitude: 3., bv: 0., companion_arcsec: None };
            let sharp = field.point(star.eq * STAR_DISTANCE, star.bv, star.magnitude, 11.);
            field.star(&mut scene, star, star.eq, 11., 0.);
            let (core, fan) = scene.puffs.split_last().unwrap();
            let flux: f32 = scene
                .puffs
                .iter()
                .map(|p| {
                    let ratio = p.size / sharp.size;
                    p.glow * ratio * ratio
                })
                .sum();
            assert!((flux / sharp.glow - 1.).abs() < 1e-5);
            assert!((core.glow / sharp.glow - (1. - (0.06 * tilt).min(0.45))).abs() < 1e-5);

            let mut previous = core;
            for p in fan {
                let along = core.at.x - p.at.x;
                assert!(along > 0. && p.at.y.abs() <= along * tan(30. * DEG));
                if p.at.y == 0. {
                    let step = previous.at.distance(p.at) / (2. * previous.size);
                    assert!(step > 0. && step <= 0.45);
                    assert!(p.size >= previous.size && p.glow < previous.glow);
                    previous = p;
                } else {
                    assert!(p.at.distance(previous.at) <= 0.45 * 2. * previous.size);
                    assert!(p.glow < previous.glow);
                }
            }
            assert!(previous.size > core.size && fan.iter().any(|p| p.at.y != 0.));
        }
    }

    #[test]
    fn high_power_seeing_and_newtonian_coma_redistribute_the_core() {
        let clear = SkyRenderParams { optic_design: OPTIC_NEWTONIAN, ..Default::default() };
        let seeing = SkyRenderParams { seeing_arcsec: 2., ..clear };
        let draw = |optic, params, t| {
            let mut scene = view(Quat::NONE, optic);
            let field = Field::with_params(scene.eye, optic, params);
            let star = Star { eq: -Vec3::Z, magnitude: 3., bv: 0., companion_arcsec: None };
            field.star(&mut scene, star, star.eq, 11., t);
            scene.puffs
        };
        let sharp = draw(Optic::Plossl9, clear, 0.)[0];
        let soft = draw(Optic::Plossl9, seeing, 0.)[0];
        assert!(soft.size > sharp.size && soft.glow < sharp.glow);
        assert_eq!(soft.glow, draw(Optic::Plossl9, seeing, 0.)[0].glow);
        assert_ne!(soft.glow, draw(Optic::Plossl9, seeing, 0.1)[0].glow);
        assert_eq!(draw(Optic::Plossl, seeing, 0.)[0].glow, draw(Optic::Plossl, seeing, 0.1)[0].glow);
        // Also retain the original six samples for the wider default
        // point. The physical tube splits the fan into more samples.
        let clear = SkyRenderParams::default();
        let sharp = draw(Optic::Plossl9, clear, 0.)[0];
        let tilted = SkyRenderParams { collim_x_arcmin: 6., collim_y_arcmin: -4., ..clear };
        let fan = draw(Optic::Plossl9, tilted, 0.);
        assert_eq!(fan.len(), 6);
        assert!(fan[..5].iter().all(|p| p.at.x < 0. && p.at.y > 0.));
        assert!((fan.iter().map(|p| p.glow).sum::<f32>() - sharp.glow).abs() < 1e-5);
        assert_eq!(draw(Optic::Larkspur9Barlow, tilted, 0.).len(), 1);
    }

    fn events(elapsed: f64, dir: Vec3, optic: Optic) -> Vec<Puff> {
        let sky = SkyState::at(elapsed, 0., 1.);
        let mut scene = view(Quat::facing(dir, Vec3::Y), optic);
        let field = Field::new(scene.eye, optic, 0.);
        draw_sky_events(&mut scene, &sky, &field, elapsed, optic.limit(&sky.night));
        scene.puffs
    }

    #[test]
    fn iss_fades_into_shadow_and_satellites_and_aircraft_keep_their_light_patterns() {
        let station = |t, optic| {
            let iss = sky_events::iss_pass(t, &SkyState::at(t, 0., 1.)).unwrap();
            events(t, iss.dir, optic).into_iter().find(|p| p.at == iss.dir * EVENT_DISTANCE)
        };
        for optic in [Optic::Eye, Optic::Finder] {
            let peak = station(sky_events::ISS_PASS_1_PEAK_S, optic).unwrap();
            assert_eq!(peak.kind, PuffKind::Point);
            assert!(peak.color.x > peak.color.z && peak.glow > station(470., optic).unwrap().glow);
            assert!(station(490., optic).is_none());
        }
        let sat = sky_events::active_satellites(0., &SkyState::epoch())[0];
        let dots = events(0., sat.dir, Optic::Finder);
        assert!(
            dots.iter().any(|p| p.kind == PuffKind::Point && p.at == sat.dir * EVENT_DISTANCE && p.glow > 0.)
        );
        let lights = |t| {
            let jet = sky_events::active_aircraft(t).unwrap();
            events(t, jet.dir, Optic::Finder)
                .into_iter()
                .filter(|p| p.at.distance(jet.dir * EVENT_DISTANCE) < EVENT_DISTANCE * 3. * DEG / 60.)
                .map(|p| p.color)
                .collect::<Vec<_>>()
        };
        let steady = lights(0.5);
        assert_eq!(steady.len(), 2);
        assert!(steady[0].x > steady[0].y && steady[1].y > steady[1].x);
        assert!(lights(0.).contains(&Vec3::new(1., 1., 1.)));
        assert_eq!(lights(0.87).iter().filter(|&&c| c == steady[0]).count(), 2);
    }

    #[test]
    fn both_white_flashes_clear_the_steady_wingtips_in_the_finder() {
        for t in [0., 0.15] {
            let jet = sky_events::active_aircraft(t).unwrap();
            let dots = events(t, jet.dir, Optic::Finder);
            let flash = dots.iter().find(|p| p.color == Vec3::new(1., 1., 1.)).unwrap();
            for color in [Vec3::new(1., 0.16, 0.10), Vec3::new(0.16, 1., 0.36)] {
                let nav = dots.iter().find(|p| p.color == color).unwrap();
                assert!(flash.at.distance(nav.at) > flash.size + nav.size);
                assert!(flash.glow > 2. * nav.glow);
            }
        }
    }

    #[test]
    fn atlas_condensation_and_tail_fade_in_stray_light() {
        let t = 8. * 3600.;
        let comet = sky_events::comet_state(t, &SkyState::at(t, 0., 1.)).unwrap();
        for optic in [Optic::Finder, Optic::Plossl] {
            let draw = |lamps| {
                let sky = SkyState::at(t, lamps, 1.);
                let mut scene = view(Quat::facing(comet.dir, Vec3::Y), optic);
                let field = Field::new(scene.eye, optic, 0.);
                draw_sky_events(&mut scene, &sky, &field, t, optic.limit(&sky.night));
                scene
                    .puffs
                    .into_iter()
                    .filter(|p| (p.at.length() - DEEP_DISTANCE).abs() < 0.001)
                    .collect::<Vec<_>>()
            };
            let dark = draw(0.);
            let lit = draw(1.);
            let [coma, nucleus, tail @ ..] = dark.as_slice() else { panic!("missing ATLAS") };
            assert_eq!(nucleus.at, coma.at);
            assert!(nucleus.size < coma.size && nucleus.glow > 0. && nucleus.glow < coma.glow);
            assert_eq!(tail.len(), 10);
            assert!(tail.array_windows().all(|[a, b]| {
                a.way.length() < b.way.length()
                    && a.at.distance(b.at) < (a.way.length() + b.way.length()) * 0.5
            }));
            assert_eq!(lit.len(), dark.len());
            assert!(lit.iter().zip(&dark).all(|(a, b)| a.glow < 0.5 * b.glow));
        }
    }

    #[test]
    fn iss_lunar_transit_resolves_h_wing_segments_and_orionids_and_comet_draw_cleanly() {
        let catalogue = load();
        let elapsed = sky_events::ISS_PASS_2_PEAK_S;
        let sky = SkyState::at(elapsed, 0., 1.);
        let iss = sky_events::iss_pass(elapsed, &sky).unwrap();
        assert!(iss.in_lunar_transit);
        let mut scene = view(Quat::facing(sky.moon, Vec3::Y), Optic::Plossl9Barlow);
        catalogue.draw_extended(&mut scene, Optic::Plossl9Barlow, &sky, elapsed, false, Default::default());
        let sparks: Vec<_> = scene.puffs.iter().filter(|p| p.kind == PuffKind::Spark).collect();
        assert_eq!(sparks.len(), 10);
        assert_eq!(scene.items.len(), sparks.len());
        for (p, mask) in sparks.iter().zip(&scene.items) {
            assert_eq!(p.at, mask.at);
            assert!((p.at.length() - EVENT_DISTANCE).abs() < 0.001);
            assert!(p.alpha >= 0.95 && p.color.length() < 0.1 && mask.clear == 0.);
            assert!(mask.turn.up().dot(p.way.direction().unwrap()) > 0.999);
        }
        assert!((sparks[0].way.length() / (EVENT_DISTANCE * ARCSEC) - 44.).abs() < 0.01);
        assert!(sparks[0].way.dot(iss.vel_dir).abs() < 1e-6);
        assert!(sparks[2..].iter().all(|p| p.way.direction().unwrap().dot(iss.vel_dir) > 0.999));
        let mut legacy = view(scene.eye.turn, Optic::Plossl9);
        catalogue.draw_full(&mut legacy, Optic::Plossl9, &sky, false, 0., None);
        assert_eq!(legacy.items.len(), 10);
        assert!(legacy.items[0].at.distance(scene.items[0].at) < 3. * ARCSEC * EVENT_DISTANCE);

        let (t, streak) = (0..12000)
            .find_map(|i| {
                let t = f64::from(i) / 10.;
                sky_events::active_meteors(t, &SkyState::at(t, 0., 1.))
                    .into_iter()
                    .find(|m| m.is_orionid && m.is_bolide && m.alpha > 0.3)
                    .map(|m| (t, m))
            })
            .unwrap();
        let wake: Vec<_> = events(t, streak.head, Optic::Eye)
            .into_iter()
            .filter(|p| p.kind == PuffKind::Spark && p.color == streak.color)
            .collect();
        assert_eq!(wake.len(), 12);
        assert!(wake.iter().all(|p| p.way.dot(streak.head - streak.tail) > 0. && p.color.y > p.color.x));
        assert!(wake.array_windows().all(|[a, b]| a.glow < b.glow && a.size < b.size));

        let t = 8. * 3600.;
        let comet = sky_events::comet_state(t, &SkyState::at(t, 0., 1.)).unwrap();
        let trail: Vec<_> =
            events(t, comet.dir, Optic::Finder).into_iter().filter(|p| p.color == comet.color).collect();
        assert_eq!(trail.len(), 11);
        assert_eq!(trail[0].kind, PuffKind::Point);
        assert_eq!(trail[0].at, comet.dir * DEEP_DISTANCE);
        assert!(trail[1..].iter().all(|p| p.kind == PuffKind::Spark && p.way.dot(comet.tail_dir) > 0.));
        assert!(trail[1..].array_windows().all(|[a, b]| a.glow > b.glow && a.size < b.size));
    }

    #[test]
    fn vega_retains_a_luminous_disc_at_the_focuser_stop() {
        use telescope_shared::items::{FOCUS_MAX_MM, PART_EYEPIECE_9, PART_EYEPIECE_32, defocus_arcsec};
        let catalogue = load();
        let sky = SkyState::epoch();
        let vega = sky.to_world(equatorial(279.235 * DEG, 38.784 * DEG));
        for (optic, kind) in [(Optic::Plossl, PART_EYEPIECE_32), (Optic::Plossl9, PART_EYEPIECE_9)] {
            let point = |blur| {
                let mut scene = view(Quat::facing(vega, Vec3::Y), optic);
                catalogue.draw_at(&mut scene, optic, &sky, false, blur);
                scene
                    .puffs
                    .into_iter()
                    .filter(|p| p.at.distance(vega * STAR_DISTANCE) < STAR_DISTANCE * 0.002 * DEG)
                    .max_by(|a, b| a.glow.total_cmp(&b.glow))
                    .unwrap()
            };
            let sharp = point(0.);
            let soft = point(defocus_arcsec(kind, FOCUS_MAX_MM));
            assert!(soft.size > 10. * sharp.size);
            assert!(soft.glow > sharp.glow * 0.1 && soft.glow < sharp.glow);
        }
    }

    #[test]
    fn defocus_blur_broadens_eyepiece_stars_and_attenuates_peak_glow() {
        for optic in [Optic::Plossl, Optic::Plossl9] {
            let scene = view(Quat::NONE, optic);
            let sharp = Field::new(scene.eye, optic, 0.0).point(-Vec3::Z * STAR_DISTANCE, 0.2, 8., 4.0);
            let slight = Field::new(scene.eye, optic, 25.0).point(-Vec3::Z * STAR_DISTANCE, 0.2, 8., 4.0);
            let heavy = Field::new(scene.eye, optic, 100.0).point(-Vec3::Z * STAR_DISTANCE, 0.2, 8., 4.0);
            assert!(slight.size > sharp.size && heavy.size > slight.size);
            assert!(slight.glow < sharp.glow && heavy.glow < slight.glow && heavy.glow > 0.0);
        }
    }

    #[test]
    fn hercules_at_the_guide_position_survives_eyepiece_and_barlow_changes() {
        use telescope_shared::astro_cam::SiteId;
        use telescope_shared::house_state::HouseLights;
        use telescope_shared::seasons::NightConfig;
        use telescope_shared::{
            AIM_BARLOW, AIM_BURROW, AIM_DIAGONAL, AIM_LARKSPUR, AIM_MERIDIAN, Aim, guide, items::*,
            optics_sim::RigOptics,
        };

        let catalogue = deep_catalogue();
        let cluster = catalogue.atlas.iter().find(|o| o.name == "M13").unwrap();
        let map = atlas_map("M13", 0.25);
        let site = SiteId::BackyardPatio;
        let night = NightConfig::default();
        let lights = HouseLights::default();
        let eyepieces = [
            PART_EYEPIECE_40,
            PART_EYEPIECE_32,
            PART_EYEPIECE_20,
            PART_EYEPIECE_13,
            PART_EYEPIECE_9,
            PART_EYEPIECE_6,
        ];
        for (lamps, adapt) in [(0., 1.), (lights.stray_lamps(true), lights.adapt)] {
            let sky = SkyState::at_site(0., lamps, adapt, night, site);
            let dir = sky.to_world(cluster.eq);
            let target = guide::target_direction(guide::find_target("M13").unwrap().1, &sky);
            let (az, alt) = angles(target);
            let observe = |flags, eyepiece, optic_design| {
                let focus_mm = best_focus_mm(eyepiece);
                let aim = Aim { az, alt, view: 2, eyepiece, flags, focus_mm, ..Aim::default() };
                let optic = aim.optic();
                let params = SkyRenderParams {
                    optic_design,
                    defocus_arcsec: tube_defocus_arcsec(aim.tube_kind(), eyepiece, focus_mm),
                    seeing_arcsec: RigOptics::default().total_seeing_with_weather(
                        alt,
                        aim.tube_kind(),
                        site.spec().seeing_arcsec,
                        night.weather,
                    ),
                    ..Default::default()
                };
                let mut scene = view(aim.tube(), optic);
                assert!(dir.distance(scene.eye.turn.forward()) < optic.field() * 0.05);
                scene.sky.strength = 1.;
                catalogue.draw_extended(&mut scene, optic, &sky, 0., false, params);

                // Sample the packed plate plus the replacement core at its
                // own distance so a bright foreground star cannot pass this.
                let plate = scene.bodies.iter().find(|b| b.id == named("M13", 0));
                let patch = plate.map_or(0., |b| b.glow * map(0., 0.));
                let core = profile(&scene.puffs, dir * DEEP_DISTANCE);
                // Above the renderer's 0.0033 black point, even with the
                // lights on. At extreme power check resolved stars instead.
                if eyepiece != PART_EYEPIECE_6 || optic.power() <= 400. {
                    let threshold = if eyepiece == PART_EYEPIECE_9 { 0.015 } else { 0.0033 };
                    assert!(patch + core > threshold, "{optic:?} lamps {lamps} plate {patch} core {core}");
                } else {
                    assert!(scene.puffs.iter().any(|p| {
                        p.at.distance(dir * STAR_DISTANCE) < ARCMIN * STAR_DISTANCE && peak_y(p) > 0.01
                    }));
                }
                if aim.tube_kind() == PART_BIG_TUB_8 {
                    if eyepiece == PART_EYEPIECE_32 {
                        assert!(core > 0.05, "{optic:?} lamps {lamps} core {core}");
                        assert!(patch > 0.004, "{optic:?} lamps {lamps} plate {patch}");
                    } else if eyepiece == PART_EYEPIECE_9 {
                        assert!(core > 0.045, "{optic:?} lamps {lamps} core {core}");
                        let grains = scene
                            .puffs
                            .iter()
                            .filter(|p| {
                                p.at.distance(dir * DEEP_DISTANCE) < 2. * ARCMIN * DEEP_DISTANCE
                                    && p.size < 8. * ARCSEC * DEEP_DISTANCE
                                    && peak_y(p) > 0.01
                            })
                            .count();
                        assert!(grains > 200, "{optic:?} lamps {lamps} only {grains} bright blends");
                        if lamps == 0. {
                            let stars = scene
                                .puffs
                                .iter()
                                .filter(|p| {
                                    p.at.distance(dir * STAR_DISTANCE) < 2. * ARCMIN * STAR_DISTANCE
                                        && peak_y(p) > 0.01
                                })
                                .count();
                            assert!(stars >= 80, "{optic:?} only {stars} bright points within 2′");
                        }
                    }
                }
                scene.sky.strength
            };
            for (tube, design) in [
                (0, OPTIC_NEWTONIAN),
                (AIM_LARKSPUR, OPTIC_ACHROMAT),
                (AIM_BURROW, OPTIC_CATADIOPTRIC),
                (AIM_MERIDIAN, OPTIC_CATADIOPTRIC),
            ] {
                for diagonal in [0, AIM_DIAGONAL] {
                    for ep in eyepieces {
                        let plain = observe(tube | diagonal, ep, design);
                        let doubled = observe(tube | diagonal | AIM_BARLOW, ep, design);
                        assert!(plain > doubled && (plain / doubled - 4.).abs() < 1e-5);
                    }
                }
            }
        }
    }

    #[test]
    fn m13_giants_stand_out_above_the_faint_halo_at_high_power() {
        use telescope_shared::astro_cam::SiteId;
        use telescope_shared::seasons::{MoonMode, NightConfig, NightPreset};

        let catalogue = deep_catalogue();
        let night = NightConfig::for_preset(NightPreset::Autumn, MoonMode::NewMoon);
        let sky = SkyState::at_site(0., 0., 1., night, SiteId::MountainObservatory);
        let cluster = catalogue.atlas.iter().find(|o| o.name == "M13").unwrap();
        let dir = sky.to_world(cluster.eq);
        for optic in [Optic::Plossl, Optic::Plossl9, Optic::Plossl9Barlow] {
            let mut scene = view(Quat::facing(dir, Vec3::Y), optic);
            let field = Field::new(scene.eye, optic, 0.);
            catalogue.deep_sky(&mut scene, &sky, &field, optic.limit(&sky.night));
            let mut peaks = Vec::new();
            let mut sampled = Vec::new();
            for p in scene.puffs.iter().filter(|p| (p.at.length() - STAR_DISTANCE).abs() < 0.001) {
                // Measure each pinpoint alone, at its centre and at the nearest
                // pixel centre in a 2100 px tall image. A narrow peak can miss it.
                let pixel = p.at.dot(field.forward) * field.slope / HEIGHT;
                let offset = |axis| (0.5 - (p.at.dot(axis) / pixel).rem_euclid(1.)) * pixel;
                let at = p.at + field.right * offset(field.right) + field.up * offset(field.up);
                let star = std::slice::from_ref(p);
                peaks.push(profile(star, p.at));
                sampled.push(profile(star, at));
            }
            if optic == Optic::Plossl {
                assert!(peaks.is_empty());
                assert!(scene.bodies.iter().any(|b| b.id == named("M13", 0) && b.glow > 0.));
                continue;
            }
            let map = scene.bodies.iter().find(|b| b.id == named("M13", 0)).unwrap();
            let core = profile(&scene.puffs, map.at);
            let edge = profile(&scene.puffs, map.at + field.right * (2. * ARCMIN * DEEP_DISTANCE));
            let grain = scene
                .puffs
                .iter()
                .filter(|p| {
                    p.at.distance(map.at) < 2. * ARCMIN * DEEP_DISTANCE
                        && p.size < 6. * ARCSEC * DEEP_DISTANCE
                        && peak_y(p) > 0.1 * map.glow
                })
                .count();
            println!(
                "{optic:?} M13 added core Y {core:.5}, map gain {:.5}, 2′ Y {edge:.5}, blends {grain}",
                map.glow
            );
            assert!(core > 2. * map.glow && core > 6. * edge && grain > 200);
            let pixel = 2. * DEEP_DISTANCE * field.slope / HEIGHT;
            let sparks = scene
                .puffs
                .iter()
                .filter(|p| p.at.distance(map.at) < 2. * ARCMIN * DEEP_DISTANCE && p.size < 1.2 * pixel);
            assert!(sparks.clone().count() > 1500);
            assert!(sparks.clone().any(|p| p.color.x < p.color.z));
            assert!(sparks.clone().any(|p| p.color.x > p.color.z));
            peaks.sort_by(|a, b| b.total_cmp(a));
            sampled.sort_by(|a, b| b.total_cmp(a));
            assert!(peaks.len() >= 80);
            println!(
                "{optic:?} M13 linear Y at centre {:.6}, 40th {:.6}, 80th {:.6}, sampled peak {:.6}, 40th {:.6}",
                peaks[0], peaks[39], peaks[79], sampled[0], sampled[39]
            );
            assert!(peaks[39] > 0.4 && peaks[79] < 0.3);
            assert!(sampled[39] > 0.35);
        }
    }

    #[test]
    fn m13_giants_and_horizontal_branch_clear_the_unresolved_core_at_677x() {
        use telescope_shared::astro_cam::SiteId;
        use telescope_shared::items::{PART_BIG_TUB_8, PART_EYEPIECE_6, PART_MERIDIAN_8};
        use telescope_shared::seasons::{MoonMode, NightConfig, NightPreset};

        let catalogue = deep_catalogue();
        let night = NightConfig::for_preset(NightPreset::Summer, MoonMode::NewMoon);
        let sky = SkyState::at_site(0., 0., 1., night, SiteId::MountainObservatory);
        let object = catalogue.atlas.iter().find(|o| o.name == "M13").unwrap();
        let cluster = object.cluster.as_ref().unwrap();
        let dir = sky.to_world(object.eq);
        let meridian = eyepiece(PART_MERIDIAN_8, PART_EYEPIECE_6, true);
        let big_tub = eyepiece(PART_BIG_TUB_8, PART_EYEPIECE_6, true);
        let haze = [Optic::Plossl9, Optic::Plossl9Barlow, big_tub, meridian].map(|optic| {
            let mut scene = view(Quat::facing(dir, Vec3::Y), optic);
            let params = SkyRenderParams { seeing_arcsec: 1.5, ..Default::default() };
            let field = Field::with_params(scene.eye, optic, params);
            catalogue.deep_sky(&mut scene, &sky, &field, optic.limit(&sky.night));
            if optic == meridian {
                // A bright blend must not pass for an actual giant.
                let mut peaks = Vec::new();
                let mut giants = 0;
                for p in &scene.puffs {
                    if p.at.distance(dir * STAR_DISTANCE) < 2. * ARCMIN * STAR_DISTANCE {
                        peaks.push(peak_y(p));
                        if peak_y(p) > 0.4
                            && cluster
                                .giants
                                .iter()
                                .any(|s| s.magnitude < 13. && sky.to_world(s.eq) * STAR_DISTANCE == p.at)
                        {
                            giants += 1;
                        }
                    }
                }
                peaks.sort_by(f32::total_cmp);
                let [faint, mid, bright] = [25, 75, 99].map(|i| peaks[peaks.len() * i / 100]);
                assert!(giants >= 25 && mid > 2. * faint && bright > 4. * mid);
            }
            // Average just the broad light around each ring. A single
            // bright star or gap in the Propeller can bias a radial cut.
            scene.puffs.retain(|p| p.size > 12. * ARCSEC * DEEP_DISTANCE);
            [0., cluster.core, 2.].map(|radius| {
                (0..32)
                    .map(|i| {
                        let (s, c) = sin_cos(TAU * i as f32 / 32.);
                        let offset = (field.right * s + field.up * c) * (radius * ARCMIN);
                        profile(&scene.puffs, (dir + offset) * DEEP_DISTANCE)
                    })
                    .sum::<f32>()
                    / 32.
            })
        });
        for [a, b] in haze.array_windows() {
            assert!(a.iter().zip(b).all(|(a, b)| a > b), "{haze:?}");
        }
        let [core, shoulder, halo] = haze[3];
        assert!((0.01..0.025).contains(&core) && core > 2. * shoulder && shoulder > 10. * halo && halo > 0.);
    }

    #[test]
    fn m13_and_other_globulars_resolve_across_the_core_as_the_exit_pupil_shrinks() {
        use telescope_shared::astro_cam::SiteId;
        use telescope_shared::items::{PART_BIG_TUB_8, PART_BURROW_127, PART_EYEPIECE_6, PART_MERIDIAN_8};
        use telescope_shared::seasons::{MoonMode, NightConfig, NightPreset};

        struct Sample {
            count: usize,
            map: f32,
            mist: f32,
            median: f32,
            width: f32,
        }

        let catalogue = deep_catalogue();
        let night = NightConfig::for_preset(NightPreset::Summer, MoonMode::NewMoon);
        let sky = SkyState::at_site(0., 0., 1., night, SiteId::MountainObservatory);
        let barlow = |tube_kind| Optic::Custom {
            tube_kind,
            eyepiece_kind: PART_EYEPIECE_6,
            barlow: true,
            diagonal: false,
        };
        let optics = [
            Optic::Plossl9,
            Optic::Plossl9Barlow,
            barlow(PART_BIG_TUB_8),
            barlow(PART_BURROW_127),
            barlow(PART_MERIDIAN_8),
        ];
        for name in ["M13", "M3", "M5", "M15", "M22"] {
            let cluster = catalogue.atlas.iter().find(|o| o.name == name).unwrap();
            let dir = sky.to_world(cluster.eq);
            let views = optics.map(|optic| {
                let mut scene = view(Quat::facing(dir, Vec3::Y), optic);
                let params = SkyRenderParams { seeing_arcsec: 1.5, ..Default::default() };
                let field = Field::with_params(scene.eye, optic, params);
                catalogue.deep_sky(&mut scene, &sky, &field, optic.limit(&sky.night));
                let map = scene.bodies.iter().find(|b| b.id == named(name, 0));
                let at = dir * DEEP_DISTANCE;
                let mist = scene.puffs.iter().filter(|p| p.at == at).map(peak_y).sum();
                let pixel = STAR_DISTANCE * field.slope / HEIGHT;
                let mut stars: Vec<&Puff> = Vec::new();
                for p in &scene.puffs {
                    if p.at.distance(dir * STAR_DISTANCE) >= 2. * ARCMIN * STAR_DISTANCE {
                        continue;
                    }
                    // As for the giants, sample the nearest pixel in a 2100 px view.
                    // Count neighbours within one seeing disc as a single star.
                    let offset = |axis| (0.5 - (p.at.dot(axis) / pixel).rem_euclid(1.)) * pixel;
                    let at = p.at + field.right * offset(field.right) + field.up * offset(field.up);
                    let separation = params.seeing_arcsec * ARCSEC * STAR_DISTANCE;
                    if profile(std::slice::from_ref(p), at) > 0.01
                        && stars.iter().all(|other| p.at.distance(other.at) > separation)
                    {
                        stars.push(p);
                    }
                }
                let count = stars.len();
                let centre = stars
                    .iter()
                    .filter(|p| p.at.distance(dir * STAR_DISTANCE) < 0.5 * ARCMIN * STAR_DISTANCE)
                    .count();
                println!(
                    "{name} {:.1}× {count} within 2′, {centre} within 0.5′, map {:.7}, mist {mist:.7}",
                    optic.power(),
                    map.map_or(0., |body| body.glow)
                );
                if optic.power() >= 400. {
                    assert!(count > 400 && centre > 50, "{name} {optic:?}");
                    let blur = 0.5 * 10_f32.sqrt() * field.seeing_fwhm() * STAR_DISTANCE;
                    assert!(stars.iter().all(|p| p.size < 8. * pixel || p.size < blur.hypot(3. * pixel)));
                    assert!(map.is_none(), "oversampled globular plate at {}×", optic.power());
                    // The fine background population must survive independently
                    // of the newly resolved points and the fading haze.
                    let grain = scene
                        .puffs
                        .iter()
                        .filter(|p| {
                            p.at.distance(at) < 2. * ARCMIN * DEEP_DISTANCE
                                && p.size < 5. * pixel * DEEP_DISTANCE / STAR_DISTANCE
                                && peak_y(p) > 0.01
                        })
                        .count();
                    assert!(grain > 500, "{name} {optic:?} {grain} visible grains");
                }
                let width = stars.iter().map(|p| p.size / pixel).sum::<f32>() / count as f32;
                let mut peaks: Vec<_> = stars.iter().map(|p| peak_y(p)).collect();
                peaks.sort_by(f32::total_cmp);
                Sample { count, map: map.map_or(0., |body| body.glow), mist, median: peaks[count / 2], width }
            });
            for [a, b] in views.array_windows() {
                assert!(
                    a.count < b.count && (a.map > b.map || a.map == 0. && b.map == 0.) && a.mist > b.mist,
                    "{name}"
                );
            }
            let [_, medium, big_tub, _, meridian] = views;
            if name == "M13" {
                assert_eq!(meridian.count, 1_103);
            }
            assert!(big_tub.map < 0.2 * medium.map && big_tub.mist < 0.2 * medium.mist);
            assert!(meridian.median < big_tub.median && meridian.width > big_tub.width);
        }
    }

    #[test]
    fn king_halo_resolves_from_outside_in_with_magnification() {
        let catalogue = deep_catalogue();
        let sky = SkyState::epoch();
        let cluster = catalogue.atlas.iter().find(|o| o.name == "M13").unwrap();
        let dir = sky.to_world(cluster.eq);
        let render = |optic: Optic| {
            let mut scene = view(Quat::facing(dir, Vec3::Y), optic);
            let field = Field::new(scene.eye, optic, 0.);
            catalogue.deep_sky(&mut scene, &sky, &field, optic.limit(&sky.night));
            scene
                .puffs
                .into_iter()
                .filter(|p| (p.at.length() - STAR_DISTANCE).abs() < 0.001 && p.glow > 0.01)
                .collect::<Vec<_>>()
        };
        assert!(render(Optic::Finder).is_empty() && render(Optic::Plossl).is_empty());
        let medium = render(Optic::Plossl9);
        let high = render(Optic::Plossl9Barlow);
        let radius = |p: &Puff| p.at.distance(dir * STAR_DISTANCE) / (STAR_DISTANCE * ARCMIN);
        let inner = high.iter().filter(|p| radius(p) < 2.).count();
        let outer = high.iter().filter(|p| radius(p) > 4.).count();
        println!(
            "Wave14 M13 133x {}, 267x {}, within 2′ {inner}, beyond 4′ {outer}",
            medium.len(),
            high.len()
        );
        assert!(!medium.is_empty() && medium.len() < high.len());
        assert!(medium.iter().all(|p| radius(p) > 0.5));
        assert!(high.len() >= 100 && inner > high.len() / 2 && outer > 2);
        assert!(high.iter().any(|p| p.color.x > p.color.z) && high.iter().any(|p| p.color.x < p.color.z));
        for (i, p) in high.iter().enumerate() {
            assert!(p.kind == PuffKind::Point && p.size < STAR_DISTANCE * ARCSEC * 2.);
            assert!(high[..i].iter().all(|other| other.at != p.at));
        }
    }

    #[test]
    fn dumbbell_caps_outshine_the_pinched_waist_and_show_oxygen_fronts() {
        let catalogue = deep_catalogue();
        let target = catalogue.atlas.iter().find(|o| o.name == "M27").unwrap();
        let map = atlas_map("M27", 0.25);
        let sky = SkyState::epoch();
        let dir = sky.to_world(target.eq);
        let north = sky.axes[2].along_plane(dir).direction().unwrap();
        let axis = north * 0.97 + north.cross(dir) * 0.24;
        let waist = axis.cross(dir);
        for sensor in [SensorMode::RgbBroadband, SensorMode::OiiiNarrowband] {
            let scene = camera_view(&catalogue, target.eq, 0., sensor);
            let body = scene.bodies.iter().find(|b| b.id == named("M27", 0)).unwrap();
            let sample = |offset| profile(&scene.puffs, (dir + offset * ARCMIN) * DEEP_DISTANCE);
            let combined = |offset: Vec3| {
                let r = offset * (ARCMIN / target.half);
                sample(offset) + map(r.dot(body.turn.right()), r.dot(body.turn.up())) * body.glow
            };
            let fine = scene
                .puffs
                .iter()
                .filter(|p| {
                    (p.at.length() - DEEP_DISTANCE).abs() < 0.001 && p.size < 0.5 * ARCMIN * DEEP_DISTANCE
                })
                .count();
            println!("M27 {sensor:?} fine rim knots {fine}");
            assert_eq!(fine > 40, sensor == SensorMode::OiiiNarrowband);
            for side in [-1., 1.] {
                let cap = sample(axis * (2.35 * side));
                let throat = sample(waist * (1.45 * side));
                let cheek = sample((axis * 1.85 + waist * 1.45) * side);
                println!("M27 {sensor:?} cap {cap:.4}, cheek {cheek:.4}, waist {throat:.4}");
                assert!(cap > 1.3 * sample(Vec3::ZERO) && cheek > 4. * throat);
                assert!(cap > 6. * sample(waist * (3.1 * side)));
                let ratio = combined(axis * (2.35 * side)) / combined(waist * (1.45 * side));
                println!("M27 {sensor:?} cap / waist including survey {ratio:.2}×");
                assert!(ratio > 2.);
            }
        }
    }

    #[test]
    fn sculpted_emission_and_continuum_depend_on_filter_pupil_and_stray_light() {
        let mut catalogue = deep_catalogue();
        catalogue.atlas.retain(|o| matches!(o.name, "M42" | "M27" | "NGC6960" | "NGC6992" | "M31" | "M51"));
        for object in &catalogue.atlas {
            let name = object.name;
            let mut sky = (0..24)
                .map(|h| SkyState::at(3600. * f64::from(h), 0., 1.))
                .max_by(|a, b| a.to_world(object.eq).y.total_cmp(&b.to_world(object.eq).y))
                .unwrap();
            sky.sun = -Vec3::Y;
            sky.moon = -Vec3::Y;
            let dir = sky.to_world(object.eq);
            let knots = |optic, filter, lamps, adapt| {
                let mut sky = sky;
                sky.adapt = adapt;
                sky.night = night_light(-90. * DEG, -90. * DEG, 0., lamps);
                let mut scene = view(Quat::facing(dir, Vec3::Y), optic);
                let field =
                    Field::with_params(scene.eye, optic, SkyRenderParams { filter, ..Default::default() });
                catalogue.deep_sky(&mut scene, &sky, &field, optic.limit(&sky.night));
                scene.puffs
            };
            let flux = |image: &[Puff]| image.iter().map(|p| p.glow * p.size * p.size).sum::<f32>();
            let wide = knots(Optic::Plossl, 0, 0., 1.);
            let clear = flux(&wide);
            let uhc = flux(&knots(Optic::Plossl, 2, 0., 1.));
            let small = knots(Optic::Larkspur32, 0, 0., 1.);
            let lit = flux(&knots(Optic::Plossl, 0, 1., 1.));
            println!(
                "Wave14 {name} {} knots, UHC {:.3}x, 80mm {:.3}x, lamps {:.4}x",
                wide.len(),
                uhc / clear,
                flux(&small) / clear,
                lit / clear
            );
            assert!(wide.len() > 15 && clear > 0.);
            assert!(if object.line { uhc > 2. * clear } else { uhc < 0.3 * clear });
            assert!(clear > flux(&small) && lit < 0.25 * clear);
            assert!(flux(&knots(Optic::Plossl9Barlow, 0, 0., 1.)) < clear);
            assert!(flux(&knots(Optic::Plossl, 0, 0., 0.2)) < 0.25 * clear);
            if name == "M42" {
                let rose = |p: &Puff| p.color.x > p.color.z && p.color.z > p.color.y;
                assert!(wide.iter().any(rose) && !small.iter().any(rose));
                assert!(!knots(Optic::Plossl, 2, 0., 1.).iter().any(rose));
            }
        }
    }

    #[test]
    fn planetary_globes_turn_about_the_pole_and_resolve_the_sunlit_hemisphere() {
        let catalogue = load();
        load_solar_system(&catalogue);
        let optic = Optic::Plossl9Barlow;
        let names = ["mercury", "venus", "mars", "jupiter", "saturn", "uranus", "neptune"];
        for (i, name) in names.iter().enumerate() {
            let index = i + 1;
            let sky = (0..24)
                .map(|h| SkyState::at(3600. * f64::from(h), 0., 1.))
                .max_by(|a, b| a.body(index).0.y.total_cmp(&b.body(index).0.y))
                .unwrap();
            let dir = sky.body(index).0;
            let draw = |elapsed| {
                let mut scene = view(Quat::facing(dir, Vec3::Y), optic);
                let field = Field::new(scene.eye, optic, 0.);
                catalogue.bodies(&mut scene, &sky, &field, 15., elapsed);
                scene.bodies.into_iter().find(|b| b.id == named(name, 0)).unwrap()
            };
            let disc = draw(0.);
            let diameter = 2. * disc.scale.x / (BODY_DISTANCE * ARCSEC);
            println!("Wave14 {name} diameter {diameter:.3}″");
            match index {
                1 | 2 => {
                    assert_eq!(disc.clear, 1.);
                    let axis = disc.turn.up();
                    let fraction = 0.5 * (1. - axis.dot(dir));
                    let limb = axis.along_plane(dir).direction().unwrap();
                    println!("Wave14 {name} illuminated {fraction:.4}");
                    assert!(limb.dot(sky.sun.along_plane(dir).direction().unwrap()) > 0.9999);
                    assert!(if index == 1 { fraction < 0.3 } else { fraction > 0.5 && fraction < 1. });
                }
                3..=5 => {
                    let period = [24.623, 9.925, 10.656][index - 3] * 3600.;
                    let a = draw(60.).turn * disc.turn.inverse();
                    let b = draw(120.).turn * disc.turn.inverse();
                    let pole = planet_pole(&sky, index);
                    assert!(a.turn(pole).distance(pole) < 1e-5);
                    assert!((a * a).turn(dir).distance(b.turn(dir)) < 1e-5);
                    let tangent = pole.cross(dir).direction().unwrap();
                    let step = a.turn(tangent);
                    let rate = atan2(tangent.cross(step).dot(pole), tangent.dot(step)) / DEG;
                    assert!((rate - (360. * 60. / period) as f32).abs() < 0.0001);
                    assert!(draw(period).turn.forward().distance(disc.turn.forward()) < 1e-5);
                    println!("Wave14 {name} spin {rate:.5}°/min");
                }
                6 => assert!((diameter - 3.7).abs() < 0.4 && disc.tint.y > 0.8 && disc.tint.x < disc.tint.y),
                _ => assert!((diameter - 2.3).abs() < 0.3 && disc.tint.z > 1.7 * disc.tint.y),
            }
        }
        // Same sightline near inferior conjunction. A nearer Venus
        // must show a thin crescent with both horns toward the night side.
        let sky = SkyState::epoch();
        let dir = Quat::around(sky.axes[2], 18. * DEG).turn(sky.sun);
        let sun = planet_sun(&sky, dir, 6051.8 / (0.30 * 149_597_870.), 6051.8);
        let fraction = (1. - sun.dot(dir)) * 0.5;
        println!("Wave14 synthetic Venus crescent {fraction:.4}");
        assert!((0.02..0.09).contains(&fraction));
        let phase = planet_mesh(1, Vec3::Y);
        assert!(!phase.order.is_empty());
        assert!(phase.points.iter().all(|p| p.at.y >= 0. && p.color.x > 0.));
        assert!(phase.points.iter().any(|p| p.at.y == 0.));
        assert!(phase.points.iter().filter(|p| p.at.y > 0.2).all(|p| p.color.x > 0.6));
    }

    #[test]
    fn lunar_cutovers_fall_back_to_natural_and_suppress_new_moon() {
        let catalogue = load();
        load_solar_system(&catalogue);
        let mut sky = SkyState::epoch();
        for (phase, name) in [
            (0.02, ""),
            (0.03, "moon_crescent"),
            (0.279, "moon_crescent"),
            (0.28, "moon"),
            (0.34, "moon"),
            (0.347, "moon"),
            (0.42, "moon_half"),
            (0.50, "moon_half"),
            (0.64, "moon_gibbous"),
            (0.88, "moon_full"),
        ] {
            sky.phase = phase;
            let optic = Optic::Plossl;
            let mut scene = view(Quat::facing(sky.moon, Vec3::Y), optic);
            let field = Field::new(scene.eye, optic, 0.);
            catalogue.bodies(&mut scene, &sky, &field, 14., 0.);
            let moon = scene.bodies.iter().find(|b| b.id == named("lunar disc", 0));
            if name.is_empty() {
                assert!(moon.is_none());
            } else {
                assert_eq!(lunar_mesh(phase), name);
                assert_eq!(
                    Some(moon.unwrap().mesh),
                    catalogue.moon.mesh(name, 0.).or_else(|| catalogue.moon.mesh("moon", 0.))
                );
            }
        }
    }

    #[test]
    fn defocused_vega_keeps_its_pupil_after_scatter_and_scene_blur() {
        use telescope_shared::items::PART_BIG_TUB_8;
        let sky = SkyState::epoch();
        // Use Vega's unquantized magnitude (the packed catalogue rounds to 0.02).
        let vega = Star {
            eq: equatorial(279.235 * DEG, 38.784 * DEG),
            magnitude: 0.03,
            bv: 0.,
            companion_arcsec: None,
        };
        let dir = sky.to_world(vega.eq);
        let at = dir * STAR_DISTANCE;
        for (optic, design) in [
            (Optic::Plossl9, OPTIC_NEWTONIAN),
            (Optic::Plossl9Barlow, OPTIC_NEWTONIAN),
            (Optic::Camera { tube_kind: PART_BIG_TUB_8, barlow: false }, OPTIC_NEWTONIAN),
            (Optic::Plossl9, OPTIC_CATADIOPTRIC),
            (Optic::Larkspur9Barlow, OPTIC_ACHROMAT),
        ] {
            let params = SkyRenderParams {
                optic_design: design,
                defocus_arcsec: 32.,
                seeing_arcsec: 1.5,
                ..Default::default()
            };
            let mut scene = view(Quat::facing(dir, Vec3::Y), optic);
            scene.look.blur = 0.5 * params.defocus_arcsec * ARCSEC / optic.fov();
            let field = Field::with_params(scene.eye, optic, params);
            let stops = optic.limit(&sky.night) - vega.magnitude - extinction(dir.y);
            let radius = field.point(at, vega.bv, vega.magnitude, stops).size;
            field.scatter(&mut scene, vega, dir, stops);
            field.star(&mut scene, vega, dir, stops, 0.);
            assert_eq!(scene.look.blur, 0.);
            assert!(scene.puffs.iter().all(|p| p.kind == PuffKind::Point));
            let sample = |angle: f32, r: f32| {
                let (s, c) = sin_cos(angle * DEG);
                profile(&scene.puffs, at + (field.right * c + field.up * s) * (radius * r))
            };
            let centre = profile(&scene.puffs, at);
            let rim = sample(57., 0.93);
            let vane = sample(12., 0.93);
            println!(
                "{optic:?} design {design} Vega Y centre {centre:.8}, rim {rim:.8}, vane {vane:.8}, ratios {:.8}, {:.8}",
                centre / rim,
                vane / rim
            );
            assert!(rim > 0.);
            if design == OPTIC_ACHROMAT {
                assert!(centre > 0.85 * rim);
            } else {
                assert!(centre < 0.15 * rim && sample(57., 0.38) < 0.15 * rim);
            }
            for angle in [12., 102., 192., 282.] {
                for r in [0.65, 0.79, 0.93] {
                    let ratio = sample(angle, r) / sample(angle + 45., r);
                    assert!(if design == OPTIC_NEWTONIAN { ratio < 0.55 } else { ratio > 0.9 });
                }
            }
        }
    }

    #[test]
    fn defocused_shadow_tracks_the_signed_knob_vector_inside_a_fixed_rim() {
        let mut tube = telescope_shared::TubeCondition::default();
        let measure = |tube: telescope_shared::TubeCondition| {
            let params = SkyRenderParams {
                optic_design: OPTIC_NEWTONIAN,
                defocus_arcsec: 32.,
                collim_x_arcmin: tube.collim_x,
                collim_y_arcmin: tube.collim_y,
                ..Default::default()
            };
            let optic = Optic::Plossl9Barlow;
            let axis = pointing(0., 60. * DEG);
            let field = Field::with_params(view(axis, optic).eye, optic, params);
            let star = single_star(optic, params, 60., 1., 0., 0.);
            assert_eq!(star.len(), 120);
            let centre = |zone: &[Puff]| {
                zone.iter().fold(Vec3::ZERO, |sum, p| sum + (p.at - axis.forward() * STAR_DISTANCE))
                    / zone.len() as f32
            };
            let rim = centre(&star[80..]);
            let delta = centre(&star[..40]) - rim;
            assert!(rim.length() < star[0].size * 0.01);
            [delta.dot(field.right), delta.dot(field.up)]
        };
        let zero = measure(tube);
        for k in 0..3 {
            tube.turn_primary(k, true);
            let plus = measure(tube);
            assert!(plus[0] * tube.collim_x + plus[1] * tube.collim_y > 0.);
            tube.turn_primary(k, false);
            tube.turn_primary(k, false);
            let minus = measure(tube);
            for j in 0..2 {
                assert!((plus[j] + minus[j]).abs() < 0.01 * plus[0].abs());
            }
            tube.turn_primary(k, true);
            assert_eq!(zero, measure(tube));
        }
    }

    #[test]
    fn obstructed_pupils_have_a_shadow_and_only_newtonians_show_vanes() {
        for design in [OPTIC_NEWTONIAN, OPTIC_CATADIOPTRIC, OPTIC_ACHROMAT] {
            let params = SkyRenderParams { optic_design: design, defocus_arcsec: 32., ..Default::default() };
            let optic = Optic::Plossl9Barlow;
            let tube = pointing(0., 60. * DEG);
            let field = Field::with_params(view(tube, optic).eye, optic, params);
            let at = tube.forward() * STAR_DISTANCE;
            let radius = field.point(at, 0., 1., 11.).size;
            let image = single_star(optic, params, 60., 1., 0., 0.);
            let sample = |angle: f32, r: f32| {
                let (s, c) = sin_cos(angle * DEG);
                profile(&image, at + (field.right * c + field.up * s) * (radius * r))
            };
            let centre = profile(&image, at);
            let rim = sample(57., 0.93);
            let notch = sample(12., 0.93);
            println!("Wave14 design {design} centre {centre:.5}, rim {rim:.5}, vane {notch:.5}");
            assert!(rim > 0.);
            if design == OPTIC_ACHROMAT {
                assert!(centre > rim);
            } else {
                assert!(centre < 0.02 * rim && sample(57., 0.2) < rim * 0.1);
            }
            assert_eq!(notch < 0.8 * rim, design == OPTIC_NEWTONIAN);
        }
    }

    #[test]
    fn low_stars_flash_in_colour_and_light_only_at_low_power() {
        let range = |optic, alt| {
            let mut lo = f32::MAX;
            let mut hi = f32::MIN;
            for i in 0..120 {
                let p = single_star(optic, Default::default(), alt, 0.5, 0., f64::from(i) / 60.)[0];
                lo = lo.min(p.glow);
                hi = hi.max(p.glow);
            }
            hi / lo
        };
        for optic in [Optic::Eye, Optic::Finder] {
            let low = range(optic, 10.);
            let high = range(optic, 75.);
            println!("Wave14 {optic:?} peak/trough 10° {low:.3}x, 75° {high:.3}x");
            assert!(low > 1.3 && high == 1.);
            let flash = |t| single_star(optic, Default::default(), 10., 0.5, 0., t)[0].color;
            assert!(flash(0.).distance(flash(0.2)) > 0.01 && flash(0.) == flash(0.));
        }
        assert_eq!(range(Optic::Plossl, 10.), 1.);
    }

    #[test]
    fn camera_trail_conserves_light_and_follows_local_right_ascension() {
        let sky = SkyState::at(4500., 0., 1.);
        let dir = sky.to_world(equatorial(12. * DEG, 40. * DEG));
        let east = sky.axes[2].cross(dir).direction().unwrap();
        let image = |optic, star_elongation| {
            let mut scene = view(Quat::facing(dir, Vec3::Y), optic);
            let params = SkyRenderParams { star_elongation, ..Default::default() };
            let field = Field { pole: sky.axes[2], ..Field::with_params(scene.eye, optic, params) };
            let star = Star { eq: sky.to_equatorial(dir), magnitude: 9., bv: 0.5, companion_arcsec: None };
            field.star(&mut scene, star, dir, 4., 0.);
            scene.puffs
        };
        let sharp = image(CAMERA, 0.)[0];
        assert_eq!(image(CAMERA, 1.08).len(), 1);
        assert_eq!(image(Optic::Plossl9, 2.5).len(), 1);
        let trail = image(CAMERA, 2.5);
        let delta = trail.last().unwrap().at - trail[0].at;
        let alignment = delta.direction().unwrap().dot(east);
        assert!(trail.len() >= 5 && alignment > 0.9999);
        let flux: f32 = trail.iter().map(|p| p.glow * p.size * p.size).sum();
        assert!((flux / (sharp.glow * sharp.size * sharp.size) - 1.).abs() < 1e-5);
        // The point shader uses exp2(-10 r²). Add its variance to the
        // distribution of exposure samples to measure the image axes.
        let variance = sharp.size * sharp.size / (20. * std::f32::consts::LN_2);
        let second = |axis: Vec3| {
            variance
                + trail
                    .iter()
                    .map(|p| {
                        let x = (p.at - sharp.at).dot(axis);
                        x * x
                    })
                    .sum::<f32>()
                    / trail.len() as f32
        };
        let ratio = (second(east) / second(east.cross(dir))).sqrt();
        println!("Wave14 camera measured axes {ratio:.3}x, RA dot {alignment:.6}");
        assert!((2.3..2.7).contains(&ratio));
    }
}
