use crate::{Entity, Kind};
use das_math::{DVec3, Quat, Vec3};
use std::fmt;

/// The value of one field, for tools and saving. Rules use the typed components instead.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Value {
    Number(f64),
    /// Kept apart from `Number`, because a 64-bit whole number does not fit in one.
    Whole(u64),
    Bool(bool),
    Vec3(Vec3),
    DVec3(DVec3),
    Quat(Quat),
    Entity(Entity),
}

fn take<const N: usize>(bytes: &[u8], at: usize) -> [u8; N] {
    bytes[at * N..][..N].try_into().expect("N bytes")
}

impl Value {
    /// `bytes` is exactly one field of this kind.
    pub fn read(kind: Kind, bytes: &[u8]) -> Self {
        let f = |i| f32::from_le_bytes(take(bytes, i));
        let d = |i| f64::from_le_bytes(take(bytes, i));
        match kind {
            Kind::F32 => Self::Number(f64::from(f(0))),
            Kind::F64 => Self::Number(d(0)),
            Kind::U8 => Self::Number(f64::from(bytes[0])),
            Kind::U16 => Self::Number(f64::from(u16::from_le_bytes(take(bytes, 0)))),
            Kind::U32 => Self::Number(f64::from(u32::from_le_bytes(take(bytes, 0)))),
            Kind::I16 => Self::Number(f64::from(i16::from_le_bytes(take(bytes, 0)))),
            Kind::I32 => Self::Number(f64::from(i32::from_le_bytes(take(bytes, 0)))),
            Kind::U64 => Self::Whole(u64::from_le_bytes(take(bytes, 0))),
            Kind::Bool => Self::Bool(bytes[0] != 0),
            Kind::Vec3 => Self::Vec3(Vec3::new(f(0), f(1), f(2))),
            Kind::DVec3 => Self::DVec3(DVec3::new(d(0), d(1), d(2))),
            Kind::Quat => Self::Quat(Quat { x: f(0), y: f(1), z: f(2), w: f(3) }),
            Kind::Entity => Self::Entity(Entity::from_bits(u64::from_le_bytes(take(bytes, 0)))),
        }
    }

    /// False if any part of it is infinite or not a number.
    pub fn is_finite(self) -> bool {
        match self {
            Self::Number(n) => n.is_finite(),
            Self::Vec3(v) => v.is_finite(),
            Self::DVec3(v) => v.is_finite(),
            Self::Quat(q) => q.to_array().iter().all(|part| part.is_finite()),
            Self::Whole(_) | Self::Bool(_) | Self::Entity(_) => true,
        }
    }

    /// Writes this value as `kind`, converting between numbers. Fails if that would lose its meaning.
    pub fn write(self, kind: Kind, bytes: &mut [u8]) -> Result<(), String> {
        let whole = |low: f64, high: f64| -> Result<f64, String> {
            let number = match self {
                Self::Number(n) => n,
                Self::Whole(n) => n as f64,
                Self::Bool(b) => f64::from(u8::from(b)),
                _ => return Err(self.wrong(kind)),
            };
            if number < low || number > high || number.fract() != 0.0 {
                return Err(format!(
                    "{number} does not fit. {} holds whole numbers from {low} to {high}",
                    kind.name()
                ));
            }
            Ok(number)
        };
        match (kind, self) {
            (Kind::F32, Self::Number(n)) => bytes.copy_from_slice(&narrow(n)?.to_le_bytes()),
            (Kind::F64, Self::Number(n)) => bytes.copy_from_slice(&n.to_le_bytes()),
            (Kind::F32, Self::Whole(n)) => bytes.copy_from_slice(&(n as f32).to_le_bytes()),
            (Kind::F64, Self::Whole(n)) => bytes.copy_from_slice(&(n as f64).to_le_bytes()),
            (Kind::U8, _) => bytes[0] = whole(0.0, 255.0)? as u8,
            (Kind::U16, _) => bytes.copy_from_slice(&(whole(0.0, 65_535.0)? as u16).to_le_bytes()),
            (Kind::U32, _) => bytes.copy_from_slice(&(whole(0.0, 4_294_967_295.0)? as u32).to_le_bytes()),
            (Kind::I16, _) => bytes.copy_from_slice(&(whole(-32_768.0, 32_767.0)? as i16).to_le_bytes()),
            (Kind::I32, _) => {
                bytes.copy_from_slice(&(whole(-2_147_483_648.0, 2_147_483_647.0)? as i32).to_le_bytes());
            }
            (Kind::U64, Self::Whole(n)) => bytes.copy_from_slice(&n.to_le_bytes()),
            (Kind::U64, _) => bytes.copy_from_slice(&(whole(0.0, 9e15)? as u64).to_le_bytes()),
            (Kind::Bool, Self::Bool(b)) => bytes[0] = u8::from(b),
            (Kind::Vec3, Self::DVec3(v)) => {
                let [x, y, z] = v.to_array().map(narrow);
                Self::Vec3(Vec3::new(x?, y?, z?)).write(kind, bytes)?;
            }
            (Kind::DVec3, Self::Vec3(v)) => Self::DVec3(v.wide()).write(kind, bytes)?,
            (Kind::Vec3, Self::Vec3(v)) => put(bytes, v.to_array().map(f32::to_le_bytes)),
            (Kind::DVec3, Self::DVec3(v)) => put(bytes, v.to_array().map(f64::to_le_bytes)),
            (Kind::Quat, Self::Quat(q)) => put(bytes, q.to_array().map(f32::to_le_bytes)),
            (Kind::Entity, Self::Entity(e)) => bytes.copy_from_slice(&e.to_bits().to_le_bytes()),
            _ => return Err(self.wrong(kind)),
        }
        Ok(())
    }

