//! Imported models as a file. It is a row of parts from coarse to fine, and each is useful as soon as it has arrived.

use crate::{
    mesh::{POINT_BYTES, Packed},
    skin::{SIZES, SKIN, Size},
    take::{Bone, Take},
};
use das_math::Vec3;

const FIRST: &[u8; 4] = b"DAS1";
/// The kind of the last part, so that a download that broke off is noticed.
const END: u8 = 9;
/// Metres. Nothing in a file is further from its middle.
const FURTHEST: f32 = 1e5;
/// No file says that something is longer than this.
const LONGEST: usize = 64 << 20;
/// Skins have this size, which is 128 by 128, and all smaller ones in the start of a file that was taken apart.
const AT_ONCE: usize = 3;

/// What is known before anything can be drawn.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Contents {
    /// Every skin's name. Points name them by their place here, counted from [`FIRST_SKIN`].
    pub skins: Vec<String>,
    pub shapes: Vec<Outline>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Outline {
    pub name: String,
    pub low: Vec3,
    pub high: Vec3,
    /// For each level from fine to coarse, how far its surface is from the finest one, in metres.
    pub errors: Vec<f32>,
}

/// What is left out of the start of a file, and lies in a second one from which each piece can be fetched alone. See [`apart`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Later {
    /// Changes whenever the second file does, and is part of its name.
    pub name: u64,
    pub pieces: Vec<Piece>,
}

/// Where a part lies in the second file. It is squeezed by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub of: Of,
    /// The finest size in it, if it is of a skin.
    pub finest: usize,
    pub at: usize,
    pub length: usize,
}

/// The material number of a file's first skin. Smaller ones are surfaces that every game has.
pub const FIRST_SKIN: u8 = 64;

#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    Contents(Contents),
    /// Some sizes of a skin, each with its number. 0 is the largest.
    Skin {
        skin: usize,
        sizes: Vec<(usize, Size)>,
    },
    /// One level of a shape. 0 is the finest.
    Level {
        shape: usize,
        level: usize,
        mesh: Packed,
    },
    /// The bones of a shape. They come before its first level.
    Bones {
        shape: usize,
        bones: Vec<Bone>,
    },
    /// A movement for the bones of a shape.
    Take {
        shape: usize,
        take: Take,
    },
    Later(Later),
}

/// The most bones of one shape, because a point names them with one byte.
pub const MOST_BONES: usize = 255;
/// The most moments of one take. That is ten minutes.
const MOST_MOMENTS: usize = 18_000;

struct Out(Vec<u8>);

impl Out {
    fn u32(&mut self, value: usize) {
        self.0.extend((value as u32).to_le_bytes());
    }

    fn f32(&mut self, value: f32) {
        self.0.extend(value.to_le_bytes());
    }

    fn text(&mut self, text: &str) {
        self.u32(text.len());
        self.0.extend(text.as_bytes());
    }

    /// Small numbers take one byte.
    fn small(&mut self, mut value: u32) {
        while value > 127 {
            self.0.push(value as u8 | 128);
            value >>= 7;
        }
        self.0.push(value as u8);
    }
}

struct In<'a>(&'a [u8]);

