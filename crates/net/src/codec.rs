//! Turns components into few bytes, and back. What it reads may come from a hostile player.

use das_entity::{Entity, Field, Info, Kind, Reader, Value};
use das_math::{DVec3, Quat, Vec3};

/// How much to keep of each number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Detail {
    /// Every bit. For what a player predicts, for places, where a tiny error in the rotation moves the far end of a
    /// ship, and for whatever stands still, because people bump into it.
    Exact,
    /// Positions to within half a millimetre along each axis, speeds to within half a millimetre a second, rotations to about a fifth of a degree.
    Compact,
}

/// Small numbers take one byte, larger ones more.
pub fn put_varint(out: &mut Vec<u8>, mut value: u64) {
    while value >= 0x80 {
        out.push(value as u8 | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
}

pub fn varint_bytes(value: u64) -> usize {
    (64 - (value | 1).leading_zeros() as usize).div_ceil(7)
}

pub fn get_varint(reader: &mut Reader) -> Result<u64, String> {
    let mut value = 0;
    for shift in (0..64).step_by(7) {
        let byte = reader.u8()?;
        value |= u64::from(byte & 0x7F) << shift;
        if byte < 0x80 {
            return Ok(value);
        }
    }
    Err("a number is too long".to_owned())
}

/// Folds negative numbers in between positive ones, so small ones stay small.
fn put_signed(out: &mut Vec<u8>, value: i64) {
    put_varint(out, ((value << 1) ^ (value >> 63)) as u64);
}

fn get_signed(reader: &mut Reader) -> Result<i64, String> {
    let folded = get_varint(reader)?;
    Ok((folded >> 1) as i64 ^ -((folded & 1) as i64))
}

pub fn put_entity(out: &mut Vec<u8>, entity: Entity) {
    let bits = entity.to_bits();
    put_varint(out, bits & 0xFFFF_FFFF);
    put_varint(out, bits >> 32);
}

pub fn get_entity(reader: &mut Reader) -> Result<Entity, String> {
    let (slot, life) = (get_varint(reader)?, get_varint(reader)?);
    if slot > 0xFFFF_FFFF || life > 0xFFFF_FFFF {
        return Err("an entity id is out of range".to_owned());
    }
    Ok(Entity::from_bits(life << 32 | slot))
}

/// A power of two, so that halves and quarters stay exact.
const POSITION_STEPS: f64 = 1024.0;
const VECTOR_STEPS: f32 = 1024.0;
/// Each of the three smallest parts of a rotation is at most this large.
const QUAT_LIMIT: f32 = std::f32::consts::FRAC_1_SQRT_2;
const QUAT_STEPS: f32 = 511.0;

fn put_quat(out: &mut Vec<u8>, q: Quat) {
    let parts = q.normalized().to_array();
    // The largest part can be worked out from the others, so only say which it is.
    let largest = (1..4).fold(0, |best, i| if parts[i].abs() > parts[best].abs() { i } else { best });
    let sign = if parts[largest] < 0.0 { -1.0 } else { 1.0 };
    let mut packed = largest as u32;
    for (i, part) in parts.iter().enumerate().filter(|(i, _)| *i != largest) {
        let _ = i;
        let step = (part * sign / QUAT_LIMIT * QUAT_STEPS + 0.5).floor().clamp(-QUAT_STEPS, QUAT_STEPS);
        packed = packed << 10 | (step + QUAT_STEPS) as u32;
    }
    out.extend(packed.to_le_bytes());
}

fn get_quat(reader: &mut Reader) -> Result<Quat, String> {
    let packed = reader.u32()?;
    let largest = (packed >> 30) as usize;
    let mut parts = [0.0; 4];
    let mut sum = 0.0;
    for (place, i) in (0..4).filter(|i| *i != largest).enumerate() {
        let step = (packed >> (20 - 10 * place) & 0x3FF) as f32 - QUAT_STEPS;
        parts[i] = step / QUAT_STEPS * QUAT_LIMIT;
        sum += parts[i] * parts[i];
    }
    parts[largest] = (1.0_f32 - sum).max(0.0).sqrt();
    Ok(Quat { x: parts[0], y: parts[1], z: parts[2], w: parts[3] }.normalized())
}

pub fn put_component(out: &mut Vec<u8>, info: &Info, bytes: &[u8], detail: Detail) {
    for field in info.fields {
        let raw = &bytes[field.offset..][..field.kind.size()];
        if detail == Detail::Exact && is_rounded(field.kind) {
            put_exactly(out, info, field, raw);
        } else {
            put_field(out, field.kind, raw);
        }
    }
}

/// Whether the short form of this kind loses anything.
fn is_rounded(kind: Kind) -> bool {
    matches!(kind, Kind::Vec3 | Kind::DVec3 | Kind::Quat)
}

/// Whether [`Detail::Compact`] changes anything about this one.
pub fn loses(info: &Info, bytes: &[u8]) -> bool {
    info.fields.iter().filter(|field| is_rounded(field.kind)).any(|field| {
        let raw = &bytes[field.offset..][..field.kind.size()];
        let mut out = Vec::with_capacity(40);
        put_exactly(&mut out, info, field, raw);
        out[0] == 0
    })
}

/// A byte that says if the short form follows, which is enough for many numbers, or all of it.
fn put_exactly(out: &mut Vec<u8>, info: &Info, field: &Field, raw: &[u8]) {
    let start = out.len();
    out.push(1);
    put_field(out, field.kind, raw);
    let mut back = [0; 32];
    let alone = Field { offset: 0, ..*field };
    let read = get_field(&mut Reader::new(&out[start + 1..]), info, &alone, &mut back);
    if read.is_err() || back[..raw.len()] != *raw {
        out.truncate(start);
        out.push(0);
        out.extend(raw);
    }
}

fn put_field(out: &mut Vec<u8>, kind: Kind, raw: &[u8]) {
    match (kind, Value::read(kind, raw)) {
        (Kind::U16 | Kind::U32, Value::Number(n)) => put_varint(out, n as u64),
        (Kind::I16 | Kind::I32, Value::Number(n)) => put_signed(out, n as i64),
        (Kind::U64, Value::Whole(n)) => put_varint(out, n),
        (_, Value::Vec3(v)) => {
            v.to_array()
                .into_iter()
                .for_each(|part| put_signed(out, (part * VECTOR_STEPS + 0.5).floor() as i64));
        }
        (_, Value::DVec3(v)) => {
            v.to_array()
                .into_iter()
                .for_each(|part| put_signed(out, (part * POSITION_STEPS + 0.5).floor() as i64));
        }
        (_, Value::Quat(q)) => put_quat(out, q),
        (_, Value::Entity(e)) => put_entity(out, e),
        _ => out.extend(raw),
    }
}

/// Reads a component into `out`, which is exactly its size.
pub fn get_component(reader: &mut Reader, info: &Info, detail: Detail, out: &mut [u8]) -> Result<(), String> {
    for field in info.fields {
        if detail == Detail::Exact && is_rounded(field.kind) && reader.u8()? == 0 {
            let size = field.kind.size();
            out[field.offset..][..size].copy_from_slice(reader.take(size)?);
        } else {
            get_field(reader, info, field, out)?;
        }
    }
    info.check(out)
}

fn get_field(reader: &mut Reader, info: &Info, field: &Field, out: &mut [u8]) -> Result<(), String> {
    let slot = &mut out[field.offset..][..field.kind.size()];
    let mut three = |steps: f64| -> Result<[f64; 3], String> {
        Ok([
            get_signed(reader)? as f64 / steps,
            get_signed(reader)? as f64 / steps,
            get_signed(reader)? as f64 / steps,
        ])
    };
    let value = match field.kind {
        Kind::U16 | Kind::U32 => Value::Number(get_varint(reader)? as f64),
        Kind::I16 | Kind::I32 => Value::Number(get_signed(reader)? as f64),
        Kind::U64 => Value::Whole(get_varint(reader)?),
        Kind::Vec3 => {
            let v = three(f64::from(VECTOR_STEPS))?;
            Value::Vec3(Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32))
        }
        Kind::DVec3 => Value::DVec3(DVec3::from_array(three(POSITION_STEPS)?)),
        Kind::Quat => Value::Quat(get_quat(reader)?),
        Kind::Entity => Value::Entity(get_entity(reader)?),
        Kind::F32 | Kind::F64 | Kind::U8 | Kind::Bool => {
            slot.copy_from_slice(reader.take(field.kind.size())?);
            if field.kind == Kind::Bool && slot[0] > 1 {
                return Err(format!("{}.{} is neither true nor false", info.name, field.name));
            }
            return Ok(());
        }
    };
    value.write(field.kind, slot).map_err(|problem| format!("{}.{}: {problem}", info.name, field.name))
}

/// Whole numbers in a list are often a little more than the one before.
fn is_counted(kind: Kind) -> bool {
    matches!(kind, Kind::U16 | Kind::U32 | Kind::I16 | Kind::I32)
}

/// Items of a list. Each says only how it differs from the one before it.
pub fn put_items(out: &mut Vec<u8>, info: &Info, items: &[u8]) {
    let mut before = vec![0; info.size];
    (info.default)(&mut before);
    for item in items.chunks_exact(info.size) {
        let raw =
            |field: &Field, item: &[u8]| -> Vec<u8> { item[field.offset..][..field.kind.size()].to_vec() };
        let differs = |field: &Field| raw(field, item) != raw(field, &before);
        let mask = (info.fields.iter().enumerate())
            .fold(0_u64, |mask, (i, field)| mask | u64::from(differs(field)) << i);
        put_varint(out, mask);
        for field in info.fields.iter().filter(|field| differs(field)) {
            let (now, old) =
                (Value::read(field.kind, &raw(field, item)), Value::read(field.kind, &raw(field, &before)));
            match (now, old) {
                (Value::Number(now), Value::Number(old)) if is_counted(field.kind) => {
                    put_signed(out, (now - old) as i64)
                }
                _ => put_field(out, field.kind, &raw(field, item)),
            }
        }
        before.copy_from_slice(item);
    }
}

pub fn get_items(reader: &mut Reader, info: &Info, count: usize) -> Result<Vec<u8>, String> {
    let mut before = vec![0; info.size];
    (info.default)(&mut before);
    let mut out = Vec::with_capacity(count * info.size);
    for _ in 0..count {
        let mask = get_varint(reader)?;
        for (_, field) in info.fields.iter().enumerate().filter(|(i, _)| mask >> i & 1 == 1) {
            if !is_counted(field.kind) {
                get_field(reader, info, field, &mut before)?;
                continue;
            }
            let slot = &mut before[field.offset..][..field.kind.size()];
            let Value::Number(old) = Value::read(field.kind, slot) else { continue };
            Value::Number(old + get_signed(reader)? as f64)
                .write(field.kind, slot)
                .map_err(|problem| format!("{}.{}: {problem}", info.name, field.name))?;
        }
        out.extend(&before);
    }
    Ok(out)
}
