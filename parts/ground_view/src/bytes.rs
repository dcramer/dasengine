//! Orders on their way to another thread.

use crate::{
    MatterLook, Order, Tile,
    woods::{GrassOrder, GrownOrder, Solid},
};
use das_entity::{Component, Reader, read_component, write_component};
use das_ground::{Bend, Grown, Growth, Land, Layer, Matter, Recipe, Stroke3};
use das_math::{DVec3, Vec3};
use das_plants::{Blades, Plant, Size};
use das_render::Packed;

fn put<T: Component>(out: &mut Vec<u8>, value: T) {
    let start = out.len();
    out.resize(start + T::INFO.size, 0);
    write_component(&mut out[start..], value);
}

fn take<T: Component>(reader: &mut Reader) -> Result<T, String> {
    read_component(reader.take(T::INFO.size)?).ok_or_else(|| "an order for ground is damaged".to_owned())
}

fn take_f32(reader: &mut Reader) -> Result<f32, String> {
    Ok(f32::from_bits(reader.u32()?))
}

fn put_wide(out: &mut Vec<u8>, v: DVec3) {
    v.to_array().iter().for_each(|part| out.extend(part.to_bits().to_le_bytes()));
}

fn take_wide(reader: &mut Reader) -> Result<DVec3, String> {
    let mut part = || reader.u64().map(f64::from_bits);
    Ok(DVec3::new(part()?, part()?, part()?))
}

/// What kind of order it is comes first.
const GROUND: u8 = 0;
const PLANT: u8 = 1;
const GRASS: u8 = 2;
const GROWN: u8 = 3;

/// Reads an order and does it.
pub(crate) fn make(order: &[u8]) -> Result<Packed, String> {
    match order.first() {
        Some(&PLANT) => make_plant(&mut Reader::new(&order[1..])),
        Some(&GROWN) => read_grown(&mut Reader::new(&order[1..]))?.make(),
        Some(&GRASS) => read_grass(&mut Reader::new(&order[1..]))?.make(),
        _ => Order::from_bytes(order)?.make(),
    }
}

/// What grows on the land does not change its shape, so that is left out.
fn put_recipe(out: &mut Vec<u8>, recipe: &Recipe) {
    put(out, recipe.land);
    out.extend([recipe.layers.len() as u8, recipe.matters.len() as u8]);
    recipe.layers.iter().for_each(|step| put(out, *step));
    recipe.matters.iter().for_each(|matter| put(out, *matter));
    out.extend((recipe.bends.len() as u32).to_le_bytes());
    recipe.bends.iter().for_each(|bend| put(out, *bend));
}

fn take_recipe(reader: &mut Reader) -> Result<Recipe, String> {
    let land: Land = take(reader)?;
    let (layers, matters) = (reader.u8()?, reader.u8()?);
    let layers = (0..layers).map(|_| take::<Layer>(reader)).collect::<Result<_, _>>()?;
    let matters = (0..matters).map(|_| take::<Matter>(reader)).collect::<Result<_, _>>()?;
    let bends = (0..reader.count(40)?).map(|_| take::<Bend>(reader)).collect::<Result<_, _>>()?;
    Ok(Recipe { land, layers, matters, growths: Vec::new(), bends })
}

fn put_strokes(out: &mut Vec<u8>, strokes: &[Stroke3]) {
    out.extend((strokes.len() as u32).to_le_bytes());
    for stroke in strokes {
        put_wide(out, stroke.at);
        out.extend(stroke.radius.to_bits().to_le_bytes());
        out.extend(stroke.order.to_le_bytes());
        out.extend(stroke.matter.to_le_bytes());
    }
}

fn take_strokes(reader: &mut Reader) -> Result<Vec<Stroke3>, String> {
    let count = reader.count(34)?;
    let mut strokes = Vec::with_capacity(count);
    for _ in 0..count {
        let at = take_wide(reader)?;
        let (radius, order, matter) = (take_f32(reader)?, reader.u32()?, reader.u16()?);
        strokes.push(Stroke3 { at, radius, order, matter });
    }
    Ok(strokes)
}

fn put_all(out: &mut Vec<u8>, numbers: &[f32]) {
    numbers.iter().for_each(|number| out.extend(number.to_bits().to_le_bytes()));
}

fn take_three(reader: &mut Reader) -> Result<Vec3, String> {
    Ok(Vec3::new(take_f32(reader)?, take_f32(reader)?, take_f32(reader)?))
}

impl Order {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(512 + self.strokes.len() * 34);
        out.push(GROUND);
        put_recipe(&mut out, &self.recipe);
        for look in &self.looks {
            let color = look.color;
            put_all(&mut out, &[color.x, color.y, color.z, look.roughness, look.glow]);
            out.push(look.surface);
        }
        out.extend([self.tile.level, self.tile.face]);
        out.extend(self.tile.x.to_le_bytes());
        out.extend(self.tile.y.to_le_bytes());
        put_wide(&mut out, self.middle);
        put_strokes(&mut out, &self.strokes);
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        let reader = &mut Reader::new(bytes);
        if reader.u8()? != GROUND {
            return Err("this is no order for ground".to_owned());
        }
        let recipe = take_recipe(reader)?;
        let mut looks = Vec::with_capacity(recipe.matters.len());
        for _ in &recipe.matters {
            let color = take_three(reader)?;
            let (roughness, glow, surface) = (take_f32(reader)?, take_f32(reader)?, reader.u8()?);
            looks.push(MatterLook { color, roughness, glow, surface, blades: None });
        }
        let (level, face) = (reader.u8()?, reader.u8()?);
        let tile = Tile { level, face, x: reader.u32()? as i32, y: reader.u32()? as i32 };
        let middle = take_wide(reader)?;
        Ok(Self { recipe, looks, tile, middle, strokes: take_strokes(reader)? })
    }
}