impl<'a> In<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u8], String> {
        let (now, rest) = self.0.split_at_checked(count).ok_or("it ends too early")?;
        self.0 = rest;
        Ok(now)
    }

    fn u32(&mut self) -> Result<usize, String> {
        let bytes = self.take(4)?;
        Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize)
    }

    /// How many of something follow, each of which takes at least `bytes`.
    fn count(&mut self, bytes: usize) -> Result<usize, String> {
        let count = self.u32()?;
        if count.saturating_mul(bytes) > self.0.len() {
            return Err(format!("it says that {count} things follow, but it ends before that"));
        }
        Ok(count)
    }

    fn f32(&mut self) -> Result<f32, String> {
        let value = f32::from_bits(self.u32()? as u32);
        if value.is_finite() { Ok(value) } else { Err("a number in it is not a number".to_owned()) }
    }

    fn vec3(&mut self) -> Result<Vec3, String> {
        Ok(Vec3::new(self.f32()?, self.f32()?, self.f32()?))
    }

    fn text(&mut self) -> Result<String, String> {
        let count = self.count(1)?;
        String::from_utf8(self.take(count)?.to_vec()).map_err(|_| "a name in it is no text".to_owned())
    }

    fn small(&mut self) -> Result<u32, String> {
        let mut value = 0;
        for shift in (0..35).step_by(7) {
            let byte = self.take(1)?[0];
            value |= u32::from(byte & 127) << shift;
            if byte < 128 {
                return Ok(value);
            }
        }
        Err("a number in it is too long".to_owned())
    }
}

/// Writes parts in the order in which they should arrive. Meshes have to be tidy: see [`tidy`](crate::tidy).
pub fn write(parts: &[Part]) -> Vec<u8> {
    let mut file = Out(FIRST.to_vec());
    for part in parts {
        let mut out = Out(Vec::new());
        let kind = match part {
            Part::Contents(contents) => {
                out.u32(contents.skins.len());
                contents.skins.iter().for_each(|name| out.text(name));
                out.u32(contents.shapes.len());
                for shape in &contents.shapes {
                    out.text(&shape.name);
                    shape.low.to_array().into_iter().chain(shape.high.to_array()).for_each(|v| out.f32(v));
                    out.u32(shape.errors.len());
                    shape.errors.iter().for_each(|v| out.f32(*v));
                }
                0
            }
            Part::Skin { skin, sizes } => {
                out.u32(*skin);
                out.u32(sizes.len());
                for (number, size) in sizes {
                    out.u32(*number);
                    out.0.extend(&size.color);
                    out.0.extend(&size.slope);
                }
                1
            }
            Part::Level { shape, level, mesh } => {
                out.u32(*shape);
                out.u32(*level);
                put_mesh(&mut out, mesh);
                2
            }
            Part::Bones { shape, bones } => {
                out.u32(*shape);
                out.u32(bones.len());
                for bone in bones {
                    out.text(&bone.name);
                    out.u32(bone.parent.map_or(0, |parent| parent + 1));
                    bone.at.to_array().iter().for_each(|v| out.f32(*v));
                }
                3
            }
            Part::Take { shape, take } => {
                out.u32(*shape);
                put_take(&mut out, take);
                4
            }
            Part::Later(later) => {
                put_later(&mut out, later);
                5
            }
        };
        file.0.push(kind);
        file.u32(out.0.len());
        file.0.extend(out.0);
    }
    file.0.push(END);
    file.u32(0);
    file.0
}

fn put_later(out: &mut Out, later: &Later) {
    out.u32(later.name as u32 as usize);
    out.u32((later.name >> 32) as usize);
    out.u32(later.pieces.len());
    for piece in &later.pieces {
        let (kind, first, second) = match piece.of {
            Of::Level { shape, level } => (2, shape, level),
            Of::Skin(skin) => (1, skin, piece.finest),
            other => unreachable!("{other:?} is always in the start"),
        };
        [kind, first, second, piece.length].into_iter().for_each(|number| out.u32(number));
    }
}

fn take_later(input: &mut In) -> Result<Later, String> {
    let name = input.u32()? as u64 | (input.u32()? as u64) << 32;
    let mut at = 0;
    let pieces = (0..input.count(16)?).map(|_| {
        let (kind, first, second, length) = (input.u32()?, input.u32()?, input.u32()?, input.u32()?);
        let (of, finest) = match kind {
            1 => (Of::Skin(first), known(second, SIZES)?),
            2 => (Of::Level { shape: first, level: second }, 0),
            _ => return Err(format!("a piece of kind {kind} cannot come later")),
        };
        if length > LONGEST {
            return Err("a piece of it is too long".to_owned());
        }
        at += length;
        Ok(Piece { of, finest, at: at - length, length })
    });
    Ok(Later { name, pieces: pieces.collect::<Result<_, String>>()? })
}