    fn wrong(self, kind: Kind) -> String {
        format!("{self} is not a {}", kind.name())
    }

    /// Reads what [`Display`](fmt::Display) writes.
    pub fn parse(kind: Kind, text: &str) -> Result<Self, String> {
        let text = text.trim();
        let list = |count: usize| -> Result<Vec<f64>, String> {
            // Brackets are allowed, but not needed: many shells treat them as a wildcard.
            let inner = text.trim_start_matches('[').trim_end_matches(']');
            let parts: Option<Vec<f64>> = inner.split(',').map(|part| part.trim().parse().ok()).collect();
            parts.filter(|parts| parts.len() == count && parts.iter().all(|p| p.is_finite())).ok_or_else(
                || format!("\"{text}\" is not a {}. Write {count} numbers like 1,2,3", kind.name()),
            )
        };
        Ok(match kind {
            Kind::Bool => match text {
                "true" => Self::Bool(true),
                "false" => Self::Bool(false),
                _ => return Err(format!("\"{text}\" is not true or false")),
            },
            Kind::Vec3 | Kind::DVec3 => {
                let v = list(3)?;
                Self::DVec3(DVec3::new(v[0], v[1], v[2]))
            }
            Kind::Quat => {
                let v = list(4)?;
                let part = |i: usize| narrow(v[i]);
                Self::Quat(Quat { x: part(0)?, y: part(1)?, z: part(2)?, w: part(3)? }.normalized())
            }
            Kind::Entity => Self::Entity(text.parse()?),
            Kind::U64 => Self::Whole(text.parse().map_err(|_| format!("\"{text}\" is not a whole number"))?),
            _ => {
                let number: f64 = text.parse().map_err(|_| format!("\"{text}\" is not a number"))?;
                if !number.is_finite() {
                    return Err(format!(
                        "{text} is not allowed in the world, because it spreads to everything it touches"
                    ));
                }
                Self::Number(number)
            }
        })
    }
}

/// Fails for numbers that would turn into infinity.
fn narrow(number: f64) -> Result<f32, String> {
    let narrow = number as f32;
    if number.is_finite() && !narrow.is_finite() {
        return Err(format!("{number:e} does not fit. A 32-bit number holds up to {:e}", f32::MAX));
    }
    Ok(narrow)
}

fn put<const N: usize, const S: usize>(bytes: &mut [u8], parts: [[u8; S]; N]) {
    for (slot, part) in bytes.as_chunks_mut::<S>().0.iter_mut().zip(parts) {
        *slot = part;
    }
}

fn write_list<const N: usize>(f: &mut fmt::Formatter, parts: [f64; N], steps: f64) -> fmt::Result {
    // Adding zero turns -0 into 0.
    let parts = parts.map(|part| ((part * steps).round() / steps + 0.0).to_string());
    f.write_str(&parts.join(","))
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Number(n) => write!(f, "{}", (n * 10_000.0).round() / 10_000.0),
            Self::Whole(n) => write!(f, "{n}"),
            Self::Bool(b) => write!(f, "{b}"),
            Self::Vec3(v) => write_list(f, v.to_array().map(f64::from), 1000.0),
            Self::DVec3(v) => write_list(f, v.to_array(), 1000.0),
            Self::Quat(q) => write_list(f, q.to_array().map(f64::from), 10_000.0),
            Self::Entity(e) => write!(f, "{e}"),
        }
    }
}