pub(crate) fn plant_order(plant: &Plant, size: Size, form: u32, level: u8) -> Vec<u8> {
    let mut out = vec![PLANT, level];
    out.extend(form.to_le_bytes());
    out.extend(plant.to_bytes());
    put_all(&mut out, &[size.tall, size.trunk]);
    out
}

/// So that the coarse ones can be made first.
pub(crate) fn plant_level(order: &[u8]) -> u8 {
    u8::MAX - order.get(1).copied().unwrap_or(0)
}

fn make_plant(reader: &mut Reader) -> Result<Packed, String> {
    let (level, form) = (reader.u8()?, reader.u32()?);
    let plant = Plant::from_bytes(reader.take(Plant::BYTES)?).ok_or("an order for a plant is damaged")?;
    let size = Size { tall: take_f32(reader)?, trunk: take_f32(reader)? };
    Ok(plant.grow(size, form, level).pack())
}

pub(crate) fn grown_order(order: &GrownOrder) -> Vec<u8> {
    let mut out = Vec::with_capacity(1024);
    out.push(GROWN);
    put_recipe(&mut out, &order.recipe);
    out.push(order.recipe.growths.len() as u8);
    order.recipe.growths.iter().for_each(|growth| put(&mut out, *growth));
    out.push(order.which.len() as u8);
    out.extend(&order.which);
    out.extend([order.level, order.face]);
    order.at.iter().for_each(|at| out.extend(at.to_le_bytes()));
    out
}

fn read_grown(reader: &mut Reader) -> Result<GrownOrder, String> {
    let mut recipe = take_recipe(reader)?;
    let count = reader.u8()?;
    recipe.growths = (0..count).map(|_| take::<Growth>(reader)).collect::<Result<_, _>>()?;
    let count = usize::from(reader.u8()?);
    let which = reader.take(count)?.to_vec();
    let (level, face) = (reader.u8()?, reader.u8()?);
    Ok(GrownOrder { recipe, which, level, face, at: [reader.u32()? as i32, reader.u32()? as i32] })
}

/// What grows on a square: how many of each growth, and then all of them.
pub(crate) fn grown_facts(all: &[Vec<Grown>]) -> Vec<u8> {
    let mut out = vec![all.len() as u8];
    for list in all {
        out.extend((list.len() as u32).to_le_bytes());
        for Grown { which, number, foot, up, size, turn, form } in list {
            out.extend([which.to_le_bytes(), number.to_le_bytes()].as_flattened());
            put_wide(&mut out, *foot);
            put_all(&mut out, &[up.x, up.y, up.z, *size, *turn]);
            out.extend(form.to_le_bytes());
        }
    }
    out
}

pub(crate) fn read_facts(facts: &[u8]) -> Result<Vec<Vec<Grown>>, String> {
    let reader = &mut Reader::new(facts);
    let mut all = Vec::new();
    for _ in 0..reader.u8()? {
        let count = reader.count(52)?;
        let mut list = Vec::with_capacity(count);
        for _ in 0..count {
            let (which, number, foot) = (reader.u16()?, reader.u16()?, take_wide(reader)?);
            let (up, size, turn) = (take_three(reader)?, take_f32(reader)?, take_f32(reader)?);
            list.push(Grown { which, number, foot, up, size, turn, form: reader.u32()? });
        }
        all.push(list);
    }
    Ok(all)
}

pub(crate) fn grass_order(order: &GrassOrder) -> Vec<u8> {
    let mut out = Vec::with_capacity(512 + order.strokes.len() * 34);
    out.push(GRASS);
    put_recipe(&mut out, &order.recipe);
    for blades in &order.blades {
        // Nothing grows where there are none.
        let (color, tall, thick) = blades.map_or((Vec3::ZERO, 0.0, 0.0), |b| (b.color, b.tall, b.thick));
        put_all(&mut out, &[color.x, color.y, color.z, tall, thick]);
    }
    out.extend([order.level, order.face, u8::from(order.fine)]);
    order.at.iter().for_each(|at| out.extend(at.to_le_bytes()));
    put_wide(&mut out, order.middle);
    put_strokes(&mut out, &order.strokes);
    out.extend((order.solid.len() as u32).to_le_bytes());
    for Solid { from, to, radius } in &order.solid {
        put_all(&mut out, &[from.x, from.y, from.z, to.x, to.y, to.z, *radius]);
    }
    out
}

fn read_grass(reader: &mut Reader) -> Result<GrassOrder, String> {
    let recipe = take_recipe(reader)?;
    let mut blades = Vec::with_capacity(recipe.matters.len());
    for _ in &recipe.matters {
        let (color, tall, thick) = (take_three(reader)?, take_f32(reader)?, take_f32(reader)?);
        let sound = tall.is_finite() && (0.01..=20.0).contains(&tall) && thick > 0.0;
        blades.push(sound.then_some(Blades { color, tall, thick }));
    }
    let (level, face, fine) = (reader.u8()?, reader.u8()?, reader.u8()? != 0);
    let at = [reader.u32()? as i32, reader.u32()? as i32];
    let middle = take_wide(reader)?;
    let strokes = take_strokes(reader)?;
    let count = reader.count(28)?;
    let mut solid = Vec::with_capacity(count);
    for _ in 0..count {
        solid.push(Solid { from: take_three(reader)?, to: take_three(reader)?, radius: take_f32(reader)? });
    }
    Ok(GrassOrder { recipe, blades, level, face, at, fine, middle, strokes, solid })
}