/// A part with less than this is in the start in any case. To ask for it alone would take longer than to send it.
const TINY: usize = 8 << 10;

/// Takes a file apart. The first of the two that come back is a file like any other, but it has only what is needed to show
/// everything coarsely, and a list of what is in the second. There every part is made smaller with `squeeze` by itself, so
/// that a browser can fetch the few that it needs: most of a file are the finest sizes of skins that nobody is close to.
/// The number is the [`Later::name`] of the second.
pub fn apart(file: &[u8], squeeze: impl Fn(&[u8]) -> Vec<u8>) -> Result<(Vec<u8>, Vec<u8>, u64), String> {
    let mut arriving = Arriving::default();
    let parts = arriving.more_sealed(file)?;
    if !arriving.is_whole() {
        return Err(damaged("it ends too early".to_owned()));
    }
    let shapes = &arriving.contents.shapes;
    let (mut first, mut rest, mut second, mut later) = (Vec::new(), Vec::new(), Vec::new(), Later::default());
    for part in parts {
        let (comes_later, finest) = match part.of {
            Of::Later => return Err("this file was taken apart already".to_owned()),
            Of::Level { shape, level } => (level + 1 < shapes[shape].errors.len(), 0),
            Of::Skin(_) => {
                let finest = part.finest()?;
                (finest < AT_ONCE, finest)
            }
            Of::Contents | Of::Bones(_) | Of::Take(_) => (false, 0),
        };
        let record = part.record();
        if comes_later && part.bytes() > TINY {
            let piece = squeeze(&record);
            later.pieces.push(Piece { of: part.of, finest, at: second.len(), length: piece.len() });
            second.extend(piece);
        } else if part.of == Of::Contents {
            first.extend(record);
        } else {
            rest.extend(record);
        }
    }
    // A name for the second file that is another one for every other content: FNV-1a.
    let mix = |sum: u64, byte: &u8| (sum ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
    later.name = second.iter().fold(0xcbf2_9ce4_8422_2325, mix);
    let name = later.name;
    let list = write(&[Part::Later(later)]);
    // Without its own beginning and end.
    let list = &list[FIRST.len()..list.len() - 5];
    let end = [END, 0, 0, 0, 0];
    Ok(([&FIRST[..], &first, list, &rest, &end].concat(), second, name))
}

/// Points one number after another instead of point by point, and only how each differs from the last. That way the
/// general packing that every browser can undo makes them much smaller.
fn put_mesh(out: &mut Out, mesh: &Packed) {
    let points = mesh.points.as_chunks::<POINT_BYTES>().0.iter();
    let (mut low, mut high) = ([f32::MAX; 3], [f32::MIN; 3]);
    let place = |point: &[u8], axis: usize| {
        f32::from_le_bytes([point[axis * 4], point[axis * 4 + 1], point[axis * 4 + 2], point[axis * 4 + 3]])
    };
    for point in points.clone() {
        for axis in 0..3 {
            low[axis] = low[axis].min(place(point, axis));
            high[axis] = high[axis].max(place(point, axis));
        }
    }
    out.u32(points.len());
    low.iter().chain(&high).for_each(|v| out.f32(*v));
    let mut rows: Vec<Vec<u16>> = (0..3)
        .map(|axis| {
            let wide = (high[axis] - low[axis]).max(1e-9);
            points.clone().map(|p| ((place(p, axis) - low[axis]) / wide * 65535.0 + 0.5) as u16).collect()
        })
        .collect();
    for at in (12..24).step_by(2) {
        rows.push(points.clone().map(|p| u16::from_le_bytes([p[at], p[at + 1]])).collect());
    }
    for row in rows {
        let mut last = 0;
        // Near zero in both directions becomes a small number.
        let steps: Vec<u16> = row
            .iter()
            .map(|v| {
                let step = v.wrapping_sub(std::mem::replace(&mut last, *v)) as i16;
                (step << 1 ^ step >> 15) as u16
            })
            .collect();
        out.0.extend(steps.iter().map(|v| *v as u8));
        out.0.extend(steps.iter().map(|v| (v >> 8) as u8));
    }
    for at in 24..POINT_BYTES {
        let mut last = 0;
        out.0.extend(points.clone().map(|p| p[at].wrapping_sub(std::mem::replace(&mut last, p[at]))));
    }
    out.u32(mesh.order.len());
    let mut newest = 0;
    for i in &mesh.order {
        out.small(newest - i);
        newest = newest.max(i + 1);
    }
}

/// Like the points of a mesh, one number after another and each as its step from the last.
fn put_take(out: &mut Out, take: &Take) {
    out.text(&take.name);
    out.u32(take.moments);
    out.f32(take.pace);
    out.u32(take.turns.len());
    for turns in &take.turns {
        out.u32(turns.len());
        for axis in 0..4 {
            let mut last = 0_i16;
            let steps =
                turns.iter().map(|turn| turn[axis].wrapping_sub(std::mem::replace(&mut last, turn[axis])));
            let steps: Vec<i16> = steps.collect();
            out.0.extend(steps.iter().map(|v| *v as u8));
            out.0.extend(steps.iter().map(|v| (v >> 8) as u8));
        }
    }
    out.u32(take.shifts.len());
    for (bone, shifts) in &take.shifts {
        out.u32(*bone);
        out.u32(shifts.len());
        shifts.iter().flat_map(|shift| shift.to_array()).for_each(|v| out.f32(v));
    }
}

fn take_take(input: &mut In, bones: usize) -> Result<Take, String> {
    let (name, moments, pace) = (input.text()?, input.u32()?, input.f32()?);
    if moments == 0 || moments > MOST_MOMENTS {
        return Err(format!("a movement in it has {moments} moments"));
    }
    let count = input.count(4)?;
    if count != bones {
        return Err(format!("a movement in it is for {count} bones, but the shape has {bones}"));
    }
    // One for each moment, or one for all of them.
    let fits = |count: usize| {
        if count == 1 || count == moments { Ok(count) } else { Err("a movement in it has gaps".to_owned()) }
    };
    let mut turns = Vec::with_capacity(count);
    for _ in 0..count {
        let count = fits(input.count(8)?)?;
        let mut all = vec![[0_i16; 4]; count];
        for axis in 0..4 {
            let (small, large) = (input.take(count)?, input.take(count)?);
            let mut last = 0_i16;
            for (turn, step) in all.iter_mut().zip(small.iter().zip(large)) {
                last = last.wrapping_add(i16::from_le_bytes([*step.0, *step.1]));
                turn[axis] = last;
            }
        }
        turns.push(all);
    }
    let count = input.count(8)?;
    let shifts = (0..count).map(|_| {
        let bone = input.u32()?;
        if bone >= bones {
            return Err(format!("a movement in it moves bone {bone} of {bones}"));
        }
        let count = fits(input.count(12)?)?;
        Ok((bone, (0..count).map(|_| input.vec3()).collect::<Result<_, _>>()?))
    });
    Ok(Take { name, moments, pace, turns, shifts: shifts.collect::<Result<_, String>>()? })
}

fn take_bones(input: &mut In) -> Result<Vec<Bone>, String> {
    let count = input.count(20)?;
    if count > MOST_BONES {
        return Err(format!("a shape in it has {count} bones, and {MOST_BONES} is the most"));
    }
    let bones = (0..count).map(|number| {
        let (name, parent, at) = (input.text()?, input.u32()?.checked_sub(1), input.vec3()?);
        if parent.is_some_and(|parent| parent >= number) {
            return Err("a bone in it hangs on one that comes later".to_owned());
        }
        Ok(Bone { name, parent, at })
    });
    bones.collect()
}

fn take_mesh(input: &mut In) -> Result<Packed, String> {
    let count = input.count(POINT_BYTES - 6)?;
    let (low, high) = (input.vec3()?.to_array(), input.vec3()?.to_array());
    #[cfg(not(fault = "files_are_believed"))]
    if low.iter().chain(&high).any(|part| part.abs() > FURTHEST) {
        return Err("a shape in it is larger than 100 km".to_owned());
    }
    let mut points = vec![0_u8; count * POINT_BYTES];
    for row in 0..9 {
        let (small, large) = (input.take(count)?, input.take(count)?);
        let mut last = 0_u16;
        for i in 0..count {
            let step = u16::from_le_bytes([small[i], large[i]]);
            last = last.wrapping_add(step >> 1 ^ (step & 1).wrapping_neg());
            let point = &mut points[i * POINT_BYTES..][..POINT_BYTES];
            if row < 3 {
                let at = low[row] + (high[row] - low[row]) * f32::from(last) / 65535.0;
                point[row * 4..][..4].copy_from_slice(&at.to_le_bytes());
            } else {
                point[6 + row * 2..][..2].copy_from_slice(&last.to_le_bytes());
            }
        }
    }
    for at in 24..POINT_BYTES {
        let mut last = 0_u8;
        for (i, step) in input.take(count)?.iter().enumerate() {
            last = last.wrapping_add(*step);
            points[i * POINT_BYTES + at] = last;
        }
    }
    let corners = input.count(1)?;
    if corners % 3 != 0 {
        return Err("a triangle in it is not complete".to_owned());
    }
    let (mut order, mut newest) = (Vec::with_capacity(corners), 0_u32);
    for _ in 0..corners {
        let i = newest.checked_sub(input.small()?).filter(|i| (*i as usize) < count);
        let i = i.ok_or("a triangle in it has a corner that is not there")?;
        order.push(i);
        newest = newest.max(i + 1);
    }
    let furthest = [0, 1, 2].map(|axis: usize| low[axis].abs().max(high[axis].abs()));
    let reach = Vec3::from_array(furthest).length();
    Ok(Packed { points, order, reach, ..Packed::default() })
}

/// How many bytes one size of a skin takes for its colours, and as many again for its slopes.
fn size_bytes(number: usize) -> usize {
    let blocks = (SKIN >> number) / 4;
    blocks * blocks * 16
}

/// A part that has arrived, and is still as small as in the file. Most of a file with many models is never needed, and
/// unpacking takes time and several times the room.
#[derive(Clone, Debug)]
pub struct Sealed {
    /// What it belongs to.
    pub of: Of,
    /// How many bones the shape has.
    bones: usize,
    bytes: Vec<u8>,
}

/// What a part of a file belongs to. Numbers count from the first one in the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Of {
    Contents,
    Skin(usize),
    Level {
        shape: usize,
        level: usize,
    },
    Bones(usize),
    Take(usize),
    /// The list of what is not in this file.
    Later,
}

