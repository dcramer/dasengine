use crate::codec::{Detail, get_component, get_entity, get_varint, put_component, put_entity, put_varint};
use das_entity::{Component, ComponentId, Entity, Reader, World};
use das_math::DVec3;
use das_place::Spot;

/// Something that happened once, for show: a shot, an explosion, a door that squeaks. Nobody waits for it, and
/// it may get lost. What must stay true belongs in a component.
#[derive(Clone, Debug, PartialEq)]
pub struct Announcement {
    pub spot: Spot,
    /// How far away it can be noticed, in metres.
    pub reach: f32,
    /// Only for this player. Everyone near, if it is none.
    pub only: Entity,
    /// Not for this player, whose browser has already shown it.
    pub except: Entity,
    pub component: ComponentId,
    pub bytes: Vec<u8>,
}

/// Tells everyone within `reach` metres. In [`Game::act`], set `except` to the player who acts: their browser
/// runs the same code and shows it at once.
///
/// [`Game::act`]: https://docs.rs/das_game
pub fn announce<T: Component>(world: &mut World, spot: Spot, reach: f32, except: Entity, what: T) {
    let component = known::<T>(world);
    let mut bytes = vec![0; T::INFO.size];
    das_entity::write_component(&mut bytes, what);
    world.tell(Announcement { spot, reach, only: Entity::NONE, except, component, bytes });
}

fn known<T: Component>(world: &World) -> ComponentId {
    let name = T::INFO.name;
    world.registry().id_of::<T>().unwrap_or_else(|| {
        panic!("browsers do not know {name}. Add world.register::<{name}>() to the game's register function")
    })
}

/// Tells one player, wherever they are.
pub fn announce_to<T: Component>(world: &mut World, only: Entity, what: T) {
    let component = known::<T>(world);
    let mut bytes = vec![0; T::INFO.size];
    das_entity::write_component(&mut bytes, what);
    let spot = world.get::<Spot>(only).copied().unwrap_or_default();
    world.tell(Announcement { spot, reach: f32::MAX, only, except: Entity::NONE, component, bytes });
}

impl Announcement {
    /// What it says, if it is a `T`. For tests and records of a match.
    pub fn is<T: Component>(&self, world: &World) -> Option<T> {
        let same = world.registry().id_of::<T>() == Some(self.component);
        same.then(|| das_entity::read_component(&self.bytes)).flatten()
    }

    pub fn put(&self, out: &mut Vec<u8>, world: &World, tick: u32) {
        put_varint(out, u64::from(self.component.number()));
        out.extend(tick.to_le_bytes());
        put_entity(out, self.spot.place);
        self.spot.at.to_array().iter().for_each(|part| out.extend((*part as f32).to_le_bytes()));
        put_component(out, world.registry().info(self.component), &self.bytes, Detail::Compact);
    }

    /// Reads what [`put`](Self::put) wrote. Returns the tick when it happened too.
    pub fn read(reader: &mut Reader, world: &World) -> Result<(u32, Self), String> {
        let number = u16::try_from(get_varint(reader)?).ok();
        let component = number.and_then(|number| world.registry().by_number(number));
        let component = component.ok_or("it announces an unknown component. Reload the page")?;
        let tick = reader.u32()?;
        let place = get_entity(reader)?;
        let mut part = || reader.u32().map(|bits| f64::from(f32::from_bits(bits)));
        let at = DVec3::new(part()?, part()?, part()?);
        let info = world.registry().info(component);
        let mut bytes = vec![0; info.size];
        get_component(reader, info, Detail::Compact, &mut bytes)?;
        let spot = Spot { at, place, ..Spot::default() };
        let all = Self { spot, reach: 0.0, only: Entity::NONE, except: Entity::NONE, component, bytes };
        Ok((tick, all))
    }
}