impl Sealed {
    /// As it is in a file.
    fn record(&self) -> Vec<u8> {
        let mut numbers = Out(Vec::new());
        let kind = match self.of {
            Of::Contents => 0,
            Of::Skin(skin) => {
                numbers.u32(skin);
                1
            }
            Of::Level { shape, level } => {
                numbers.u32(shape);
                numbers.u32(level);
                2
            }
            Of::Bones(shape) => {
                numbers.u32(shape);
                3
            }
            Of::Take(shape) => {
                numbers.u32(shape);
                4
            }
            Of::Later => 5,
        };
        let mut out = Out(vec![kind]);
        out.u32(numbers.0.len() + self.bytes.len());
        out.0.extend(numbers.0);
        out.0.extend(&self.bytes);
        out.0
    }

    /// The finest size in a part of a skin.
    fn finest(&self) -> Result<usize, String> {
        match self.open()? {
            Part::Skin { sizes, .. } => Ok(sizes.iter().map(|(number, _)| *number).min().unwrap_or(SIZES)),
            _ => Ok(SIZES),
        }
    }

    /// How much room it takes while it waits.
    pub fn bytes(&self) -> usize {
        self.bytes.len()
    }

    /// Unpacks it.
    pub fn open(&self) -> Result<Part, String> {
        self.unpack().map_err(damaged)
    }
}

fn damaged(why: String) -> String {
    format!("this file of models is damaged: {why}. Import it again")
}

/// Reads a file while it arrives.
#[derive(Default)]
pub struct Arriving {
    bytes: Vec<u8>,
    at: usize,
    contents: Contents,
    /// How many bones each shape has.
    bones: Vec<usize>,
    ended: bool,
}

impl Arriving {
    /// More of the file is there. Returns the parts that are complete now.
    pub fn more(&mut self, bytes: &[u8]) -> Result<Vec<Part>, String> {
        self.more_sealed(bytes)?.iter().map(Sealed::open).collect()
    }

    /// Like [`more`](Self::more), for who does not need all of them, or not at once.
    pub fn more_sealed(&mut self, bytes: &[u8]) -> Result<Vec<Sealed>, String> {
        self.bytes.extend(bytes);
        let mut parts = Vec::new();
        loop {
            let mut input = In(&self.bytes[self.at..]);
            if self.at == 0 {
                if input.0.len() < 4 {
                    return Ok(parts);
                }
                if input.take(4)? != FIRST {
                    return Err("this is no file of models. Make one with: cargo das import".to_owned());
                }
                self.at = 4;
                continue;
            }
            if input.0.len() < 5 {
                break;
            }
            let (kind, length) = (input.take(1)?[0], input.u32()?);
            if length > LONGEST {
                return Err(
                    "this file of models is damaged: a part of it is too long. Import it again".to_owned()
                );
            }
            if input.0.len() < length {
                break;
            }
            if kind == END && length == 0 {
                self.ended = true;
                self.at += 5;
                break;
            }
            let part = self.seal(kind, input.take(length)?).map_err(damaged)?;
            // What comes later is checked against these.
            match part.of {
                Of::Contents | Of::Bones(_) | Of::Later => match part.open()? {
                    Part::Contents(contents) => {
                        self.bones = vec![0; contents.shapes.len()];
                        self.contents = contents;
                    }
                    Part::Bones { shape, bones } => self.bones[shape] = bones.len(),
                    Part::Later(later) => {
                        #[cfg(not(fault = "what_comes_later_is_believed"))]
                        later.pieces.iter().try_for_each(|piece| self.has(piece.of)).map_err(damaged)?;
                    }
                    _ => {}
                },
                _ => {}
            }
            parts.push(part);
            self.at += 5 + length;
        }
        // What was read is not needed twice.
        if self.at > 4 {
            self.bytes.drain(4..self.at);
            self.at = 4;
        }
        Ok(parts)
    }

    /// Whether its last part has arrived.
    pub fn is_whole(&self) -> bool {
        #[cfg(fault = "a_broken_download_looks_whole")]
        return self.at == 4 && self.bytes.len() == 4;
        #[cfg(not(fault = "a_broken_download_looks_whole"))]
        self.ended
    }

    /// Whether the file has what a piece belongs to.
    fn has(&self, of: Of) -> Result<(), String> {
        let shapes = &self.contents.shapes;
        match of {
            Of::Skin(skin) => known(skin, self.contents.skins.len()).map(drop),
            Of::Level { shape, level } => {
                known(level, shapes[known(shape, shapes.len())?].errors.len()).map(drop)
            }
            _ => Ok(()),
        }
    }

    /// A piece that was fetched alone, no longer squeezed. See [`Later`].
    pub fn piece(&self, bytes: &[u8]) -> Result<Sealed, String> {
        let mut input = In(bytes);
        let mut read = || {
            let (kind, length) = (input.take(1)?[0], input.u32()?);
            let part = self.seal(kind, input.take(length)?)?;
            if input.0.is_empty() { Ok(part) } else { Err("a piece of it is too long".to_owned()) }
        };
        read().map_err(damaged)
    }

    /// Finds out what a part belongs to, and whether that is there.
    fn seal(&self, kind: u8, bytes: &[u8]) -> Result<Sealed, String> {
        let mut input = In(bytes);
        let shapes = &self.contents.shapes;
        let of = match kind {
            0 => Of::Contents,
            1 => Of::Skin(known(input.u32()?, self.contents.skins.len())?),
            2 => {
                let shape = known(input.u32()?, shapes.len())?;
                Of::Level { shape, level: known(input.u32()?, shapes[shape].errors.len())? }
            }
            3 => Of::Bones(known(input.u32()?, shapes.len())?),
            4 => Of::Take(known(input.u32()?, shapes.len())?),
            5 => Of::Later,
            _ => return Err(format!("this version knows no part of kind {kind}")),
        };
        let bones = match of {
            Of::Level { shape, .. } | Of::Take(shape) => self.bones[shape],
            _ => 0,
        };
        Ok(Sealed { of, bones, bytes: input.0.to_vec() })
    }
}

fn known(number: usize, count: usize) -> Result<usize, String> {
    if number < count { Ok(number) } else { Err(format!("there is no number {number} of {count}")) }
}

impl Sealed {
    fn unpack(&self) -> Result<Part, String> {
        let mut input = In(&self.bytes);
        let part = match self.of {
            Of::Contents => {
                let count = input.count(4)?;
                let skins = (0..count).map(|_| input.text()).collect::<Result<Vec<_>, _>>()?;
                let count = input.count(32)?;
                let shapes = (0..count).map(|_| {
                    let (name, low, high) = (input.text()?, input.vec3()?, input.vec3()?);
                    let levels = input.count(4)?;
                    let errors = (0..levels).map(|_| input.f32()).collect::<Result<_, _>>()?;
                    Ok(Outline { name, low, high, errors })
                });
                Part::Contents(Contents { shapes: shapes.collect::<Result<_, String>>()?, skins })
            }
            Of::Skin(skin) => {
                let count = input.count(4)?;
                let sizes = (0..count).map(|_| {
                    let number = known(input.u32()?, SIZES)?;
                    let bytes = size_bytes(number);
                    let (color, slope) = (input.take(bytes)?.to_vec(), input.take(bytes)?.to_vec());
                    Ok((number, Size { color, slope }))
                });
                Part::Skin { skin, sizes: sizes.collect::<Result<_, String>>()? }
            }
            Of::Level { shape, level } => {
                let mesh = take_mesh(&mut input)?;
                // A point that names a bone which is not there would hang on one of another body.
                let named = mesh.points.as_chunks::<POINT_BYTES>().0.iter().flat_map(|point| {
                    let (bones, weights) = (&point[32..36], &point[36..40]);
                    bones
                        .iter()
                        .zip(weights)
                        .filter(|(_, weight)| **weight > 0)
                        .map(|(bone, _)| usize::from(*bone))
                });
                let bones = self.bones;
                #[cfg(not(fault = "bones_are_believed"))]
                if bones > 0 && named.max().is_some_and(|bone| bone >= bones) {
                    return Err("a shape in it hangs on a bone that is not there".to_owned());
                }
                Part::Level { shape, level, mesh }
            }
            Of::Bones(shape) => Part::Bones { shape, bones: take_bones(&mut input)? },
            Of::Take(shape) => Part::Take { shape, take: take_take(&mut input, self.bones)? },
            Of::Later => Part::Later(take_later(&mut input)?),
        };
        if input.0.is_empty() { Ok(part) } else { Err("a part of it has something left over".to_owned()) }
    }
}
